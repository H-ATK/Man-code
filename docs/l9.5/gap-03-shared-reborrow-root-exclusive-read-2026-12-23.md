# GAP-03（P0）缺陷修复：共享重借用自 `&mut` 的根排他读（B5-R27，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**（本项为 R26 边界余项之一，不是关闭）；P0 不 waiver；L2。**范围**：`crates/l-borrow`（借用检查：`Borrow.soft_shared` + `ref_bases.base_mut` + 冲突豁免/共存）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：6 冲突 + 5 正例）；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号（GAP-03 既有）。

## 1. 缺陷（R26 边界记录的余项 → R27 修复）
R26（`eeb48b4d`）修复重借用链根贷款（写/移/析构根）后仍留：**共享重借用/复制自 `&mut` 后直接读根**被允许——
- `let mut x: i64 = 1; let a: &mut i64 = &mut x; let b: &i64 = &*a; let y: i64 = x; let z = *b;` 旧 exit 0（R26 边界 (i)）。Rust（`rustc 1.9x` 实测）：**E0502** `cannot borrow x as immutable because it is also borrowed as mutable`。
- `let s: &i64 = a`（`&mut→&` 复制，MIR 实为 `s = ref a.*` 共享重借用）后 `let y: i64 = x` 旧 exit 0；Rust 同样 E0502。
- 链：`b=&*a; c=&*b; let y=x`、`b=&*a; c=b; let y=x` 同；`&mut` 重借用后读根 `let b=&mut *a; let y=x` 旧已拒（`&mut` 排他）。
- 注：`v[0]`（Vec 下标/`v.len`/`v.ptr.*`）在 R26 前已被既有路径拒绝；本项补的是**标量直接读根**（`let y = x`）等标量路径。

**根因**：`b = &*a` 的共享重借用事实 root=`x`、kind=`Shared`（R26 已改挂最终根）；写/移/析构根时 probe 为 `Mut` → 与 `Shared` 冲突 ✓；但**读根** probe=`Shared` 与 `Shared` 事实**不冲突**（共享-共享合法）→ 漏。语义上 x 仍被 `a` 的 `&mut` 贷款排他占用（b 是它的共享重借用，Rust 中 `x` 在 b 存活期间不可读），故共享视图仍需「根排他」。

## 2. 修复（`crates/l-borrow`；`lib.rs` +~20 / `check.rs` +~40）
1. `RefBase` 增 `base_mut: bool`：`a=&mut x` true；`a=&x` false；重借用/复制继承并或上自身可变性（`b=&*a` 从 &mut → true；`a=&x; b=&*a` → false）。
2. `Borrow.soft_shared: bool`：共享重借用若 `orig_kind==Shared && rb.base_mut` → **有效 `kind=Mut`**（直接读/写/移/析构根一律冲突；`conflicts` 不变），并 `soft_shared=true`（渲染按 `&`；`explain` 把 soft 记为共享侧，避免“两个可变”误述）；`false` = 普通借用/`&mut` 重借用。
3. 持有者：`kind==Mut && !soft_shared` 才走“单持有者”规则；soft 事实按共享保留**全部**持有者（`let s = b` 等复制/传播仍受约束）；下游持有者（pass_edges）祖先链补上游持有者。
4. 冲突豁免（`conflict_with_excluding`）：经源/派生**读**（probe=`Shared`）时跳过「从被访问 ref 派生的 soft 事实」——`let b=&*a; let y=*a`、`let c=&*b; let y=*b`、`let s:&i64=a; let y=*a` 仍允许（与 Rust 一致；rustc 实测 `read_source_while_shared_reborrow`/`copy_read_source`/`copy_chain_read_b` 均 rc=0）。写（probe=`Mut`）不跳过 → `*a=5`/`a.push` 与 shared 视图冲突（与 Rust 一致）。
5. 创建冲突：两个 soft 视图若祖先链相交（同一 `&mut` 基础贷款，如 `[r, r]`、`s1=&*r; s2=&*r`、`s2=&*s1`）→ 可共存；与 R26 祖先持有者跳过一起工作（`[r, r]` 数组/`let q=r;...` 既有正例保持）。
6. 祖先/排除传递：`exclude` 事实的 ancestors 持有者事实跳过（R26）；新增 soft 派生跳过；`map_read_place` 不变（经 b 读映射到 root x，exclude=b）。

## 3. 行为（rustc 对照；修复后）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. 共享重借用读根：`let a=&mut x; let b=&*a; let y=x`（Rust E0502 ✓）
  2. `&mut→&` 复制后读根：`let a=&mut x; let s:&i64=a; let y=x`（Rust E0502 ✓）
  3. 复制链读根：`a=&mut x; b=&*a; c=b; let y=x`（Rust E0502 ✓）
  4. 重借用链读根：`a=&mut x; b=&*a; c=&*b; let y=x`（Rust E0502 ✓）
  5. `&mut` 重借用读根：`a=&mut x; b=&mut *a; let y=x`（Rust E0502 ✓）
  6. 写源：`a=&mut x; b=&*a; *a=5`（Rust E0502 ✓）；写根：`x=5` 仍拒 ✓（R26）。
- 允许（Rust 对照 ✓）：
  - 读源 `*a`（共享 b 存活）、`let s:&i64=a; let y=*a`（copy 读源）、读 `*b`、复制链读 `*b`/`*c`、读根在 b 最后使用之后（NLL）、`a=&x; b=&*a; 读 x`（共享链，无 &mut → 允许）、`*b=2; *a=3` / `*b=2; x-2`（`&mut` 重借用 NLL）、`[r, r]`/`let q=r` 等 R4/R26 正例。
- 门禁/回归：见 §4。

## 4. 测试与全量门（B5-R27）
- 新增 `borrow_soundness::shared_reborrow_from_mut_keeps_root_exclusive_read`：**6 冲突 + 5 正例**；`borrow_soundness` 45→**46**；测试总数 **1773**（1777 tests / 6 ignored / cargo-passed 1771 / +2 显式 ignored 重跑=1773）；诊断码 **102** 不变；bins 129。R26 测试 `reborrow_chain_keeps_root_loan_live`（6 冲突+5 正例）保持通过。
- 回归：`l-borrow` 15+6；`borrow_soundness` 46、`method_receiver` 9（含 `mut_ref_reborrows_at_let_and_assign`：`[r, r]`、`q=r`、`r.bump()`——**曾因两 soft 视图共存未豁免而失败 → 修**）、`nll` 6、`move_borrow` 7、`box_heap` 4、`for_borrow` 9、`ref_container_borrow` 3、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 等全过；**`checks` 401/0/1 ignored（160.73s）**；`evidence -Update` → 129/1777/6/1771/1773；`-CheckOnly` **EVIDENCE COUNTS OK**（B2 当前逐二进制 `borrow_soundness` 45→46 已同步）。
- 全量门：**通过：`19:53:11–20:06:57`（826.3s ≈13.8min；exit 0；1773 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `5eadfbfb..b831db43`：verify `27d0d355`（C+3/E4 全量验证；clean VM 19/19）、Lead `dacfd1b5`（C+3/E4 状态）、independent `b831db43`（P11 本地重打交付复核）；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；C+3/E4 由 Lead/repair/verify（B5 产品不入）。
- CI/release：R21–R26 ci+release success（dev-latest=R26）；**R27（`bba86dac`）ci success + release success（dev-latest=R27）**；IR-36（D118）：C+2 归档/audit/F-02 fixtures 被干跑硬链污染 → Lead 还原 514B/88ff、解链、ARCHIVE 9/9 bad=0；verify 复核 `bfae16b8`、independent P12 `7cb9debe`；P11 `b831db43`（FI-FIND-01/02 CLOSED_BY_REVIEW）；C+3 冻结待 IR-37/P12；非 release-ready/未发布；H3 22:00 进行中；B5 产品不入 C+3。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- 本项只覆盖 **soft 共享视图（共享重借用/复制自 `&mut`）对根的排他读**；R26 余项仍在：参数 `&mut T` 重借用（无本地最终根）沿用旧 root；经 match/`EnumPayload` 来源未进 `ref_bases`（回退旧行为）；分支/循环多来源歧义→None；**读经其他别名/聚合字段/切片视图**未逐项建模（如 `&x` 存进数组/结构后经字段读根——由 R5/R6/R23 传播事实按原路径判）；`&mut` 自别名/`mem_replace` 保守不判；跨函数逃逸/返回引用。
- 共享源链（`a=&x; b=&*a`）读根允许（Rust ✓；无排他贷款）。
- 候选树（E4 `9b504a93` 等）未含本项/R26（B5 产品不入候选）；候选测试临时目录仍固定名（主线已 pid 唯一；建议错峰）。
- 非本项：GAP-02 provenance；GAP-03 其余；不宣称 GAP-03/Gate-L 完成。
