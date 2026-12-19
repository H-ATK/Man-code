# 待修专项第 287 轮：Linux 默认 full `.deb`（D53 打包形态收口）+ 发布验收（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 287 轮 = 项目 **145/160**（续期窗口 15/30）。
> 来源：286 轮 §18.8 复核后唯一剩余打包形态缺口 ③ —— **deb 仍 slim**（`make-deb.py` 只装 lanc+docs；D53“对外默认 full 自包含”未达）。
> 范围：`dist/linux/make-deb.py`、`.github/workflows/release.yml`（linux-full job）、本证据、`docs/l7/acceptance-18.8.md`、待修清单；不改编译器/测试/语言。

## 1. 交付

**`dist/linux/make-deb.py`（新增 `--full-tree <stage>`；slim 路径保留）**
- full 模式数据布局（D53 自包含）：
  - `./usr/bin/lanc` —— **349 B 启动器**：设 `LD_LIBRARY_PATH=/usr/lib/man-lang/lib/man/llvm/lib` 后 `exec /usr/lib/man-lang/bin/lanc "$@"`；
  - `./usr/lib/man-lang/bin/lanc`（lanc 本体，0755）；
  - `./usr/lib/man-lang/lib/man/llvm/bin/{clang,ld.lld,llvm-as,llvm-objcopy,llvm-dwarfdump}`（0755，来自 pinned LLVM 23.1.7）；
  - `./usr/lib/man-lang/lib/man/llvm/lib/*.so*`（`libgcc_s.so.1`/`libstdc++.so.6`/`libz.so.1` 等非系统库）；
  - `./usr/lib/man-lang/{README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh}`；
  - 兼容路径：`./usr/share/doc/man-lang/README.md`、`./usr/share/man-lang/{mans.toml,LICENSE}`。
- `control`：`Depends: libc6`、`Installed-Size` 按实际、描述明确 full 自包含（bundled LLVM/LLD；host libc/CRT sysroot gap 见 manifest）。
- 校验：ar 成员顺序、`./usr/bin/lanc` 0755 + 启动器内容、bundled `clang`/`ld.lld`/`lanc`/`manifest.json` 存在与模式、无 `..` 条目、`Depends: libc6`。
- slim 模式（无 `--full-tree`）不变：`./usr/bin/lanc` + docs，仅 lanc；仅作开发者包保留。

**`.github/workflows/release.yml`（linux-full job）**
- 新步骤 **Build full .deb**：`tar -xzf dist/out/*-full.tar.gz -C dist/out/stage-full` → `make-deb.py --full-tree dist/out/stage-full --arch amd64 --out dist/out` → `dpkg-deb -I`/`-c` 列表落文件后断言（`/usr/bin/lanc`、bundled clang、无 `.git`、size<800MB）；
- 新步骤 **Sanity: full .deb install + clean-env doctor/hello + uninstall**：`sudo dpkg -i` → 干净 env（`env -i HOME=$HOME PATH=/usr/bin:/bin`，无 `MAN_LLVM`/`MAN_HOME`）`/usr/bin/lanc --version` 须含 `LLVM 23.1.7` + `commit $GITHUB_SHA` → `doctor` **0 errors, 0 warnings** → `new/--check/build/run hello` → `sudo dpkg -r man-lang` → `/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/man-lang` 均不存在；
- 上传步骤：上传 `*-full.tar.gz` + `man-lang_0.1.0_amd64.deb`（**覆盖旧 slim deb 资产**）；`SHA256SUMS-linux` 改为 **tar + deb 两行**（`sha256sum | sort -k2`，197 B）；Windows job 仍由 dev-latest 资产 digest 重建 `SHA256SUMS`（自动纳入新 deb digest）。
- 失败修复（287b）：`dpkg-deb -c | head`/`| grep -q` 在 `set -o pipefail` 下因提前关管道误报 `tar: stdout: write error`；改为列表先落 `dist/out/deb.list` 再 `head`/`grep`（deb 本体当时已正确生成）。

## 2. 本地结构验证（Windows；无 Linux LLVM，用合成 stage 验证打包器）

- 合成 stage（`bin/lanc`、5 个 LLVM tool、`libLLVM-23.so`、README/mans.toml/mans.lock/LICENSE/manifest.json/man-env.sh）→ `make-deb.py --full-tree` → `kind: full`、`STRUCT_OK`、17 条目；control 含 `Depends: libc6`；`./usr/bin/lanc` 0755=启动器、`./usr/lib/man-lang/bin/lanc`、`.../llvm/bin/clang` 0755、libs 0644；slim 路径同样 `STRUCT_OK`。
- 真实 full deb 的大小/内容/可运行性由 release runner 验证（见 §3）。

## 3. 发布实跑（2026-12-19 17:01 确认）

- 首跑 **run `50467352721`（`49049ce`）**：linux-full 在 **Build full .deb** 假失败（pipefail + `head`/`grep -q` 提前关管道）；deb 已生成：`172,530,612 B`、19 data entries、`Installed-Size 551769`、`Depends: libc6`、`/usr/bin/lanc` 349 B。
- 修复（`ca3ed37`）后 **run `50467852940`：`linux-full` + `windows-full` 双 success**（08:56:14→09:00:24Z / 08:56:18→08:59:31Z）。
- runner 日志（linux job 155721936048）：`deb size: 172532446 bytes`、`entries: 34`（dpkg 列表）、`Unpacking man-lang (0.1.0)`、`Setting up`、`--version` 通过（LLVM 23.1.7 + commit）、`doctor` → **`0 errors, 0 warnings`**、`hello OK`、`Removing man-lang (0.1.0)`、**`DEB SANITY OK: bundled LLVM 23.1.7; doctor 0/0; hello; clean uninstall`**。
- **dev-latest（17:01 查询，`ca3ed37` / R22 代码）**：
  | 资产 | 大小 | 时间 | digest |
  |---|---|---|---|
  | `man-lang_0.1.0_amd64.deb`（**full**） | **172,532,446 B** | 08:59:27Z | `d733083ef3134fd54…` |
  | `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 173,722,010 B | 08:59:27Z | `bbed5c6b25154e39a…` |
  | `man-lang-0.1.0-x86_64-pc-windows-msvc-full.zip` | 153,104,449 B | 09:00:15Z | `c0178380e0ff564b8…` |
  | `ManLang-Setup-0.1.0-x64.exe` | 89,545,854 B | 09:00:06Z | `42b9d807582c30ddd…` |
  | `*-portable.zip` | 834,480 B | 12-12 | `baee3aba…` |
  | `SHA256SUMS` | **419 B / 4 行** | 09:00:19Z | `3308ad15…` |
  | `SHA256SUMS-linux` | **197 B / 2 行** | 08:59:29Z | `45b6dc1f…` |
- `SHA256SUMS`（4 行）逐行与 digest 一致：`d733083e…` deb、`c0178380…` full、`baee3aba…` portable、`42b9d807…` setup；`SHA256SUMS-linux`（2 行）：`bbed5c6b…` linux full、`d733083e…` deb。

## 4. D53 / §18.8 状态变化

- **D53 打包形态全部 full 化**：Windows full zip、**Inno full 安装器**（286）、Linux full tar、**Linux full deb**（287）；`portable.zip`（slim）仅作开发者便携包保留、不再作默认；`make-deb.py` 默认 slim 仅作本地/开发用途，发布资产为 full deb。
- **§18.8 #5 → PASS**：`ubuntu-latest` 实跑 `dpkg -i` → 干净 env `--version`（LLVM 23.1.7 + commit）/doctor 0/0/hello → `dpkg -r` 无残留（边界：runner 非独立 VM；Debian 发行版本身/rpm 仍待）。
- **#13**：deb 由 11 条目/857KB 变为 **34 行（19 文件）/172.5MB**，无编辑器/UI/Pure/.git。
- **#14**：`SHA256SUMS` 4 行（419 B）+ `SHA256SUMS-linux` 2 行（197 B），与资产 digest 一致；签名 D48 不做。
- **#15**：deb **172,532,446 B（~164.5MB）<800MB** ✓；Inno 89.5MB；full zip 153.1MB；linux tar 173.7MB。
- 仍开放（非打包形态）：干净 Windows VM 双击/免 UAC/升级、rpm（无 rpmbuild/Fedora）、Windows arm64、Android（可选）、网络隔离、target 包 §18.4b、干净 Linux full 端到端（tar 安装脚本 QEMU+Alpine PASS #8；deb 已 ubuntu-latest 实测）、DAP 剩余、`lanc test` 设计门、Vec/String 小缺口、GAP-13、UEFI 等。

## 5. 待修/验收更新

- `docs/l7/acceptance-18.8.md`：状态头三次复核（287）；§0.3 当前资产/发布 run `50467852940`/Linux full deb 段/剩余项；#5 PASS；#13/#14/#15 更新；§3 ③ 全修、剩余清单收敛；#1/#2/#3/#16 干净 VM 边界保留。
- 待修：轮次 287 = 145/160（窗口 15/30）；280 发现 ③ → 全修（Inno 286 + deb 287）；§18.8 条更新；待修专项 ㉖；最近更新 24；R22 已收口 `1220ff9`/`3a23e9d`（GL-11a match 常量求值；门 1428/613.9s）；R23 待起。
- 证据：本文件；相关 `docs/l6/repair-286-inno-full-installer-2026-12-19.md`、`docs/l6/repair-284-windows-full-release-and-sums-2026-12-19.md`。
