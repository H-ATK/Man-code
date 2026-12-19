# 待修专项第 290 轮：Linux full `.rpm`（§18.8 #6）+ release 串行化（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 290 轮 = 项目 **148/160**（续期窗口 18/30）。
> 来源：`docs/l7/acceptance-18.8.md` §18.8 **#6 Fedora/RHEL `rpm -i`**（原 SKIP：无 rpmbuild/Fedora 宿主、rpm 未打）。
> 范围：`dist/linux/make-rpm.py`（新）、`.github/workflows/release.yml`（linux rpm 构建/验收/上传 + 作业排序/并发）、本证据、`docs/l7/acceptance-18.8.md`、待修清单；不改编译器/测试。

## 1. 交付

**`dist/linux/make-rpm.py`（新；Python 生成 spec + 调 `rpmbuild -bb`，无 Python 依赖）**
- 校验 full stage（`bin/lanc`、`lib/man/llvm/bin/{clang,ld.lld,llvm-as}`、`lib/man/llvm/lib`、`manifest.json`）。
- 布局与 full deb / tar 一致：**`/usr/lib/man-lang/{bin/lanc,lib/man/llvm/{bin,lib},README.md,mans.toml,mans.lock,LICENSE,manifest.json,man-env.sh}`** + **`/usr/bin/lanc` 启动器**（设 `LD_LIBRARY_PATH` 后 exec `/usr/lib/man-lang/bin/lanc`）+ `/usr/share/doc/man-lang/README.md`、`/usr/share/man-lang/{mans.toml,LICENSE}`。
- spec：`Name/Version/Release/Arch=x86_64`、`License: MIT`、`AutoReqProv: no`、`Requires: glibc`、`%define __os_install_post %{nil}`、`debug_package %{nil}`、`_build_id_links none`；`%install` 用 `cp -a` 拷贝 stage + `install -m` 启动器/文档；`%files` 列 `/usr/bin/lanc`、`/usr/lib/man-lang`、`/usr/share/doc/man-lang`、`/usr/share/man-lang`；`%changelog`。
- 输出 `dist/out/man-lang-0.1.0-1.x86_64.rpm`；大小上限 800MB；`STRUCT_OK`；`--dry-run` 仅生成并打印 spec（本地验证用）。

**`.github/workflows/release.yml`（linux-full + 排序/并发）**
- 新步骤 **Build full .rpm**：缺 `rpmbuild` 时 `apt-get install -y rpm`；`make-rpm.py --full-tree dist/out/stage-full`；`rpm -qp --qf`、`rpm -qp --requires`（断言 `glibc`）、`rpm -qpl` 落 `rpm.list` 断言 `/usr/bin/lanc`、bundled clang、无 `.git`、条目数、size<800MB；
- 新步骤 **Sanity: full .rpm payload**：`rpm2cpio | cpio -idmu` 解包 → 干净 env（`env -i HOME=… PATH=/usr/bin:/bin LD_LIBRARY_PATH=…/llvm/lib`，无 `MAN_LLVM`/`MAN_HOME`）跑解包出的 `usr/lib/man-lang/bin/lanc`：`--version` 须含 LLVM 23.1.7+commit → `doctor` **0 errors, 0 warnings** → `new/--check/build/run hello`；再 `rpm --root "$work/root" --initdb` → `rpm --root -i --nodeps --noscripts` → `rpm --root -q man-lang` → 断言 `/usr/bin/lanc`、bundled clang 已安装 → `rpm --root -e man-lang` → 断言 `/usr/bin/lanc`、`/usr/lib/man-lang` 已移除；
- 上传：`*-full.tar.gz` + deb + **rpm**；`SHA256SUMS-linux` = **tar + deb + rpm 三行**；Windows `SHA256SUMS` 由资产 digest 重建（自动含 rpm）。
- **290b 作业排序**：`windows-full: needs: linux-full`（Windows job 在 Linux job 上传新 deb/rpm 后才重建 `SHA256SUMS`；首跑出现过早重建）。
- **290c 并发串行**：workflow 级 `concurrency: { group: release-dev-latest, cancel-in-progress: false }`（主线的 push 常把 crates 变更与 docs/收口一起推 → 两次 release 重叠会交错上传；首跑即与 R24 收口 release `50473886658`（push 含 `8274bd9` crates）重叠）。

## 2. 本地验证（无本地 rpmbuild）

- `python -m py_compile dist/linux/make-rpm.py` → 0；合成 full stage 上 `--dry-run` → 生成 spec（`DRY_RUN_OK`）；人工核对：`%install` 路径/启动器/文档、`%files`、`Requires: glibc`、`AutoReqProv: no`、changelog 日期/版本、`buildroot` 引用正确。
- 真实构建/安装/验收由 release runner 执行（见 §3）。

## 3. 发布实跑

**首跑 run `50473767542`（`a3ed0f0`）：`linux-full` + `windows-full` 双 success**（10:01:22→10:08:30Z / 10:01:02→10:05:33Z）
- linux job 日志（job 155759…）：`/usr/bin/rpmbuild` 可用；`rpmbuild -bb` 构建成功（约 3m22s：`cp -a` 446MB + gzip 载荷）；`rpm: dist/out/man-lang-0.1.0-1.x86_64.rpm`、`kind: full`、`STRUCT_OK`；`rpm -qp --requires` → `glibc`（+ rpmlib(LargeFiles)）；`rpm -qpl` **28 条**；`rpm size: 129120134 bytes`（本次构建；后续资产见下）；解包 lanc：`--version` LLVM 23.1.7+commit、`doctor` **0 errors, 0 warnings**、`hello OK`；`rpm --root` 安装/查询（`man-lang-0.1.0-1.x86_64`）/卸载通过 → **`RPM SANITY OK: bundled LLVM 23.1.7; doctor 0/0; hello; rpm --root install/erase`**。
- **发现并修复的发布竞态**：首跑同时有 R24 收口 `50bd788` 的 release `50473886658`（同一 push 含 crates 变更）在执行；两次 run 交错上传 → `SHA256SUMS`（Windows job，10:06:41Z）里 deb 行为旧 digest（`6cd43f6f…`，当时新 deb 尚未上传）且**缺 rpm**，而 Linux job 10:08:36–37Z 才上传新 deb（`382a479d…`）/rpm（`2f59a58e…`）；`SHA256SUMS-linux`（291 B/3 行，10:08:39Z）与资产一致。根因：① Windows job 不等 Linux job；② 两个 release run 并发。
  - 修复：290b `windows-full: needs: linux-full`；290c `concurrency` 串行化；并取消重叠 run，改为单跑验证。

**修复后验证 run `50474888945`（`75597f4`，含 `290b`+`290c`）：`linux-full` + `windows-full` 双 success**（linux 10:12:55→10:19:29Z；windows **10:19:32→10:24:16Z**——`needs: linux-full` 生效，Windows 在 Linux 上传后才重建 sums；`concurrency` 生效：此前 `2bdfb9b` 的重叠 run `50474804807` 已取消）。linux 步骤：Build full .rpm success、Sanity rpm payload success、Upload success。
- **dev-latest（18:25 查询，全部来自 `75597f4` run）**：
  | 资产 | 大小 | 时间 | digest |
  |---|---|---|---|
  | `man-lang-0.1.0-1.x86_64.rpm`（**full**） | **129,137,226 B** | 10:19:23Z | `da5ab42583668e6f…` |
  | `man-lang_0.1.0_amd64.deb`（full） | 172,551,162 B | 10:19:24Z | `07e5ab56cc85137d…` |
  | `man-lang-0.1.0-linux-x86_64-full.tar.gz` | 173,737,011 B | 10:19:24Z | `51f32b8bf473fcfd…` |
  | `*-windows-msvc-full.zip` | 153,135,812 B | 10:24:08Z | `933d4665bfd93…` |
  | `ManLang-Setup-0.1.0-x64.exe` | 89,574,376 B | 10:24:07Z | `5ab74a00e1567…` |
  | `*-portable.zip` | 834,480 B | 12-12 | `baee3aba…` |
  | `SHA256SUMS` | **514 B / 5 行** | 10:24:11Z | `b49cf0f0…` |
  | `SHA256SUMS-linux` | **291 B / 3 行** | 10:19:26Z | `20c6c7f0…` |
- **`SHA256SUMS`（5 行）逐行与资产 digest 一致**：deb `07e5ab56…`、**rpm `da5ab425…`**、full `933d4665…`、portable `baee3aba…`、setup `5ab74a00…` ✓；**`SHA256SUMS-linux`（3 行）**：rpm `da5ab425…`、linux full `51f32b8b…`、deb `07e5ab56…` ✓。
- 修复前后对比：首跑 `50473767542`（`a3ed0f0`，与 `50bd788` release `50473886658` 重叠）时 `SHA256SUMS` 为 419 B/4 行（deb 旧 digest `6cd43f6f…`、无 rpm）；修复后 514 B/5 行、含 rpm 且 deb 为本轮 digest。

## 4. §18.8 变化

- **#6 → PARTIAL（不再是 SKIP）**：rpm 由 `release.yml` 构建（`man-lang-0.1.0-1.x86_64.rpm`，~123MB），`rpm -qpl`/`--requires` 断言、`rpm2cpio|cpio` 解包运行（干净 env `--version`/doctor 0/0/hello）、`rpm --root` 安装/查询/卸载在 `ubuntu-latest` 实跑通过；**边界**：非 Fedora/RHEL 宿主、`--root` 安装用 `--nodeps --noscripts`（无真实依赖解析/脚本）、未在 Fedora VM `dnf install`；`Requires: glibc`（host libc/CRT sysroot gap 同 deb/full tar）。
- **#13**：新增 rpm（`rpm -qpl` 28 条，无 `.git`/编辑器/UI/Pure）。
- **#14**：`SHA256SUMS-linux` 291 B/3 行（rpm+tar+deb）、`SHA256SUMS` 514 B/5 行（deb+rpm+full+portable+setup），逐行与资产 digest 一致（§3.1）。
- **#15**：rpm 129,137,226 B（~123MB）<800MB。
- §3：PASS 保持；#6 从 SKIP → PARTIAL；SKIP 剩 #4/#9/#11；"仍开放"移除 rpm（仅剩 Fedora 实机安装未验）；新增 release 排序/并发说明。

## 5. 边界（诚实）

- rpm 在 Ubuntu runner 构建（非 Fedora）；`rpmbuild` 3m22s；未做签名（D48 1.0 不做）；`%files` 未用 `%dir` 精细归属（目录随包删除；`rpm --root -e` 后 `/usr/lib/man-lang` 已移除）；Fedora/RHEL 真实 `dnf` 安装、依赖解析、SELinux/文件权限策略、升级/卸载脚本未验。
- 并发/排序修复后单次 release 总时长约 12–13 分钟（Linux ~7.5min + Windows ~4.5min）；`cancel-in-progress: false`（不取消进行中的发布；新 run 排队）。
- R24 收口 `8274bd9`/`50bd788` 门 **1435**（`1435 = 1434 + 289 dap 1`；dap 53/53 门内通过；GAP-29 仍 🟡）；本轮仅改 `dist/linux/make-rpm.py` + `release.yml`（无 Cargo），全仓计数不变（1435）；R25 WIP 未触碰。
