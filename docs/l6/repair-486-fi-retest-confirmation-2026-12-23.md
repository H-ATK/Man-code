# 修复 486（新窗口 485–524 / 项目 486）：verify clean VM 19/19 PASS + 交付 hash 确认 + D114/C+3 交接（2026-12-23）

> 修复 AI 新窗口（485–524）第 2 轮；项目 **486**；goal 轮次 1/40。
> 本轮无新代码改动：确认 485 交付 hash = verify clean VM 复测快照；按 Lead **D114** 同步待修（FI 项加 486 确认；C+3 第 10 资产流程）；C+3 release 触发/上传需 token（修复侧无 gh/token）→ 已备 `dist/c3_postprocess.ps1` 并干跑（见 487/本节 §4）。**不改 C/C+1/C+2 归档/候选**。

## 1. 交付 hash 确认（verify 复测快照 = 已提交交付物）

- 已提交：**`28cecbb6`**（`fix(dist): 修复 485——FI-FIND-01/02 …`，18:14:21 push `origin/main`）。
- `dist/linux/install.sh`：**sha256 `38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1`**（33,373 B）。
  - verify `docs/l9.5/verify-fi-fix-retest-2026-12-23.md` 记录复测快照 `install-new.sh` sha256 前缀 **`38645def`** → 与交付物**逐字节一致**（即 clean VM 复测针对本轮交付的 installer）；independent 亦核 `28cecbb6` 的 `install.sh` blob = 该 sha。
- 其他交付：`install-smoke.sh` sha256 `5989103a91452bcba8f62ed827e0773158e1bfdffec586804f2aef048fcaf783`；`install-upgrade-smoke.sh` sha256 `f2cae6d79521d7b520c97dc85c21e2d5cda06f6c1bc37e16db56b905c1627188`；证据 `docs/l6/repair-485-*`（md+JSON+logs）。

## 2. verify clean VM 复测（`6f169526`；19/19 PASS；`docs/l9.5/verify-fi-fix-retest-2026-12-23.*`）

环境：Ubuntu 24.04.5 cloud image clean VM（QEMU TCG `-cpu max -smp 2 -m 4G`；12G fresh overlay；**离线**；root）；C+2 tar（E2=`be292d70`）、C+1 tar、new installer（`38645def…`）、old installer（C+2 原装）。

| 场景 | 结果 |
|---|---|
| A1/A2 有效 C+2 fresh（new installer） | rc0；`payload validation`/`post-install` 输出存在；E2 + doctor 0/0 — **PASS** |
| B1 FI-FIND-01：C+2 上 `--force` 损坏 C+1（`bin/lanc` 0B） | rc1 拒绝；仍 E2、doctor 0/0、state 全 YES（旧安装完整）— **PASS** |
| B2/B5 有效 C+1↔C+2 `--force` 升级/回滚 | rc0；版本切换 E2/C+1；doctor 0/0；用户文件保留 — **PASS** |
| B3/B4 损坏 incoming（C+1 上 `--force` 损坏 C+1/C+2） | rc1 拒绝；仍 C+1 0/0 — **PASS** |
| B6 `--uninstall` | rc0；bin/lanc、lib/man、manifest 无；prefix 仅用户文件 — **PASS** |
| C1/C2 fresh 损坏（`bin/lanc` 0B / README 篡改） | rc1；无半装；prefix 空 — **PASS** |
| C3 fresh 有效 C+2 + uninstall | rc0；E2；0/0；卸载零残留 — **PASS** |
| D1 **FI-FIND-02**：真 220MB loop ENOSPC fresh | rc1；`cp: No space left…`；`install failed; cleaning up partial fresh install...`；`cleanup: partial fresh install removed (user files kept)`；无半装 — **PASS** |
| D2 old installer 对照（220MB ENOSPC） | rc1；`lib/man=YES manifest=NO`（旧缺陷复现：半装）— **PASS（基线复现，F2P）** |
| D3/D4/D5 半装：plain `--uninstall` / `--uninstall --force` / `--clean-partial` | plain rc1 拒绝并给指引；force rc0 清理 lib/man+bin/lanc、prefix 空；clean-partial rc0 — **PASS** |
| E1 损坏 install-manifest 后 `--uninstall` | rc1 拒绝；不删任何东西 — **PASS** |
| E2 非 root 安装到 `/opt` | rc1 `cannot create /opt/man-nr`；无安装 — **PASS** |
| E3 `--modify-path` 安装/卸载 | marker 成对；零残留 — **PASS** |

（verify 限制/如实：VM 为 QEMU TCG 非物理；复测时 new installer 为工作树快照——现确认 = 交付 `28cecbb6`/`38645def…`；FI-FIND-01“回滚恢复树损坏”负例未在真 tar 注入（repair fixtures 5c 覆盖）；不含 Windows/F-02 余项。）

## 3. D114 / C+3 交接（修复侧）

- **D114（Lead 18:2x）**：**C+3 = C+2 E2 `be292d70` + repair-485 `28cecbb6`**（仅 install.sh/smokes/docs；无 crates/CI/B5）；**`install.sh` 作第 10 个资产（9→10）**；`SHA256SUMS`/provenance/归档/audit 覆盖 10 项；tar 结构不变（**不含 installer**）；clean VM 必须用 **C+3 交付的 `install.sh` 资产 + C+3 tar**；C/C+1/C+2 归档保留；C+2 不可 release-ready；C+3 非 release-ready/未发布；**责任**：repair 重打/第 10 项资产/provenance/归档，verify clean VM/Strict/audit/readiness/FI 复测，independent P11，Lead 冻结。
- **E3 已备**：verify 已建 `candidate-c3` 分支 = **`f989ef49`**（`C+3 证据 E3——base E2 be292d70 + repair-485 28cecbb6；10 项（9+install.sh）`；前驱 `3258dd67` 为 C+3 源）。E3 diff vs E2 = 仅 repair-485 delta + C+3 gate/证据/docs（无 crates/CI/B5）。
- **10th-asset 工具**：verify 已干跑（`docs/l9.5/verify-c3-10th-asset-tool-dryrun-2026-12-23.json` OK）；修复侧本机仿真（C+2 8 资产 + 交付 install.sh → `SHA256SUMS` **6 行**含 install.sh → `install-verify-artifacts -Strict -ExpectCommit be292d70` **findings=0** → `provenance.ps1` **assets=9/sums_ok/unlisted=0**）→ **现有 audit/provenance 无需改**（只要 install.sh 入 `SHA256SUMS`）。**`dist/c3_postprocess.ps1` 已写好并干跑 PASS**（见 `docs/l6/repair-487-c3-postprocess-2026-12-23.md`）。
- **阻塞/需 token**：修复侧**无 gh CLI / 无 GH_TOKEN** → 不能 `workflow_dispatch` candidate-c3 release，也不能 `gh release upload` 第 10 项到 dev-latest。**`main` 上 run 541（head `28cecbb6`, event=push）是 main 推送触发（含 B5-R24/文档），不是 C+3（非 E3、非 10 项）**。需 **Lead/用户带 token 触发 candidate-c3 的 release 并上传**（或给 repair token）：① `workflow_dispatch` on `candidate-c3`（E3）；② `gh release upload dev-latest install.sh SHA256SUMS release-provenance.json --clobber`；③ 修复侧/verify 下载 10 项 → audit/provenance/归档 `candidate-c3-<E3>` → verify clean VM（交付 installer + tar）→ independent P11。
- 若 release 路径持续阻塞：按 D114 退回“本地重打+归档”须**显式声明**给 P11（非静默替换）；修复侧可在获知后执行（需先确认 E3 身份/构建环境）。

## 4. 待修同步（486）

- **FI-FIND-01/02**：保留（Lead 已更新为「repair-485 `28cecbb6`；19/19 PASS 对应交付 hash；待 C+3+P11；owner=repair」）；486 追加交付 hash 确认（`38645def…` = verify 快照）与 C+3/P11 状态。
- **C+3 流程（D114）**：追加 E3=`f989ef49`、工具 dryrun/仿真、`c3_postprocess.ps1` 干跑 PASS、**release 触发/上传需 token（Lead/用户）**。
- **F-03 收口**：更新——FI-FIND-01/02 已修复+clean VM 19/19 PASS；待 C+3 第 10 资产/clean VM/P11/independent 复核 IR-31/IR-32；另 F-02 余项/H3/29FI 剩余（E01/E02/C03）/IR-22/29/33/签核。
- 其余不动：F-02 余项、IR-29（P2 D16/F-02 口径）、temp hygiene/§18.8、DAP 长期（主线）。

## 5. 边界 / 口径

- **C+2 含旧 `install.sh` → 不可 release-ready**；本修复 post-C+2；**C+3 由 Lead 冻结**；不静默改 C/C+1/C+2；**Gate-L 未过、无发布、1.0 未完成**；F-03/F-02/IR-29/IR-31/IR-32 按 owner/verify/Lead 收口；不写全关/发布。
- 本轮只 add 自己文件；不碰 crates/CI/主线 WIP；486 提交等主线 B5-R25 gate（attempt2，18:15:22 起）释放后落库（D91）。
