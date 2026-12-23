# GAP-03（P0）缺陷修复：嵌套枚举 payload 与结构体字段里的 Vec（B6-R8，2026-12-24 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/lib.rs`（`Segment` 加 `PartialOrd`/`Ord`）+ `crates/l-borrow/src/check.rs`（`EnumBaseMap` 内层前缀 + 聚合 Enum 嵌套 payload + `EnumPayload` 聚合目标传播 + Vec 映射键 `(根, 字段前缀)` + `vec_push(s.v,..)` + `key_from_projections` 的 `ptr`+Deref 前导）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷
### 1.1 嵌套枚举 payload（`enum E { A(Inner) }`）
`let e = E::A(Inner(&mut x)); let q: &mut i64 = match e { E::A(h) => &mut *h.r, E::B => &mut y }; x = 5i64; *q = 6i64` 旧允许（两层 `E::A(Mid(Inner(&mut x), &mut y))` 的 `&mut *m.h.r` 同）。
根因：`EnumPayload` 绑定的 h 是**聚合局部**（`h = payload(e, v, f) -> Inner`，非 ref 局部）；`enum_base` 只记直接引用 payload（`E::A(&mut x)`）；`h.r` 的字段基未传播 → `&mut *h.r` 挂 root=h，e 死（match 结束）后脱钩。
### 1.2 结构体字段里的 Vec（`struct VS { v: Vec<&mut i64> }`）
`let mut s = VS(vec_new()); vec_push(s.v, &mut a); vec_push(s.v, &mut b); let q = &mut *s.v[0]; a = 5i64; *q` 旧允许（`s.v[1]`/b 同）。
根因：VecPush 只认裸 Vec 局部（`v.projections.is_empty()`）；`vec_push(s.v,..)` 的 vec place 是 `s.v`（root=s、前缀 `[Field v]`）→ 不记元素基；`*s.v[0]` 路径 `[Field v, Field ptr, Deref, Index, Deref]` 的 key 需保留 `Field v`。

## 2. 修复
1. **`lib.rs`**：`Segment` 加 `PartialOrd, Ord`（`vec_ambig: BTreeSet<(u32, Vec<Segment>)>` 需要）。
2. **`check.rs` / 枚举**：
   - `enum_base` 值改为 `Vec<(内层前缀, 基)>`（`EnumBaseMap` 类型别名，避免 clippy::type_complexity）；直接引用 payload → 前缀空；**嵌套 payload** 操作数是带字段基的聚合局部 l → 取 `field_list` 的 `(l, iprefix, base)` 记入。
   - `EnumPayload` 赋值目标为**聚合局部 h** 时（`target_is_ref` 之前）：取 `enum_base[(e, v, idx)]` 中非空前缀条目 → `field_base[(h, iprefix)] = 基`（祖先补 e）并进 `field_list`；直接引用 payload 仍走原 ref 目标继承（改为找空前缀条目）。
   - `&mut *h.r` 创建：key `[Field r]`（或两层 `[Field h, Field r]`）命中 `field_base[(h, …)]` → 改挂 x、祖先 `[h, e]`；e 的旧事实在创建时跳过，e 死后 q 仍约束根。
3. **`check.rs` / Vec**：
   - `vec_next`/`vec_ambig` 键改 `(根局部, 字段前缀)`；`VecPush` 允许纯 Field 前缀（`s.v` → `[Field v]`），记录 `field_base[(s, [Field v, #i])]` 与 `field_list`；`VecNew`/其它裸 Vec 赋值只清 `(target, [])`；字段 Vec 的重赋（`s = …`）仍边界（未清旧映射）。
   - `key_from_projections`：Index 前紧邻 `Field("ptr")` + `Deref`（`*v[0]`/`*s.v[0]`）时，取 `ptr` 之前的 Field 段（`s.v` → `Field v`；裸 `v` → 空）→ `[Field v, #0]`/`[#0]`；否则沿用“最后一个 Deref 之后”的 Field 段（`o.a[0]` → `[Field a, #0]`）。
   - `holder_path`（事实 holder=s 的元素基）标 `[Field v, #0]` → 读写 `*s.v[0]` 按 key 选事实映射 root=a/b。
4. 其余复用 R1–R7：创建跳过祖先、字段/元素拆分、常量下标传播。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：嵌套枚举 `&mut *h.r` 后写 x；两层 `&mut *m.h.r` 后写 x；`s.v[0]` 后写 a；`s.v[1]` 后写 b。
- 允许：嵌套枚举写另一分支的 y（q 在 x）、arm 内直接读 `*h.r`；`s.v[0]` 时写/读 `s.v[1]` 的 b；R1–R7/R6 正例全部回归。
- 预存：`E::A(&mut x)` 直接引用 payload（R4）行为不变；裸 `Vec<&mut i64>`（R5）行为不变；`[&mut a,&mut a]` 创建即拒不变。

## 4. 测试与全量门（B6-R8）
- 新增 `borrow_soundness::enum_nested_payload_and_field_vec_keep_base_loans`：**4 冲突 + 4 正例**；`borrow_soundness` 54→**55**；测试总数 **1782**（1786 tests / 6 ignored / cargo-passed 1780 / +2 rerun=1782）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 55、`ref_container_borrow`、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（162.92s）**；`clippy -p l-borrow --all-targets -- -D warnings` 通过（先修 `type_complexity`：`EnumBaseMap` 别名）；`evidence -Update` → 129/1786/6/1780/1782；`-CheckOnly` OK（B2 `borrow_soundness` 54→55 同步）。
- 全量门：**通过：`02:14:06–02:27:29`（803.3s ≈13.4min；exit 0；1782 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `a76bfaca..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R8 只跑 CI。
- CI：**R8（`d9b056a7`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **运行时下标**（函数参数/循环变量）仍 `[Index]` → 混合基不映射；非入口块/循环 push 歧义；`vec_set`/pop/insert；**字段 Vec 的父结构体重赋值**（`s = …`）未清旧元素映射（边界）；多重嵌套 Vec（`Vec<Vec<&mut T>>`）；嵌套枚举 payload 更深/多引用字段以 `field_list` 已有条目为限；`enum E { A(&mut T) }` 直接引用（R4）覆盖，`A(Vec<&mut T>)` 不覆盖；字段重赋值；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02 provenance。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
