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

## 5. 续：`build`/`run`（第 54 轮，**已通过**）

在 VM 里 `apk add --no-progress clang lld`（后台 + `/tmp/apk.done` 轮询），确认
`/usr/bin/clang`、`/usr/bin/lld` 就绪后：

| 步骤 | 命令 | 结果 |
|---|---|---|
| 构建 | `cd /tmp/p/demo && /tmp/lanc build` | ✅ `已构建 demo → /tmp/p/demo/target/demo`，`BUILD_EXIT=0` |
| 运行 | `./target/demo` | ✅ `RUN_EXIT=0`（模板 `return 0`） |

关键坑：**`lanc build` 不接受 `-o`**（早期测试写 `lanc build -o /tmp/demo.exe src/main.man`，
被当成不认识参数、exit 2，看起来像"Linux 构建失败"，其实是用法错）。项目模式
（有 `mans.toml`）产物固定 `target/<name>`（`build.rs` 契约，Linux 上无扩展名）。

驱动脚本的采集缺陷也修了（旧版把命令回显当完成标记，导致每步瞬间返回）：
`scripts\linux-smoke.ps1` 现在"命令前清缓冲 + 只匹配独立输出行 + 长任务用文件标记轮询"，
快速模式已在 VM 实测（`--version`/`uname`/`ls` 输出均正确捕获）。

## 6. install.sh 安装/卸载往返（**通过**）

在 VM 里用 `install.sh` 期望的目录布局手工组包（`bin/lanc` + `README.md` + `mans.toml`
+ `manifest.json`），`tar -czf` 后经 `10.0.2.2` 传进 guest：

| 步骤 | 命令 | 结果 |
|---|---|---|
| 安装 | `sh ./install.sh --prefix /tmp/inst` | ✅ `INSTALL_EXIT=0`（输出 `installed:`，拷到 `<prefix>/lib/man` + 建 `<prefix>/bin/lanc`） |
| 使用 | `/tmp/inst/bin/lanc --version` | ✅ `lanc 0.1.0 (commit unknown)`，`VER_EXIT=0` |
| 卸载 | `sh ./install.sh --prefix /tmp/inst --uninstall` | ✅ `UNINSTALL_EXIT=0`，`/tmp/inst/bin/lanc` 已删除 |

**踩到的坑（真问题，已记）**：工作树下 `dist/linux/install.sh` 当时是 **CRLF**（`install.sh` 在
git 索引/HEAD 里是 LF，但这个工作树副本被别的写文件路径带成了 CRLF）。CRLF 的 shell 脚本在
Linux 上会报 `: not found` / `set: illegal option -`、exit 2——**看起来像安装器坏了，其实是换行**。
本轮已把工作树规范成 LF（`git ls-files --eol` 现在 `i/lf w/lf`，工作树干净）。
教训：往 Linux 传 `.sh` 前先确认 LF；`.gitattributes` 的 `* text=auto eol=lf` 只管 git 路径，
管不了"从 Windows 打包/复制出来"的副本。

## 7. 仍未验（Linux）

- 全量 `cargo test`（Windows oracle，用 clang 产 Windows PE 直接执行，Linux 跑不了同样断言）。
