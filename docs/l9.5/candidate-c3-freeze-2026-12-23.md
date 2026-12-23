# C+3 候选冻结（2026-12-23 20:3x；Lead；P12 后）

> **冻结对象**：C+3 候选 = **E4 `9b504a93`**（base C+2 E2 `be292d70` + repair-485 `28cecbb6` + 仅 `crates/lanc/tests/checks.rs` test-only install 夹具 93 行；E3 `f989ef49` 作废；无 B5 产品/其他 crates/CI）。
> **载体**：**D116 本地重打归档 `Man大文件\candidate-c3-9b504a93`**（10 项；非 GHA；`run_id=local`；未上传 dev-latest；无签名/release）。
> **状态**：**C+3 已冻结为候选；仅内部；D121 用户发布冻结——整个 Man 语言设计彻底完成前不发布（不对外发正式/pre-release/候选包；不上传 dev-latest/GitHub Releases）；非 release-ready、未发布**（F-03/F-02 OPEN、H3 22:00、29FI E02/Windows 物理/arm64、P0 IR-01/02/03 等未收口）。

## 1. 冻结依据

- **P13 `f8811bdb`（冻结核实）**：C+3 归档 10/10 bad=0；C+2 9/9 bad=0；D116/非 GHA/run_id=local；Windows clean Win11 FI 审阅通过（限定）；**IR-38 新增 P2（D03 诊断缺口）列入冻结携带项**；IR-35 保持 OPEN；P14 待 H3/IR-38/IR-35/发布决定。
- **verify `c0979857`**：Windows FI 复核 + 29FI 归并 **22/7/0/0**（非 29/29）；readiness c3 4/24/0/4/1/0 不变；P12/D119 口径。

- **P11 `b831db43`**：FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32 → **CLOSED_BY_REVIEW**（残余限制逐项）；IR-33/IR-34 CLOSED_BY_REVIEW；C+3 归档 10/10 独立复算/Strict/audit/clean VM 19/19；readiness c3 4/24/0/4/1/0（DEFECT 0；C+2 保留 DEFECT 2）。
- **P12 `7cb9debe`**：**IR-36 → CLOSED_BY_REVIEW**（C+2 归档/audit/fixtures 已还原解链；ARCHIVE 9/9 bad=0；来源=硬链干跑；声明更正；C+3 不受影响）；**IR-37 → CLOSED_BY_REVIEW**（verify E3 元数据更正为 E4/历史保留）；**IR-35 保持 OPEN**（本地重打/发行版/Windows 等边界）；**建议可冻结 C+3 为候选**；P11 FI 闭合不变。
- **Windows FI（Lead；`docs/l9.5/winfi-c3-windows-2026-12-23.md`）**：C+3 E4 Windows full/portable/Inno 在 Win11 LTSC 26100 清理态复测；C+2↔C+3 同版本升级/回滚；B05/D03（安全卸载）/B08（占位阻塞）/B09（缺失修复）/D04 PASS（限定）；B01/B02/B03/E03 PARTIAL；D01/B04 未跑；**IR-35 仍 OPEN**（非 GHA/同机、musl/C+2 LLVM、C+3 Rocky/RHEL/Fedora 未复测、本轮非全新快照/在线未抓包、版本夹具/B04/D01/E03 注入未做）。
- **C+2**：保留为缺陷/证据候选（归档/audit/fixtures 已还原，只读；DEFECT 2；非 release-ready）。
- **C/C+1/C+2 归档保留**；**B5 不入 C+3**；**dev-latest=R27（B5）≠ C+3**；**无 GHA release**。

## 2. 冻结内容/哈希（已独立复核）

- E4 `9b504a93`；E4 CI `51314533415` success；install.sh `38645def…`（33,373B）；E4 tar `dc6e629c…`（174,092,736B）；10 项 = 6 包（Windows full/portable/Inno；Linux tar/deb/rpm）+ install.sh + SHA256SUMS（6 行）/SHA256SUMS-linux（4 行）+ release-provenance.json（local-build：commit=E4、run_id=local、run_url=""、is_signed/is_release=false、assets=9、items_total=10、sums_ok=true、unlisted=[]）。
- 归档 `candidate-c3-9b504a93` 10/10 与 ARCHIVE-SHA256 一致；tar commit=E4、不含 installer；无 B5；C+2 其余/C+1/C 未变。
- **不得**把 C+3 写成 GHA release/已上传 dev-latest/已发布/签名。

## 3. 冻结携带的限制/未关闭项

- **IR-35 OPEN**：见上；F-04 不变、F-03/F-02 OPEN；F-02 余项/版本夹具/Windows 中断/回滚失败等未收口。
- **IR-38 [P2] OPEN（P13 新；冻结携带）**：D03 观察——损坏已装 `install-manifest.json` 后 `lanc --version`/`doctor` 仍 rc0（未告警）；Inno 卸载安全；Linux install.sh fail-closed；属诊断/完整性检出缺口，不阻断冻结/FI 闭合；verify 复现/定期望/测试；
- **IR-24/IR-28/IR-29 OPEN**（H3 22:00；E4 本地 run1 IR-28 flake→run2 clean；临时目录/§18.8）；P0 **IR-01/IR-02/IR-03** OPEN；IR-05/07/…等已闭环不重开。
- **H3 22:00**（E02/IR-24）；**29 FI 17/12/0/0**（E01 EXECUTED/E02 PARTIAL；C03 限定 PASS）；Windows FI 本批待 verify 归并 29FI/readiness（不擅自改 29/29）。
- **F-04 CLOSED_WITH_LIMITATIONS 不变**（非全过）；F-01 closed；F-03/F-02 OPEN。
- **Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2**。
- **发布**：由用户决定；当前 **不建议发布**；C+3 冻结仅候选证据。C+2 保留；C+3 非 release-ready。

## 4. 待办

- **D121–D126 用户发布冻结**：整个 Man 语言设计彻底完成 + 用户明确同意前，不发布；**只停 GitHub Release：不创建/更新 dev-latest/pre-release/正式/Release Assets**；其他 GitHub（源码/提交/CI/Actions artifacts）正常；C+3 仅本地/内部归档；**release.yml 已停（主线 `56b9f52b`：无 push 触发/上传 if:false/contents read；CI 正常）**；用户将删除已上传 Releases（P14 20:4x 时 dev-latest=R27 仍存在；IR-39 待删/复核；未删前按历史存在、不新增、不宣传）；不因发布冻结停止 H3/F-02/F-03/IR-35/P0 等收口。

- verify：复核 Windows FI raw/更新 29FI/readiness 注记（不改 C+3 归档）；H3 22:00 结果回填（E02/IR-24）；C+3 冻结记录。
- independent：P13（按需；IR-35 边界/Windows FI 复核/C+3 冻结）；P12 已闭环 IR-36/37。
- Lead：清单/manifest/F-04/HANDOFF 状态回填；发布决策交用户；P0 GAP-25/GL-11 等主线；F-02/F-03 收口。
- docs：手册 17/README 补 P12/IR-36/37 已闭环、C+3 已冻结候选、IR-35 边界、Windows FI；不写发布。
