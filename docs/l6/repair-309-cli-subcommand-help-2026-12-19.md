# 待修专项第 309 轮：`lanc` 子命令 `--help`/`-h` 统一（修 `lanc new --help` 建目录副作用）（2026-12-19）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339）。
> 轮次：第 309 轮 = 项目 **167/200**（窗口 10/40）。
> 来源：待修 §3.2「`lanc test` 其它小项/帮助细节」延伸——审计 `lanc` 子命令帮助时发现各子命令 `--help` 行为不一致，**`lanc new --help` 会把 `--help` 当项目名建目录**（副作用）；`lsp/dap --help` 会直接起服务等 stdin。
> 范围：`crates/lanc/src/cli.rs`（`subcommand_help` + `usage_text`）、`crates/lanc/src/main.rs`（分发前帮助处理）、`crates/lanc/tests/cli.rs`（+1 测试）；提交 `88dde87`（基于 `4cafc2e`；R36 WIP 未触碰）。

## 1. 问题（修前实测，临时 cwd 探针）

| 命令 | 修前行为 |
|---|---|
| `lanc new --help` | **`已创建 --help/`**（真在 cwd 建了 `--help/mans.toml` + `--help/src/main.man`，exit 0！） |
| `lanc build --help` / `lanc run --help` | `错误：不认识的参数 --help`，exit 2 |
| `lanc pkg --help` | 去读 `.\mans.toml` → `E-PKG-MANIFEST`，exit 1 |
| `lanc target --help` | 打印 target 用法但 exit 2 |
| `lanc fmt --help` | `lanc fmt: 未知选项 --help`，exit 2 |
| `lanc doc --help` | `错误：不认识的参数 --help`，exit 2 |
| `lanc edit --help` | `错误：lanc edit 不认识选项 --help`，exit 2 |
| `lanc audit --help` | `错误：lanc audit 目前只支持 unsafe`，exit 2 |
| `lanc doctor --help` | `错误：doctor 不认识参数 --help`，exit 2 |
| `lanc env --help` | 打印 env JSON（当作无参 env），exit 0 |
| `lanc lsp --help` / `lanc dap --help` | **直接启动服务**（stdin EOF 才退出；终端里会挂住等输入） |
| `lanc test --help` | 正常打印测试选项（283 轮已做），exit 0 |

- 另：`lanc --help` 写 `doctor 自检（D1–D15）`，但 doctor 实际输出含 **D16**（便携包 manifest 校验）。
- 探针最初在仓库根执行时，`lanc new --help` 确实创建了 `Man语言开发\--help\`（`mans.toml` 74 B + `src/main.man` 137 B）；已即时删除，`git status` untracked=0（未污染仓库）。

## 2. 修复

- **`cli.rs` 新增 `subcommand_help(cmd) -> Option<&'static str>`**（与 `usage_text` 一样集中维护）：`new`/`build`/`run`/`pkg`/`target`/`fmt`/`doc`/`lsp`/`dap`/`edit`/`audit`/`doctor`/`env` 各一条准确用法（`Usage: lanc <cmd> ...` 中文风格「用法：lanc <cmd>」）；`test` 不在表内（继续由 `test_runner` 打详细选项，避免改变既有输出）。
- **`main.rs` 在子命令分发前**：
  - `lanc <子命令> --help|-h` → 打印 `subcommand_help` 并 `ExitCode::SUCCESS`，**不执行子命令**；
  - `lanc help <子命令>` → 同上（`lanc help` 无参仍打主帮助）。
- **`usage_text()`**：补「帮助」段（`lanc <子命令> --help` 列表）；`doctor` 行改为 **D1–D16**。
- 未改 `lanc test --help`（仍列 `--list/--filter/--exact/--jobs/--timeout/--retry/--shuffle/--fail-fast/--help`）。

## 3. 新增回归测试（`tests/cli.rs`，`cli` 16→**17**）

`subcommand_help_flags_print_usage_without_side_effects`：
- 在**按 pid 隔离的临时 cwd** 下，对 13 个子命令 × `--help`/`-h` 以及 `lanc help <cmd>`：断言 exit 0、stdout 以 `用法：lanc <cmd>` 开头、**cwd 不新增任何文件/目录**（`new --help` 建目录 / `lsp|dap` 起服务 / `pkg` 读 mans.toml 都会被抓）；
- 断言 `lanc test --help` 仍列 `--fail-fast`/`--retry`/`--shuffle`；`lanc --help` 含 `lanc <子命令> --help` 与 `D1–D16`。
- **旧代码实测**：**FAILED**——`lanc new --help 应打印用法：已创建 '--help/'`（0.74s）；
- **修复后**：1 passed（1.22s）。

## 4. 验证汇总（快照 `C:\tmp\man-origin-309` = `4cafc2e` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **17 passed / 0 failed（1.51s）**；
- `cargo test -p lanc --test checks help` → **2 passed**（`help_lists_every_shipped_command`、`help_goes_to_stdout_and_no_args_exits_two`）；
- `cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 探针：13 子命令 `--help`/`-h`/`help <cmd>` 均 exit 0 + 用法 + cwd 无副作用；`new --help` 不再建目录。
- 落盘 `88dde87`（`cli.rs` +32/−?、`main.rs` +17、`tests/cli.rs` +84；3 文件 **+132/−1**）；提交前 3 文件在 repo clean；base=HEAD=`4cafc2e`；只 `git add` 自己的 3 文件；R36 的 WIP（`l-types/src/lib.rs`、`l-types/tests/layout.rs`、`l-types/tests/matrix.rs`）未触碰。

## 5. 计数 / CI / 发布

- **计数**：当前 **1487**（R35 官方门 `aadb6d0`：**1487 passed / 0 failed / 6 ignored / 460.4s**；= R34 门 1485 + R35 生成式 1 + 308 cli 1；**已含 308 doctor 修复**）；**更正**：308 回填「下一门 1486」应为 1487（R35 门已计）；309 新增 cli 1 → **下一门预期 1488**（R36 若加测试另计）。`dap` 74、`cli` **17**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **CI/发布（23:11，token 认证查询）**：`aadb6d0`（R35 门）CI success；`44c04ae`（308）CI success / release **in_progress**；`3ca50ca`（R35 收口）release **cancelled**（被后续发布取代）/ CI in_progress；`07c472d`/`4cafc2e` CI in_progress；`88dde87`（309）CI queued / release pending；dev-latest 23:11 处于发布中间态（44c04ae release：linux 15:07:33 已更新；windows 15:01:54、`SHA256SUMS` 15:01:58 待更新）→ 下轮按最终核对 5/5、3/3。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 6. 边界 / 仍未做

- 子命令帮助只认**紧跟子命令的首个参数**：`lanc pkg lock --help`、`lanc build --target x --help` 仍未特殊处理（`pkg` 会按 `lock` 的目录参数走、`build` 报不认识 `--help`）；本轮先统一常见形式 `lanc <子命令> --help`；如需"任意位置 `--help`"可后续扩展（需逐子命令参数解析配合，避免与"文件名叫 --help"混淆）。
- `lanc help <未知子命令>` 回落到主帮助（不报错）；`lanc --emit-ir --help` 等主编译选项组合未变（把 `--help` 当文件）。
- 其它：DAP/`lanc test`/§18.8 边界不变；`lanc-tests`/`lanc-checks` 静态目录未清；R36 WIP（l-types HashMap/GL-11c）未触碰。
