# 主线新一批 40 轮（B4 R1–R40）台账（2026-12-22 起）

> **用户 2026-12-22 12:2x 指示**：“根据清单的改动先清除后台的所有准备好的待发送目标。重开40轮并按清单继续开发。”
> **清除/重置**：后台待发送自动目标已清除（`schedule_list` 空；`job_list` 无运行中作业；无测试孤儿）；旧 goal（**B3**，暂停 21/40，`goal-e5e84fad-…`）**已终止/清除**（phase=complete）；旧批 **B3 终止于 R21**（HEAD `27afe491`；R21 代码 `cc359043`；B3 台账 `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` 保留历史；B2 台账 `mainline-40-rounds-2026-12-20-b2.md` 保留历史）。
> **新批**：从 **HEAD `2e337df0`**（= B3-R21 收口 `27afe491` + D93–D103 核对报告 `2e337df0`）起重新开 **B4 R1–R40**（新 goal `goal-ef6d9edd-e403-4bb0-96af-df5d3546a968`，max 40，armed；每轮结束自动下一轮，B4-R40 后收口）。
> **清单基线（D93–D103，2026-12-22 Lead 更新后）**：**D103：1.0 完整交付 = Gate-L 语言核心 + 全部设计清单项（无排除项）**（宏/L10、GPU/NPU、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线、服务器 GAP-27、产品线/编辑器/Pure/嵌入式/UI/驱动/Man-App/N/MR/CC/UX/H4 全部纳入 1.0；硬平台边界保留：8/16、Xtensa/XT/AT、macOS host/target、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载、通用 Web/后端/云原生）；**顺序：主线核心先、其他线路后**（不抢 P0/资源；D72 阶段不变；修复 AI 支线排在主线核心完成后，当前待命）；D90 全部功能不后置；D91 质量不降提速；Gate-L 未过前不得宣称完成/发布。
> **D93–D103 核对（2026-12-22，R21 后）**：报告 `docs/l9.5/design-docs-reconcile-2026-12-22.md`——D93–D103 决策本体一致；**遗留（Lead 文档，主线未改，只跟踪）**：① D103 的 `1.x` 标签未扫全（~148 处/16 文件；13 处高优先冲突）；② Android 残留 2 处设计（03 L163 `#[jni]`、14 L1057 `android/`）+ 19 jni 示例；③ 19 四处“当前主线暂停 B3-R20”与 AGENTS §1“B3-R21 进行中”状态行滞后；④ 其余 `1.x` 逐章审校。
> **纪律**：双 AI 简化规则（不碰修复 AI 支线/WIP；共享文件写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock`；只 `git add` 自己文件；不用 `github-sync.ps1`；同一时间只一个全量门；一轮一次稳定树门）；D91：P0/安全/ABI/借用/codegen 轮 → 全量 `scripts\check.cmd` + 完整 conformance；非 P0 轮 → precheck + 定向、每 2 轮/里程碑全量；门中修复 AI 只读/待命；每轮：实现 + 测试 + 证据/文档 + 状态/HANDOFF/manifest + 提交/推送 + 孤儿清理；新 `.ps1` 用 UTF-8 BOM；ASCII-only `check.ps1`；提交前 `git status --short`；历史证据/结论不删（不声称“已解决”未经验证项）。
> **主线核心优先级**（不变）：P0 **GAP-03/07/25** → **GL-11c**（HashMap 其他键值/`Entry`/`for`、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）→ **GAP-28/GL-11a**（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针载荷、const 指针/函数指针组合）→ **GL-04f/GAP-19**（`if let`/`while let`/`let ... else` 等）→ **GL-11b/GL-11d/GL-11f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01**；主线核心完成后按 D103 推进其他线路/支线（嵌入式/编辑器/Pure/服务器/兼容/包验证/宏/GPU/游戏/U5/GAP-26 等）。
> **B3 累计成果（R1–R21，供 B4 接续）**：readall 40k `--check` 18.95s → **1.37–1.45s**（≈13.8×；parse 真正 lex+parser 0.24s、resolve 0.217s、lower 0.234s、verify1 0.163s、moves 0.155s、check 0.082s；`MAN_PHASE_TIME` 标签已修正）；测试 **1745**（快照 1749/ignored 6/cargo-passed 1743）；诊断码 **102**；bins 129；内建名 32 行；文法 69/95/17；GAP-03 七刀（方法接收者重借用、`byval`、闭包自动判写、按值 `self` move、`Box` 自动解引用方法 + `place_mutability` Box 链递归）；GAP-25 十二刀（liveness worklist/分块/快速路径、DCE 位标记、move_check DAG、lower flag_scan 合并、OverflowFlag add/sub + 释放快速路径、lexer 字节快路径 + `MAN_PHASE_TIME` 修正）；GL-11c Box 多级；GAP-28 static 前向引用/fn-ptr const alias。

## 轮次表（B4 R1–R40）

| 轮次 | 日期 | 内容（增量） | 测试/证据 | 门/CI | 提交 |
|---|---|---|---|---|---|
| B4-R1 | 2026-12-22 | **GAP-25 P0 lowering body 临时/分配/快速路径**：溢出检查复用同一 bool 临时（`flag = overflow_flag` → `flag = not flag` → `switch flag`；每 add/sub/mul 3→2 临时）+ 容量预留（每局部 10 表/块/入口块）+ 赋值快速路径（`unmark_place` moved 空、`mark_place_initialized` 简单整根、`target_needs_drop` 只算一次、非 Use 不 `dyn_match`）；readall 4k MIR 84,061→**72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 1.64→1.62s 中位（≈−1–2%，噪声内）；H3 仍过；`l-mir/tests/lower.rs` 19→21；测试 1745→1747 | `l-mir/tests/lower.rs` 19→21：`checked_arith_reuses_one_bool_temp_for_flag_and_not`、`scalar_assigns_balance_storage_with_one_temp_per_checked_add`；回归 crates 6 + lanc 29 定向 71 行/1106/0/1；evidence 129 bins/tests 1751/passed 1745/门预期 1747；H3 1.48s/2.08s | **precheck 1 次通过 12:40:33–12:47:33（≈419.6s；71 行/1106/0/1）；官方门尝试 1 通过 12:47:33–13:02:47（≈914.2s；exit 0 / 1747 passed / 0 failed / 6 ignored / 146 行 / QUALITY GATE PASSED / 门后孤儿 0）**；开跑 HEAD `342062b2`（Lead 1.x/Android/状态行清理，仅 docs；门期间无提交；代码树稳定）；P-51 无需；最终 1747 = 门 1747 + 0 | `0f19c1d7` + 状态提交 |
| B4-R2–R40 | — | 待续（每轮一个 Gate-L 主线增量；按上方优先级与 D103） | — | — | — |

## 每轮记录

### B4-R1（2026-12-22）— GAP-25 P0 lowering body 临时/分配/快速路径（完成，待门/提交回填）
- 起点 HEAD `abc64eb6`（B4 重置；含 B3-R21 代码基线 + D93–D103 核对报告）；用户指示见文首（清后台目标/重开 40 轮/按清单继续）。
- 选择：GAP-25 主线继续（P0 最高优先；B4 首轮先做可控、可测的 lowering body 优化）。插桩（`MAN_LOWER_PROFILE3`，已移除）→ 实现（`lower.rs` 单文件）→ 测试（`l-mir/tests/lower.rs` 19→21）→ 回归（71 行/1106/0/1）→ H3 → A/B。
- 结果：readall 4k MIR 84,061→**72,057 行（−14.3%）**、局部 160,006→120,005（−25%）、storage_live 16,006→12,005；插桩 lower body 227→191ms；readall 40k 同窗口 A/B 中位 1.64→1.62s（≈−1–2%，噪声内；不宣称大幅提速）；H3 10k-fn 1.48s/143.2MB、100k-lines 2.08s/252.5MB。
- 证据：`docs/l9.5/gap-25-lower-body-temp-reuse-2026-12-22.md`、P-131、21 §364、22 GAP-25、17 编译器正确性行、三环 GAP-25 行、evidence-counts（tests 1751）。
- 门/提交：precheck 12:40:33–12:47:33（≈419.6s；71 行/1106/0/1）；全量门 12:47:33–13:02:47（≈914.2s；1747/0/6/146；QUALITY GATE PASSED；EVIDENCE COUNTS OK）；开跑 HEAD `342062b2`（Lead 1.x/Android/状态行清理 docs 提交，仅 docs；门期间无提交；代码树稳定）；P-51 无需；最终 1747 = 门 1747 + 0；提交 `0f19c1d7` + 状态提交；下一轮 B4-R2 自动开始。
- **D93–D103 核对后续（Lead 2026-12-22 `342062b2`）**：Lead 已清理 1.x 标签（148→0 真残留；`14` L790 `1.x86_64` 为 RPM 文件名误报）、Android/JNI 残留（03 L163、19 示例已清；**仅剩 `14` L1057 `android/ # 可选 target/so 说明` 1 行**）、19/AGENTS 状态行；D93–D103 核对报告遗留基本闭环（见 audit addendum）。**用户要求（B4 指示）：清后台待发送自动目标（已做）→ 重开 40 轮（B4 R1–R40）→ 按 D93–D103 清单继续（主线核心先、其他后；不改 Lead 文档/Android 清理；D93–D103 核对遗留待 Lead/用户处置）。**
