# 新发现 P0（IR 编号待 Lead/independent 登记，暂记 **IR-46 候选**）：引用局部重赋值（直写/条件写）→ 候选基/多基（B6-R27，2026-12-24 傍晚）

> **状态**：实现/测试完成；全量门/CI 见 §5；**新 P0 修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；IR-45 已 CLOSED_BY_REVIEW（P24 `ba71e6aa`/verify `cb409986`；D177/v32）；GAP-03 仍 OPEN；GL-11c 仍 OPEN；**D178：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；R23–R27 不进 C+4**；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`（+1 测试）；无诊断码/语法/其它 crates；测试 **1800→1801**；`borrow_soundness` 68→**69**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN 族；R27 发现；R26 代码 exit 0；rustc 1.100.1 拒）
**引用局部重赋值**（`r: &mut i64`）后经 `&mut *r` 重借用：
```man
// M0（直写）：
let mut r: &mut i64 = &mut z
r = &mut x
let q: &mut i64 = &mut *r
x = 5      // R26 exit 0（FN；rustc 拒）；q 映到 x
```
同族（R26 代码均 exit 0 放行；rustc 拒）：
- **M0** 直写重赋 `r = &mut x`；写 `x` 放行（**M0b** 旧 `z` 写：rustc 允、R26 允——修后仍允）；
- **M1** 两分支条件重赋 `if flag { r=&mut x } else { r=&mut y }`；写 `x`（M1）/`y`（M1b）放行；**M1c** 写旧 `z`：R26 放行（rustc 允；修后保守拒，见 §6）；
- **M2** 单分支 `if flag { r=&mut x }`；写 `x` 放行；**M3** 写旧 `z` 放行（flag=false 时 r 仍指 z；rustc 拒）。
根因：`ref_bases[r]` 对多次不同基赋值置 None（`r=&mut z` + `r=&mut x`）→ R20 引用链在 `*r` 处断开 → q 事实回退 root=r → 写 x/y/z 不冲突。

## 2. 修（`crates/l-borrow/src/check.rs`）
1. 新增 `ref_candidates: HashMap<u32, Vec<RefBase>>`（引用局部候选基）。
2. **重赋值处理**（删除原“不同即 None”逻辑）：
   - **必经直写**（`r = &mut x` 无条件；M0）：覆盖 `ref_bases[r]=Some(x)`、`ref_candidates[r]=[x]` → q 映 x；旧 `z` 写允（M0b）；
   - **非必经（条件）写**（M1/M2）：候选累积（旧基∪新基）；**仅多候选**置 `ref_bases[r]=None`（单候选分支临时如 `_t=&mut a3` 保持 Some——避免破坏 R23/R25 的基解析）；pass-through `r = s` 继承源候选。
3. **创建期 `*r` 多基**：R20 链在 `ref_bases[r]` 为 None 且 `ref_candidates[r]` 非空、直接 `*r`（`a` 空、`cur_path.len()==1`）→ `dyn_whole=Some([])`、`dyn_elem_bases=候选` → 逐候选元素基事实 + 整引用局部代理（root=r, path=[]）；`*q` 允（多事实 holder 歧义→probe 自身）；q 死后/无关值允。
4. 两个误报规避：多候选时**跳过主事实**（root=r/[Deref]；否则与代理/元素事实同 r 根触发“中间引用 r 正被借用”）；**先建元素基事实、后建代理**（否则代理先入 state 后元素事实触发同误报）。
**不改**：R23/R25/R26 移动/推入候选主逻辑（临时单候选仍精确）；R20 链（除多候选回退）；R14；R21。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R26 | R27 |
|---|---|---|
| M0 直写后写 x | exit 0（FN） | **拒**；旧 z 写（M0b）**允**；q 死后写 x **允** |
| M1 条件两分支写 x / 写 y | exit 0（FN） | **拒** / **拒**；仅 `*q` 允；q 死后写 x/y/z 允；无关 w 允 |
| M2 单分支写 x / M3 写旧 z | exit 0（FN） | **拒** / **拒** |
| M1c 两分支写旧 z | 允（rustc 允） | **拒**（保守 FP；见 §6） |
| q 活跃时重赋 `r = &mut w` | — | **拒**（rustc 亦拒） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-r27final.json`；binary sha `962F2574…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| R23/R24/R25/R26 回归 | 通过 | **通过**（borrow 68/68；for_borrow 4/4；全部套件绿） |

## 4. 测试
- 新增 `borrow_soundness` 测试 `ref_local_reassignment_candidates`（**9 拒 + 4 允**）：M0 写 x 拒、旧 z 允、q 死后允；M1 写 x/y 拒、仅 `*q` 允、q 死后写 x/y/z 允、无关 w 允；M2 写 x 拒；M3 写旧 z 拒；q 活跃重赋 r 拒。
- `borrow_soundness` 68→**69**；总测试 1800→**1801**（1805 tests / 6 ignored / 1799 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 69/69；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1805/6/1799/1801；`-CheckOnly` OK（B2 `borrow_soundness` 69、`checks` 406 同步）；`manifest.tests=1801`。

## 5. 全量门/CI（回填）
- 全量门：**通过：`20:16:46–20:31:52`（905.9s ≈15.1min；exit 0；1801 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `63ab76b8`（含 Lead/其他线更新；未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R27 只跑 CI。
- CI：**`a45b1880` CI run 51585696897 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**。无发布；P0 不 waiver；L2。
- **新 P0（IR-46 候选）**：R27 修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭）；P0 不 waiver。
- **IR-45**：已 CLOSED_BY_REVIEW（P24 `ba71e6aa`；verify `cb409986`；D177/v32；R25+R26 修复）；GAP-03 仍 OPEN。
- **C+4（D178）**：用户选 A——暂不做 C+5；C+4 冻结留档（pinned `7539ff37`；含旧 IR-43/IR-45；不验收/不重打/不发布/非 release-ready/final DEFERRED）；**R23–R27 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：当前范围=语言设计清单+编辑器开发清单（Pure 系统暂缓；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载旧版再安装新版（禁止覆盖安装；GAP-35 待实现）；不发布；P0 不 waiver；L2。

## 6. 边界（诚实）
- 覆盖：直写/条件（1–2 分支）引用局部重赋值；`*r` 直接重借用；`*q`/q 死后/无关值允；q 活跃重赋 r 拒。
- **保守 FP**：两分支**都覆盖**旧值时旧值写也拒（M1c；rustc 允——无路径敏感）；单分支旧值拒（M3；rustc 亦拒）；引用链多层含重赋值（如 `**r` 中 r0/r1 重赋）未穷举；间接经字段/数组/枚举保存的引用重赋值（`w.r = &mut x` 条件）沿用 R25 字段候选（F2 已拒）。
- 未穷举：3+ 分支/循环内重赋/`r = s` 条件 pass-through 混合/借用到 `r` 的其他形式（方法接收者 `*r`、`r` 作为参数传走）；R1 静态回退其它非直线块仍可能 FP。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B6；无发布；P0 不 waiver；L2。
