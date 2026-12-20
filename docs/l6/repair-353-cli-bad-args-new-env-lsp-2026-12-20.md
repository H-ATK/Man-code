# 待修专项第 353 轮：选项形/空名参数校验——`new` / `env` / `lsp` 三处静默吞坏参数（`cli` 26→27）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 353 轮 = 项目 **211/240**（窗口 12/40）。
> 来源：待修 §3.2 CLI/文档——逐子命令探未知参数时发现三处静默吞坏参数：
> ① `lanc new --bogus` 被当成项目名 → **在 cwd 建出 `--bogus/` 目录**（假选项被吞）；`lanc new ""` 通过字符检查（`all()` 对空串为真）→ 空名项目；
> ② `lanc env --bogus` 忽略参数照打 JSON（exit 0）；
> ③ `lanc lsp --bogus` 忽略参数直接启动服务（stdin 关闭即 exit 0）。
> 范围：`crates/lanc/src/main.rs`（lsp/env 参数校验，+15）、`crates/lanc/src/cli.rs`（new 空名/`-` 开头校验 + 主帮助/new 帮助同步，+13/−1）、`crates/lanc/tests/cli.rs`（+1 端到端 + 帮助 needles）；提交 `5d5ded1`（基于 `81ce6b6`）。

## 1. 修复

- `new_project`：`name.is_empty()` → 「错误：项目名不能为空」exit 2；`name.starts_with('-')` → 「错误：项目名不能以 `-` 开头（看起来像选项；用法：lanc new <名字>）」exit 2；其余字符集规则不变。主帮助与 `new --help` 同步「不能为空、不能以 `-` 开头」。
- `main.rs`：`env` 只接受 `--json`（可省/可重复），其它 → 「错误：`env` 不认识参数 `--bogus`（只接受 --json；`--json` 可省，始终输出 JSON）」exit 2；`lsp` 不接受参数（`--help` 已由 subcommand_help 拦截），多余参数 → 「错误：`lsp` 不接受参数 `--bogus`（只有 --help；服务端走 stdio）」exit 2（不启动服务）。

## 2. 新增端到端（`tests/cli.rs` +1；`cli` 26→**27**）

`lanc_new_env_lsp_reject_bad_args`（临时 cwd，stdin null）：
- `new --bogus` → exit 2 + stderr「不能以 `-` 开头」+ **不建 `--bogus/` 目录**；
- `new ""` → exit 2 + stderr「不能为空」+ **不建 `mans.toml`**；
- `env --bogus` → exit 2 + stderr 指名参数 + stdout 空；`env --json` 仍 exit 0 + JSON（`schema: 1`）；
- `lsp --bogus` → exit 2 + stderr「`lsp` 不接受参数 `--bogus`」+ stdout 空（不启动服务）。
- 帮助 needles：主帮助 +`不能以 - 开头`；`new --help` +`不能为空`/`不能以 `-` 开头`。

## 3. 验证（快照 `C:\tmp\man-origin-353` = `81ce6b6` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`new --bogus` 应 exit 2，旧 exit 0 且输出「已创建 `--bogus/`」（1.00s）；旧帮助缺「不能以 - 开头」→ **FAILED**。
- 新代码 **PASS（1.00s）**；全量 `cargo test -p lanc --test cli` → **26→27（2.78s）**；`bin` 63/63；fmt/clippy 0；清旧实验遗留 `lanc-badargs-*` 1 个；无 `--bogus` 等残留。
- 落盘 `5d5ded1`（`main.rs` +15、`cli.rs` +13/−1、`tests/cli.rs` +73；3 文件 +100/−2；仅 own 3 文件；base=`81ce6b6`）。

## 4. 主线 / CI / 发布（09:18 认证查询）

- **主线 R4 进行中**：mainline 09:16:59 取锁；WIP：`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、新 `crates/lanc/tests/move_out_of_ref.rs`（**未触碰**；与我的 3 文件无重叠）；无新提交。
- **dev-latest 发布中间态**（updated `01:17:15Z`：linux/`SHA256SUMS-linux` 已更新 01:17:15；windows/`SHA256SUMS` 仍 01:08:38/42 = 348 `d46be08` release）→ 下轮核最终（应为 350 `db617e3` release）。
- CI：350 `db617e3` release `50563145713` in_progress；`3138f5b` release pending；`7e79c76` release `50563936190` pending；`e9cdc3a` release cancelled；345–353 CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:18 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351 `cli` 1 + 352 `cli` 1 + 353 `cli` 1 → **下一门预期 1536**（=1533+3；主线 R4 另计）；`dap` **99**、`cli` **27**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、`lsp` 1。
- 边界：`new` 仍允许数字开头/大写（TOML 键/包名约定未收紧；仅拒绝空名与 `-` 开头）；`env` 允许重复 `--json`；`lsp` 只接受无参数（`--help`/`-h` 由通用帮助拦截）；doctor 未知 triple 仍宽松；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（354）：核 dev-latest 最终与 CI；**取锁**：回填 353+354（若 R4 仍持锁顺延并如实记录）；继续待修；观察主线 R4 提交/新待修项。
