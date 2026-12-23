# 独立评审 P9：F-04 带限制关闭最终复核 + F-03 状态 + IR-29/30（2026-12-23 16:1x–16:5x）

> 角色：独立评审 AI `independent-review`（**L2 只读**；不跑 cargo/check/QEMU/VM/构建/安装器；不改被审对象；只写 `docs/l9.5/independent-review-*`）。
> 触发：Lead 16:1x「用户"全按建议来"，pause lifted；D109 已落；F-04 用户签核带限制关闭并起草 `f04-closure-with-limitations-2026-12-23.md`；请做 F-04/F-03 最终关闭意见复核」。
> 独立核对：`c6286a3f`（D109/F-04 记录）、`f04-closure-with-limitations-2026-12-23.md`、C+2 clean Win11/持久/升级回滚、C+2 clean Linux VM（`24cfcc93`）、Rocky/RHEL（`c67acac3`）、Fedora C、E2 CI/release 回填（`24cfcc93`）、verify `33c65cbb` EV p14/readiness c2、`pause-and-f04-decisions`、F-02 Inno smoke/D16 文档、D108/D109、HANDOFF/17/22/RN。
> 结论：**F-04 用户签核"带限制关闭"记录与证据/限制逐项一致，本评审确认该带限制关闭（非"全过/全关"；非独立全过签核）；IR-06 → `CLOSED_WITH_LIMITATIONS (user signoff)`；F-03 保持 OPEN（IR-08 `FIXED_AWAITING_REVIEW`）；新增 IR-29 [P2]（D16/F-02 口径）、IR-30 [P2]（RHEL/Rocky 9/glibc 2.39 用户文档）；IR-24（H3-overnight）、IR-28（gate flake）、IR-01/02/03（P0）、F-02 余项、29 FI（0/29）仍 OPEN；F-01 保持 closed；C+2 冻结 E2 不可作 release-ready/未发布；Gate-L NOT PASSED/1.0 未完成/无发布；P0 不 waiver；L2。**

---

## 1. F-04 带限制关闭记录核对（`docs/l9.5/f04-closure-with-limitations-2026-12-23.md`；`c6286a3f`）

| 项 | 核对结果 |
|---|---|
| 签核 | 用户 2026-12-23 16:1x「全按建议来」→ 同意 F-04 **带限制关闭**；F-03 保持 OPEN；记录由 Lead 起草，**待 independent 最终复核**（本报告即复核） |
| 措辞 | 记录标题/正文为"**带限制关闭**"；明确"**不写 F-04 全过/全关**"；"Gate-L NOT PASSED；1.0 未完成；无发布；C+2 非 release-ready；P0 不 waiver；L2"——**未发现"全过/全关"夸大**；§3 "仍 OPEN（不随 F-04 关闭）"列 F-03/F-02/H3/29 FI/P0 等 |
| 限制逐项（§1，7 项） | ①物理/真机、物理 air-gap ENV_BLOCKED；②arm64 clean VM 未跑（GHA arm test 仅 CI）；③Inno 内部未直接读（black-box）；④硬断电/磁盘满（F-02 余项）；⑤clean Win11 同一 VM、无 checkpoint；⑥RHEL/Rocky 9 不支持（glibc 2.34；lanc 需 GLIBC_2.39；bundled LLVM/libstdc++ 需 2.38/2.36）；RHEL/Rocky 10+ 支持（Rocky 10.3 33/0/1）；⑦C 历史无 SBOM 保留、Inno 内部未读、审计 self-consistency；F-01 已 closed；**逐项与 Lead/verify/HANDOFF 记录一致** |
| 已做证据（§2） | C+2 clean Win11（full/Inno build/hello exit0+运行 exit0、doctor 0/0、Inno 安装/卸载零残留、离线）；C+2 持久重启 + 真实包升级/回滚（fix-482 E→C+2 E2→E；同版本 0.1.0；外部数据保留；零残留）；C+2 clean Linux VM 59/0/2（Ubuntu 24.04、TCG、离线；run1 48/11 脚本 bug 如实留证）；Fedora 43 C 28/0；Rocky 10.3 33/0/1；Rocky 9.9 不支持；C+2 release/9 项/Strict/audit-packages/WSL rpm 23/clean-SDK/repair smoke/clean Win11 复核/P8/verify/E2 CI；C 历史证据；**均与对应文档/日志一致（抽查）** |
| 未做/限制声明（§4） | 不写 F-04 全过/全关；不写 clean arm VM/物理/Secure Boot 实机/硬断电/磁盘满/Inno 内部通过；不写"所有 Linux/Windows/硬件通过"；RHEL 9 明确不支持；C+2 非 release-ready/未发布/未签名；**独立不代签、不宣告 Gate-L/1.0/发布** |

**本评审意见**：**确认 F-04 以"带限制关闭"（用户签核）生效**——记录与证据/限制逐项一致，未夸大；限制为**用户已知并接受**（physical/arm64/Inno 内部/硬断电/磁盘满/同 VM 无 checkpoint/RHEL 9 边界 + 审计 self-consistency）；**不是 F-04 全过，也不是本评审对"全部通过"的签核**。**IR-06 → `CLOSED_WITH_LIMITATIONS (user signoff)`**（不计入 `CLOSED_BY_REVIEW` 的独立全过关闭）。**F-03 保持 OPEN**（见 §2）。

---

## 2. F-03 / F-02 / H3 / 29 FI / P0（F-03 仍 OPEN）

- **F-03（IR-08 `FIXED_AWAITING_REVIEW`）：保持 OPEN**——F-04 带限制关闭不自动关闭 F-03；余项：**F-02 余项**（硬断电/磁盘满/clean Windows 升级回滚/arm64/Inno 完整）、**H3-overnight**（IR-24；计划今晚 22:00 C+2 worktree 8h；未启动）、**29 例 FI**（**0/29**；verify 出执行计划/可执行项；非可执行项交用户签核，不默认 waiver）、**P0**（IR-01/02/03；GAP-03/07/25 未关；GAP-25 整体/GL-11）、**IR-22/F-06** 限制（Inno 内部/rpm WSL/self-consistency）、IR-29/IR-30 文档对齐、independent/Lead 最终签核；**不写"F-03 全关"**。
- **F-02 余项**：断电/磁盘满/离线（物理）/clean Windows 升级回滚/arm64/Inno 完整；**29/29 FI executed=0**；RHEL 9 边界已文档化（用户接受）；**P0 不 waiver**。
- **H3-overnight（IR-24）**：今晚 22:00 C+2 worktree 8h（D109/恢复优先级）；**未启动/无结果**；EV p14 `missing=EV-H3-OVERNIGHT`；不伪造/不提前关闭。
- **29 FI（IR-03/P0）**：0/29；verify 恢复执行计划/可执行项；物理/不可执行项逐项交用户签核；**不默认 waiver**；IR-03 OPEN。
- **P0/GAP-25/GL-11**：readiness c2 `gate_l=NOT_PASSED`、`release_gate_ready=false`；open_p0 仍含 GAP-25/07/03（p16/main；c2 由 verify 记录）；B5-R21（volatile DCE）/R23（引用复制借用）/R24（alloc effect 清单）为 post-C+2 主线进展（测试 1771；不属 C+2）；**P0 未关**；**Gate-L NOT PASSED；1.0 未完成；无发布**。
- **D108/D109 口径（用户决策；非我判定）**：服务器线路删除（D108）；Xtensa Tier 3 规划（D109；不入 Gate-L/1.0 must、语言零改动）；Pure 安全双档/OQ-SEC；嵌入式 32 位优先；**1.0 仍不完整**（Gate-L/GL-11/GAP-25/P0 等）；本评审 IR-01/02/03 不因 D108/D109 改变；不重审 D108/D109 本身。

---

## 3. 新增/待定发现

| ID | 严重度 | 标题 | 说明/关闭条件 |
|---|---|---|---|
| **IR-29** | **P2** | D16 安装根额外文件 vs F-02 Inno smoke "用户文件保留" 口径不一致 | 事实：clean Win11 把 `my-notes.txt` 放安装根（prefix）→ `doctor` 1 error `D16 E-DOCTOR-MANIFEST`（未列 manifest 的额外文件）；`{app}` 外外部用户数据 → doctor 0/0；`807e1c08` 记录。**非构建缺陷**（D16 严格 manifest 完整性设计）；但 `docs/l7/release-fault-injection-smoke-inno.md` 仍写"`{app}` 下未知文件如 `my-notes.txt` 保留"作为 smoke 断言——与 D16 行为不一致。**本评审意见**：①不阻断 F-04 带限制关闭/F-03；②建议 verify/修复小补：smoke 的"保留用户文件"改用 prefix 外外部用户数据（或显式断言 D16 error 为预期）；文档写明"用户文件不应放安装根"；③关闭=smoke/docs 对齐或 Lead 书面接受观察项；**不写 D16 缺陷/不改 D16 设计（除非 Lead 另定）**。 |
| **IR-30** | **P2** | RHEL/Rocky 9 不支持/最低 glibc 2.39 的用户文档落点 | 边界：C/C+1/C+2 Linux full 在 Ubuntu 24.04（glibc 2.39）构建；`lanc` 需 GLIBC_2.39、bundled LLVM/libstdc++ 需 2.38/2.36；Rocky 9.9（glibc 2.34）不支持；Rocky 10.3（glibc 2.39+）33/0/1 支持；用户已接受并"文档化"。**已见落点**：`f04-closure-with-limitations`、`pause-and-f04-decisions`、HANDOFF、verify Rocky/RHEL 文档；**未在 release notes/§18.8/README 检出**（verify 建议写清最低 glibc）。**意见**：内部记录已可追溯（用户接受口径成立）；建议在 **release notes/§18.8/README** 增补"支持 RHEL/Rocky 10+（glibc ≥2.39）；RHEL/Rocky 9 不支持"；关闭=用户文档补充或 Lead 确认内部记录足够；非阻断。 |

**IR-28（gate flake）**：保持 OPEN（观察/triage）；E2 CI `51249876607` success、C+2 门 attempt2 1749/0/6、attempt1 单测 flake 单跑通过；无新复发证据；不隐去 attempt1；非阻断。
**IR-22/F-06**：保持 `FIXED_AWAITING_REVIEW`（C+2 Linux SBOM 已落位；余 Inno 内部/rpm WSL 非 clean/自审计 self-consistency；F-04 限制已含 Inno 内部；F-06 或接受限制）；不写"F-06 已实现"。
**IR-04**：EV p14（ok9/stale4/missing1/drift4；H3 missing）；readiness c2（EVIDENCE 4/PARTIAL 21/MISSING 1/ENV 4/BLOCKED 1/DEFECT 0）；tree-equiv 保持；C+2 EV/readiness 已回填；保持 `FIXED_AWAITING_REVIEW`（H3-overnight/F-04 限制/最终签核）。
**IR-12/16 残余**：main manifest/candidate_c 对齐 C+2（当前 main=34ce4f98/1771? 见 §4）、gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、ENV 分级、probe、RHEL9/glibc 文档；保持 PARTIAL/FIXED。
**IR-08**：`FIXED_AWAITING_REVIEW`（F-03 OPEN）。

---

## 4. IR 状态（P9；30 发现）

| ID | 严重度 | P8 | **P9** | 依据 |
|---|---|---|---|---|
| IR-01/02/03 | P0 | OPEN | **OPEN** | Gate-L NOT PASSED；GAP-03/07/25；GAP-25 整体；29/29 FI=0；D108/D109 不改 Gate-L；不 waiver |
| IR-04 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | EV p14 ok9/stale4/missing1(H3)/drift4；readiness c2 4/21/1/4/1/0；H3-overnight（IR-24）；F-04 限制；签核 |
| IR-05 | P1 | CLOSED | **CLOSED_BY_REVIEW** | C+1/C+2 绑定；401 限制接受；GAP-25 整体不关 |
| IR-06 | P1 | OPEN | **CLOSED_WITH_LIMITATIONS (user signoff)** | 用户 16:1x 签核 F-04 带限制关闭；记录与证据/限制逐项一致（物理/arm64/Inno 内部/硬断电/磁盘满/同 VM 无 checkpoint/RHEL9）；不写全过；非独立全过签核 |
| IR-07 | P1 | CLOSED | **CLOSED_BY_REVIEW** | F-01 保持 closed（元数据；C 历史无 SBOM/Inno 内部/self-consistency）；F-03/F-04 另计 |
| IR-08 | P1 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW（F-03 OPEN）** | C+2 修复/clean Win11/9 项/审计；F-03 仍 OPEN：F-02 余项、H3、29 FI、P0、IR-22/F-06、IR-29/30、签核；不写"F-03 全关" |
| IR-09 | P1 | PARTIAL | **PARTIAL** | P9 已做；L2；R-09/GAP-31 未签；L3 未定；F-03 未关；C+2 未 release-ready |
| IR-10 | P2 | PARTIAL | **PARTIAL** | C+2 release/CI 回填（E2 CI success）；API 403 限流（前轮）；GHA 原日志 401；R-06/H3 |
| IR-11 | P2 | PARTIAL | **PARTIAL** | R-06 CI（F2/F2b/E2 CI success）；R-03/BI、contract-all 重跑待 |
| IR-12 | P2 | PARTIAL | **PARTIAL** | main manifest commit=34ce4f98/tests 1771/round B5-R24/40/candidate_c=b1d569b8（notes 仍 F-01/F-03 OPEN 旧句）、待对齐 C+2；gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、candidate-c2-freeze 已落；RHEL9/glibc 文档（IR-30）；HANDOFF 264 行/65,776 字符/1 H1（单份）；HTML 307,605 未变 |
| IR-13/14/17 | P2 | CLOSED | **CLOSED_BY_REVIEW** | HTML 307,605/`c32f8156…` 未变；HANDOFF 264 行/1 H1 单份；GAP-33 |
| IR-15 | P1 | CLOSED | **CLOSED_BY_REVIEW** | 诊断修复；C+1/C+2 绑定；401 限制接受 |
| IR-16 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | 17 L277、RN L69、22 GAP-07、ENV 分级、probe、candidate-assets 旧节、RHEL9 文档（IR-30） |
| IR-18 | P2 | CLOSED | **CLOSED_BY_REVIEW** | D107 一致集 C+1/C+2；F-03/F-04 另计 |
| IR-19 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+2=E2 be292d70（源 F2b dee27428；base C+1 E；Lead 8a3d4a39 冻结）；B5 不入 |
| IR-20 | P1 | CLOSED | **CLOSED_BY_REVIEW** | 污染事件关闭；C/C+1/C+2 归档保留 |
| IR-21 | P2 | CLOSED | **CLOSED_BY_REVIEW** | F-05/release 51250121568/9 项/provenance；限制保留 |
| IR-22 | P2 | FIXED_AWAITING_REVIEW | **FIXED_AWAITING_REVIEW** | C+2 Linux SBOM 继续；余 Inno 内部/rpm WSL/self-consistency；F-04 限制已含 Inno 内部；F-06 或接受限制 |
| IR-23 | P2 | CLOSED | **CLOSED_BY_REVIEW** | C+2 不含 B5；B5-R23/R24 为 post-C+2 主线；后续 B5 需 C+3 |
| IR-24 | P2 | OPEN | **OPEN** | H3-overnight 今晚 22:00 C+2 worktree 8h 计划；未启动/无结果；EV p14 missing；不伪造 |
| IR-25 | P2 | CLOSED | **CLOSED_BY_REVIEW** | verify md 更正 |
| IR-26 | P1 | CLOSED | **CLOSED_BY_REVIEW** | C+2 修复+clean Win11 PASS；C/C+1 缺陷证据保留 |
| IR-27 | P2 | CLOSED | **CLOSED_BY_REVIEW** | clean-SDK/requiredLibs 守卫；CI 接入为后续建议 |
| IR-28 | P2 | OPEN | **OPEN** | gate attempt1 flake 观察/triage；attempt2/CI 无复发 |
| **IR-29** | **P2（新）** | — | **OPEN** | D16 E-DOCTOR-MANIFEST vs F-02 Inno smoke `{app}` 用户文件保留口径；非构建缺陷；docs/smoke 对齐或接受；不阻断 F-04/F-03 |
| **IR-30** | **P2（新）** | — | **OPEN** | RHEL/Rocky 9 不支持/最低 glibc 2.39 用户文档（release notes/§18.8/README 未检出；closure/HANDOFF/verify 已有）；建议补充；非阻断 |

**计数**：`CLOSED_BY_REVIEW` **14**（P1 5：IR-05/07/15/20/26；P2 9：IR-13/14/17/18/19/21/23/25/27）；`CLOSED_WITH_LIMITATIONS (user signoff)` **1**（IR-06 F-04）；**P0 0 关闭**；`FIXED_AWAITING_REVIEW` 4（IR-04、IR-08、IR-16、IR-22）；`PARTIAL` 4（IR-09/10/11/12）；`OPEN` **7**（IR-01/02/03 P0；IR-24、IR-28、IR-29、IR-30 P2）；共 **30 发现**；**F-03/F-02/H3/29 FI/P0 OPEN；F-01 closed；Gate-L NOT PASSED / 1.0 未完成 / NOT READY TO RELEASE / 无发布；P0 不 waiver；L2**。

---

## 5. 需 Lead/用户决策/后续

1. **F-04 关闭落库**：本评审确认带限制关闭记录；Lead 可据本报告将 F-04 关闭（带限制）记录定稿（IR-06 `CLOSED_WITH_LIMITATIONS (user signoff)`）；**F-03 保持 OPEN**。
2. **F-03 关闭路径**：F-02 余项 + H3-overnight（IR-24）+ 29 FI（IR-03/P0）+ P0/GAP-25/GL-11 + IR-22/F-06 + IR-29/IR-30 + 独立/Lead 签核；不写"F-03 全关"。
3. **IR-29**：verify/修复对齐 F-02 smoke 与 D16（prefix 外用户数据或显式预期 D16 error + 文档）；或接受观察项。
4. **IR-30**：release notes/§18.8/README 增补 RHEL/Rocky 10+ 支持、9 不支持、glibc ≥2.39；或确认内部记录足够。
5. **今晚 22:00 H3 8h overnight**（C+2 worktree；IR-24）；**29 FI 执行计划**（0/29；不可执行项逐项用户签核；不默认 waiver）。
6. **主线 B5-R25+**（B5-R23 16ee179d/B5-R24 c5f02341 已收；主线会话恢复）；P0/GAP-25/GL-11；B5 不入 C+2（IR-23）。
7. **IR-12/16 清洗**：main manifest/candidate_c 对齐 C+2、gate_l/open_p1、22 GAP-07/GAP-31、17 L277、RN L69、candidate-assets 旧节、ENV、probe；HANDOFF 单份；HTML 不变。
8. **IR-28** flake 观察/triage；**IR-22** 限制/F-06；**L2/L3、R-09/GAP-31**；**D108/D109 口径**（用户决策；1.0 范围变化；Gate-L 不变；不重审）；**1.0 其余**（NPU 32a/32b、嵌入式、Pure 安全等；真机 ENV_BLOCKED）。

---

## 6. 在途/限制/诚实声明

- **本轮只读**：未改被审对象/`f04-closure`/F-02/C+2/归档；未跑 cargo/check/QEMU/VM/构建/安装器；只写 `docs/l9.5/independent-review-*`；无 token；前轮匿名 API 曾 403（本轮引用已回填的 verify/release 证据：E2 CI success、release jobs、C+2 clean VM、Rocky 10/9、EV p14、readiness c2）。
- **F-04 带限制关闭**非独立全过签核；限制逐项由用户接受（physical/real/air-gap、arm64 clean VM、Inno 内部、硬断电/磁盘满、同 VM 无 checkpoint、RHEL/Rocky 9 不支持、C 历史无 SBOM/self-consistency）；不写"F-04 全过/全关"。
- **F-03 未关**；F-02 余项/29 FI（0/29）/H3（未启动）/P0 未关；H3 22:00 计划未执行；29 FI 计划未执行；C+2 非 release-ready/未发布；B5 不入 C+2；C/C+1 归档保留；D108/D109 为用户决策（不重审）。
- **结论**：**F-04 带限制关闭（用户签核；本评审确认记录/证据/限制一致；非全过）；F-03 保持 OPEN；F-01 保持 closed；IR-26/27/25 closed；IR-29/IR-30 新增；IR-24/IR-28/IR-01-03（P0）OPEN；F-02 余项/29 FI/H3/P0 未完成；C+2 冻结 E2 非 release-ready/未发布；Gate-L NOT PASSED；1.0 NOT COMPLETE；NOT READY TO RELEASE；无发布；P0 不 waiver；L2。**
