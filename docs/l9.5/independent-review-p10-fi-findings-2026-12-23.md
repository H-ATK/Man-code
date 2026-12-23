# 独立评审 P10（定稿）：29 FI 结果、FI-FIND-01/02 定级、F-04/F-03 口径与 C+2/release 影响（2026-12-23 16:47–17:5x；17:35 清单冻结/HOLD 解除后定稿）

> 角色：独立评审 AI `independent-review`（**L2 只读**；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> 触发/定稿：Lead 16:4x（verify `b680d0de`、Lead `c2ba40e0`；29 FI 结果、2 真实 gap、F-04 记录更新、readiness）；Lead 17:35（用户「暂时就先这样。开始动工」：**清单冻结、HOLD 解除、工程恢复**；D112/D113 已定；**P10 定稿→P11**）。
> 独立核对：`verify-29fi-execution-plan-2026-12-23.{md,json}`（17:52 版：16/11/2/0）、`verify-fi-linux-vm-2026-12-23.{md,json}` + raw、`verify-fi-a-group`、`verify-fi-b07-rocky10-dnf-*`、`verify-f04-closure-evidence-review-2026-12-23.md`、`f04-closure-with-limitations-2026-12-23.md`（`c2ba40e0`/`251128b9` 后版本）、readiness c2（17:56 版；4/22/0/4/1/2）、`规划清单/Man语言-待修清单.md`、`HANDOFF.md`（17:35 开工版）、`status/manifest.json`（17:40 版：`active_start`/`h3`/`checklist_hold ended`）、README/release notes/18.8（IR-30）、D112/D113 定案（`19 §4.35/§4.36`、Pure 23/24/25、BOMB-APP6..8、BOMB-UI6/7）。
> **结论（定稿；已并入 verify 17:51–17:56 更新）**：**FI-FIND-01（D01）定级 P0（阻断；P0-loss/fault-injection 族；D01 为 P0 标记用例；不 waiver）→ IR-31 [P0] OPEN；FI-FIND-02（B08）定级 P1（F-02；阻断 F-02/F-03；不 waiver）→ IR-32 [P1] OPEN；IR-30 → CLOSED_BY_REVIEW（文档已补；D112/D113 不影响）；IR-33 收窄为 P2：verify 17:56 readiness c2 已反映 2 gaps（DEFECT 2：REL-08/REL-09；见 §5），剩余为 F-04 记录 L27/L44 状态残留（H3「HOLD 取消/待重排」→今晚 22:00；29 FI 15/11/2/1→16/11/2/0（C03 已执行）；「P10 初步/未定稿/HOLD」→P10 定稿；非阻断）；F-04 `CLOSED_WITH_LIMITATIONS` 不变（用户签核；P9 确认；非全过）；F-03/F-02 保持 OPEN；F-01 closed；**29 FI 15/11/2/1 → 16/11/2/0**（verify 17:51 C03 已执行：限定 PASS；E01/E02 P0 仍待主线/H3；非 29/29）；readiness c2 **4/22/0/4/1/2**（DEFECT 2=REL-08/REL-09；REL-07 PARTIAL；17:56 版；原 4/22/0/4/1/0 已被取代）；H3 今晚 22:00 已重排（未启动）；C+2 含 install.sh 缺陷 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；repair 已开始改 `dist/linux/install.sh` + smoke（17:5x WIP，未交付）；P11 待 repair 交付+verify clean VM 复测+C+3 候选后复核；不宣告 29/29 通过/F-04 全过/Gate-L/1.0/发布；P0 不 waiver；L2。**

---

## 1. 29 FI 结果（定稿；不写 29/29 通过）

- **处置计数（17:56 更新）**：`EXECUTED_VERIFY` **16** / `PARTIAL` **11** / `NEEDS_MAINLINE` **2**（E01/E02，P0）/ `NEEDS_DRILL` **0** = 29；**不是 29/29 通过；P0 不 waiver**。（P10 触发时 verify `b680d0de` 为 15/11/2/1；17:35 恢复后 verify 17:51 执行 C03 → 16/11/2/0。）
- **A 组 7/7 PASS**：A01 篡改→sums/strict 拒绝；A02 截断→sums+dpkg -x/tar 失败；A03 sums 篡改→strict 拒绝；A04 C+1 冒充 E2→commit-mismatch（strict+audit-packages）；A05 SBOM 许可篡改→8 findings（基线 0）；A06 禁用内容 0；A07 审计先于 VM 流程。
- **Linux clean VM 子集**：第一轮 49 PASS/4 FAIL（4 FAIL 均脚本 bug：C04 路径/cwd、D01/4c 冲突路径）→ fix 轮修正；原始 raw 保留如实；**不把脚本 bug 写成产品缺陷/通过**。含 B04 硬断电（安装早期 ~2s 强杀，重启后 `hp_file_count=0`/无 manifest/无 bin/lanc → 恢复 clean）、D03 manifest 损坏→拒绝+恢复、C04/E03 缺 bundled LLVM→doctor rc1/4 errors（`--check` 仍 rc0；恢复后 0/0）、D04 标记 1/1/1/0、B09 重复卸载/重装/零残留、B10/D02 工程 hash 保留、E04 回滚启动。
- **FI-B07 Rocky 10.3 dnf PASS**：`SELinux=Enforcing`、`dnf 4.20.0`、离线本地 rpm `dnf install` rc0、E2+LLVM、doctor 0/0、SBOM 双路径、用户文件保留、`dnf remove` rc0、零残留、**AVC=0**（RHEL 10 等效）。
- **C03（已执行；限定 PASS；非 P0）**：C+2 clean VM、**网络可用**（user-net）+ QEMU `filter-dump` 抓包 + guest `ss -tunap` 每 1s + 静态审计（install.sh/lanc/llvm-as）；安装/升级/回滚/卸载与常用命令全部 rc0；**未见安装器/`lanc` 强制自动更新/遥测/账号外连**；唯一外部流量=Ubuntu OS 后台（snapd/DNS/NTP，含测试窗口，已归因）；**不写“绝对零外连”**；限制：VM/user-net（非物理 air-gap）、未做 egress-deny/进程级归属、~2min 窗口、静态未穷尽 LLVM 600MB；证据 `verify-c03-runtime-capture-2026-12-23.*`/`verify-c03-static-audit-2026-12-23.json`。
- **未执行/部分**：E01/E02 P0（候候选 commit conformance/差分/探针；H3 8h 今晚 22:00）→ NEEDS_MAINLINE；Windows clean VM 注入（B01 交互 UAC、B02/B03 版本号夹具、B04/B05/B08/B09/D01/D03/D04/E03 Windows 侧）→ Lead/用户；物理/arm64/真实断电 → ENV_BLOCKED/用户签；Linux 安装后期中断（可选）；Inno 内部 → 限制。
- **2 真实 gap**：FI-FIND-01（D01，§2）、FI-FIND-02（B08，§3）；另有 FI-FIND-03（B04 限制：早期强杀未覆盖安装后期/Windows 中断）、FI-FIND-04（说明：备份冲突 fail-safe/runner 覆盖未在 clean VM 复现）；**不当作产品缺陷/不当作通过**。

---

## 2. FI-FIND-01（D01）定级：**P0**（阻断；P0-loss/fault-injection 族；不 waiver）→ IR-31 [P0] OPEN

**事实**：`install.sh` 升级/回滚**不校验 payload 完整性**：实验把旧包内 `bin/lanc` 截为 0 字节（tar 结构有效）→ `--force` **rc=0 照装**（无 payload 完整性自检）；随后 `lanc --version` **无输出 rc=0**（bash 对 0 字节可执行 ENOEXEC 回退）、`doctor` **rc=0 无输出** → **静默损坏安装（非 fail-closed）**；有效包 `--force` 可恢复（实测）；**tar 级损坏已捕获**（解包 exit2；C+2 仍可用/0/0）；备份阶段冲突（`<prefix>/lib/man/README.md` 为目录）→ `error: cannot back up...; upgrade aborted, nothing changed` rc1（fail-safe）；copy 阶段失败自动回滚由 repair 474/478 runner 覆盖（非 clean VM）。

**定级理由（P0 而非 P1）**：
1. **D01 在 29 FI 目录中为 P0 标记用例**（"无法启动/无法回滚"）；本 gap 正是该 P0 场景的失败：损坏 payload 被以 rc0 接受 → 安装后 lanc 不可用且无 fail-closed/无回滚/无告警；属 **P0-loss/fault-injection 不可 waiver 族**。
2. **"不静默错值"红线**（D73–D75/D90）：安装器报告成功而编译器静默损坏（`--version`/`doctor` 无输出 rc0 进一步加重"静默"），不是普通 F-02 易用性问题。
3. **Lead 口径**："暂按阻断/P0-candidate，不轻放"；独立评审 P10 定稿**按 P0 处理**（不降为 P1；不写"非 P0"）。
4. **限定如实**：触发需"tar 结构有效但成员截断/被篡改"的包（tar 级损坏已被捕获；无用户数据丢失；有效包重装可恢复；非远程/非默认正常包路径）；**这降低概率但不改变定级**——检测/fail-closed 是 D01 要求，静默成功即 P0 缺口；F-01/元数据不受影响。
5. **影响**：**F-02/F-03 阻断**；C+2（含 `dist/linux/install.sh`）不可作 release-ready；**发布阻断**；修复前不得 release；不 waiver；D112/D113 不影响本定级。

**关闭条件（P11 复核）**：
- **修**（repair owner；待修已登记）：`install.sh` 安装/升级/回滚**校验 payload 完整性**（对 manifest/SHA256SUMS/内嵌哈希逐文件或至少 `bin/lanc`+关键载荷校验；大小/哈希；缺失/截断/不匹配→**rc≠0 拒绝**，fail-closed、nothing changed 或保留旧安装；`--force` 不绕过完整性；回滚同样校验旧包）；可选：wrapper/安装后 smoke 检测空/坏 lanc；`lanc --version`/`doctor` 对损坏二进制的行为不应 rc0 无输出——至少安装器侧拒绝；
- **复测**（verify/clean VM；C+3）：FI-D01 复跑：0 字节 `bin/lanc` payload `--force`/upgrade/rollback → 拒绝 rc≠0、旧安装完整、无静默损坏；有效包恢复；tar 损坏/备份冲突仍 fail-safe；clean VM raw；runner/FI 回归；
- **候选/审计**：C+3（Lead；不静默改 C+2；C/C+1/C+2 归档保留）；9 项/Strict/audit；verify + independent **P11**；F-02/F-03；**P0 不 waiver**；关闭需修复+复测+独立核。

---

## 3. FI-FIND-02（B08）定级：**P1**（F-02；阻断 F-02/F-03 关闭；不 waiver；非 P0）→ IR-32 [P1] OPEN

**事实**：Linux fresh 安装 220MB 磁盘满 → `cp: error writing... No space left on device`，安装 **rc1**（错误明确）但**留半装**（`bin/`、`lib/`、`LICENSE`、`README.md`、`manifest.json`；**无 `install-manifest.json`**）；`--uninstall` rc1 与 `--force` rc1 均拒绝（"existing install has no install-manifest.json; refusing to guess. Remove manually..."）；恢复=**手工 `rm -rf`**（消息给出路径）→ 重装；非 root 写只读目标 → rc1 无 lanc（PASS）。
**定级理由**：B08 非 P0 标记；ENOSPC 可检测、错误明确、拒绝猜测（不会误删/误覆盖）、需手工清理、**无数据丢失**（用户数据不在 prefix 内/保留）；但 fresh 失败留半装且无安全自动清理/卸载路径，属 **F-02 磁盘满健壮性**缺陷 → **P1**（F-02/F-03 阻断；修复后 clean VM 复测；非 P0，但不 waiver）。
**关闭条件（P11 复核）**：fresh 安装失败（ENOSPC/中途错误）→ **事务化/清理**（删除本次已写文件，恢复原状）或写入可安全 `--uninstall`/`--force`/显式修复命令的状态；`--uninstall`/`--force` 对半装不必求手工 rm；错误信息保留；clean VM 220MB 磁盘满复测：不留半装或可安全清理/卸载/force（无手工 rm 需求）；runner/FI 回归；C+3；verify+independent 复评；F-02/F-03。

---

## 4. F-04 / F-03 口径（定稿）

- **F-04：`CLOSED_WITH_LIMITATIONS` 不变**（用户 16:1x 签核；independent P9 `8c4550f3` 确认；**非全过/非全关**）：限物理/真机、arm64 clean VM、Inno 内部、硬断电/磁盘满（Linux 子集已做含 2 gaps；Windows/物理/后期未做）、同 clean Win11 VM/无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/审计 self-consistency；§1.4/§3/§5 已更新（§3 29 FI 已同步 15/11/2/1；F-03 条件含 IR-01/02/03/31 + FI-FIND/IR-32/IR-29/33 + IR-30 P10 已关）；**FI-FIND-01/02 是 F-02/F-03 阻断（P0/P1），不改变 F-04 带限制关闭，也不构成 F-04 全过**。
- **F-03 保持 OPEN（IR-08 `FIXED_AWAITING_REVIEW`）**：F-02 余项（断电/磁盘满/clean Windows 升级回滚/arm64/Inno 完整）；FI-FIND-01/02 修复+clean VM 复测；H3-overnight（IR-24；今晚 22:00；未启动）；29 FI（16/11/2/0；C03 已执行限定 PASS；E01/E02 P0；Windows；物理/arm64/真实断电）；P0（IR-01/02/03/31；GAP-03/07/25；GAP-25 整体/GL-11）；IR-22/F-06；IR-29/IR-33；independent/Lead 签核；**不写"F-03 全关"**。
- **F-01**：保持 `CLOSED_BY_REVIEW`（元数据；C 历史无 SBOM/Inno 内部/self-consistency 限制）；不受 FI-FIND/C+2 缺陷影响。
- **H3/IR-24**：**今晚 22:00 已重排**（C+2 worktree 8h；manifest `h3`：queued 17:3x，start 22:00，ends ~06:00；非 Windows 定时任务；会话/主机重启需重排）；**未启动**；E01/E02 P0 依赖；**C03 已由 verify 17:51 执行（限定 PASS；非 P0；见 §1）**；不伪造/不提前关闭。
- **D112/D113（17:1x/17:3x 已定；清单冻结）**：D112 默认应用（Firefox 隔离 Linux VM/PCK 非原生/自研浏览器后置不进 1.0；图片查看/编辑 1.0 Must；视频 1.0 Must；目录/构建白名单=安全中心→文件与执行保护，非网络安全组；BOMB-APP6..8 新 Must）；D113 桌面外壳/垃圾桶/任务栏/菜单/Alt+Tab/彼岸花/Lottie（BOMB-UI6/7 新 Must）；均设计稿未实现、不新增 Gate；**不改变 FI/F-04/F-03/C+2/IR 结论**；1.0 范围仍不完整。

---

## 5. IR 状态（P10 定稿；33 发现）

| ID | 严重度 | P9 | **P10 定稿** | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | Gate-L NOT PASSED；GAP-03/07/25；GAP-25 整体；29 FI 部分执行（16/11/2/0；C03 已执行；E01/E02 P0）；仍非 29/29；不 waiver |
| **IR-31** | **P0** | — | **OPEN** | **FI-FIND-01（D01）P0**：`install.sh` 升级/回滚不校验 payload；0 字节 `bin/lanc` 以 `--force` rc0 安装；`--version`/doctor 无输出 rc0 → 静默损坏安装；D01 P0 标记；P0-loss/fault-injection 族；阻断 F-02/F-03/release；不 waiver；关闭=P11（修复+clean VM 复测+独立/verify+C+3） |
| **IR-32** | **P1** | — | **OPEN** | **FI-FIND-02（B08）P1**：Linux fresh ENOSPC 留半装（无 manifest）；`--uninstall`/`--force` 拒绝；手工 rm -rf；fail-safe 但需手工；F-02/F-03；关闭=P11 |
| **IR-33** | **P2** | — | **OPEN（收窄；readiness 部分已收敛）** | **verify 17:56 readiness c2 已反映 2 gaps**（DEFECT 2：REL-08 FI-FIND-01 P0/IR-31、REL-09 FI-FIND-02 P1/IR-32；4/22/0/4/1/2；IR-33 已反映）→ **readiness 部分 resolved**；**剩余 = F-04 记录残余**：L27 「H3-overnight（IR-24；HOLD 取消/待重排）」、L27 「29 FI（15/11/2/1）」、L44 「F-04 带限制关闭不变（independent P10 初步：不变；P10 未定稿；HOLD）」在 17:35 开工/C03 执行/P10 定稿后需 Lead 同步为「H3 今晚 22:00 已重排」「29 FI 16/11/2/0（C03 已执行）」「P10 定稿不变」（条件列表 L27/L44 已含 IR-01/02/03/31 + FI-FIND/IR-32/IR-29/33）；非阻断、不改 F-04 状态 |
| IR-30 | P2 | OPEN | **CLOSED_BY_REVIEW** | README/release notes/18.8 已补 RHEL/Rocky 10+ 支持、9 不支持、glibc ≥2.39（`c4618ad8` 等；D112/D113 不影响）；**定稿落库** |
| IR-04 | P1 | FIXED | **FIXED_AWAITING_REVIEW** | readiness c2 17:56：4/22/0/4/1/2（DEFECT 2=REL-08/09；REL-07 PARTIAL）；EV p14；H3（今晚 22:00）/F-04 限制/签核 |
| IR-06 | P1 | CLOSED_WITH_LIMITATIONS | **CLOSED_WITH_LIMITATIONS (user signoff)** | F-04 不变；非全过；P10 定稿确认 |
| IR-08 | P1 | FIXED | **FIXED_AWAITING_REVIEW（F-03 OPEN）** | FI-FIND-01 P0/FI-FIND-02 P1；F-02 余项/H3/29FI/P0/IR-22/29/33/签核 |
| IR-29 | P2 | OPEN | **OPEN** | D16/F-02 smoke/docs 未对齐（`{app}` 用户文件 vs D16）；非构建缺陷；建议对齐或接受；不阻断 |
| IR-24 | P2 | OPEN | **OPEN** | H3 8h 今晚 22:00 已重排（未启动）；C03 已执行（限定 PASS；非 P0）；EV missing；E01/E02 依赖 |
| IR-28 | P2 | OPEN | **OPEN** | gate attempt1 flake 观察/triage；无新复发 |
| IR-22 | P2 | FIXED | **FIXED_AWAITING_REVIEW** | 余 Inno 内部/rpm WSL/self-consistency；F-04 限制/F-06 |
| IR-09/10/11/12 | P1/P2 | PARTIAL | **PARTIAL** | P10 定稿已交；L2；R-09/GAP-31；R-06/R-03/BI；IR-12 残余 |
| IR-05/07/13/14/15/17/18/19/20/21/23/25/26/27/30 | P1/P2 | CLOSED | **CLOSED_BY_REVIEW** | 15 项（不变 + IR-30 定稿） |
| IR-16 | P2 | FIXED | **FIXED_AWAITING_REVIEW** | 残余（17/RN/22/ENV/probe/candidate-assets） |

**计数（定稿）**：**33 发现**；`CLOSED_BY_REVIEW` **15**（P1 5：IR-05/07/15/20/26；P2 10：IR-13/14/17/18/19/21/23/25/27/**30**）；`CLOSED_WITH_LIMITATIONS (user signoff)` **1**（IR-06 F-04）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09/10/11/12）；`OPEN` **9**（**P0 4**：IR-01/02/03/**31**；**P1 1**：IR-32；P2 4：IR-24、IR-28、IR-29、IR-33）；**F-03/F-02/H3/29 FI/P0 OPEN；F-01 closed；C+2 冻结 E2 非 release-ready/未发布；Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无发布；P0 不 waiver；L2**。

---

## 6. 对 C+2 / release 的影响（定稿）

- **C+2 冻结 E2=`be292d70` 不变**（Lead `8a3d4a39`；源 F2b=`dee27428`；base C+1 E=`6881e9a3`；载体归档 `candidate-c2-be292d70`；C/C+1 保留；B5 不入 C+2）。
- **C+2 包含 `dist/linux/install.sh`，因此含 FI-FIND-01（P0）与 FI-FIND-02（P1）缺陷**：**C+2 不可作 release-ready；发布阻断**。**不得静默改 C+2/归档**；修复（repair；待修已登记）→ clean VM 复测（FI-D01/B08 + 回归）→ **新候选 C+3（Lead/用户定；范围=install.sh 修复+必要测试/文档；无 B5/crates 变更）** → 9 项/Strict/audit/verify/independent **P11**；C+2 保留为缺陷候选/历史；F-01 closed 不受影响；IR-26/27/25 closed 不受影响（Windows 打包已修）；F-04 closed-with-limitations 不变；F-03 保持 OPEN。
- **release**：**不发布**；`release_gate_ready=false`；Gate-L NOT PASSED；1.0 NOT COMPLETE；P0 不 waiver；不宣告 29/29 通过/F-04 全过/发布。
- **是否重开 IR-26/IR-27**：**不重开**（Windows SDK libs/uuid 修复与 clean Win11 PASS 不因 install.sh 缺陷失效）；F-02 阻断由 IR-31/IR-32 跟踪。
- **D112/D113**：冻结新增项（1.0/BOMB 新 Must）；设计稿未实现；不改变 C+2/C+3/F-04/F-03/IR 结论。

---

## 7. P11 触发与范围（待命；不代签）

**P11 触发**：repair 交付 FI-FIND-01/02 修复（**17:5x 已见 repair 在 `dist/linux/install.sh` + `install-smoke.sh`/`install-upgrade-smoke.sh` 上 WIP，尚未 commit/交付**）→ verify clean VM 复测（FI-D01：0 字节/截断 payload 被拒、old install intact、无静默损坏、有效恢复；FI-B08：ENOSPC 不留半装或可安全清理/卸载/force；+ 回归）→ **C+3 候选**（Lead/用户；E3/源 F3 约定待定；9 项/Strict/audit/provenance/归档；不静默改 C+2）→ verify 复核 → **independent P11**。
**P11 范围**：C+3 身份/范围（仅 install.sh 修复+测试/文档；无 B5/crates/CI 变更）；FI-FIND-01/02 修复是否真正 fail-closed/事务化（不只看声明）；clean VM raw 复测；9 项/审计/归档/provenance；F-02/F-03 关闭意见（仍看 F-02 余项/H3/29 FI/P0/IR-22/IR-29/IR-33/签核）；IR-31/IR-32/IR-33 状态；H3（22:00）/29 FI 剩余（E01/E02 P0、C03、Windows、物理）；F-04 不变；C+2 保留；release/冻结由 Lead/用户；不代签、不写全过/发布；P0 不 waiver；L2。
**当前（18:0x）**：P11 未启动；repair WIP（install.sh/smoke 修改中；未交付）；verify 已恢复并完成 C03（29 FI 16/11/2/0）与 readiness c2 更新（4/22/0/4/1/2；DEFECT 2）；H3 22:00 未启动；C+3 未定；docs 手册索引/BOMB 正文 Lead/docs 继续。

---

## 8. 需 Lead/用户决策/后续

1. **P10 定稿落库**：本报告+状态 v10/矩阵 P10/候选 C §13/复评计划 §18 已提交；Lead 后续同步 manifest：`open_ir`（P10 定稿）、`p10`（final）、`fi_findings`（P0/P1 定稿去「初步」）、`worktree_notes`（P10 提交后清）、`stage`/`mainline_round`（"HOLD 清单整理中"→"17:35 开工/B5-R25+ 待恢复"）、`d113` 增补；F-04 L27/L44 状态行（IR-33）；readiness c2 DEFECT（IR-33）。
2. **FI-FIND-01/02 修复**：repair（P0/P1；待修）；修后 verify clean VM 复测；C+3（Lead/用户）；verify/independent P11。
3. **H3 今晚 22:00**（C+2 worktree 8h；IR-24；E01/E02 P0）；29 FI 剩余：E01/E02（主线/H3）、Windows 注入（Lead/用户）、物理/arm64/真实断电（用户签）；C03 已由 verify 17:51 执行（限定 PASS；非 P0）；Linux 后期中断（可选）；不默认 waiver、P0 不 waiver。
4. **F-03/F-02 关闭**：FI 修复/复测 + F-02 余项 + H3 + 29 FI + P0/GAP-25/GL-11 + IR-22/29/33 + 签核；不写"F-03 全关"。
5. **C+2 发布/C+3**：C+2 不可 release-ready/未发布；C+3 待定；C/C+1/C+2 归档保留；B5 不入 C+2。
6. **IR-33**：verify 已于 17:56 更新 readiness（DEFECT 2=REL-08/09；已反映 2 gaps）；剩余 Lead 同步 F-04 L27/L44（H3 22:00 已重排；29 FI 16/11/2/0；P10 定稿）；IR-29 smoke/docs 对齐或接受；IR-28 flake；IR-22 限制/F-06；IR-12/16 残余。
7. **D112/D113**：设计稿未实现；BOMB-APP6..8/BOMB-UI6/7 新 Must；不抢主线；不改 FI/F-04/F-03/C+2 结论。
8. **主线 B5-R25+**（外部会话恢复）；P0/GAP-25/GL-11/1.0 其余；NPU 32a/32b；物理/arm64/真机 ENV_BLOCKED；L2/L3、R-09/GAP-31。

---

## 9. 限制/诚实声明

- 本轮只读（未跑 cargo/check/QEMU/VM/构建/安装器）；未改被审对象/`install.sh`/C+2/归档/F-04 记录/清单；只写 `docs/l9.5/independent-review-*`；无 token。
- 依据：verify `b680d0de`（29 FI 计划/结果、FI Linux VM、B07 dnf、F-04 closure review）、Lead `c2ba40e0`（记录更新/待修）、readiness c2（17:56 版：4/22/0/4/1/2；16:45 版 4/22/0/4/1/0 已被取代）、README/18.8/release notes、f04 closure（更新）、`verify-29fi-execution-plan`（16:48）、起始版 `cfb3e59e`/manifest（17:40）；**未独立执行 FI**（只读 verify 日志/文档/计数）；FI-FIND-01/02 事实以 verify clean VM raw 为准（本轮只读未重跑）；脚本 bug（首轮 4 FAIL）与产品 gap 区分；E01/E02/C03/Windows/物理未完成；H3 未启动（22:00 排期）；Inno 内部未读；rpm WSL 非 clean；审计 self-consistency；FI-FIND-01 触发需 tar 有效但成员截断/篡改（tar 级损坏已捕获；无数据丢失；有效包可恢复）。
- **结论（定稿）**：**FI-FIND-01 = P0（阻断；不 waiver）；FI-FIND-02 = P1；IR-30 closed；IR-33 收窄；F-04 `CLOSED_WITH_LIMITATIONS` 不变；F-03/F-02 OPEN；H3 22:00 未启动；readiness 4/22/0/4/1/2（DEFECT 2）；C+2 含 install.sh 缺陷、不可 release-ready、发布阻断；C+3 待定；修复→clean VM 复测→C+3→P11；不宣告 29/29 通过/F-04 全过/Gate-L/1.0/发布；P0 不 waiver；L2。**
