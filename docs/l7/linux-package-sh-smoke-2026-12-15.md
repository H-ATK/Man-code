# `dist/package.sh` Linux 实测（2026-12-15，第 162 轮）

> 对应待修清单 §3.2：**"`dist/package.sh` 未在 Linux 验证（本机没宿主）：只做过 `sh -n`"**。
> 本轮在 **QEMU + Alpine** 里真实跑了 `dist/package.sh`（`SKIP_BUILD=1`），并验证产物。
> 脚本：`scripts/linux-package-smoke.ps1`；转录：`%TEMP%\linux-package-smoke.log`（不入库）。

## 1. 环境与前提

- 本机无 WSL/Docker；沿用 `scripts/linux-smoke.ps1` 的 QEMU + Alpine 虚拟 ISO 方案：
  `C:\Program Files\qemu\qemu-system-x86_64.exe`（`-accel tcg`）、`%TEMP%\alpine-virt.iso`、
  `%TEMP%\alpine-boot\boot\{vmlinuz-virt,initramfs-virt}`。
- `lanc` 用 **当前 HEAD 的 musl 静态构建**：
  `RUSTFLAGS='-C linker=rust-lld' cargo build --release -p lanc --target x86_64-unknown-linux-musl`
  （2026-12-15 重建；2,768,336 字节；含第 161 轮 P0 修复）。
- 客户机里 `apk add tar zstd jq`（GNU tar 才能 `--zstd`；`jq` 校验 manifest）。
- 通过 `http://10.0.2.2:<port>` 从宿主 HTTP 服务器取最小仓库树：
  `Cargo.toml`、`README.md`、`mans.toml`、`dist/package.sh`、`dist/linux/install.sh`、
  `target/release/lanc`（= musl `lanc`）。
  这是**最小仓库**：`package.sh` 当前只需要这些输入；`git` 不在 guest 里 → `commit=unknown`；
  `llvm-as` 不在 guest 里 → manifest 的 `llvm=unknown`（slim 包不捆绑 LLVM，见 §4 边界）。

## 2. 流程（`scripts/linux-package-smoke.ps1`）

1. 在宿主拼最小仓库树、用 `tar` 打成 `repo.tar` 放到 HTTP 共享目录；
2. 启动 QEMU + Alpine（串口 TCP），登录 root、`udhcpc` 配网、`apk add tar zstd jq`；
3. `wget` + 解包 `repo.tar` 到 `/tmp/repo`；
4. `cd /tmp/repo && SKIP_BUILD=1 sh dist/package.sh`；
5. 断言 **28 条**：
   - `package.sh` 退出 0、输出 tarball 名；
   - `dist/out` 有 `man-lang-0.1.0-x86_64-unknown-linux-gnu-portable.tar.zst`、`SHA256SUMS`、`manifest.json`；
   - `sha256sum -c SHA256SUMS` 通过；
   - `jq` 校验 `dist/stage/manifest.json`：`schema=1`、`product=man-lang`、`version=0.1.0`、
     `host=x86_64-unknown-linux-gnu`、`kind=portable-tar.zst`、`files=4`（README/mans.toml/install.sh/bin/lanc）；
   - `tar --zstd -xf` 解包到 `/tmp/man`：含 `install.sh`、`manifest.json`、`README.md`；
   - **`bin/lanc` 可执行**（`test -x`）；`--version` 退出 0 且打印 `lanc 0.1.0`；
   - `--check` 一个含 `print("hello @{1i64}")` 的小程序退出 0；
   - `install.sh` 可执行；
   - **#8 全链路**：把 tar.zst 解包目录交给 `sh install.sh --prefix /tmp/inst`（非默认前缀）→ 退出 0、
     `/tmp/inst/bin/lanc` 存在且 `--version` 退出 0 并打印 `lanc 0.1.0` → `install.sh --uninstall --prefix /tmp/inst`
     退出 0 且 `/tmp/inst/bin/lanc` 已删除。

## 3. 结果

**28/28 断言 PASS**（`log=... ok=True`）。关键输出：

```
package.sh 退出 0；产物 man-lang-0.1.0-x86_64-unknown-linux-gnu-portable.tar.zst
sha256sum -c：...portable.tar.zst: OK
jq: 1 / man-lang / 0.1.0 / x86_64-unknown-linux-gnu / portable-tar.zst / 4
bin/lanc --version → lanc 0.1.0 (commit unknown) / LLVM 未找到... / host x86_64-unknown-linux-gnu
bin/lanc --check hello.man → exit 0
```

## 4. 本轮发现并修的问题

1. **`dist/package.sh` 没保证 `bin/lanc` 的可执行位**（真 bug）。
   首轮实测：`target/release/lanc` 在测试夹具里是 `0644`（从 Windows 拷入丢权限位），
   `cp` 后进包仍是 `0644`；解包后 `/tmp/man/bin/lanc --version` 报 `Permission denied`（退出 126）。
   Linux 上 cargo 产物通常是 0755，但 `-SKIP_BUILD=1` / 复制 / 挂载 / 解包都可能丢权限位；
   打包脚本应自己保证。**修复**：`dist/package.sh` 在 `cp` 后加 `chmod 755 "$stage/bin/lanc"`；
   smoke 里断言 `test -x /tmp/man/bin/lanc`。
2. **Windows 工作树的 `dist/package.sh` 是 CRLF**（git index 是 LF；`.gitattributes` 写 `eol=lf`）。
   首轮直接把工作树文件 tar 进 guest → `sh` 报 `set: illegal option -` / `line 16: \r: not found`。
   真实 Linux clone 会检出 LF；smoke 脚本因此把要 serve 的文本文件按真实 clone 归一化为 LF
   （并 `git checkout -- dist/package.sh` 后工作副本仍是 CRLF，属 Windows 检出设置，不影响 Linux 克隆）。
   **提醒**：以后手工把仓库 tar 到 Linux 时，`.sh` 要按 LF 处理，别直接打 Windows 工作树。
3. **PS5.1 读「无 BOM 的 UTF-8 脚本」会吞行**（本轮踩到，值得记）：
   `scripts/linux-package-smoke.ps1` 里中文注释行末尾的 UTF-8 字节被按 ANSI/GBK 解码时吃掉了换行，
   导致紧随其后的 `$o = Cmd "wget .../install-chain.sh ..."` **整行变成注释**——现象是
   脚本没有报错，但该行既没发命令也没 `###` 转录，`$o` 还是上一条命令的旧值（检查全 FAIL）。
   **修复**：脚本保存为 **UTF-8 with BOM**（与 AGENTS 既有坑一致）；之后 install 全链路一次通过。
   **教训**：`scripts/*.ps1` 含中文就带 BOM；调试“某行像被跳过”先查编码。

## 5. 边界（没证明什么）

- **slim 包**：不捆绑 LLVM。guest 没装 LLVM，所以 `--version` 第三行是 `LLVM 未找到`（预期）；
  `doctor` 全绿依赖系统 LLVM（D53 **full 包未做**），不在本项范围。
- `SKIP_BUILD=1`：验证的是**打包逻辑**（stage/manifest/SHA256SUMS/tar.zst/可执行位/解包可用）；
  **`cargo build --release` 在 Linux 上编 `lanc`** 仍只在 musl 交叉构建里做过，未在 Linux 本机全量构建。
- **Linux 全量 `check.cmd` 未跑**（测试含 QEMU/clang/llvm-as，需 Linux 宿主完整工具链）；
  Linux 侧证据仍限于：musl build + clippy、`linux-smoke.ps1`（CLI/LSP/`--check`/`--emit-ir`/`fmt`/`build`+run）、
  `linux-install-smoke.ps1`（D61 安装/卸载 31 断言）、本轮 `package.sh` 28 断言（含 tar.zst → `install.sh --prefix` → 运行 → `--uninstall` 全链路）。

## 6. 结论

- 待修清单 §3.2 **"`dist/package.sh` 未在 Linux 验证"可删**（打包 + 从 tar.zst 安装/卸载全链路已实跑；边界见 §5）。
- 遗留项并入"Linux 宿主全量测试/全量构建"（需 Linux 机器或更完整 QEMU 镜像）与 D53 full 包。
