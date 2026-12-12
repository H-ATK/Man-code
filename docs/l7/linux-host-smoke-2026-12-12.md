# Linux 宿主验收（第 54 轮，QEMU + Alpine）

> 目的：验证 `lanc` 在 Linux x86_64 上**能跑**（Tier 1 的另一半）。
> 本机没有 WSL/Docker（`wsl --install` 需要管理员+重启），也没有 Linux 分区，
> 所以用 QEMU 起 Alpine live 系统，把 **musl 静态**的 `lanc` 放进 guest 运行。

## 1. 环境与方法

| 项 | 值 |
|---|---|
| QEMU | 9.2.94（v10.0.0-rc4+） |
| Guest | Alpine Linux 3.22（kernel 6.12.115-0-virt），live（RAM） |
| 加速 | `-accel tcg`（本机 WHPX 能起，但 `-kernel` + `console=ttyS0` 下串口无输出；TCG 正常） |
| `lanc` | `x86_64-unknown-linux-musl` 静态产物 **2,069,448 B**（`cargo build --release -p lanc --target …`） |
| 传输 | guest 内 `wget http://10.0.2.2:8765/lanc`（host 上 `python -m http.server`）；**本 QEMU 构建的 `virtfs`/9p 是 disabled**，所以没用 `-virtfs` |
| 驱动脚本 | `scripts\linux-smoke.ps1`（串口 over TCP，自动登录、下载、跑步骤） |

## 2. 结果

| 步骤 | 命令 | 结果 |
|---|---|---|
| 启动 | `/tmp/lanc --version` | ✅ `lanc 0.1.0 (commit unknown)` |
| 自检 | `/tmp/lanc doctor` | ✅ D1（lanc 自身）/D2（MAN_HOME）/D7（默认 target `x86_64-unknown-linux-gnu`）/D9（包缓存）/D10（**LSP 握手**）/D11（**`--check` 冒烟**）全 `[ok]`；D4/D5/D6 按预期 `[FAIL]`（VM 里没有 `llvm-as`/`ld.lld`/`clang`） |
| 新建 | `/tmp/lanc new demo` | ✅ 生成 `mans.toml` + `src/main.man` |
| 类型检查 | `/tmp/lanc --check src/main.man` | ✅ 无诊断（exit 0） |
| 出 IR | `/tmp/lanc --emit-ir src/main.man` | ✅ 正常 IR（`target datalayout = "e-m:e-p270:32:32-…"`） |
| 格式化 | `/tmp/lanc fmt --check src/main.man` | ✅ 通过 |
| 用法 | `/tmp/lanc build`（无参） | ✅ 打印用法（说明命令在 Linux 上可调用） |

**结论（本轮）**：`lanc` 在 Linux x86_64 上**可运行**；纯前端/工具命令（doctor、LSP、
`--check`、`--emit-ir`、`fmt`、`new`）在 guest 里全部通过。

## 3. 未验 / 边界（必须照实写）

- **`lanc build` / `lanc run` 未在 Linux 验证**：它们要 spawn `clang` + `ld.lld`，
  这个 minimal VM 没装（TCG 下 `apk add clang lld` 太慢，本轮没跑完）。
  复现：guest 里 `apk add clang lld` 后 `lanc build -o /tmp/a.exe src/main.man`。
- **`dist/linux/install.sh` 未在 VM 里跑**（需要打包产物 + manifest）。
- **完整 `cargo test` 仍是 Windows oracle**：测试用 clang 产 Windows PE 并直接执行，
  Linux 上跑不了同样断言；要 Linux 全量测试得另写 Linux 版测试驱动（不是本轮范围）。
- 所以冻结清单 #6「Tier 1 全过」**仍是 🟡**：Linux 侧从「完全未验」变成
  「CLI/LSP/前端命令已验，build/run/安装/全量测试未验」。

## 4. 附带修掉的 Linux 可移植性 bug（`a0cddf9`）

交叉编译 musl 时暴露 3 处 Windows-only 泄漏，`lanc` 之前**根本编不过 Linux**：

1. `dap.rs` 的 `fn stopped_body(info: &StopInfo)` 没门控，而 `StopInfo` 是
   `#[cfg(windows)]` → `E0425`；
2. dap 的 Windows-only imports 在非 Windows 变成 unused → `clippy -D warnings` 红；
3. 非 Windows 的 `term::RawMode` 没有 `Drop`，主流程 `drop(raw)` 触发
   `clippy::drop_non_drop`。

修后：`cargo build` + `cargo clippy -- -D warnings` 在
`x86_64-unknown-linux-musl` 上**全绿**。

## 5. 续：`build`/`run` 的尝试（**未成功**，第 54 轮）

在 VM 里 `apk add --no-progress clang lld`（后台 + 轮询 `/tmp/apk.done`），
apk 完成标记出现了，但随后 `lanc build -o /tmp/demo.exe src/main.man`
**没有产出** `/tmp/demo.exe`（`ls: No such file or directory`），
`/tmp/demo.exe` 自然跑不了（`EXITCODE:127`）。

- **原因未定位**：这一轮的串口驱动脚本有个缺陷——每一步只捕获了命令回显，
  真正的 `tail /tmp/apk.log`、`which clang lld`、`lanc build` 的 stderr 都没进日志
  （`Read-For` 的时间窗与缓冲没有对齐）。
- **不能写成"Linux build 已验证"**：目前只能说 apk 安装过程走完了，
  `clang`/`lld` 是否就绪、`lanc build` 报什么错，都**没有证据**。
- 下一步（下一窗口）：修 `scripts\linux-smoke.ps1` 的捕获逻辑（按"命令前清缓冲 +
  轮询文件标记"的写法，别用出现在命令回显里的字符串当完成标记），重跑一次；
  预期 `lanc build` 在 Linux 上要么成功、要么给出可读的 clang/lld 诊断。
