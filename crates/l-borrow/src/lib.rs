//! 借用路径与冲突判定（纯逻辑，无遍历）。
//!
//! 设计见 `docs/l3/borrow-design.md` §2–§3。
//!
//! 这个模块**没有任何 IO 和遍历**：只回答"这两个借用冲突吗"。
//! 把它独立出来，是因为冲突判定错了整个借用检查就错了，
//! 而它是最容易用单测钉死的部分。

pub mod check;
pub mod move_check;

pub use check::check;
pub use move_check::check_moves;

use std::fmt;

/// 路径上的一段。
///
/// **v1 的两个保守选择**（见设计 §3）：
/// - `Index` 不记具体下标 → `a[0]` 与 `a[1]` 视为同一路径
/// - `Deref` 不记被解引用的指针 → `*p` 与 `*q` 视为同一路径
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Segment {
    Field(String),
    Index,
    Deref,
}

impl fmt::Display for Segment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Segment::Field(name) => write!(f, ".{name}"),
            Segment::Index => write!(f, "[…]"),
            Segment::Deref => write!(f, ".*"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorrowKind {
    Shared,
    Mut,
}

impl fmt::Display for BorrowKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BorrowKind::Shared => write!(f, "&"),
            BorrowKind::Mut => write!(f, "&mut "),
        }
    }
}

/// 一个借用：根 + 路径 + 种类。
#[derive(Clone, Debug)]
pub struct Borrow {
    /// 根的局部变量编号（用 `u32` 而不是具体 crate 的 id，保持本模块独立）
    pub root: u32,
    pub path: Vec<Segment>,
    pub kind: BorrowKind,
    /// 借用所在的作用域深度；到这一层结束时释放
    pub scope: usize,
    /// 存放这个引用值的局部（`let r = &x` / 临时引用）。它 `StorageDead` 时借用也结束。
    ///
    /// 这样 `f(&mut x); f(&mut x)` 的临时借用不会拖到函数末（D65 方法调用需要）。
    pub holder: Option<u32>,
    /// B5-R26：重借用链的**祖先 ref 局部**（`let a = &mut v; let b = &mut *a` → b 的事实
    /// root=`v`、ancestors=`[a]`）。创建新事实与“经派生引用访问”时排除这些祖先持有者的事实
    ///（它们与 root 事实是同一条贷款，不应自冲突）；空 = 非重借用/直接借用。
    pub ancestors: Vec<u32>,
    /// B5-R27：**共享重借用自 `&mut` 基础贷款**（`let a = &mut x; let b = &*a` / `let s: &T = a`）——
    /// 有效 `kind` 记 `Mut`（直接读/写/移/析构根都被拒，符合 &mut 排他），但渲染仍按 `&`，
    /// 且“经源 `*a`/经派生 `*b` 读”豁免（`conflict_with_excluding` 跳过祖先含被访问 ref 的 soft 事实）；
    /// 持有者传播按共享（多持有者）。false = 普通借用/`&mut` 重借用。
    pub soft_shared: bool,
    /// B6-R3：**聚合持有者的字段偏移**——当本事实挂在聚合局部 `w` 上（`let w = P(&mut x, &mut y)`）时，
    /// 记录该引用在 `w` 里的字段路径（`[Field a]` / `[Index]`），供 `*w.a`/`*w.b` 读写映射到各自基
    /// （多基字段各归各的；空 = 直接持有/非聚合/未知）。只用于映射，不参与冲突判定。
    pub holder_path: Vec<Segment>,
    /// B9-R17：**祖先→根的字段来源路径**——当事实经祖先局部 `a` 的字段引用链解析到根 `r`
    ///（如 `sa.w.r` → 根 p3、祖先 sa）时，记录从 `a` 到被引用点的路径（`[Field w, Field r]`）；
    /// 供 B7-R3「容器借用 vs 元素借用」比较：新借用首字段与来源首字段不同 → 不同字段兄弟区不冲突。
    pub origin: Vec<Segment>,
    /// 附加信息，方便诊断（比如变量名）
    pub label: String,
}

impl Borrow {
    pub fn new(
        root: u32,
        path: Vec<Segment>,
        kind: BorrowKind,
        scope: usize,
        label: impl Into<String>,
    ) -> Self {
        Self {
            root,
            path,
            kind,
            scope,
            holder: None,
            ancestors: Vec::new(),
            soft_shared: false,
            holder_path: Vec::new(),
            origin: Vec::new(),
            label: label.into(),
        }
    }

    /// 渲染成 `&mut s.x` 这样的可读形式。
    pub fn render(&self) -> String {
        // soft_shared 的有效 kind 是 Mut（排他判据），但语义上是共享视图（从 &mut 重借用/复制）→ 按 `&` 渲染。
        let kind = if self.soft_shared {
            BorrowKind::Shared
        } else {
            self.kind
        };
        let mut out = format!("{}{}", kind, self.label);
        for seg in &self.path {
            out.push_str(&seg.to_string());
        }
        out
    }

    /// 是否覆盖了另一条路径（本条是另一条的前缀）。
    fn covers(&self, other: &Borrow) -> bool {
        is_prefix(&self.path, &other.path)
    }
}

/// `a` 是不是 `b` 的前缀。
fn is_prefix(a: &[Segment], b: &[Segment]) -> bool {
    a.len() <= b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
}

/// place 的借入视角：借用检查器从 MIR 的 `Place` 转成这个。
pub struct PathOf {
    pub root: u32,
    pub path: Vec<Segment>,
    pub label: String,
}

/// 两个借用是否冲突。
///
/// 三条件（设计 §3）：
/// 1. 同一个根
/// 2. 路径前缀重叠
/// 3. 至少一个是 `&mut`
pub fn conflicts(a: &Borrow, b: &Borrow) -> bool {
    if a.root != b.root {
        return false;
    }
    if !(a.covers(b) || b.covers(a)) {
        return false;
    }
    a.kind == BorrowKind::Mut || b.kind == BorrowKind::Mut
}

/// 冲突时给一句人话解释。
pub fn explain(a: &Borrow, b: &Borrow) -> Option<String> {
    if !conflicts(a, b) {
        return None;
    }

    let a_mut = a.kind == BorrowKind::Mut && !a.soft_shared;
    let b_mut = b.kind == BorrowKind::Mut && !b.soft_shared;
    let why = if a_mut && b_mut {
        "同一处不能同时有两个可变借用"
    } else {
        "有可变借用时不能同时共享借用（或反过来）"
    };

    Some(format!("`{}` 与 `{}` 冲突：{why}", a.render(), b.render()))
}

// ----------------------------------------------------------------------
// 借用集合
// ----------------------------------------------------------------------

/// 当前活跃的借用集合。
#[derive(Default)]
pub struct BorrowSet {
    active: Vec<Borrow>,
}

/// 登记的结果。
pub enum RegisterResult {
    Ok,
    /// 与已有借用冲突（给出冲突的那一条与解释）
    Conflict {
        existing: Borrow,
        reason: String,
    },
}

impl BorrowSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.active.len()
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    /// 登记一个新借用；冲突时不登记。
    pub fn register(&mut self, borrow: Borrow) -> RegisterResult {
        for existing in &self.active {
            if let Some(reason) = explain(existing, &borrow) {
                return RegisterResult::Conflict {
                    existing: existing.clone(),
                    reason,
                };
            }
        }
        self.active.push(borrow);
        RegisterResult::Ok
    }

    /// 深度为 `depth` 的作用域结束时调用：
    /// 释放**该层及更深层**的所有借用（外层不受影响）。
    pub fn release_scope(&mut self, depth: usize) {
        self.active.retain(|b| b.scope < depth);
    }

    pub fn active(&self) -> &[Borrow] {
        &self.active
    }

    /// 某个局部死亡时，释放所有以它为根的借用。
    pub fn release_root(&mut self, root: u32) {
        self.active.retain(|b| b.root != root);
    }

    /// 某个局部死亡时，释放"以它为根"或"引用值存在它里面"的借用。
    ///
    /// holder 规则让临时引用的借用随临时变量一起结束（不是拖到被借用变量死亡）。
    pub fn release_local(&mut self, id: u32) {
        self.active.retain(|b| b.root != id && b.holder != Some(id));
    }

    /// 写某个 place 时，找一个和它冲突的活跃借用。
    pub fn conflict_with(&self, place: &crate::PathOf, kind: BorrowKind) -> Option<&Borrow> {
        let probe = Borrow::new(place.root, place.path.clone(), kind, 0, place.label.clone());
        self.active.iter().find(|b| conflicts(b, &probe))
    }

    /// GAP-02（部分）：把「持有者已经最后一次使用」的借用提前释放。
    ///
    /// v1 原本是纯词法：借用活到被借用者 `StorageDead`。这会把
    /// `let m = &mut a; m.x = 1; a.x` 误判成冲突（m 之后不再用）。
    /// 这里按**线性语句序号**做保守的 last-use 释放；循环/分支下可能
    /// 提前释放或少释放，属于 GAP-02 未关闭部分。
    pub fn release_finished(
        &mut self,
        stmt: usize,
        last_use: &std::collections::HashMap<u32, usize>,
    ) {
        self.active.retain(|b| match b.holder {
            Some(h) => last_use.get(&h).is_some_and(|&u| u >= stmt),
            None => true,
        });
    }
}
