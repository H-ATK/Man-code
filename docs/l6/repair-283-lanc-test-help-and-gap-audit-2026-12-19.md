# 待修专项第 283 轮：`lanc test --help` + `lanc test`/Vec·String 缺口复核（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 283 轮 = 项目 **141/160**（续期窗口 11/30）。
> 待修来源：§3.2 `lanc test` 条 / Vec·String 小缺口；另：Lead 2026-12-19 把设计文档/规划清单迁入各项目仓（待修新路径 `Man语言开发\规划清单\Man语言-待修清单.md`；旧 Desktop/`workspace` 镜像退役）——本轮起按新路径更新。
> **范围**：`crates/lanc/src/test_runner.rs`（`lanc test --help`/`-h`）+ `crates/lanc/tests/test_cmd.rs`（新回归）+ 证据/待修清单；不改语言语义/core。

## 1. 修复：`lanc test --help` / `-h`（第 283 轮）

**问题（实测）**：`lanc test --help` 走未知选项分支 → `错误：lanc test 暂不支持选项 --help`，exit 2；`lanc --help` 虽有一行 `lanc test [...]` 摘要，但子命令内无选项说明（`--retry` 等只能看 `lanc --help` 一行）。

**修复（`crates/lanc/src/test_runner.rs::run` 开头）**：`args` 含 `--help`/`-h` 时打印用法并 `ExitCode::SUCCESS`：
- 用法行（`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle[=<种子>]`/`--fail-fast`/`<文件或目录>...`）；
- 逐项说明（默认值：`--jobs` 1..=64、`--timeout` 默认 60/0=不限、`--retry` 1..=20 默认 1=不重试、`--shuffle` 确定性洗牌、`--fail-fast` 首败后不启动新测试）；
- 说明行：`#[test]` 返回 i64（0=通过）、失败显示 stdout/stderr、无 `#[panic_handler]` 自动注入、断言 `assert`/`assert_eq`/`assert_ne`；
- 未知选项行为不变（仍 exit 2 并点名）；`--help` 不要求文件参数。

**回归（`crates/lanc/tests/test_cmd.rs::lanc_test_help_flag_prints_usage`）**：`--help`/`-h` 均 exit 0、stdout 含 `用法：lanc test` + 全部选项 + `-h, --help` + `#[test]` + `assert_eq`、不报“暂不支持选项”、stderr 空；`lanc test --no-such-flag` 仍 exit 2 并点名。`test_cmd` 19→**20** 全过。

## 2. 复核：`lanc test` 剩余项（待修条与实现一致）

- `lanc test` 现有：`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry <N>`/`--shuffle[=种子]`/`--fail-fast`/`--help`（283 新增）、自动注入退出型 `#[panic_handler]`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言与失败值打印）、多文件/目录递归、失败时 stdout+stderr、超时 kill+回收、`--retry` 重跑与摘要；`test_cmd` 20/20。
- 剩余仍为**设计门**（待修条保留）：`String`/聚合/枚举/数组/切片断言（聚合 `==` 按 OQ-22 禁止；`assert_eq` 对 `String`/`&String` 内容特判或 `assert_str_eq` 需设计）；断言宏/格式化消息模板、参数化（`#[test(args)]`）、跨文件 fixture（v1 无宏、测试框架未设计；多文件/目录发现已有）；用户自写 `loop {}` panic handler 依赖 `--timeout`（已文档化，非缺陷）。

## 3. 复核：Vec/String/str 小缺口（待修条精确化）

用 R14 快照 `C:\tmp\man-origin-282\target\debug\lanc.exe`（`ddd33e7`）`--check` 实测：

| 缺口候选 | 结果 |
|---|---|
| `vec_concat(a, b)` | ❌ `E-RESOLVE-UNDEFINED`：找不到函数 `vec_concat` |
| `vec_iter(a)` | ❌ `E-RESOLVE-UNDEFINED`：找不到函数 `vec_iter` |
| `str_split(s, sep)` | ❌ `E-RESOLVE-UNDEFINED`：找不到函数 `str_split` |
| `str_replace(s, from, to)` | ❌ `E-RESOLVE-UNDEFINED`：找不到函数 `str_replace` |
| `65i64 as char` | ❌ `E-CAST-INVALID`：`i64` 不能 `as` 成 `char` |
| `'A' as i64` | ✅ 通过（char→整数可用） |

已存在（不必列缺口）：`vec_reverse`/`vec_truncate`/`vec_sort`/`vec_contains`/`vec_position`/`vec_drain`；`str_contains`/`str_starts_with`/`str_ends_with`/`str_find`/`str_trim`；`string_insert`/`string_pop`/`string_push_char`/`string_remove`/`string_reserve`/`string_truncate`/`string_try_reserve`。
→ 待修“Vec/String/str 小缺口”精确化：`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i64 as char`（`char as i64` 已可用）；仍待主线 core WIP 收敛后处理（`l-hir`/`l-mir` 核心；本轮不碰）。

## 4. 布局迁移（Lead 2026-12-19）

- 设计文档/规划清单迁入项目仓：**待修清单新路径 = `Man语言开发\规划清单\Man语言-待修清单.md`**；`workspace/design|gates|planning` 镜像删除（`workspace/` 只留 `restore/`+README）；不再复制回 Desktop/workspace；笔记本轮起按新路径更新并随仓库提交（本轮 `规划清单\Man语言-待修清单.md` 含 283 更新；旧 `workspace/planning/...` 删除由 Lead 迁移提交处理，我不代提交其 134 项迁移 WIP）。
- 锁路径不变（`Man本地文件\ai-write.lock`）；交接清单 `规划清单\Man交接清单.md`。

## 5. 验证 / 提交 / 协作纪律

- 改动文件：`crates/lanc/src/test_runner.rs`、`crates/lanc/tests/test_cmd.rs`、本证据、`规划清单/Man语言-待修清单.md`；
- 测试：仓库 `target` 被**主线 R15 全量门**占用（`cargo test --quiet` 在使用 `target\debug\lanc.exe` → 重建报 `拒绝访问`），按规则不杀主线进程；改用独立 `CARGO_TARGET_DIR=C:\tmp\target-283` 构建/测试（`fmt --check` 0；`test_cmd` 20/20；`--help` 回归绿）；未并发跑全量 `scripts\check.cmd`；
- 未碰主线 R15 WIP（`crates/l-hir/src/check.rs` 等）与 Lead 迁移 134 项 WIP；只 `git add` 自己 4 个文件；写待修前抢锁；无长驻进程/孤儿（QEMU/cargo 为主线门，未触碰）；
- 提交/CI：见收口报告；**Gate-L 未过、无发布**。

## 6. 仍待修（下一轮起，待修清单 §3.2）

- `lanc test` 设计门（`String`/聚合断言 OQ-22；断言宏/参数化/跨文件 fixture）；
- Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i64 as char`）；
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；payload 不可表示（仅不可命名的闭包值）；move 状态不显示（观察用，不伪造）；已知调试信息限制（第 273 轮行表回跳）；`jmp` 链/优化尾调不识别；明确不做：`*p.f()`/函数调用求值、`&dyn Fn` 字段/索引直接调用；
- 发布/打包（交主线/后续）：Windows full 进 release.yml + `dist/package-full.ps1`；Inno/deb 默认 full（D53）或 waiver；full `--version` 带 commit；`SHA256SUMS` 覆盖 full/deb/Inno；
- §18.8 剩余：干净 Windows VM、Debian/Ubuntu `dpkg -i`、rpm、Windows arm64、网络隔离、Android（可选）、target 包 §18.4b、干净 Linux full 端到端；
- 性能 GAP-13、签名（D48 1.0 不做）；UEFI 服务表/驱动；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03（R15 第二刀）/07/25、§18.4b 交叉 target 包。
