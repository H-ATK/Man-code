# 修复 481（repair task-20；post-C）：Linux tar/deb/rpm 补 SBOM/许可一致性（F-01/F-03/IR-22 gap；C+1 候选修复；2026-12-22）

> **角色/来源**：用户 2026-12-22 晚授权「修复 AI 暂停，需要修由 Lead 派只修子智能体」；Lead 夜间 **IR-22 选项①**：在 **C+1** 为 Linux tar/deb 增加 SBOM/许可并审计（备选限制留明早）；task-20（repair）。**候选 C=`b1d569b8` 已冻结、未改**；本修复只在 **post-C 工作树**（`dist/linux/*` + 文档），**不是 C、不是候选 C+1、不是发布**；C+1 载体/范围（纯 C+1 或含 B5）由 **Lead 明早定**；**F-01/F-03/IR-22 保持 OPEN**；不宣称 Gate-L/1.0/候选/发布。
> 范围：只修（不改 crates/B5、CI/release.yml、核心/全量门、C 冻结提交/归档、`dist/out`/`dist/stage`、Windows 打包）；TEMP 布局构建/解包/核验；门/锁中只读；只 add 自己范围。
> 关联：`docs/l7/release-linux-sbom-2026-12-22.md`（落点/格式/C+1 重建/请求）、`docs/l7/release-fault-injection-smoke-linux.md` §7、`docs/l7/release-candidate-assets-2026-12-22.md` §8、`docs/l7/release-candidate-audit.md` §2.1b、`docs/l9.5/parallel-verify-requests-p5-2026-12-22.md` §18；对照：`docs/l9.5/verify-f03-candidate-c-full-audit-2026-12-22.md`、`docs/l9.5/verify-sbom-license-audit-b1d569b8-2026-12-22.md`、`docs/l9.5/independent-review-candidate-c-rereview-2026-12-22.md`（IR-22）。

## 1. 缺口与 C 现状（只读核对；C 归档 `Man大文件\candidate-C-b1d569b8`）

| C 资产 | 只读事实 |
|---|---|
| Windows full zip | 449 entries；`manifest.files` 448（含 sbom）；`LICENSE` 5,165B sha `9d9ca130…` MITNC；`sbom.spdx.json` 307,584B：SPDX-2.3、`LicenseRef-MITNC-1.0`、447 files、448 rels、`Tool: dist/sbom.ps1`、`name=man-lang-0.1.0-x86_64-pc-windows-msvc-portable`、`comment=host=… commit=… llvm=23.1.7` |
| Windows portable zip | 7 entries；6 manifest files；SBOM 5 files/6 rels；同格式 |
| **Linux tar.gz** | `802addbf…`/174,031,668B；15 payload files；manifest.files 14；commit=`b1d569b8…`、llvm 23.1.7、host linux-x86_64；LICENSE 5,165B sha `9d9ca130…` MITNC；**无 `sbom.spdx.json`（manifest 也未列）** |
| **Linux deb** | `9eeb81ae…`/172,845,354B；19 payload files；manifest.files 14；LICENSE 在 `usr/lib/man-lang/` 与 `usr/share/man-lang/`（MITNC）；**无 `sbom.spdx.json`（两路径均无）** |
| Linux rpm | `e4415cf1…`/129,310,021B；magic `edabeedb`；本地无 rpm 工具 → 载荷未读（C 构建时 stage 无 SBOM） |

**根因**：`package-full.sh` 不生成 SBOM；`make-deb.py` full 允许列表无 `sbom.spdx.json` 且不要求；`make-rpm.py` 只 `cp -a`（stage 无）；三者无 fail-closed 元数据校验。Windows `dist/package.ps1` 已在 step 3b 生成 SBOM 并回填 manifest（`sbom.ps1`），故 Windows full/portable 有而 Linux 无。

## 2. 修（fix commit 仅 `dist/linux/*`；新文件 4 + 改 6；无 C/归档/B5/CI 改动）

| 文件 | 改动 |
|---|---|
| `dist/linux/package_meta.py` **（新）** | 共享元数据模型：`build_sbom`（与 `sbom.ps1` 逐字段对齐：SPDX-2.3/CC0-1.0/`LicenseRef-MITNC-1.0`/host-commit-llvm comment/files=manifest−sbom/DESCRIBES+CONTAINS/`name=…-portable`）；`validate_metadata`/`validate_stage_tree`（manifest 形状、payload 逐文件 bytes+sha、未列/缺失、LICENSE MITNC 标记、SBOM 字段/许可/关系/commit/llvm、兼容拷贝等） |
| `dist/linux/make-sbom.py` **（新）** | `--manifest --out` 生成 Linux SBOM；写前校验 manifest、逐文件 bytes/sha、LICENSE MITNC、manifest 未预列 sbom；输出 UTF-8 无 BOM |
| `dist/linux/package-full.sh` | 解析 `python3`（无则 **fail**，不静默跳过）；manifest→SBOM→把 sbom `bytes/sha256` 追加进 manifest.files→重写；grep 断言（manifest 列 sbom、SBOM 声明 LicenseRef-MITNC-1.0）；保持 `"llvm":"23.1.7"` 紧凑形态（release.yml grep 兼容）；`--dry-run` 提示；头部注明 `OUT`/`MAN_COMMIT` 与 TEMP 要求 |
| `dist/linux/make-deb.py` | full：要求 `LICENSE`+`sbom.spdx.json` + `validate_stage_tree` fail-closed；`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`（LICENSE 同两路径）；构建后独立读回 `data.tar.gz` 校验：payload SBOM/两处 LICENSE/manifest 与 stage 字节一致、SBOM `LicenseRef-MITNC-1.0`+commit/llvm、manifest 列 sbom 且全部 manifest 文件在 payload。slim 开发包保持原样（非发布资产；无 manifest/SBOM） |
| `dist/linux/make-rpm.py` | `check_tree` 要求 SBOM/LICENSE + `validate_stage_tree`；compat 安装行 `/usr/share/man-lang/sbom.spdx.json`；构建后若 `rpm` 可用：`rpm -qpl` 断言 `/usr/lib/man-lang/{sbom.spdx.json,LICENSE,manifest.json}` + `/usr/share/man-lang/{sbom.spdx.json,LICENSE}`，`rpm -qp --qf '%{LICENSE}'` 断言 `LicenseRef-MITNC-1.0`（不满足即 fail） |
| `dist/linux/audit-packages.py` **（新；IR-22/F-06 增强）** | 只读审计：tar.gz 流式逐成员哈希+元数据校验；deb 解 ar/control/data；`--tree`；`--rpm`（有 `rpm2cpio`+`cpio` 时解到 TEMP 校验，否则记 limitation）；`--sums SHA256SUMS-linux` 逐行；`--expect-commit`；产出 JSON（`man-linux-package-audit/v1`）；findings→exit 2 |
| `dist/linux/sbom-smoke.sh` **（新夹具）** | 可重复 TEMP 冒烟（stub lanc/LLVM；合成 commit；断言 tar/deb/spec/审计/负例/未写 dist/out|stage）；`sh dist/linux/sbom-smoke.sh` → 26 PASS + `ALL PASS` |
| `dist/linux/install-smoke.sh`、`install-snapshot.sh`、`install-upgrade-smoke.sh` | 夹具 LICENSE → MITNC 文本；SBOM → 真实 SPDX 形状（非 `{}`；upgrade A/B 版本化）；断言安装/清单/sbom/升级/回滚/卸载/零残留 |
| `dist/linux/install.sh` | **未改**（已复制/记录 `sbom.spdx.json`；见 `docs/l7/release-linux-sbom-2026-12-22.md` §5） |

文档提交（另一 commit）：本文件 + 5 个证据 JSON + `docs/l7/release-linux-sbom-2026-12-22.md` + `release-fault-injection-smoke-linux.md` §7 + `release-candidate-assets-2026-12-22.md` §8 + `release-candidate-audit.md` §2.1b + `repair-index-480-519.md` 481 行 + `parallel-verify-requests-p5-2026-12-22.md` §18。

**未改**：`dist/windows/*`、`dist/package.ps1`、`dist/sbom.ps1`、`.github/**`、`release.yml`、`crates/**`、`status/**`、C 冻结提交/归档、`Man大文件\candidate-C-b1d569b8`、`dist/out`、`dist/stage`、B5 WIP。

## 3. 落点/格式（摘要；详见 `docs/l7/release-linux-sbom-2026-12-22.md` §2）

- tar：`./sbom.spdx.json`（包根）+ manifest.files 含 sbom；deb：`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`；rpm：同两路径（stage `cp -a` + spec compat）；LICENSE 同落点；`LicenseRef-MITNC-1.0`；`manifest.files` 含 sbom、SBOM `files`=manifest−sbom（与 Windows 448/447、6/5 同关系）；`name` 用 `…-portable` 同 `sbom.ps1` 规则（保持字段口径；未改 Windows/C）；`creator=Tool: dist/linux/make-sbom.py`；`created`/UUID 非确定（同 `sbom.ps1`）；非签名（D48）。

## 4. 验证（TEMP 布局；WSL Ubuntu 非 clean；合成 commit `48148148…`；未写 `dist/out|stage`；未动 C 归档）

**环境**：WSL Ubuntu（python3 3.14.4、tar、sha256sum、dpkg-deb；无 rpm/rpmbuild/rpm2cpio/cpio/zstd）；Windows 侧 python 用于读 C 归档（只读）。**门/锁**：准备与 TEMP 夹具运行期间主线 B5-R3 门（22:56:30–~23:10；`bed8fdb6`；1751/0/6/146/753.2s；QEMU 8/8）及 B5-R4 门（23:13:35 起）在跑；**未跑 cargo/check/QEMU/VM/真实 full 构建**；commit/push 等门/锁窗口。

### 4.1 新构建（TEMP；夹具）

- `OUT=%TEMP%\repair481\out LANC=<stub> LLVM_BIN=<stub> MAN_COMMIT=48148148… sh dist/linux/package-full.sh` → exit 0；tar 8,322B sha `09835c61…`（合成夹具）；`manifest.files` 12 项含 `{"path":"sbom.spdx.json","bytes":7773,"sha256":"5066981e…"}`；`manifest.commit=48148148…`、`llvm=23.1.7`、`host=linux-x86_64`；SBOM 11 files/12 rels、`LicenseRef-MITNC-1.0`、`Tool: dist/linux/make-sbom.py`、`host=linux-x86_64 commit=48148148… llvm=23.1.7`。
- `make-deb.py --full-tree <TEMP stage>` → exit 0/`STRUCT_OK`；**12,606B** sha `54d5b9ec…`（旧 builder 对照 10,870B，见 §4.2）；`dpkg-deb -c` 可读；含 `/usr/lib/man-lang/sbom.spdx.json`、`/usr/share/man-lang/sbom.spdx.json`、两处 LICENSE。
- `make-rpm.py --dry-run` → `DRY_RUN_OK`；spec `License: LicenseRef-MITNC-1.0`、`cp -a <tree>/. /usr/lib/man-lang/`、`install -m 0644 …/sbom.spdx.json …/usr/share/man-lang/sbom.spdx.json`；**无 rpmbuild**（rpm 真构建/`rpm -qpl` 自检待 CI）。
- `audit-packages.py --tar/--deb/--sums --expect-commit 48148148` → **exit 0 / findings=[]**；tar/deb `payload_files=13/18`、`license=LicenseRef-MITNC-1.0`、`files=11`、`rels=12`、commit/llvm/host 匹配；sums 2 行 OK。`--tree <stage>` → exit 0/findings=[]。JSON：`repair-481-linux-sbom-audit-new-2026-12-22.json`、`repair-481-linux-sbom-audit-stage-2026-12-22.json`。
- `sbom-smoke.sh`（提交的夹具脚本）：**26 PASS + ALL PASS**；`dist/out|stage` 449 文件运行前后一致；无 `stage-full` 泄漏。

### 4.2 F2P / 旧码对照（缺 SBOM 会被检出）

- **旧 `HEAD` `make-deb.py`（= C 版 builder）× 新 stage**：可构建但**丢 sbom**（entries 16 vs 新 18）；`audit-packages.py --deb` → **exit 2 / 6 findings**：`required-missing: usr/lib/man-lang/sbom.spdx.json`、`required-missing: usr/share/man-lang/sbom.spdx.json`、`file-missing: sbom.spdx.json (declared in manifest, absent from package)`、`sbom-missing`、`sbom-unreadable`、`compat-missing: usr/share/man-lang/sbom.spdx.json`。JSON：`repair-481-linux-sbom-audit-oldbuilder-2026-12-22.json`。
- **旧 C 归档只读审计**（`--tar/--deb/--rpm/--sums --expect-commit b1d569b8`，exit 2；JSON `repair-481-linux-sbom-audit-c-archive-2026-12-22.json`）：
  - tar `802addbf…`：**4 findings**（`manifest-no-sbom`、`sbom-missing`、`sbom-unreadable`、`required-missing: sbom.spdx.json`）；**无其它 finding**（14/14 文件 bytes+sha 全部匹配、LICENSE 5,165B/`9d9ca130…` MITNC、commit=`b1d569b8…`、llvm 23.1.7、布局齐）。
  - deb `9eeb81ae…`：**6 findings**（lib/share `required-missing`、`manifest-no-sbom`、`sbom-missing`、`sbom-unreadable`、`compat-missing`）；**无其它 finding**（payload 14/14 校验、control Package/Version/Depends OK、两处 LICENSE MITNC）。
  - rpm `e4415cf1…`：magic `edabeedb`/sha 与 sums 一致；**载荷未本地读**（`rpm2cpio/cpio` 缺失 → limitation，不写通过）；`SHA256SUMS-linux` 3/3 行匹配。
  - → 证明审计**准确检出 C 的 IR-22 缺口且不误报**；C 自身仍无 SBOM（冻结，不重建/不回填）。

### 4.3 负例（fail-closed）

| 负例 | 行为 |
|---|---|
| SBOM 许可改 `MIT`（tamper stage） | `make-deb` 拒绝：`file-size-mismatch`/`file-hash-mismatch` + `sbom-package-licenseConcluded/Declared: got 'MIT'` + 逐文件 `sbom-file-license`；`audit-packages --tree` exit 2（15 findings，JSON `repair-481-linux-sbom-audit-bad-sbom-2026-12-22.json`） |
| 旧 MIT LICENSE（tamper stage） | `make-rpm --dry-run` 拒绝：`file-size/hash-mismatch` + `license-mismatch: LICENSE lacks MITNC-1.0 markers ['MITNC','NO CLAUDE','LicenseRef-MITNC-1.0']` |
| 删 `sbom.spdx.json` | `make-deb` 拒绝：`full stage missing required file: sbom.spdx.json (… run package-full.sh)` |
| `audit --expect-commit` 不符 | 逻辑：`commit-mismatch`（findings；审计 JSON 记 `commit_matches_expect=false`） |

### 4.4 安装器夹具（与 SBOM 相关）

- `install-smoke.sh`：**37 PASS / ALL PASS**（sbom 安装 + install-manifest 列 sbom + LicenseRef-MITNC-1.0 + MITNC LICENSE + 卸载清除 sbom/LICENSE）。
- `install-snapshot.sh`：**14 PASS / ALL PASS**（安装含 sbom；卸载后 HOME 树逐字节恢复/根移除/零残留）。
- `install-upgrade-smoke.sh`：**50 PASS / ALL PASS**（A SBOM=0.1.0 → 升级 B=0.1.1 → 回滚 A=0.1.0 → 损坏 manifest 拒绝 → 中段故障回滚后 SBOM=A → 卸载 sbom/LICENSE 清除、残余仅用户文件）。
- 日志在 `%TEMP%\repair481\logs`（不入库）；命令与断言在 `dist/linux/{sbom-smoke,install-smoke,install-snapshot,install-upgrade-smoke}.sh` 可重跑。

### 4.5 未做/边界（如实）

- **真实 full 包**（174MB tar/173MB deb/129MB rpm）未本地构建/下载；**rpm 真构建/载荷读取**未本地跑（WSL 无 rpm 工具；CI 会真跑 `make-rpm.py` 的 `rpm -qpl`/`%{LICENSE}` 自检 + rpm sanity）；**D16 `doctor` 真跑**待 C+1 CI/F-04（本轮按 `crates/lanc/src/cli.rs` D16 源码核对合法性：sbom 列入 manifest 且存在；`manifest.json` 例外）；**真实安装/升级/回滚**在真包上未重跑（本轮夹具；C+1/F-04 做）；**Windows 侧未改/未重审**（C 冻结）；slim 默认 `make-deb.py` 仍无 manifest/SBOM（非发布资产，release 仅 `--full-tree`）；SBOM 非确定（created/UUID 同 Windows）；WSL 非 clean OS；审计为 self-consistency（非构建来源/非 clean-VM/非签名）。

## 5. C+1 重建/分支建议（Lead 决定；repair 未建分支/未改 C/未发布）

- **纯 C+1（B5 不入，IR-23）**：fix commit **F** 只改 `dist/linux/*`；C..F^ 的 dist 无差异 → 以 C 为基 `git cherry-pick F`（应无冲突），建分支（如 `candidate-c1-linux-sbom`）→ `gh workflow run release.yml --ref <branch>`（workflow_dispatch）；**不要**把 F 直接 push 到 main 当纯 C+1（`paths: dist/**` 会在 post-C/B5 HEAD 触发 rolling release）。若 Lead 允许 C+1 含 B5，则按 Lead 决定重审范围。
- **C+1 release 检查**：linux-full 建 tar（SBOM）→ Sanity doctor 0/0（D16 含 sbom）→ make-deb（stage 校验/双落点/读回）→ dpkg sanity → make-rpm（stage 校验/compat/`rpm -qpl`+`--qf`）→ rpm sanity；9 项一致集后 `install-verify-artifacts -Strict -ExpectCommit <C+1>` + `dist/linux/audit-packages.py --tar/--deb/--rpm/--sums --expect-commit <C+1>`；归档证据；verify/independent 复审 IR-22/F-03；EV/readiness 在 C+1 重生成；F-04/F-02 另计。
- **请求**（详见 `docs/l7/release-linux-sbom-2026-12-22.md` §6、p5 requests §18）：verify 在 C+1 用 `audit-packages.py` 复审并考虑 F-06 增强（`install-verify-artifacts` 不读 tar/deb/rpm 内部）；主线/Lead 可选在 release.yml 加 tar/deb/rpm 的 sbom 断言（builder 已 fail-closed，属纵深防御）；independent 复评 IR-22（C vs C+1、格式一致、rpm/CI 证据、self-consistency 限制）。

## 6. 状态/建议（不代签）

- **IR-22**：post-C 修复 + 审计工具已备；C 仍无 SBOM（IR-22 在 C 上仍成立）；**待 C+1 真实构建 + 审计 + independent 复评后**由 Lead/independent 关闭；rpm 本地未读/Inno 内部/self-consistency 限制保留。
- **F-01**：C 的 Linux 侧许可已闭合、SBOM 缺；C+1 补上并审计后仍需 F-04/F-02/independent/Lead → **保持 OPEN**。
- **F-03**：Linux 元数据缺口修于 post-C；F-03 仍需 F-04、F-02 余项、EV/readiness 在 C+1、independent/Lead → **保持 OPEN**。
- **未宣告**：候选 C+1 未定/未构建；无发布；Gate-L 未过；1.0 未完成；P0 不 waiver。
- **风险**：rpm 真构建首次在 CI 跑（自检可能暴露 rpm 版本差异；fail loud 优于静默）；真实 stage 校验首次在 CI 跑（预期 0 findings）；`package-full.sh` 增 python3 硬依赖（CI 有）；直接 push F 会触发 post-C rolling release（非纯 C+1）；SBOM 非确定；`-portable` 命名 quirk 保留（Windows 一致）。

## 7. 证据文件

- `docs/l6/repair-481-linux-sbom-audit-c-archive-2026-12-22.json`（C 归档只读审计；10 findings + rpm limitation；sums 3/3）
- `docs/l6/repair-481-linux-sbom-audit-new-2026-12-22.json`（TEMP 新 tar+deb+sums；0 findings）
- `docs/l6/repair-481-linux-sbom-audit-stage-2026-12-22.json`（TEMP stage 树；0 findings）
- `docs/l6/repair-481-linux-sbom-audit-oldbuilder-2026-12-22.json`（旧 `HEAD` builder 丢 sbom；6 findings）
- `docs/l6/repair-481-linux-sbom-audit-bad-sbom-2026-12-22.json`（篡改 SBOM 许可；15 findings）
- 可重跑：`sh dist/linux/sbom-smoke.sh`；`sh dist/linux/install-smoke.sh`；`sh dist/linux/install-snapshot.sh`；`sh dist/linux/install-upgrade-smoke.sh`；`python3 dist/linux/audit-packages.py --tar … --deb … --rpm … --sums … --expect-commit … --json …`
- 归档（不入库）：`C:\Users\20823\Desktop\Man大文件\candidate-C-b1d569b8`（只读）、TEMP 夹具 `%TEMP%\repair481`（不入库）。
