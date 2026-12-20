# 待修专项第 427 轮（待命/巡检，无新代码）：§3.2 可独立项耗尽 → 巡检 R11 与发布；BOM/选项/脚本/命名探针未发现新 bug（2026-12-20）

> 修复 AI 新窗口（423–462）第 5 轮；项目 **285/320**；goal 轮次头 5/40。
> 用户 2026-12-20 指示：「如果都修完了就先在后台等着。等主线往前推。有新的内容需要修时就直接动手开始修。」
> 本轮无源码/测试变更 → 计数不变（下一门预期 **1623**）。

## 1. 待修清单核对（14:26）

- §3.2 共 6 条：**无修复 AI 可独立修项**——DAP 条余项均 GAP-24/GL-11 主线（CFI/内联帧、跨平台/裸机、行表回跳、`-O2` 尾调、词法块边界）；临时目录卫生余项为非 Win/Linux 平台（本机不可验证）与 `--emit-asm` 既有语义；§18.8 外部验收；UEFI（主线）；性能门（主线）；签名（D48 1.0 不做）。
- 自 426 提交（`98d45f5`）后**主线未新增待修条目**（`git diff 98d45f5..HEAD -- 待修清单` 为空；待修清单无 `[ ]` 新增）。
- §3.1 待裁决 0 项；边界注（`lanc test` 非目标/LSP 缺项/既有命名限制）未变。

## 2. 探针（找新真 bug；均未发现缺陷，如实记录）

| 探针 | 结果 |
|---|---|
| `mans.toml` / `mans.lock` / `target.toml` 的 **UTF-8 BOM**（Notepad 保存场景） | `build` exit 0、`pkg lock`→`pkg verify` exit 0、`target add --file`（含 BOM target.toml 的 tar）exit 0 —— 解析器已容忍 BOM，无 bug |
| `lanc test` 选项边界：`--timeout -1/abc/缺值`、`--jobs 0/65/缺值`、`--retry 0/21/缺值`、`--shuffle=abc` | 全部 exit 2 + 明确范围/用法错误，无静默接受 |
| `lanc edit --script` CRLF 脚本（`run_script` 已 `trim_end_matches('\r')`；414 修的 `--keys` CRLF 也覆盖） | 代码核对：CRLF 处理在位，无漏 |
| `lanc new` 名字边界：`p.`/`p `/` p`/`.hidden`/`a/b`/`a\b`/`..`/`-x` | 全部 exit 2 + 「只能包含字母、数字、`_`、`-`」/「不能以 `-` 开头」；不建目录（405 保留名、412 triple 校验一致） |
| `target add --file` tar 条目路径穿越（370 校验：绝对路径/`..`/`.`/空组件/反斜杠/盘符） | 代码核对：校验在位（`..\`、`/abs`、`C:\` 均拒绝），无回归 |

## 3. 主线 / 发布（14:26）

- **主线**：**R10 已落+收口**（`f43fc14`+`9b99434`；门 1615/最终 1618；P-67；BI 32；诊断码 102；R1–R10 完成）。**R11 WIP 进行中**：`crates/lanc/tests/conformance.rs`、`fuzz_h2.rs`、`scripts/conformance-report.ps1`、`fuzz-long.ps1`、`docs/l9.5/conformance-report.json`、新 `docs/l9.5/gap-25-qemu-five-levels-random-seeds-2026-12-20.md`、`mainline-40-rounds`/`KNOWN_PITFALLS`/21 等（**未触碰**；无锁）；**主线 precheck/门在跑**（`cargo`×2 + `qemu-system-x86_64`×2）→ 修复 AI 不并发跑全量门。
- **发布**：`604a97b`（424）in_progress（06:25:11；linux 已更新 `06:25:02`；SHA256SUMS/win 仍 `06:18:09/06:18:06` = `f89e8a9`）→ dev-latest **中间态**；`b1ae4b0`（426）pending（06:22:42）；`ba8068c`（425）cancelled（连续推送取代）→ 待 R11 收口/后续推送后再核终态。

## 4. 下一步（待命策略）

① 每轮先核：`git` 状态、待修清单是否新增、R11+ 提交、release/CI；② 主线若登记新待修或出现回归/新真 bug：直接动手修（旧代码 FAILED → 新 PASS → 修完即删）；③ 否则保持待命，仅做轻量探针/核对并在索引+验收留一行观察，不并发跑全量门、不触碰主线 WIP；④ 持续到项目额度 320 用尽或出现可独立处理的新内容。
