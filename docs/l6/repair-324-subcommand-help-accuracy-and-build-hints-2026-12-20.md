# 待修专项第 324 轮：其余子命令帮助准确性 + `build`/`run` 未知参数提示补全（2026-12-20）

> 修复 AI 续期窗口（用户“直接开40轮”：额度 160→200，窗口 300–339；跨 12-19→12-20）。
> 轮次：第 324 轮 = 项目 **182/200**（窗口 25/40）。
> 来源：待修 §3.2 CLI 帮助（309 统一、314 任意位置、315/319 `lanc test`、323 `lsp`/`dap`）——其余子命令帮助与真实行为有偏差：`build`/`run` 未写**默认 `-O2`** 与 `-O0..-O3|-Os`；`build`/`run` 未知参数错误提示仍只有 `[-O2]`（缺 `-O0..-O3|-Os`/`--freestanding`/`--overflow-checks=on|off`）；`target` 帮助未给 `add <triple>` / `add --file <目录|.tar>` / `remove <triple>` 形式；`edit` 帮助 `[--script F] [--keys F]` 与运行时用法 `[--script <命令文件> | --keys <按键文件>]` 不一致；`audit` 帮助未说明账本列与 `E-UNSAFE-REASON`；`new` 未写名字规则；`env` 未说明 `--json` 可省/始终输出 JSON。
> 范围：`crates/lanc/src/cli.rs`（`subcommand_help` 7 条）、`crates/lanc/src/build.rs`（未知参数提示）、`crates/lanc/tests/cli.rs`（帮助/提示断言）；提交 `b2571cd`（基于 `5e773b8`）。

## 1. 改动（全部以源码实际行为为准）

| 子命令 | 帮助/提示更新 |
|---|---|
| `new` | 名字规则：只能含字母、数字、`_`、`-`（与 `new_project` 校验一致） |
| `build` | `[-O0..-O3|-Os]`、`--overflow-checks=on|off`、**包构建默认 `-O2`**（`parse_build_args` 默认 `-O2`） |
| `run` | **默认 `-O2`**（同 build 选项） |
| `target` | `list` / `add <triple>`（登记已支持目标）/ `add --file <目录|.tar>`（离线装目标包，含 `target.toml`）/ `remove <triple>` |
| `edit` | `[--script <命令文件> | --keys <按键文件>]`（与运行时 `用法：lanc edit ...` 一致） |
| `audit` | 账本列：unsafe 块 / Cap 构造 / 用户地址 / 用户拷贝边界；缺 `#[unsafe(reason = "...")]` 即失败（`E-UNSAFE-REASON`） |
| `env` | `--json` 可省，始终输出 JSON（`main` 对 `env` 忽略其余参数） |
| build/run 错误提示 | `build.rs::parse_build_args` 未知参数提示由 `[-O2] [--freestanding]` → `[-O0..-O3|-Os] [--freestanding] [--overflow-checks=on|off]` |

## 2. 回归测试（`tests/cli.rs::subcommand_help_flags_print_usage_without_side_effects` 扩展；不增测试数）

- `build --help`：`默认 -O2`、`--overflow-checks=on|off`、`-O0..-O3|-Os`；`run --help`：`默认 -O2`；
- `target --help`：`add <triple>`、`add --file <目录|.tar>`、`remove <triple>`；`edit --help`：`--script <命令文件>`、`--keys <按键文件>`；
- `audit --help`：`E-UNSAFE-REASON`、`Cap 构造`、`用户拷贝`；`new --help`：`字母、数字`；`env --help`：`始终输出 JSON`；
- `lanc build --nope` / `lanc run --nope`（隔离 cwd）：exit 2、stderr 含 `不认识的参数` + `--overflow-checks=on|off` + `用法：lanc build/run`。
- **旧帮助实测 FAILED**：`lanc build --help 应含 '默认 -O2'`（旧帮助只列 `[-O0|-O1|-O2|-O3|-Os]`，1.23s）；修复后通过（1.70s）。

## 3. 验证（快照 `C:\tmp\man-origin-324` = `5e773b8` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- `cargo test -p lanc --test cli` → **21 passed / 0 failed（1.71s）**；
- `cargo test -p lanc --test checks` → **363 passed / 1 ignored（159.11s）**（全量 checks 复核）；`--bin lanc` → 63/63；fmt/clippy 0；
- 落盘 `b2571cd`（`cli.rs` +7/−7、`build.rs` +2/−2、`tests/cli.rs` +79；3 文件 **+88/−9**；仅 own 3 文件；base=`5e773b8`）。

## 4. CI / 发布（01:42 认证查询）

- 322 `a31b77d` CI `50517752228` **success**、release `50517752231` in_progress → dev-latest **中间态**（updated `17:39:46Z`：linux/`SHA256SUMS-linux` 17:39:46 已更新 3/3 OK；windows/`SHA256SUMS` 仍 17:34:12 = 318）；323 `0b73a78` CI/release pending；324 `b2571cd` CI 触发；`ddac1fa`/`d1abdf9`/`a31b77d` CI success；`5e773b8`/`fe69fea`/`0b73a78`/`80aeb1b`/`43a1ae0` CI 仍在 windows runner 排队 → **下轮（325）核 322 release 最终 5/5、3/3**；`docs/l7/acceptance-18.8.md` §0.4 追加「01:42 复核」。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 主线 / 边界

- **计数**：当前 1497（R40 稳定树门）；317–320 各 `dap` +1、321/322 各 `test_cmd` +1；323/324 不增测试 → **下一门预期 1503**（=1497+6；主线新轮另计）；`dap` 78、`cli` 21、`test_cmd` 24、`checks` 363/1 ignored、`enum_drop` 2、bin 63、audit_cap 2。
- **主线**：R1–R40 收口；`e96c0b6` 回填；当前无新主线轮/无锁。
- 边界：`-O*` 实际接受任意 `-O...`（含非法值由后续编译阶段报错），帮助列 `-O0..-O3|-Os` 为承诺范围；`--overflow-checks <on|off>` 独立参数形式实际也接受，帮助只列 `=on|off`；DAP/`lanc test`/静态目录/§18.8 边界不变。
