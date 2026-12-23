# GAP-03（P0）缺陷修复：`&mut T` 参数的基础贷款（重借用链经参数）（B5-R28，2026-12-23）

> **状态**：实现/测试完成；全量门/CI 见 §4（回填）；**GAP-03 仍 OPEN**（R26–R28 为其中一组缺陷修复，不是关闭）；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（仅借用检查：`&mut` 参数抽象根 + 合成基贷款事实 + 参数值读取按独占）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试：5 冲突 + 5 正例）；无 `lib.rs` 改动（R26/R27 字段复用）；无语言/语法/代码生成/运行时改动；无新诊断码（102 不变）；无新 GAP 编号。

## 1. 缺陷（R26/R27 余项：参数重借用的根贷款）
R26/R27 覆盖了本地 `let a = &mut v` 的最终根；但**函数参数 `&mut T`** 无本地最终根（`ref_bases[a]` 未知）→ 经参数重借用的链仍漏（旧 exit 0；Rust 对照应拒/允许见 §3）：
- `fn f(a: &mut Vec<i64>) { let b: &Vec<i64> = &*a; let c: &Vec<i64> = b; vec_push(a, 2); use c }` —— 写 `*a` 时 b 已死、c 的事实 root=b → 写 `a` 不冲突（悬垂读 c）。
- `fn f(a: &mut i64) { let b=&*a; let c=b; *a=5; *c }`（标量版）；`fn f(a:&mut i64){ let b=&mut *a; let c=&mut *b; *a=5; *c=7 }`（`&mut` 链）；`fn f(a:&mut i64){ let b=&*a; *a=5; *b }`（R27 的写源漏，参数版）；`fn f(a:&mut i64){ let b=&*a; g(a); *b }`（`g` 取 `&mut`，传 `copy a`）。
- 既有正例须保持：`fn f(a:&mut i64){ let b=&*a; let y=*a; let z=*b; }`（读源，Rust 允许）、`b` 死后再写 `*a`、`&mut *a` 写后源用、`g(a)` 无别名、方法 `self`、字段拆分。

**根因**：`&mut T` 参数没有“被借用根”事实——重借用事实旧挂 root=a（参数本身），写 `*a` 经 `holder_fact(a)` 无事实 → 走 orig probe root=a；b 的贷款在 b 最后使用后释放 → 只剩 c 的事实 root=b，写 `*a`（root a）不匹配。

## 2. 修复（`crates/l-borrow/src/check.rs`；+~110 行，无 lib.rs）
1. **`param_base`**：扫描 `Rvalue::Ref{place: p}`，若 `p.local` 是 `&mut T` 参数且 `p.projections` 以 `Deref` 开头（`&*a`/`&mut *a`/`&mut a.x`）→ 记为“被重借用的 `&mut` 参数”。**只对这些参数**生效（其余函数/参数行为不变；避免无谓开销）。
2. **抽象根**：`ref_bases[param] = RefBase{ root: param, path: [], ancestors: [], base_mut: true }`（在扫语句前预置）→ `b=&*a` 事实改写 root=a、path=[]（+余下投影）、ancestors=[a]、base_mut=true；`&*a` 为共享 → 按 R27 规则 `soft_shared`（有效 kind=Mut、渲染 `&`）；`&mut *a` 为 Mut；链 `c=b`：`ref_bases[b]` 继承 → root=a、ancestors=[b,a]。
3. **合成基贷款事实**：函数入口为每个 `param_base` 参数放一条事实 `root=param, path=[], Mut, holder=param`（`killed_by` 登记参数 StorageDead；`in_state[0]` 初始含它；`defined_in[0]` 含该参数 → NLL：参数不再活跃即释放）。这样 `*a` 的映射（`holder_fact(a)`）有根事实；写/读 `*a` 走 mapped probe（排除自身合成事实），与派生 b/c/soft 事实按 R26/R27 规则冲突。
4. **读/拷贝参数值本身**（`g(a)` 传 `copy a`）：在 `check_place_read` 识别“位置为空且 root==holder==local 的 Mut 非 soft 事实”（合成基贷款）→ 排除自身合成事实，并把探针 kind 设为 **Mut**（交出独占引用/潜在写）→ `g(a)` 无别名允许、`let b=&*a; g(a)`/`let b=&mut *a; g(a)` 拒绝（与 Rust 一致）。
5. 其余复用 R26/R27：创建冲突跳过祖先持有者事实、soft-soft 同源共存、经源/派生读豁免、字段路径 `covers` 规则（`&mut a.x` 与读 `a.y` 字段拆分保持）。

## 3. 行为（rustc 对照；修复后）
- 拒绝（`E-BORROW-CONFLICT`）：
  1. 参数复制链写参数：`fn f(a:&mut Vec<i64>){ let b=&*a; let c=b; vec_push(a,2); use c }`
  2. 参数标量复制链：`fn f(a:&mut i64){ let b=&*a; let c=b; *a=5; *c }`
  3. 参数 `&mut` 重借链写参数：`fn f(a:&mut i64){ let b=&mut *a; let c=&mut *b; *a=5; *c=7 }`
  4. 参数写源（共享派生存活）：`fn f(a:&mut i64){ let b=&*a; *a=5; *b }`
  5. 参数传 `&mut`（共享派生存活）：`fn g(a:&mut i64){*a=1} fn f(a:&mut i64){ let b=&*a; g(a); *b }`
- 允许：
  - 读源 `*a`（共享 b 存活：`let y=*a; let z=*b`）、b 死后再写 `*a`、`&mut *a` 写后源用（`*b=2; *a=3`）、`g(a)` 无别名、方法 `self`（`self.bump()`/`self.n=...`）、字段拆分（`&mut s.a` + 读 `s.b`）、`&mut a.x` 与 `&mut a.y` 分离。
- 说明：`g(a)` 的 `copy a` 在 Man 中不是 move（R23 只禁赋值处 `&mut` 复制）；本项将其按“交出独占引用”检查（`g(a)` 后 `*a` 仍可用，但派生 b 存活时拒）。

## 4. 测试与全量门（B5-R28）
- 新增 `borrow_soundness::param_mut_ref_reborrow_keeps_param_loan`：**5 冲突 + 5 正例**（含 `g(a)` 传参、字段拆分）；`borrow_soundness` 46→**47**；测试总数 **1774**（1778 tests / 6 ignored / cargo-passed 1772 / +2 显式 ignored 重跑=1774）；诊断码 **102** 不变；bins 129；R26/R27 测试保持通过。
- 回归：`l-borrow` 15+6；`borrow_soundness` 47、`method_receiver` 7、`nll` 6、`move_borrow` 7、`box_heap` 4、`for_borrow` 9、`ref_container_borrow` 3、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2、`replace_drop` 等全过；**`checks` 401/0/1 ignored（161.04s）**；`evidence -Update` → 129/1778/6/1772/1774；`-CheckOnly` **EVIDENCE COUNTS OK**（B2 当前逐二进制 `borrow_soundness` 46→47 已同步）。
- 全量门：**通过：`20:32:54–20:47:29`（874.2s ≈14.6min；exit 0；1774 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `56b9f52b..3125a90d`：Lead D125–D128（发布冻结/停 workflow/P14/IR-39/十期最终）、verify `1b3074a7`（IR-38 跨平台复现）、independent P14 `df364ff5`、十期最终 `3125a90d`；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结：`release.yml` 已停（`56b9f52b`；D126 核对）；R28 只跑 CI。
- CI：**R28（`c798dec7`）CI success（仅 `ci`：linux-full / test ubuntu-latest / ubuntu-24.04-arm / windows-latest 全绿；**release 未触发**——D121–D128 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；`dev-latest` 仍存在（R27 `bba86dac`；非 C+3；IR-39：用户将删除、尚未删；不新增/不宣传；不得写“已删”）**；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。
- 暂停：**用户 2026-12-23 21:0x“本轮结束后先暂停”**：B5-R28 为本轮；R29 不自动开；待用户恢复（goal 暂停/保留历史）；主线工作区干净（仅我的 WIP 已提交；他人在 WIP 未动）。
- CI（**D121–D128 发布冻结**）：R28 只跑 `ci`（release 不再由 push 触发）；release.yml 已停用自动发布（`56b9f52b`；D126 核对）；**dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39：用户将删除、尚未删；不新增/不宣传；不得写“已删”）**；无发布；**用户 2026-12-23 21:0x“本轮结束后先暂停”**：B5-R28 为本轮；R29 不自动开；待用户恢复（goal 暂停/保留历史）；主线工作区干净（仅我的 WIP 已提交；他人在 WIP 未动）。
- 关联：**D121–D128 发布冻结（用户 2026-12-23）**：`release.yml` 已停（主线 `56b9f52b`；D126 核对：无 push 触发/三上传 `if:false`/contents read；CI/源码/提交正常）；**R28 起只跑 CI，不新增 dev-latest/Release**；**dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39：用户将删除、尚未删；不新增/不宣传；不得写“已删”）**；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0（非 29/29）；F-02/F-03 OPEN；正式发布待全部设计清单+全测试+用户同意；无发布；P0 不 waiver；L2。 C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0（非 29/29）；F-02/F-03 OPEN；H3 22:00。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- 本项只覆盖**被经 Deref 重借用的 `&mut T` 参数**；不重借用的 `&mut` 参数（仅 `*a` 读写）不建合成事实（无需）；`&T` 共享参数沿用旧行为（无排他贷款）。
- 经 match/`EnumPayload` 绑定的 ref、`&mut` 字段/数组元素作为“参数根”的链、跨函数返回引用/逃逸、`&mut` 自别名/`mem_replace` 保守不判、GAP-02 provenance 仍未覆盖。
- 合成基贷款事实增加带重借用参数函数的借用段工作量（仅这类函数；平凡快路径不受影响）；H3 压测（非门）未在本轮复测；下一轮/夜间可核。
- 候选树（C+3/E4 `9b504a93`；D119/D120 冻结）不含 R26–R28（B5 产品不入候选）；不宣称 GAP-03/Gate-L 完成；P0 不 waiver；L2。
