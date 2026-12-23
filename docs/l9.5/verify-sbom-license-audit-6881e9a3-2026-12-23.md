# 候选 C+1（release 标识 `6881e9a3`；源 `1f0e715c`）SBOM / 许可审计（**F-01 保持 OPEN**；C+1 真实包 Linux SBOM 已落位；C 冻结限制保留）

> 角色：并行 AI-2 `verify-release`（task-14）。范围：C+1 9 项资产（归档 `Man大文件\candidate-c1-6881e9a3`）只读核对 Windows full/portable zip 内部、Linux tar/deb/rpm 内部（`audit-packages.py` + WSL rpm 6.0.1 载荷）、LICENSE/SBOM/manifest/provenance/sums；不改 dist/C/归档；C 与 C+1 分开、不回填 C；F-01/F-03/F-04/IR-22 不提前关；不写通过。证据 JSON：`verify-sbom-license-audit-6881e9a3-2026-12-23.json`；总审计：`verify-f03-candidate-c1-full-audit-2026-12-23.{md,json}`。

## 1. 结果（C+1 真实包）

| 资产/范围 | SBOM | LICENSE/许可 | 说明 |
|---|---|---|---|
| Windows **full zip**（449 entries） | `sbom.spdx.json`：**SPDX-2.3 / LicenseRef-MITNC-1.0 / 447 files**（creators `dist/sbom.ps1`；`manifest.files` 448 含 sbom） | **MITNC-1.0**（含 NO CLAUDE） | manifest commit=**E=6881e9a3**；含 LLVM；无 android/JNI |
| Windows **portable zip**（7 entries） | `sbom.spdx.json`：SPDX-2.3/LicenseRef-MITNC-1.0/**5 files** | **MITNC-1.0**（含 NO CLAUDE） | manifest commit=E；files=6（含 sbom）；无 LLVM |
| Linux **tar.gz** | **`sbom.spdx.json` @ 包根**（9,762B；sha256 `ab5c8b99…`）：SPDX-2.3/CC0-1.0/`LicenseRef-MITNC-1.0`/14 files/15 rels；creators `Tool: dist/linux/make-sbom.py`；commit=E/llvm 23.1.7 | **LICENSE MITNC-1.0**（5,165B；sha `9d9ca130…`） | manifest commit=E/files=15（列 sbom）；n_declared=15/n_payload=15 |
| Linux **deb** | **`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`**（一致；同 9,762B/sha） | **MITNC-1.0**（两路径） | manifest commit=E/files=15；payload_files=21 |
| Linux **rpm** | **`/usr/lib/man-lang/sbom.spdx.json` + `/usr/share/man-lang/sbom.spdx.json`**（一致；SPDX-2.3/LicenseRef-MITNC/14 files；**逐文件 sha256/bytes 14/14 对 payload**；`rpm -qpl` 30 路径含两 SBOM 路径） | **`rpm %{LICENSE}=LicenseRef-MITNC-1.0`**；载荷 LICENSE=MITNC（含 NO CLAUDE） | manifest commit=E/files=15；payload `--version`=E+LLVM 23.1.7；doctor 0/0；`rpm --root` 零残留（WSL rpm 6.0.1；23 PASS/0 FAIL） |
| Windows **Inno** | **内部未读**（F-06/IR-22 限制；release windows-full job acceptance + CI smoke 间接） | 同上 | PE 魔数/normal；未读不宣称 |
| **provenance / sums** | `commit=E`/run `51212950776`/sums_ok=true/audit findings=0/is_signed=false/is_release=false；SHA256SUMS 5 行 + SHA256SUMS-linux 3 行全匹配 | — | 非签名/非发布 |

- **C+1 结论**：C+1 真实包 **Windows full/portable 与 Linux tar/deb/rpm 的 SBOM/许可均统一为 MITNC-1.0（`LicenseRef-MITNC-1.0`）**；Linux tar/deb/rpm 均含 SBOM（修复 481 生效；逐文件 hash/bytes 一致；rpm 两路径一致）；`manifest.commit=E`（release 构建 commit）；repo manifest.commit=F（源约定）。
- **与 C 的关系（不回填）**：**C（`b1d569b8`）冻结**：C 的 Linux tar/deb/rpm **无 SBOM**（C 限制保留、不回填 C+1）；C 归档 `Man大文件\candidate-C-b1d569b8` 不动；C+1 = C + repair 481（`dist/linux` 10）+ manifest/EV/counts/docs；post-C 实验 `51097922868/47ae162e` 仅作 repair 481 真实构建佐证引用（不入 C/C+1）。

## 2. F-01 / F-03 / IR-22 口径与关闭建议（verify 不自行关闭）

- **F-01 保持 OPEN**；关闭建议（交 independent task-21 + Lead/用户签核）：C+1 真实包已满足「SBOM/许可统一 MITNC + 候选一致集 + strict findings=0 + provenance + Linux SBOM 落位（tar/deb/rpm 两路径）+ rpm %{LICENSE}=MITNC + 逐文件哈希」；**如实附注**：① **C 冻结的 Linux 无 SBOM 限制保留**（不回填 C+1）；② **Inno 内部未读**（限制）；③ 审计为 self-consistency（非构建来源/签名/clean-VM）。若 independent/Lead 接受上述附注 → 可关 F-01；否则保留 Inno 内部读取/其它为余项。
- **F-03 保持 OPEN**：C+1 全 9 项审计/CI（51203987608 四 job 绿；linux-full audit 1636/0/6/144/0）/release（51212950776 success）/EV/readiness 已就绪；仍需 **F-04**（Windows 交互/UAC、C+1 clean VM、Fedora/RHEL、arm64、物理）+ independent/Lead + IR-22 接受 + EV tree-equiv 复核。
- **IR-22 保持 OPEN**：Linux SBOM 落位/格式已验证（与 Windows 对齐：SPDX-2.3/LicenseRef-MITNC/文件清单/逐文件哈希）；Inno 内部/rpm 本地（WSL 非 clean OS）限制如实；independent 复核。
- **F-04 OPEN**（C clean VM + C+1 GHA/release Linux 验收；Windows VM 由 Lead/用户；C+1 clean VM/Fedora-RHEL/arm64/物理待）；**F-02 余项 OPEN**（rpm payload WSL/`--root` 已验；clean VM payload 直接运行受限；断电/磁盘满未做）。

## 3. 边界

只读；未改 dist/C/归档/CI/核心；WSL 非 clean OS（rpm 载荷）；Inno 内部未读；审计 self-consistency；C 与 C+1 分开；B5 不入 C+1；不写通过；不宣告 F-01/F-03/F-04 关闭或 Gate-L/Linux full/1.0/发布通过；independent task-21 中午恢复。
