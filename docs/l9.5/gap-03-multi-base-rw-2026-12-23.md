# GAP-03（P0）缺陷修复：多基引用字段的读/写经字段映射（B6-R3，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/lib.rs`（`Borrow.holder_path` 字段，仅映射用）+ `crates/l-borrow/src/check.rs`（`field_list` 标记 holder_path + `map_read_place` 字段前缀选基）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：4 冲突 + 4 正例）；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R2 边界：多基字段的读与写经字段未映射）
R2 的 `field_base` 只用于**创建期重借**（`&mut *w.a`/`&mut *w.b` 事实改挂各自基 root）；但**读 `*w.a`** 与**写经字段 `*w.a = 5`** 仍走 `map_read_place` 的旧路径：多基时 `holder_fact(w)` 不唯一 → 回退 `make_probe`（root=w）→ 与派生 q 事实（root=x）不匹配：
- `struct PM { a: &mut i64, b: &mut i64 }`：`let w = PM(&mut x, &mut y); let q: &mut i64 = &mut *w.a; let n: i64 = *w.a; let m: i64 = *q` 旧允许（应拒）。
- `...; let q = &mut *w.a; *w.a = 5; *q` 旧允许（写经字段与 q 独占冲突，应拒）。
- `w.b` 对 y 同（读/写 `*w.b` 与 q(b) 并存旧允许）。

## 2. 修复
1. **`crates/l-borrow/src/lib.rs`**：`Borrow` 新增 `pub holder_path: Vec<Segment>`（`Borrow::new` 初始化为空）；语义=当事实挂在聚合局部 w 上时，该引用在 w 里的字段偏移（`[Field a]`/`[Index]`），只用于读写映射、不参与冲突判定。
2. **`crates/l-borrow/src/check.rs`**：
   - 预扫聚合时除 `field_base` 外记录 `field_list: Vec<(目标, 前缀, 基)>`；
   - 创建循环后：`holder == Some(w)` 且 `root/path` 与字段基一致的事实 → 标 `holder_path = 前缀`（多基各字段各归各的；单基 Rm/数组/元组同样标记）；
   - `map_read_place` 聚合分支：Deref 前有前缀时**先按 `holder_path == 前缀` 在存活事实中选**（唯一才用），选不到再回退 R1 的 `holder_fact(w)` 整持有者唯一基；命中后 probe=基 root+path+余下投影并排除该事实。
3. 效果：读/写 `*w.a` 映射到 root=x+path、排除 w 的 x 基事实；与 q(a)（root=x）冲突；与 q(b)（root=y）不冲突；写/读另一字段（root=y）只排除 w 的 y 基事实 → 字段拆分保持。

## 3. 行为（rustc 对照）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. `q=&mut *w.a; let n=*w.a; *q`（读 `*w.a` 与 q 独占并存，旧允许）
  2. `q=&mut *w.a; *w.a=5; *q`（写经字段与 q 并存，旧允许）
  3. `q=&mut *w.b; let n=*w.b; *q`（旧允许）
  4. `q=&mut *w.b; *w.b=5; *q`（旧允许）
- 允许：`q=&mut *w.a` 时读/写 `*w.b`（字段拆分）；无 q 读/写 `*w.a`/`*w.b`；写 q 后读/写 `*w.a`（q 已死）；q(b) 时读 `*w.a`；R1/R2/R6/R26–R28 既有正例保持（R1 `*w.r` 读与 q 冲突、R2 m1/m2 等）。
- 预存行为不变：`[&mut a, &mut a]` 创建即拒；`Vec<&mut i64>` 单元读写保持拒绝。

## 4. 测试与全量门（B6-R3）
- 新增 `borrow_soundness::aggregate_multi_base_fields_rw_mapped`：**4 冲突 + 4 正例**；`borrow_soundness` 49→**50**；测试总数 **1777**（1781 tests / 6 ignored / cargo-passed 1775 / +2 rerun=1777）；诊断码 102；bins 129。
- 回归：`l-borrow` 15+6；`borrow_soundness` 50、`ref_container_borrow`、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 全过；**`checks` 401/0/1 ignored（160.62s）**；`evidence -Update` → 129/1781/6/1775/1777；`-CheckOnly` OK（B2 `borrow_soundness` 49→50 同步）。
- 全量门：**通过：`22:35:11–22:48:04`（772.8s ≈12.9min；exit 0；1777 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8f17aa86..HEAD`（无他人提交；Lead D136–D138 H3 启动/夜间授权已在前）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R3 只跑 CI。
- CI：**R3（`cafe99ec`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- 多基字段读写映射覆盖 `Field(name)`（struct）与 tuple `Field(i)`、数组同基 `Index`；**数组混合基、`Vec<&mut T>` 多基、嵌套聚合多基**仍回退旧行为；字段重赋值/部分 move；`EnumPayload`/match 绑定来源；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02 provenance；`holder_path` 只作映射、不参与冲突判定（避免改语义）。
- 候选树不含 B6；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
