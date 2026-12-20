# 待修专项第 349 轮：`lanc env --json` / `lanc env` / `lanc --version` 契约一致性端到端（`cli` 23→24）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 349 轮 = 项目 **207/240**（窗口 8/40）。
> 来源：待修 §3.2 CLI/文档——`lanc env --json` 是「给编辑器/IDE 读的环境」契约（主帮助/`env --help` 都这么写），但此前只有 `env --help` 文案断言，**无 JSON 字段/与 `--version` 一致性测试**；若字段漂移或 `--version` 与 `env` 不一致，编辑器/IDE 会读到错误环境。
> 范围：`crates/lanc/tests/cli.rs`（+1 端到端；不改产品代码）；提交 `a753ea0`（基于 `657cce6`）。

## 1. 新增端到端（`cli` 23→**24**）

`lanc_env_json_and_version_are_consistent`：
- `lanc env --json` 与 `lanc env`（`--json` 可省）**输出相同 JSON**；
- 字段齐全：`schema: 1`、`host`、`target`、`version`、`commit`、`llvm`、`home`、`std`、`pkgCache`、`targets`（非空）；`targets` 含 `host`；
- `lanc --version`：`lanc <version> (commit <commit>)`、`LLVM <llvm>`、`host <host>` 与 `env` JSON **逐项一致**（不硬编码版本/LLVM 字符串，CI 换 LLVM 也不脆弱）。
- 当前代码 **PASS（1.00s）** → 本轮**纯补覆盖、无产品代码改动、不声称 FAILED**。

## 2. 验证（快照 `C:\tmp\man-origin-349` = `657cce6` + 1 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 全量 `cargo test -p lanc --test cli` → **23→24（1.77s）**；`bin` 63/63；fmt/clippy 0；顺带清 `lanc-cli-help-*` 2 个（旧帮助实验遗留）；无 `man-dap-*` 残留。
- 落盘 `a753ea0`（`tests/cli.rs` +79；仅 own 1 文件；base=`657cce6`）。

## 3. 主线 / CI / 发布（09:02 认证查询）

- **主线 R3 进行中**：mainline 08:53:54 取锁（至今 ≥9min，未释放）；WIP 含 `KNOWN_PITFALLS.md`、`crates/lanc/tests/conformance.rs`、`scripts/conformance-report.ps1`、`docs/l9.5/conformance-report.json`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/17,21`（**未触碰**）；无新提交。
- **dev-latest 一致**（updated `00:57:33Z`：5/5+3/3 全 OK）= **346 `0e41072` release success**（linux 00:52:39；windows 00:57:28；`SHA256SUMS` 00:57:33；构建含 R1 + 342–346 dap 能力位/行为；不含 R2）。
- CI：348 `d46be08` release `50562143761` in_progress；349 `a753ea0` CI 触发；`9906d77`/`9716411`/`0e41072` release 分别 cancelled/in_progress；345–349 CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:02 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 4. 计数 / 边界 / 下一步

- **计数**：**当前 1528**（主线 R2 官方门 @`e29e424`；最终 1530）；+346/347/348 `dap` 3 + 349 `cli` 1 → **下一门预期 1532**（= 1528 + 4；主线 R3 另计）；`dap` **99**、`cli` **24**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2。
- 边界：`stepOut` 显式守护仍未加（347 可达场景已验证只停一次）；`stepIn` 进入外部/运行时函数仍停 `0x...`；`evaluate` 纯表达式无会话仍可求值（既有行为）；多线程/CFI/内联/行表回跳等长期边界；§18.8 外部开放项不变。
- 下一步（350）：核 CI/release 与 dev-latest（更新则 §0.4 追加）；**取锁**：更正待修 347（R2 已落/计数）+ 回填 348+349+350（若 R3 仍持锁顺延并如实记录）；继续待修；观察主线 R3 提交/新待修项。
