# 待修专项第 314 轮：子命令 `--help`/`-h` 支持任意位置（`pkg lock --help`、`build --target x --help`、`new proj --help`）（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 314 轮 = 项目 **172/200**（窗口 15/40）。
> 来源：待修 §3.2 309 留下的边界——「子命令帮助只认紧跟子命令的首个参数（`pkg lock --help` 未处理）」；309 后带其它参数时仍走原逻辑（`new proj --help` 报「只接受一个项目名」、`build --target x --help` 报不认识参数、`pkg lock --help` 去读 mans.toml、`doctor --json --help` 报不认识参数、`env --json --help` 打 JSON…）。
> 范围：`crates/lanc/src/main.rs`（帮助判定 → 任意位置）、`crates/lanc/tests/cli.rs`（+1）；提交 `e7a2495`（基于 `c6588b8`；R39 WIP 未触碰）。

## 1. 修复（`main.rs`）

- 309 的 `if args.len() >= 2 && (args[1] == "--help" || args[1] == "-h")` → 改为
  `if args.iter().skip(1).any(|a| a == "--help" || a == "-h")`，且仅当 `args[0]` 在 `cli::subcommand_help` 表内
  （`new/build/run/pkg/target/fmt/doc/lsp/dap/edit/audit/doctor/env`）才生效；`test` 仍走 `test_runner`（本身已任意位置）。
- 行为：`lanc <子命令> [任意参数] --help|-h` → 打印该子命令用法、退出 0、**不执行子命令、不解析其它参数、无副作用**（`lanc new proj --help` 只打用法、不建 `proj/`；`pkg lock --help` 不读 mans.toml；`lsp/dap --help` 不起服务）；`lanc help <子命令>` 同前；`lanc --emit-ir --help` 等主编译组合不变（`--emit-ir` 不在子命令表）。

## 2. 新增回归测试（`tests/cli.rs`，`cli` 20→**21**）

`subcommand_help_is_recognized_anywhere_after_command`（pid 隔离临时 cwd）：
- 12 组带参 `--help`/`-h`：`new proj --help`、`new other -h`、`build --target aarch64-unknown-none --help`、`run -O2 --help`、`pkg lock --help`、`pkg verify -h`、`target add --file x --help`、`fmt --check --help`、`edit f.man --script s --help`、`doctor --json -h`、`env --json --help`、`dap --help`；
- 每组：exit 0、stdout 以 `用法：lanc <cmd>` 开头、**cwd 无新增文件/目录**；`test --help` 仍列选项。
- **旧代码实测 FAILED**：`lanc new ["proj","--help"] 应退出 0：错误：new 只接受一个项目名`（1.51s）；
- **修复后**：1 passed（0.90s）。

## 3. 验证汇总（快照 `C:\tmp\man-origin-314` = `c6588b8` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **21 passed / 0 failed（1.82s）**；
- `cargo test -p lanc --test checks help` → **2 passed**（`help_lists_every_shipped_command`、`help_goes_to_stdout_and_no_args_exits_two`）；
- `cargo test -p lanc --bin lanc` → **63 passed**；
- `cargo fmt --all --check` 0；`cargo clippy -p lanc --tests -- -D warnings` 0；
- 落盘 `e7a2495`（`main.rs` +10/−4、`tests/cli.rs` +63；2 文件 **+69/−4**）；提交前 2 文件在 repo clean；base=`c6588b8`；只 `git add` 自己的 2 文件；R39 WIP（`.github/workflows/ci.yml`、`tests/conformance.rs`、`scripts/conformance-report.ps1`）未触碰。

## 4. 计数 / 主线 / CI / 发布

- **计数**：**当前 1496**（R38 官方门 `6d53877`+R38：1496 / 0 failed / 6 ignored / 467.8s = R37 1495 + hashmap 4th 1；313 仅测试加固不增数；**更正**：313 回填「当前 1495、下一门 1495」已被 R38 门取代为 1496）；314 cli +1 → **下一门预期 1497**（R39 另计）；`dap` 74、`cli` **21**、`test_cmd` 22、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **R38 已收口**：`8a994c5`（HashMap 第二刀）+ `c77cff1`（R38 收口；门 1496）+ `c6588b8`（交接清单补漏）；**R39 已开始**（GAP-03 细化/Box 补齐/GAP-25 再下一刀；WIP：`.github/workflows/ci.yml`、`tests/conformance.rs`、`scripts/conformance-report.ps1`；锁 00:16:26 起；未触碰）。
- **CI/发布（00:16 认证查询）**：**dev-latest 一致**（updated `16:15:56Z`：`SHA256SUMS` 514 B/5 行 **5/5 OK**、`SHA256SUMS-linux` 291 B/3 行 **3/3 OK**；= **313 `46812ea` release success**；资产：deb 172,595,748 @16:12:04Z、windows full 153,189,123 @16:15:52Z、sums @16:15:55/16:12:05Z）→ **313 的 DAP 时序加固已在 dev-latest 发布物中**；R38 `c77cff1` release `50509844350` in_progress（将覆盖 dev-latest → 下轮核最终）；`46812ea`/`6d53877`/`a16dcc9`/`da81cd0` CI success；R37 `74d8779` CI success / release **cancelled**（并发取消）；`c77cff1` CI in_progress；`c6588b8` CI in_progress；`e7a2495` CI 触发。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 边界 / 仍未做

- 子命令帮助仅在 `args[0]` 为已知子命令时拦截 `--help`/`-h`（含任意位置）；`lanc --emit-ir --help` 等主编译选项不变；`lanc help <未知>` 回落主帮助；`lanc test --help` 由 test_runner 输出（含选项列表）。
- `new`/`build` 等其余参数校验仍只在无 `--help` 时生效（帮助优先是惯例）；若项目名真叫 `--help`（极端）会被当帮助——可接受边界。
- 其它：`lanc-tests`/`lanc-checks` 静态目录未清；dead-PID 收尾；§18.8 开放项不变；R39 WIP 未触碰。
