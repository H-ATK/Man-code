# deb 打包（第 55 轮，2026-12-12）

> L7p 发布线里"deb 未做"这一项的实测记录。**结论：能在 Windows 上产出结构正确的
> `.deb`，并在 Linux（Alpine + dpkg）里**真装、真跑、真卸**。

## 1. 为什么不是 `dpkg-deb`

本机没有 `dpkg-deb`/`rpmbuild`/`dpkg`。但 `.deb` 就是 `ar` 归档：

```text
!<arch>
debian-binary    "2.0\n"
control.tar.gz   ./control
data.tar.gz      ./usr/bin/lanc + ./usr/share/man-lang/* + ./usr/share/doc/man-lang/*
```

所以用 **Python 3（本机有）** 直接写 ar + tar：`dist\linux\make-deb.py`。

为什么不用 llvm-ar + bsdtar 拼（试过，见下）：
1. `llvm-ar rc` 会加 GNU 符号表成员（名字 `/`），dpkg 的 ar 读取器会先看到它；
   要 `rcS` 才没有——能用但更脆；
2. Windows bsdtar 写出的成员**模式全是 0777/0666**（没有 Unix 权限位），
   `/usr/bin/lanc` 会装成 644 不可执行。Python `tarfile` 可以显式写 0755/0644、
   uid/gid=0、固定 mtime（`SOURCE_DATE_EPOCH`，可复现）。

## 2. 构建与自校验

```powershell
python dist\linux\make-deb.py
```

输出 `dist\out\man-lang_0.1.0_amd64.deb`（857,242 B，sha256
`ce80dae4c4c2fa435905f9a9d7530a83ab53940a21512bf11199bddb2d501420`），脚本内部独立读回校验：

- ar magic = `!<arch>`；成员顺序 = `debian-binary control.tar.gz data.tar.gz`；
- `control.tar.gz` 里 `./control` 含 `Package/Version/Architecture/Installed-Size`；
- `data.tar.gz` 里 `./usr/bin/lanc` 的 **mode = 0755**，内容与输入二进制逐字节一致。

## 3. 在 Linux 里真装（QEMU + Alpine）

guest 里 `apk add dpkg`，然后：

| 步骤 | 命令 | 结果 |
|---|---|---|
| 看元信息 | `dpkg-deb -I /tmp/m.deb` | ✅ `Package: man-lang`、`Version: 0.1.0`、`Architecture: amd64` |
| 看内容 | `dpkg-deb -c /tmp/m.deb` | ✅ `-rwxr-xr-x 0/0 2069448 ./usr/bin/lanc`（**0755 对了**） |
| 安装 | `dpkg --force-architecture -i /tmp/m.deb` | ✅ `Unpacking… Setting up man-lang (0.1.0)`，`INSTALL_EXIT=0` |
| 运行 | `/usr/bin/lanc --version` | ✅ `lanc 0.1.0 (commit unknown)` |
| 卸载 | `dpkg -r man-lang` | ✅ `REMOVE_EXIT=0`，`/usr/bin/lanc` 已删除 |

**为什么加 `--force-architecture`**：Alpine 的 dpkg 把系统架构报成 `musl-linux-amd64`，
而 Debian/Ubuntu 是 `amd64`。包本身没问题；在真正的 Debian 系宿主上不需要 force。
（本轮没有 Debian/Ubuntu 宿主可测——**这是诚实边界**：`dpkg-deb -I/-c`、安装/运行/卸载
都已验，但"Debian 原生宿主上不带 force 安装"没验。）

## 5. 产物已发 dev-latest

`scripts\publish-artifacts.ps1` 已跑通（D52 流程）：把 `dist/out/` 下的

- `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip`（752,898 B）
- `man-lang_0.1.0_amd64.deb`（857,242 B）
- `SHA256SUMS`

替换上传到 GitHub Releases 的滚动预发布 `dev-latest`（不建版本 tag、不 bump 版本）：

```text
https://github.com/H-ATK/Man-code/releases/download/dev-latest/man-lang_0.1.0_amd64.deb
```

注意：源码推送走 SSH 别名（`gh-man-code` → `ssh.github.com:443`），产物上传走
`api.github.com` + GCM token——两条路都通。

## 6. 仍未做

- **rpm**：本机没有 `rpmbuild`，Linux 侧也没装；rpm 的 lead/header 结构复杂，
  用 Python 手写不值得（等有 rpmbuild 的宿主或 CI 再做）；
- **签名**：按 D48，1.0 不做（deb 的 `_gpgorigin` 也不做）。

## 7. rpm 结论（本轮评估，暂不做）

- 本机没有 pmbuild，Linux 侧（Alpine）也没有；pm 包不是简单的 ar 归档：
  需要 RPM lead（96 字节）+ 签名 header + cpio.gz payload + header 的 tag 区/索引区，
  手写容易"看起来像 rpm 但 rpm 装不上"，**不如等有 rpmbuild 的宿主/CI 一次做对**。
- 结论：**rpm 保持未做**，登记在冻结清单 #3 与 17 章 L7p；触发条件 = 有
  Linux 宿主/CI 带 pmbuild（或 GitHub Actions 里 dnf install rpm-build）。
- 不做 rpm 不阻塞 1.0 的"可安装"结论：deb 已在真机上验过安装/运行/卸载，
  便携 zip 解压即用。