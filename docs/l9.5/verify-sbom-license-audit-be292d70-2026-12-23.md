# 候选 C+2（release 标识 `be292d70`；源 `dee27428`；base C+1 `6881e9a3`）SBOM / 许可审计（**F-01 已 CLOSED_BY_REVIEW；元数据一致**；C+2 不重开/不写通过）

> 角色：并行 AI-2 `verify-release`（task-14）。范围：C+2 9 项资产（归档 `Man大文件\candidate-c2-be292d70`）只读核对 Windows full/portable zip 内部、Linux tar/deb/rpm（`audit-packages.py` + WSL rpm 6.0.1）、LICENSE/SBOM/manifest/provenance/sums；不改 dist/C/C+1/C+2 归档；F-01 已按 Lead 签核 CLOSED_BY_REVIEW（限制：C 历史无 SBOM、Inno 内部未读、self-consistency），C+2 重验元数据一致；不写 C+2 release-ready/F-04 通过；F-03/F-04 待 P8。证据 JSON：`verify-sbom-license-audit-be292d70-2026-12-23.json`；总审计：`verify-f03-candidate-c2-full-audit-2026-12-23.{md,json}`。

## 1. 结果（C+2 真实包）

| 资产/范围 | SBOM | LICENSE/许可 | 说明 |
|---|---|---|---|
| Windows **full zip**（477 entries） | `sbom.spdx.json`：**SPDX-2.3 / LicenseRef-MITNC-1.0 / 475 files**（creators `dist/sbom.ps1`；manifest files=476 含 sbom） | **MITNC-1.0**（含 NO CLAUDE） | manifest commit=**E2=be292d70**；libs 464/um 454/uuid 9；含 LLVM；无 android/JNI |
| Windows **portable zip**（7 entries） | SPDX-2.3/LicenseRef-MITNC-1.0/**5 files** | **MITNC-1.0**（含 NO CLAUDE） | manifest commit=E2；files=6（含 sbom）；无 LLVM（slim） |
| Linux **tar.gz** | **`sbom.spdx.json` @ 根**：SPDX-2.3/LicenseRef-MITNC/14 files/15 rels；sha256 **`e10b3883…`**；creators `make-sbom.py`；created 2026-12-23T04:48:49Z；commit=E2/llvm 23.1.7 | **MITNC-1.0**（LICENSE 5,165B sha `9d9ca130…`） | manifest commit=E2/files=15（列 sbom）；n_declared=15/n_payload=15 |
| Linux **deb** | **`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`**（一致；同 14 files/sha `e10b3883…`） | **MITNC-1.0**（两路径） | manifest commit=E2/files=15；payload_files=21 |
| Linux **rpm** | **两路径** `/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`（一致；SPDX-2.3/LicenseRef-MITNC/14 files；**逐文件 sha256/bytes 14/14 对 payload**；`rpm -qpl` 30 路径含两 SBOM 路径） | **`rpm %{LICENSE}=LicenseRef-MITNC-1.0`**；载荷 LICENSE MITNC（含 NO CLAUDE） | manifest commit=E2/files=15；payload `--version`=E2+LLVM 23.1.7；doctor 0/0；`rpm --root` 零残留（WSL rpm 6.0.1；23 PASS/0 FAIL） |
| Windows **Inno** | **内部未直接读**（限制）；clean Win11 实测 + repair smoke `-WithInstaller` 安装树 28/28/SBOM+LICENSE 复测 | 同上 | 安装/卸载零残留（Lead clean Win11 + repair smoke env 代理） |
| **provenance / sums** | commit=E2/run `51250121568`/sums_ok=true/unlisted=[]/audit findings=0/is_signed=false/is_release=false；SHA256SUMS 5 行 + SHA256SUMS-linux 3 行全匹配 | — | 非签名/非发布 |

- **C+2 结论**：SBOM/许可元数据与 C+1 一致（C+1 修复 481 已把 Linux SBOM 落位）；C+2 变更（`package.ps1` Windows SDK lib 修复 + clean-SDK smoke）**不影响 SBOM/许可**；新构建 sbom sha `e10b3883…`（E2 构建）、manifest commit=E2。
- **与 C/C+1 关系**：F-01 已 **CLOSED_BY_REVIEW**（Lead 签核；限制：C 历史无 SBOM、Inno 内部未读、self-consistency；C 冻结不回填；C+2 元数据一致、不受影响）；C+1 缺陷候选保留；C+2 候选未冻结收口。

## 2. 状态/关闭意见

- **F-01**：CLOSED_BY_REVIEW（不重开；C+2 元数据一致）；**IR-22**：FIXED_AWAITING_REVIEW（C+2 SBOM 两路径/14 文件哈希/许可一致；Inno 内部未读限制保留；P8）。
- **F-03/F-04**：保持 OPEN（余项：升级/回滚/持久/Inno 内部、C+2 clean Linux VM、RHEL/Rocky、arm64、物理；F-02/H3/29 FI/P0 OPEN）；由 independent P8/Lead 定；**不写 C+2 release-ready/F-04 通过**；C/C+1 归档不动；B5 不入 C+2。

## 3. 边界

只读 self-consistency；非构建来源/签名/clean-VM；Inno 内部未直接读；rpm 载荷由 WSL 非 clean OS 补；clean Win11 由 Lead（VM；离线）；C+2 候选未冻结收口；不写通过。
