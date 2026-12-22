# Linux 包内 SBOM/许可一致性（F-01/IR-22；post-C 修复；C+1 候选；2026-12-22）

> **口径**：**Gate-L 未过、无已发布版本、1.0 未完成**。候选 **C = `b1d569b8` 已冻结、未改动**；本修复在 **post-C 工作树**（`dist/linux/*` + 文档），**不是 C、不是候选 C+1、不是发布**。**C+1 载体/范围由 Lead 明早决定**（纯 C+1 = 从 C 只加本 Linux SBOM 修复；若含 B5 另定，IR-23）。**F-01/F-03/IR-22 保持 OPEN**，关闭归 verify/independent/Lead；本页不代签、不宣告。
> 关联：`docs/l6/repair-481-linux-sbom-2026-12-22.md`（本轮证据/验证）、`docs/l7/release-fault-injection-smoke-linux.md` §7、`docs/l7/release-candidate-assets-2026-12-22.md` §8、`docs/l7/release-candidate-audit.md` §2.1b、`docs/l9.5/independent-review-candidate-c-rereview-2026-12-22.md`（IR-22）、`docs/l9.5/verify-f03-candidate-c-full-audit-2026-12-22.md`（C Linux 无 SBOM）、`docs/l9.5/verify-sbom-license-audit-b1d569b8-2026-12-22.md`。

## 1. 缺口（C 上只读核对；IR-22 / F-03 / F-01）

C 的 Linux tar/deb 已有 `LICENSE`（MITNC-1.0，5,165B）但**无 `sbom.spdx.json`**；C 的 Windows full/portable zip 有 `sbom.spdx.json`。逐项（从 `Man大文件\candidate-C-b1d569b8` 只读解包）：

| 包（C） | 条目/清单 | LICENSE | SBOM |
|---|---|---|---|
| Windows full zip | entries 449；manifest.files 448（含 sbom） | `LICENSE` MITNC-1.0（5,165B，sha `9d9ca130…`） | `sbom.spdx.json` 307,584B；SPDX-2.3；`LicenseRef-MITNC-1.0`；447 files（= manifest − sbom）；448 rels；`Tool: dist/sbom.ps1` |
| Windows portable zip | entries 7；manifest.files 6（含 sbom） | 同上 | `sbom.spdx.json` 4,190B；5 files；6 rels；同格式 |
| **Linux full tar.gz** | entries 22；manifest.files 14 | `./LICENSE` MITNC-1.0（sha `9d9ca130…`） | **无**（manifest 也未列出） |
| **Linux full deb** | data entries 34；manifest.files 14 | `usr/lib/man-lang/LICENSE` + `usr/share/man-lang/LICENSE` | **无**（两路径均无） |
| Linux rpm | 魔数/sums/API/CI 断言；载荷未本地读 | 未本地读 | 未本地读（C 的 step 无 SBOM；本修复后 step 有） |

**为什么缺**：`dist/linux/package-full.sh` 只写 manifest/README/mans/LICENSE/man-env.sh，不生成 SBOM；`dist/linux/make-deb.py` 的 full 允许列表不含 `sbom.spdx.json`、也不要求 stage 带 SBOM；`make-rpm.py` 的 `cp -a` 会在有 SBOM 时带上，但 stage 根本没有；三者都没有 fail-closed 元数据校验。

## 2. 落点与格式（与 Windows 口径一致，不新造格式）

| 位置 | tar.gz | deb | rpm |
|---|---|---|---|
| SBOM（主） | `./sbom.spdx.json`（包根） | `./usr/lib/man-lang/sbom.spdx.json` | `/usr/lib/man-lang/sbom.spdx.json` |
| SBOM（兼容拷贝） | — | `./usr/share/man-lang/sbom.spdx.json`（与 LICENSE 同落点） | `/usr/share/man-lang/sbom.spdx.json` |
| LICENSE | `./LICENSE` | `./usr/lib/man-lang/LICENSE` + `./usr/share/man-lang/LICENSE` | `/usr/lib/man-lang/LICENSE` + `/usr/share/man-lang/LICENSE` |
| manifest.json | `./manifest.json`（`files` 含 sbom；不含自身） | `./usr/lib/man-lang/manifest.json` | `/usr/lib/man-lang/manifest.json` |
| 包管理器 License 元数据 | — | control 无 License 字段（与原样一致） | `License: LicenseRef-MITNC-1.0`（已由 F-01 463 修正；本轮加 `rpm -qp --qf '%{LICENSE}'` 自检） |

**`sbom.spdx.json` 字段与 Windows `dist/sbom.ps1` 逐字段对齐**（由 `dist/linux/package_meta.py` 生成/校验）：

- `spdxVersion: SPDX-2.3`、`dataLicense: CC0-1.0`、`SPDXID: SPDXRef-DOCUMENT`；
- `name: man-lang-<version>-<host>-portable`（**与 `sbom.ps1` 完全同规则**：Windows full zip 的 SBOM 也用 `-portable` 后缀，保持字段口径一致；未改 Windows 侧/未改 C）；
- `documentNamespace: https://man-lang.invalid/spdx/<version>/<commit>/<uuid>`；
- `creationInfo: {created: <UTC YYYY-MM-DDTHH:MM:SSZ>, creators: ["Tool: dist/linux/make-sbom.py"]}`（只 creator 工具名与 Windows 不同，如实反映生成器）；
- `packages[0]`：`name=man-lang`、`SPDXID=SPDXRef-Package-man-lang`、`versionInfo=<version>`、`downloadLocation=NOASSERTION`、`filesAnalyzed=true`、`licenseConcluded=licenseDeclared=LicenseRef-MITNC-1.0`、`copyrightText=Copyright (c) 2026 Man Language contributors`、`comment="host=<host> commit=<commit> llvm=<llvm>"`；
- `files[]`：**= `manifest.files` 去掉 `sbom.spdx.json` 自身**（即除 `manifest.json` 外全部包内文件；与 Windows 447/5 同关系）；每项 `fileName`、`SPDXID=SPDXRef-File-<sanitised path>`（同 `sbom.ps1` 规则）、`checksums=[{algorithm:SHA256,checksumValue:<manifest sha256>}]`、`licenseConcluded=LicenseRef-MITNC-1.0`、`copyrightText`、`comment="sha256 from package manifest"`；
- `relationships`：`DESCRIBES(DOCUMENT→PACKAGE)` + 每文件一条 `CONTAINS(PACKAGE→FILE)`（= files+1 条；Windows 448/6 同关系）。

**顺序**（同 `dist/package.ps1` step 3b）：先写初始 manifest（不含 sbom）→ `make-sbom.py` 从 manifest 生成 SBOM → 把 SBOM 的 `bytes`/`sha256` 追加进 `manifest.files` → 重写 manifest → 打包。因此 manifest 含 sbom 条目、SBOM 自身不含 sbom/manifest，`doctor D16`（逐文件 sha/bytes + 未列额外文件扫描）可覆盖 sbom。

**非确定性**：`created` 取当前 UTC、`documentNamespace` 含随机 UUID（与 `sbom.ps1` 相同）→ 同一树两次构建 tarball/SBOM 哈希不同；不承诺 SBOM 可复现。**SBOM ≠ 签名（D48）≠ 发布**。

## 3. 改动（仅 `dist/linux/*` + 文档；不碰 C/归档/B5/crates/CI/release.yml）

| 文件 | 改动 |
|---|---|
| `dist/linux/package_meta.py` **（新）** | 共享元数据模型：`build_sbom`（与 `sbom.ps1` 对齐）+ `validate_metadata`/`validate_stage_tree`（manifest/SBOM/LICENSE/payload/commit/llvm/关系/布局 fail-closed 校验） |
| `dist/linux/make-sbom.py` **（新）** | Linux SBOM 生成器（`--manifest --out`）；写前校验 manifest 形状、文件 bytes/sha、LICENSE MITNC 标记、manifest 未预先列 sbom |
| `dist/linux/package-full.sh` | 解析 `python3`（缺失即失败，不再静默无 SBOM）；生成 SBOM 并把条目追加进 manifest（保持 `"llvm":"23.1.7"` 紧凑形态，release.yml grep 兼容）；落盘前 grep 断言；`--dry-run` 提示；头部说明 `OUT`/`MAN_COMMIT` |
| `dist/linux/make-deb.py` | full 模式要求 `LICENSE`+`sbom.spdx.json` 并 `validate_stage_tree` fail-closed；`/usr/lib/man-lang` 与 `/usr/share/man-lang` 双落点；构建后独立读回 `data.tar.gz` 校验 SBOM/LICENSE/manifest/commit/llvm 与全文件清单；slim 开发包保持原样（非发布资产，无 manifest/SBOM） |
| `dist/linux/make-rpm.py` | `check_tree` 要求 SBOM/LICENSE + `validate_stage_tree`；compat 拷贝 `/usr/share/man-lang/sbom.spdx.json`；构建后 `rpm -qpl` 断言 SBOM/LICENSE/manifest 路径、`rpm -qp --qf '%{LICENSE}'` 断言 `LicenseRef-MITNC-1.0` |
| `dist/linux/audit-packages.py` **（新）** | 只读审计（IR-22/F-06 增强）：流式读 tar.gz、解 ar/deb payload、`--tree`、`--rpm`（有 `rpm2cpio`+`cpio` 时解到 TEMP 校验，否则明确记限制）、`--sums` 逐行、`--expect-commit`；找 sbom 缺失/许可/commit/bytes/hash/关系/布局/兼容拷贝问题 |
| `dist/linux/install-smoke.sh`、`install-snapshot.sh`、`install-upgrade-smoke.sh` | 夹具：LICENSE 改 MITNC 文本、SBOM 改真实 SPDX 形状（非 `{}`）；断言安装/清单/sbom 内容/升级/回滚/卸载/零残留 |
| `dist/linux/install.sh` | **无需改**：既有代码已复制/记录 `sbom.spdx.json`（固定列表+其它根文件 skip 列表），安装后 D16 口径与 manifest 一致（见 §5） |

未改：`dist/windows/*`、`dist/package.ps1`、`dist/sbom.ps1`、`.github/**`、`release.yml`、`crates/**`、C 冻结提交/归档/`dist/out`/`dist/stage`/B5 代码。

## 4. 本地验证（TEMP 布局；WSL Ubuntu；合成 commit，不是真实构建）

方法：`OUT=<TEMP>/repair481/out LANC=<stub> LLVM_BIN=<stub> MAN_COMMIT=48148148…` 运行 `package-full.sh`；`tar` 解到 TEMP；`make-deb.py --full-tree <TEMP stage>`；`make-rpm.py --dry-run`；`audit-packages.py` 审 tar/deb/stage/sums；旧 `HEAD` 版 `make-deb.py` 对照；篡改负例；3 个 install smoke。**未写 `dist/out`/`dist/stage`**（运行前后 449 个文件清单+大小+mtime 完全一致）；**未动 C 归档**（另只读审计，见 `repair-481`）。日志/产物在 `%TEMP%\repair481`（不入库）。

| 检查 | 结果 |
|---|---|
| `package-full.sh`（stub lanc/LLVM） | exit 0；tar 含 `sbom.spdx.json`；`manifest.files` 12 项含 sbom；`"llvm":"23.1.7"`；`manifest.commit`=合成 commit；SBOM 11 files/12 rels/`LicenseRef-MITNC-1.0`；tar sha256 `09835c61…`（8,322B，合成夹具；`sbom-smoke.sh` 自跑 8,317B——created/UUID 非确定，两次哈希不同属预期） |
| `make-deb.py --full-tree` | exit 0 / `STRUCT_OK`；deb 含 `/usr/lib/man-lang/sbom.spdx.json`、`/usr/share/man-lang/sbom.spdx.json`、两处 LICENSE；`dpkg-deb -c` 可读；deb sha256 `54d5b9ec…`（12,606B，合成夹具） |
| `make-rpm.py --dry-run` | `DRY_RUN_OK`；spec `License: LicenseRef-MITNC-1.0`、`cp -a` 全 stage、`/usr/share/man-lang/sbom.spdx.json` install 行；**无 rpmbuild**（WSL 无 rpm；真实 rpm 构建/`rpm -qpl` 自检由 CI 执行，见 §6） |
| `audit-packages.py` 新 tar+deb+sums | **exit 0 / findings=[]**；tar/deb 均 `license=LicenseRef-MITNC-1.0`、`files=11`、`rels=12`、commit/llvm/host 匹配；sums 2 行 OK |
| `audit-packages.py --tree`（TEMP stage） | **exit 0 / findings=[]** |
| 旧 `HEAD` `make-deb.py` × 新 stage（F2P 对照） | 能构建但**丢 sbom**（entries 16 vs 18）；审计 **exit 2 / 6 findings**（sbom-missing/required-missing/compat-missing/…） |
| 负例：SBOM 许可改 MIT | `make-deb` 拒绝（`file-hash-mismatch` + `sbom-package-licenseConcluded`/`sbom-file-license`）；审计 exit 2 |
| 负例：旧 MIT LICENSE | `make-rpm --dry-run` 拒绝（`license-mismatch` + hash 不符）；`make-deb` 同逻辑 |
| 负例：stage 删 `sbom.spdx.json` | `make-deb` 拒绝：`full stage missing required file: sbom.spdx.json (… run package-full.sh)` |
| `install-smoke.sh` / `install-snapshot.sh` / `install-upgrade-smoke.sh` | **ALL PASS × 3**（sbom/LICENSE 安装-记录-升级-回滚-卸载/零残留） |
| C 归档只读审计（tar/deb；`--expect-commit b1d569b8`） | 见 `docs/l6/repair-481-linux-sbom-2026-12-22.md` §4（旧 C 缺 SBOM 被审计检出；commit/许可/哈希无其它 finding） |

**边界**：夹具用 stub `lanc`/LLVM 工具，tar/deb 仅 8KB/12KB，**不是**真实 full 包；真实 full 包（~174MB tar/~173MB deb/129MB rpm）由 C+1 release 构建。**D16 doctor 真跑**需真实 tar/lanc（C+1 CI step 8 会跑）；本轮只按 D16 源码审阅（`crates/lanc/src/cli.rs` L884–1126：校验 manifest 全部文件 sha/bytes + 额外文件扫描；sbom 已列入且存在，`manifest.json`/`install-manifest.json` 例外）判断兼容。rpm 真实构建未本地跑（无 rpmbuild/rpm）；`make-rpm.py` 已加构建后 `rpm -qpl`/`--qf '%{LICENSE}'` 自检，CI 会真跑并在不符时失败。WSL 非 clean OS。`dist/linux/audit-packages.py` 是只读自洽审计，不是构建来源/签名/clean-VM 证据。

## 5. 与 D16 / install.sh 的兼容

- `install.sh` 既已：固定列表含 `sbom.spdx.json`（复制到 `$prefix/lib/man/sbom.spdx.json` 并记入 install-manifest）、`--uninstall` 按 install-manifest 精确删除、`--force` 事务回滚、D16 的 `install-manifest.json` 例外。包内 manifest 现列 sbom，安装后 sbom 在 `$prefix/lib/man/`，与 manifest 相对路径一致 → D16 应 `[ok]`（真跑待 C+1 CI / WSL 真包）。
- `package-full.sh` 产物顺序：`LICENSE`、`README.md`、`bin/lanc`、`lib/man/llvm/**`、`man-env.sh`、`mans.lock`、`mans.toml`、sbom、manifest —— D16 额外文件扫描只豁免 `manifest.json`/`install-manifest.json` 等，sbom 已列入。
- Windows 侧未变：Windows full/portable 继续由 `dist/package.ps1` + `dist/sbom.ps1` 生成（字段一致；仅 creator 工具名/Linux 包名 host 不同）。

## 6. C+1 重建步骤 / 分支与 cherry-pick 建议（**Lead 决定；repair 未建分支、未改 C**）

**纯 C+1（仅加 Linux SBOM 修复；B5-R1/R2/R3+ 不入，IR-23）**：
1. 取本修复 commit **F**（只含 `dist/linux/*`；`git diff b1d569b8..F^ -- dist` 应为空 → 与 C 的 dist 无差异）。
2. 以 C 为基：`git checkout -b candidate-c1-linux-sbom b1d569b8 && git cherry-pick F`（应无冲突；`git diff b1d569b8..HEAD --stat` 应只列 `dist/linux/*`）。**repair 未创建此分支/未改 C/未发布；由 Lead 执行或指示**。
3. 触发 release：`release.yml` 有 `workflow_dispatch`，可 `gh workflow run release.yml --ref candidate-c1-linux-sbom`（或 Lead 认可的其他载体）。**注意**：若直接把 F push 到 `main`，`release.yml` 的 `paths: dist/**` 会在**当前 post-C/B5 HEAD** 触发一次 release → 那是 rolling `dev-latest`，**不是纯 C+1**；C 已归档不受影响，但不要把它当纯 C+1 证据。
4. **若 C+1 允许含 B5**：F 已在当前 main 之上，push main 触发的 release 即 C+1 构建；由 Lead 明早定并重审范围。

**release 构建/验证清单（C+1）**：
- `linux-full`：`package-full.sh` 生成 tar（含 SBOM）→ step 8 Sanity `doctor 0/0`（D16 覆盖 sbom）→ `make-deb.py`（stage 校验 + 双落点 + 读回校验）→ dpkg sanity → `make-rpm.py`（stage 校验 + compat + `rpm -qpl`/`--qf` 自检）→ rpm sanity；`windows-full` 不变。
- dev-latest 9 项一致集后：`install-verify-artifacts -Strict -ExpectCommit <C+1>` + `dist/linux/audit-packages.py --tar <tar> --deb <deb> --rpm <rpm> --sums SHA256SUMS-linux --expect-commit <C+1> --json <audit.json>`（rpm 需 `rpm2cpio`+`cpio`；可在 Linux 宿主/runner 上跑）。
- 归档 9 项 + audit JSON；verify/independent 复审 IR-22/F-03（F-04/F-02 另计）；EV/readiness 在 C+1 重生成；F-01/F-03 关闭须 F-04、F-02 余项、IR-22、independent/Lead 签核 — **本轮不关**。
- **可选 CI 断言请求（owner 主线/Lead；repair 未改 release.yml）**：linux-full 加 `tar -tzf … | grep -qx './sbom.spdx.json'`、`dpkg-deb -c … | grep sbom.spdx.json`、`rpm -qpl … | grep sbom.spdx.json`；可加一步运行 `audit-packages.py`；因 builder 已 fail-closed，属纵深防御而非唯一防线。

**F-06 / verify 请求**：`scripts/install-verify-artifacts.ps1` 现仅审 zip/包目录，不读 tar/deb/rpm 内部（IR-22）。请 verify 在 Linux 宿主调用 `dist/linux/audit-packages.py`（或采纳其逻辑），把 Linux tar/deb 内部 SBOM/许可/manifest 纳入 F-03/F-06 证据；rpm 需 `rpm2cpio`+`cpio`（或 CI artifact 解包）。

## 7. 状态建议与风险（不代签）

- **IR-22**：本修复补上 Linux tar/deb/rpm 的 SBOM 与 fail-closed 校验，并提供只读审计工具；**在 C+1 真实 CI 集 + 审计 + independent 复评前不关闭**。rpm 本地未读、Inno 内部未读、审计为 self-consistency（非构建来源/非 clean-VM）等限制保留。
- **F-01**：C 上 Linux 侧“LICENSE 有、SBOM 无”；C+1 后 Linux tar/deb/rpm 应含 SBOM+LICENSE（MITNC）——仍须 C+1 一致集 + 审计 + independent/Lead 复评；**保持 OPEN**。
- **F-03**：Linux 包内元数据缺口（IR-22 相关部分）已修于 post-C；F-03 仍需 F-04、F-02 余项、EV/readiness 在 C+1 重生成、independent/Lead；**保持 OPEN**。
- **风险/未定**：① 真实 `rpmbuild` 未本地跑（`rpm -qpl`/`--qf '%{LICENSE}'` 自检在 CI 首次真跑；若 rpm 版本差异导致自检失败，会 loud fail，届时可调整自检而非放宽 SBOM）；② 真实 full stage 校验只在 C+1 CI 首次真跑（stage 由新 tar 解出，预期 0 findings；若 stage 有额外残留会 fail-closed，需如实处理）；③ `package-full.sh` 新增 python3 硬依赖（CI ubuntu 有；无 python 的开发机会明确失败而非静默无 SBOM）；④ SBOM 非确定性（与 Windows 一致）；⑤ 直接 push F 到 main 会触发 post-C release（非纯 C+1）；⑥ C+1 载体、纯/含 B5、是否发布由 Lead/用户决定；⑦ Windows 侧 SBOM 的 `-portable` 命名 quirk 未改（C 冻结；保持字段一致）；⑧ 本轮**不宣称** C+1 候选/发布/1.0/Gate-L，不代签 F-01/F-03/IR-22。
