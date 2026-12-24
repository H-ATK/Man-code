# IR-42（R-12）四版本复现矩阵（R18/R19/R20/R21）+ R20 边界回归：`*r0` 直接访问（B6-R22，2026-12-24 下午）

> **状态**：验证/测试完成；全量门/CI 见 §4；**IR-42 → CLOSED_BY_REVIEW（P0；P21b `0693c4c3`/D165：R21 修复 + R22 归因闭证 + CI/回填 + docs；本线提供矩阵证据、不自行关闭）**；R20 CI/回填仍 HOLD（不 clean 收口、不 backfill）；GAP-03 仍 OPEN；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/lanc/tests/borrow_soundness.rs`（+1 测试 `direct_deref_of_borrowed_ref_local`）；**未改核心代码**（R22 为归因闭证 + 边界锁定）；另新增 4 个复现 JSON 证据（`ir-42-repro-{r18,r19,r20,r21}-2026-12-24.json`）；测试 **1795→1796**；`borrow_soundness` 63→**64**；`checks` 406 不变。

## 1. IR-42 归因矩阵（R18/R19/R20/R21 同构建/同脚本/同 11 用例）
**方法**：临时 worktree 检出 `681d8c10`（R18）、`94fd5592`（R19）、`ff6bc1b3`（R20）、`4c6c80c2`（R21），共享 `CARGO_TARGET_DIR`（`%TEMP%\man-bisect-target`）各 `cargo build -p lanc`（dev，约 11–14s/个；未改仓库/未污染主 target）；用 verify 的 `scripts/verify-r12-ir42-repro.ps1` 对 `scripts/verify-r12-cases/` 11 例只读 `--check`；worktree 用后即删。**二进制未入库**（SHA 见 JSON `binary.sha256`）。

| 构建 | commit | correct/11 | FP | FN | 说明 |
|---|---|---|---|---|---|
| R18 | `681d8c10` | 5/11 | 2（K、B 旧 a3 误拒） | 4（P2/P4/P7/P11 新 b3 放行） | 字段到字段 Vec 引入即受影响 |
| R19 | `94fd5592` | 5/11 | 2（同） | 4（同） | 与 R18 完全一致 |
| R20 | `ff6bc1b3` | 5/11 | 2（同） | 4（同） | 与 R18/R19 完全一致 → **R20 非引入者** |
| R21 | `4c6c80c2` | **11/11** | 0 | 0 | 直线块修复生效 |

- **结论**：R-12 缺陷**自 R18 起即存在**（R18/R19/R20 三版同 6 处不一致：2 FP + 4 FN）；**R20 非引入者**（与 P21 `60cdf009` 代码链结论一致：R5 `c318feaa` 非入口块 vec_push 映射 + R1 `4eec1911` 静态回退既有；R18 引入依赖；R20 diff 不触及）；R21 修复 11/11。**R18/R19 复现确认项完成**（P21 关闭路径之一）。
- **证据 JSON**（本目录）：`ir-42-repro-r18-2026-12-24.json`、`ir-42-repro-r19-2026-12-24.json`、`ir-42-repro-r20-2026-12-24.json`、`ir-42-repro-r21-2026-12-24.json`（含 binary mtime/sha256、逐例 exit/error、summary）。
- **复跑**：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-r12-ir42-repro.ps1 -Lanc <bin> -OutJson <out.json> -Label Rxx`（脚本属 verify；本线只读运行；构建命令见上）。

## 2. R20 边界回归：`*r0` 直接读写 while `r0` 被借（GAP-03 R20 遗留“未系统测”项）
Rust 1.100.1 实测（`%TEMP%\rs22`）与 Man 当前行为（R21 构建）一致：

| 场景 | Rust | Man（R21） | 说明 |
|---|---|---|---|
| `r=&mut r0; *r0=5; **r`（写，可变借用活跃） | 拒 | 拒（`无法写入 r0.*：被 &mut r0`） | A |
| `s=&r0; *r0=5; **s`（写，共享借用活跃） | 拒 | 拒（`无法写入 r0.*：被 &r0`） | B |
| `r=&mut r0; y=*r0; **r`（读，可变借用活跃） | 拒 | 拒（`无法读取 r0.*：被 &mut r0`） | D |
| `s=&r0; y=*r0; **s`（读，共享借用活跃） | 允 | 允 | C |
| `r=&mut r0; y=*r0;`（`r` 之后未用 = NLL 死） | 允 | 允 | E |
| `r=&mut r0; *r0=5; y=*r0;`（`r` 死） | 允 | 允 | G |

- 含义：R20 证据中“`*r0` 直接读写 while `r0` 被借未系统测”经实测**已由现有 orig-probe 回退覆盖**（无需新规则）；R22 以测试锁定（防回归）。
- 新测试 `direct_deref_of_borrowed_ref_local`（`borrow_soundness`）：3 拒（A/B/D）+ 3 允（C/E/G）。

## 3. 验证
- `borrow_soundness` 63→**64**；总测试 1795→**1796**；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 隔离：构建在 `%TEMP%` 临时 worktree + 独立 target，未触碰主 `target`/仓库 WIP；worktree 已删除；未提交二进制。

## 4. 测试与证据（回填）
- `evidence -Update` → 129/1800/6/1794/1796；`-CheckOnly` OK（B2 `borrow_soundness` 64、`checks` 406 同步）；`manifest.tests=1796`。
- 状态补充（P21b `0693c4c3`/D165）：IR-42 **CLOSED_BY_REVIEW**（P0；非 R20 闭环）；IR-41 亦 CLOSED_BY_REVIEW；B04 fixed-build EXECUTED_VERIFY（限定非 C+3）；29FI 28/1；v26 42/CLOSED 26/OPEN 7（P0 3：IR-01/02/03）；C+4 内部候选启动（D167；pinned base=R22 `a62031e6` + 回填；非 release-ready、不发布）；**R20 仍 HOLD、不 backfill、不 clean 收口**。
- 全量门：**通过：`13:09:36–13:24:46`（910.1s ≈15.2min；exit 0；1796 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8aeed473`（含 Lead 更新；未触碰本线文件）；committed 仅 `tests/borrow_soundness.rs`（核心/其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R22 只跑 CI。
- CI：**`a62031e6` CI run 51517506048 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；C+4 pinned head 公布 `7539ff37`（R22+图标+B04 修复+P21b 闭环+D167），**R22 回填 post-pin 落于其上**。IR-39/IR-40 CLOSED（v20）；C+3 仅内部冻结；无发布；**用户 13:53「本轮结束后先暂停」**：R22 回填后暂停，R23–R40 待用户恢复。
- **IR-42 状态**：仍 OPEN；本 R22 提供 R18/R19 复现确认（P21 关闭路径项）+ R21 CI/回填（`dd410ec0`）+ docs R-12 更正（`d83dba06`）→ 建议 independent P21b/Lead 评估关闭；**R20 仍 HOLD、不 backfill、不 clean 收口**。
- **P21 遗留建议（后续轮）**：条件/循环块 `vec_push` 保守歧义；**R23 审计实测**（`mainline-audit-2026-12-24.md` §2.4）：条件分支多候选基 → **FN**（C1–C3），循环单候选 → 保守拒（L1）；R1 静态回退其它非直线块仍可能 FP；建议 R23 做多基保守映射/active-base 校验。

## 5. 边界（诚实）
- 矩阵仅 11 例（P20/verify 用例集）；不是全量 fuzz/穷举；R18/R19/R20 的“同 6 处”只对这 11 例成立。
- `*r0` 边界只测 i64/双层引用；`*r0` 写经字段/方法接收者、三层及以上未单独测（R20 `**r`/`***r2` 另测）。
- R22 未改核心代码；GAP-03 仍 OPEN（FnOnce、自定义迭代器、线程/锁/SMP、更多嵌套/组合）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
