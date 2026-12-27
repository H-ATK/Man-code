# B10-R13（B10 第十三轮；task-125 / R-03 修复；GL-07 CLI 契约）——`lanc termcheck` 进 `--help`/`termcheck --help`（+ 多余参数 exit 2）；contract-all **0 warn**；B10 13/40——2026-12-27

> **状态（B10-R13，2026-12-27 20:0x）**：B10 第十三轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**Lead D369：R-03 fix task-125（core writer；no waiver）** → 本轮执行；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：R-03（`termcheck` 出厂但不在 `--help` → contract-cli warn；task-125）
- **旧**：`main.rs` 分发 `termcheck`，但 `cli::subcommand_help` 无条目、主 `--help` 无该行 → `contract-cli` 记 `shipped_not_in_help_termcheck` **warn**；18 §8.1 标「未写 usage」；`termcheck --bogus` 静默忽略。
- **修（`crates/lanc/src/{cli.rs,main.rs}` + tests）**：
  1. `cli::subcommand_help("termcheck")`：`用法：lanc termcheck` + 说明（终端能力探针；只读、无副作用；`--help` 只打印用法不执行探针）；
  2. `cli::usage_text()` 主帮助加 `lanc termcheck —— 终端能力探针（输出终端类型/尺寸/颜色/Unicode；只读；详见 lanc termcheck --help）`；
  3. `main.rs`：`termcheck` 多余参数报用法错误 exit 2（与 `lsp` 一致；`--help/-h` 已由 `subcommand_help` 拦截 exit 0）；
  4. 测试：`tests/cli.rs` 子命令帮助表加 `termcheck`；`tests/checks.rs::help_lists_every_shipped_command` 列表加 `termcheck`。
- **效果**：`lanc --help` 含 `termcheck`；`lanc termcheck --help` exit 0（不执行探针）；`lanc termcheck --bogus` exit 2。

## 2. 验证（B10-R13 构建；binary sha `04520CD34D33E5CB`）
- **CLI**：`termcheck --help` → 用法 3 行 exit 0；`termcheck --bogus` → 错误 exit 2；主帮助含 termcheck 行。
- **契约（只读）**：`scripts\contract-cli.ps1 -CheckOnly` → **0 fail / 0 warn / 1 info → PASS**（dispatched=15；doc 8.1=15；help flags=34）；`scripts\contract-all.ps1 -CheckOnly` → **fail=0 warn=0 info=5 → PASS**（R-03 warn 清零；diagnostics/attrs/keywords/cli PASS）。
- **测试**：`cargo test -p lanc --test cli` → **65/65 passed**（含子命令帮助表）；`checks::help_lists_every_shipped_command` 1/1；总测试 **1912 不变**（改列表未增测试）；borrow 177 不变；R-12 **11/11**（sha `04520CD34D33E5CB`）；示例 19 正确；`clippy --all-targets -- -D warnings` 0；`evidence -CheckOnly/-Update` OK（129/1916/6/1910/1912）。
- **CI**：B10-R8/R9/R10/R11/R12 状态见回填（本轮前查询：R8/R9/R10 已完成 success；R11/R12 见下轮回填）；R1/R3–R7 4/4；R2 hash-fix windows audit flake 如实；R13 本轮单次 push 触发（下轮回填）。

## 3. 边界/同步（诚实）
- **R-03 修复范围**：CLI help/参数校验 + 测试 + 契约复跑；**GL-07 未关闭**（生成化/BI 单一源/`git diff` 自动回写/9 names planned/外部审计等余项仍在）；GL-05/06/07 不宣称关闭。
- **18 §8.1/§8.2/§10 文字**仍写「`termcheck` 未写进 `--help`/R-03 待决定」（历史注）→ **需 docs-delivery/Lead 同步**为「已进 help；contract-all 0 warn；R-03 resolved」；本轮不改 18（docs/Lead 范围）。
- **B10 非 B9**：B9 clean 36/40（D355）不变；IR-83 OPEN；A57（B10-R12 新发现，FN-DIFF 候选）仍待 Lead 判；不新开 IR/P0 族；不预判 v57；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。

## 4. 后续（B10-R14+）
- **A57 复核**（若 Lead 判需收紧：FnMut 捕获后保留根 `&mut` 事实；须评估 A15/R2 等允许形状）；或按 D364：GAP-03（A17 经函数改捕获值/嵌套组合；B6/B13 评估）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j；GL-04a 续；每轮单次推送+CI。
