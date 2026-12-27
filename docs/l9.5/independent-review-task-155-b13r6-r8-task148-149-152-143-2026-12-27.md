# 独立评审 task-155：B13 R6–R8（A66/A67/记录对齐）+ task-148/149（DAP/A59 无 probe）+ task-152 GL-04c v2 规格 + task-143 Fedora 43/EFI 可行性（只读；2026-12-27 22:3x–23:0x）

> 角色：独立评审 AI `independent-review`（task-155；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 v57；无付费（$0）**；不抢 B13 门；未跑全量门/未触发 CI。
> **快照**：HEAD `f9edcd69`（D395）；**B13 8/40（本审计范围；R6 `aea72f2a` A66；R7 `aec40a15` 记录对齐；R8 `ff669477` A67）**；**交付时 B13 已到 9/40（R9 在范围外/未审；不写 R9+ 结果）**；B10 28/40、B11 6/40、B12 1/40 停（非 B9；B9 clean 36/40 不变）；**GL-07 CLOSED（D385/D386；F1；1/3；GL-05/06 0/2）**；**Gate-L NOT_PASSED；1.0 未完成；外部审计待**；**GL-04c 🟡 未完成（M1 spec v2；task-147 未开始）**；IR-83 OPEN。
> **结论（各问）**：
> 1. **B13 R6–R8 一致、无过度声明；A66/A67 独立复测通过**：R6 **A66** 元组元素 Never→期望类型（miscompile **30/30**；tests **1937**；矩阵 **127/FIXED 25**；R-12 `D3A04DE817B44695`）；R8 **A67** match 对象 Never→Unreachable（miscompile **31/31**；tests **1938**；矩阵 **128/FIXED 26**；R-12 `BF288E0FCC3D5108`；保守只允 `_` 通配/无字面量臂，K4/K5 拒）；R7 记录对齐（docs-only；evidence commit `fa01b611`；CI 回填；A61–A65/D391；DAP 说明）。**我重建 R8 独立重跑**：A66 N7/N11/T1–T3 emit-ir `unreachable` 无 void、R4=2；A67 N5/K1–K3 同；K4/K5 → E-TYPE-MISMATCH — 全吻合。**CI**（实查）：R5 `52120626222` **success**、R6 `52121875270` **success**；R7 docs skip；**R8 `52123196081` in_progress**（未绿；无 clean；R9+ 不写）。
> 2. **task-148/149（DAP/A59）**：**DAP**：`241cd7dd` run `52107148295` att1 Windows 3 DAP tests failed（dap.rs 12237/12463/12659；固定 2.4s sleep 后 `proc_cpu(...).expect`；104 passed/3 failed），**公开免费重跑 failed job 一次 → att2 success**；**历史 flaky 候选、根因未完全证实**；att1 保留、不称 clean、非 P0/IR、非主线性；task-153 加固待。**审计**：归因仅“候选”，未多次复测/未证根因；D395“DAP 历史 flaky”应保持“候选/非 P0/不阻塞 B13”口径，不得写成“已确认/已修复”（O3）。**task-149**：R6 累计二进制 **42/42**（A60–A66；R-12 11/11）；14 产品轮 CI success（快照；R5/R6 当时 in_progress）、矩阵 127/tests 1937；**A59 无专用 probe**（仅文档+CI+累计状态；未隔离重跑）→ **verify 覆盖缺口（O1）**：A59 仍“不称已验证”；建议补 A59 专用 probe/verify 复跑（task-145 独立曾在 R28 用 b10r24/A17mut+b10r26 复测无 store/load void，可作辅助证据，非 formal verify）；**A67 未纳入 task-149（R8）→ verify pending（O2）**；R7/R8 未纳入。
> 3. **task-152 v2 `eefb0cbb` 对 D390/D392/O1–O10**：**O1–O4/O7/O8/O10 已在 v2 规格层闭环；O5/O6/O9 为规格化条件/记录（spikes 未执行；contention 留 M2；记录 task-151 未全完）；无实现、task-147 未开始、GL-04c 未关闭**。核对：O1 `once_is_done`/`spin_try_lock` 已删（仅“已删/M2/负例”语境）；O2 SL-6 强制；O3 guard 内无任何调用（无纯 helper 例外；helper 仅 init 调用图可）；O4 Shared R16 白名单+负例（`&i64`/`&'static`/`fn()`/带引用元组等）；O7 M1 exit criteria + 基线；O8 已实补 **b11r4 README + b11-r4 report**（`Box<i64>` E-DROP-COPY/Copy 已见）；O10 文本一致。**残余（O5/O6）**：v2 基线是 **B13 R5（1936/126/FIXED 24/miscompile 29/R-12 `14819…`）**，现为 **R8（1938/128/FIXED 26/miscompile 31/31/R-12 `BF28…`）** → task-147 启动时按当时实际基线更新；O6 3 spikes S1–S3 未执行（前置）；v2“O1–O10 已全部落实”仅指规格回写，不得读成 O5/O6/O9 已执行/已闭环。
> 4. **task-143 Fedora 43 / EFI 可行性**：**无过度声明、缺口已列明**。Fedora 43 clean VM **62 PASS/0 FAIL/3 NOTE**（JSON `clean=False/signoff=False`）；tar 19、原生 rpm **15/15**（无 `--nodeps`；C4 rpm ENV 不复现）、D180 19/19、资产/残留 5/5。**缺口**：deb 已建未在 clean VM 装（Debian 镜像为占位）；**严格 air-gap 未达成**（vvfat 516MB < 621MB；phase1 HTTP staging→phase2 `-nic none`）；仅 Fedora 43（Rocky 9/10 未跑）；TCG/非物理/非 Windows clean VM；GAP-35 OPEN。**EFI**：**仅可行性/方案（S0–S4）**；现有 app 级 `tier2_uefi_boots_in_ovmf` 已证 Man `.efi` 被 OVMF 加载执行；**kernel EFI stub/内核 UEFI 启动未实现**（task-122 未做；物理 UEFI ENV/USER）；不称 UEFI 完成/GL-11d/ Gate-L。**GL-09/10/11d 矩阵**：PARTIAL/GAP/ENV；未过；无 clean/Gate-L/1.0。
> - **过度声明扫描**：R6/R7/R8、task-148/149、task-152 v2、task-143 Fedora/EFI/矩阵：**0 正向过度声明**（“安全/已验证/clean/关闭/EFI 完成/根因已确认/已修复”均否定/待 verify/条件语境；v2 “GL-04c 关闭”为条件说明）；“clean VM”= 全新 Fedora 43 客机，非 clean 判定；`clean=False` 已记。

## 1. B13 R6–R8 核对（提交/计数/矩阵/CI/独立复测）

| 项 | R6 | R7 | R8 |
|---|---|---|---|
| 提交 | `aea72f2a` | `aec40a15`（docs-only） | `ff669477` |
| 主题 | **A66** 元组元素 Never→期望类型（`let (i64,bool)=(1i64,dive())`/return/实参/双 Never；1 文件 `l-hir/check.rs`） | 记录对齐（task-151 部分）：evidence→`fa01b611`；CI 回填；A61–A65/D391；DAP 说明 | **A67** match 对象 Never→Unreachable（`_` 通配；2 文件 l-hir/l-mir；K4/K5 字面量臂保守拒） |
| 计数 | miscompile **30/30**；tests **1937**；矩阵 **127/FIXED 25**；R-12 `D3A04DE817B44695`；borrow 179 | tests 1937、矩阵 127 不变；evidence commit `fa01b611`/22:21:16、totals 1937；R-12 沿用 | miscompile **31/31**；tests **1938**；矩阵 **128/FIXED 26**；R-12 `BF288E0FCC3D5108`；borrow 179 |
| CI | run `52121875270` **success**（实查） | docs-only `[skip ci]` | run `52123196081` **in_progress**（未绿） |
| 报告边界 | GAP-03 FP 收窄；非新 IR/P0；不写成安全/clean；待 verify | 不写成 clean；task-151 未全完；无代码改动 | GAP-03 FP 收窄；非新 IR/P0；不写成安全/clean；待 verify |

- **独立复测（temp worktree `%TEMP%\ir-p34-t155-b13r8` @`ff669477`；未改仓库/未抢门）**：
  - A66 `b13r5`：N7/N11/T1/T2/T3 `--check` allow、`--emit-ir` rc0、**含 `unreachable`**、无 `load/store/insertvalue void`；R4 run=**2** — 与报告一致。
  - A67 `b13r6`：N5/K1/K2/K3 allow、emit-ir `unreachable`、无 void；K4/K5 拒 **E-TYPE-MISMATCH**（字面量模式）— 与报告一致。
  - 未复测：K4/K5 的 Rust 对照（Rust 允，Man 保守拒；报告已注）；A66 未测其他聚合/嵌套元组边界；verify 可补。
- **A66/A67 裁定**：A66=D394（GAP-03；非新 IR/P0；verify pending）；A67=D395（GAP-03；非新 IR/P0；verify pending）；A59=D382；A60=D387；A61–A65=D391 → **A59–A67 记录链齐全**；IR-83 OPEN；非 B9；不称安全；无 clean。
- **R7 记录对齐**：evidence commit=HEAD `fa01b611`、totals 1937、CI 回填 B13-R4 4/4、R5/R6 in_progress——与其快照相符；**残余（O4）**：现 evidence 为 `91022da7`/22:30:20/totals 1938（R8），仍非 R8 `ff669477`；R5/R6 已 success（快照后）；R8 in_progress；A61–A65 注“verify 待 task-149”现已 verify；task-151 未全完（R7 自述）；需继续对齐。
- **R9+**：未写/未审（工作树 WIP）；本报告不含 R9+ 结果。

## 2. task-148 / task-149（DAP / A59 无 probe / 批次 verify）

- **task-148 `537e62f0`（D395 验收）**：
  - `241cd7dd` run `52107148295` att1 Windows `test (windows-latest)` **failure**：3 个 `dap_disconnect_keep_debuggee_{from_breakpoint_in_callee,after_pause_during_step_out,after_pause_during_next}_runs_free`（`dap.rs:12659/12463/12237`）；均固定 **2.4s sleep** 后 `proc_cpu("dkNNN.exe").expect(...)` 失败；**104 passed/3 failed**/62.55s；其余 3 job success。
  - **att2**：公开免费重跑 failed job 一次（HTTP 201；$0）→ **success**（Windows job `161168591337` 13m46s；其他 3 job success）；**原 att1 failure 保留**，不称 clean；非主线 docs 提交，不改 B13/B9 clean。
  - **判定**：**历史 flaky 候选（时序/CPU 采样敏感）；根因未完全证实**；建议轮询/超时+错误细节（task-153 待；只 test 代码）；非 P0/非 IR、不阻塞 B13。
  - **审计（O3）**：D395“DAP 历史 flaky”是工作分类，不是根因证明；文档应保持“候选/未证实”；**仅 1 次 att2 复跑，未做多次稳定性复测**；task-153 加固未做；不写“flaky 已确认/已修复/根因已定位”；att1 保留；不称 clean。
- **task-149 `91022da7`（D395 验收）**：
  - 范围：A59–A66 / B10 R25–R28、B11 R1–R6、B12 R1、B13 R1–R7；**R6 累计二进制 `d3a04de817b44695` 42/42 代表探针**（A65 5/5、A66 6/6、A60 3/3、A61 4/4、A62 6/6、A63 9/9、A64 6/6）；R-12 11/11；**14 产品轮 CI success**（快照；B13 R5/R6 当时 in_progress）；矩阵 127/tests 1937/borrow 179；分类与 D391/D394 一致；无全量门→不称 clean。
  - **A59 无专用 probe（O1）**：A59（never-call `store void`；B10-R25）**仅文档+CI `52108271014`+R6 累计状态**核；未隔离重跑；D395 如实记、不称已验证。**verify 覆盖缺口**：建议补 A59 专用 probe（如 b10r25/A59 形状）或正式隔离复跑；我 task-145 独立在 R28 用 `b10r24/A17mut`+`b10r26` 复跑 emit-ir 无 store/load void（辅助证据，非 formal verify）。
  - **其他残余**：探针用 R6 累计二进制，未逐轮重建 pre-fix；R7/R8 未纳入（**A67/R8 verify pending —— O2**）；A59 之外 A60–A66 代表探针验证通过但未本地重跑 miscompile/borrow（CI 记录）；R5/R6 CI 快照后已 success（见 §1）。
  - **A59–A66 分类**：A59=GAP-25/GL-11j P1 codegen；A60/A61/A65/A66=GAP-03；A62–A64=GL-04a FP 收窄；全 FIXED、非新 IR/P0；不称安全；与 D391/D394 一致。

## 3. task-152 v2 `eefb0cbb` × D390/D392/O1–O10

| 项 | v2 现状 | 判定 |
|---|---|---|
| O1 once_is_done/spin_try_lock | 已从 M1 API/测试/OC-4 删除；仅“已删→M2/负例”提及 | **闭环（规格）** |
| O2 SL-6 强制 | 强制静态同上下文重入禁令；无运行期放行/owner 检测；unsafe/间接仍可能死锁 | **闭环** |
| O3 guard 调用 | guard 内禁任何直接/间接调用、分配、嵌套、CS；无 pure helper 例外（helper 仅 init 调用图可） | **闭环** |
| O4 纯数据 | §4.1 `T: Send+Copy ∧ Shared R16 白名单`；负例含 `&T`/`&'static`/`fn()`/带引用元组/裸指针/String/Vec/Atomic/Token/Box/Cell/Shared | **闭环** |
| O5 非竞争验收 | §9 明确 M1 仅 API/RAII/效果/IR/非竞争；不能验互斥/HB/多核；contention→M2；M1 完成≠锁正确性/安全/GL-04c | **规格闭环（验收口径）** |
| O6 3 spikes | §6 S1 直接函数项 vs fn 指针；S2 static const eval/隐藏布局；S3 LLVM CAS 序/payload 非投机读/不优化原子；前置、失败停报 Lead；**未执行** | **规格闭环；执行未开始** |
| O7 exit/基线 | §9 8 条 M1 exit；基线 **B13 R5：1936/126/FIXED 24/miscompile 29/R-12 `14819…`** | **闭环（基线需更新，O5）** |
| O8 R7 文档 | 已补 **b11r4 README + b11-r4 report**（已实查含 `E-DROP-COPY`/Copy/`Box<i64>`）；§11 记录 | **闭环** |
| O9 记录 | v2 仅记 R4 success/R5 in_progress/R3 skip（快照）；task-151 未全完 | **记录态（非闭环事项）** |
| O10 文本 | 无旧开放问/旧 1935/125/无纯 helper 例外；D390 取代开放问 | **闭环** |

- **与 D390/D392**：Q1–Q9/D392 决定均落表；task-147 blocked_by 152（已解阻，按 Q8 排在 B13 当前序列后）；不抢 B13；多 crate/23·03·18 经 Lead 批准；verify/independent/门/CI；不自动关闭 GL-04c；**无过度声明**。
- **残余**：①**基线** v2=B13 R5，现 R8（tests 1938/矩阵 128/FIXED 26/miscompile 31/31/R-12 `BF28…`）；task-147 启动时按当时实际基线/manifest/evidence 更新（v2 已写“以实际基线为准”）；②O6 spikes 未执行、task-147 未开始、contention harness→M2；③v2 “O1–O10 已全部落实”仅规格层，勿读成 O5/O6/O9 已执行/已闭环；④evidence/R8 record（O4）；⑤R7 文档已补，无“已验证/安全”声明；⑥GL-04c 未关闭；M1 完成≠GL-04c 关闭。

## 4. task-143 Fedora 43 / EFI 可行性

- **Fedora 43 clean VM（QEMU TCG；fresh overlay；phase1 HTTP staging→phase2 `-nic none`）**：**62 PASS/0 FAIL/3 NOTE**（JSON `clean=False/signoff=False`）；A 资产 5/5；B tar 19；C **原生 rpm 15/15**（无 `--nodeps`；C4 rpm ENV 不再复现）；D D180 19/19；E 残留 5/5。**NOTE 3**：B12 `--run` ENV（Fedora cloud 缺 host crt/gcc）；deb 未 clean-VM 装；air-gap 未达。
- **缺口（已列明）**：**deb** 已构建（`ab9a7eb3…`）但**未在 clean VM 安装**（Debian 12 镜像 28KB 占位）；**严格 air-gap 未达成**（vvfat FAT16 516MB < 621MB 资产；回退宿主 HTTP staging + phase2 离线）；**仅 Fedora 43**（Rocky 9/10 未跑；Ubuntu 已有 task-120）；**TCG/非物理/非 Windows clean VM**；**GAP-35 OPEN**；非 release。
- **EFI stub+OVMF 可行性**：**只读可行性/方案（S0 骨架→S1 装 kernel+ExitBootServices→S2 串口/0xE9+JSON→S3 文档/回归→S4）**；已核 **app 级 UEFI 真启动**存在（`tier2_uefi_boots_in_ovmf`、`tier2_uefi_pe_link`）；**kernel EFI stub/内核 UEFI 启动未实现**（task-122 未做）；风险=0x200000 分配/恒等映射/ExitBootServices/MS ABI；物理 UEFI ENV/USER；**不称 UEFI 完成/GL-11d/ Gate-L**。
- **GL-09/10/11d 矩阵**：GL-09 PARTIAL/GAP；GL-10 PARTIAL（Ubuntu+Fedora clean VM/回滚改善；deb/air-gap/Windows/arm64 缺）；GL-11d PARTIAL/ENV/BLOCKED；**Gate-L NOT_PASSED；1.0 未完成**。
- **过度声明**：**0 正向**；“Fedora 43 clean VM”=全新 Fedora 43 客机（不是 clean 判定；JSON/报告明示不称 clean）；EFI 仅“可行，分阶段”，明示未实现；缺口如实；D394 验收。

## 5. 风险/缺口（O1–O8；均非 FN/P0；不改变安全/关闭结论）

- **O1（中；verify 覆盖）**：**A59 无专用 probe**；task-149 未隔离重跑；仅文档+CI+累计状态；D395 如实记、不称已验证；建议补 A59 专用 probe/隔离 verify（task-154 或后续）；task-145 独立辅助证据非 formal verify。
- **O2（中；verify 待）**：**A67（R8）未纳入 task-149**（task-149 止于 R6/A66）；R8 CI `52123196081` in_progress；A67 verify pending；R8 CI/R9+ 不写；补 verify 时含 A67 K1–K5 + A66 回归。
- **O3（中；DAP 归因）**：att1 fail→att2 success（单次免费重跑）；**历史 flaky 候选、根因未证实**；未多次复测；task-153 加固未做；D395“历史 flaky”应保留“候选/非 P0/不阻塞”限定；不写“已确认/已修复”；att1 保留；不称 clean。
- **O4（低；记录）**：R7 记录对齐为 partial（自述）；现 evidence `91022da7`/totals 1938 非 R8；R5/R6 CI 已 success、R8 in_progress；A61–A65 注“verify 待 task-149”已过时；task-151 未全完。
- **O5（低；v2 基线）**：v2 基线 B13 R5（1936/126/FIXED 24/miscompile 29/R-12 `14819…`）；现 R8（1938/128/FIXED 26/31/31/`BF28…`）；task-147 启动按实际基线更新。
- **O6（低；v2“全部落实”）**：O1–O4/O7/O8/O10 闭环；O5/O6/O9 是规格/前置/记录，未执行；spikes 未跑、task-147 未开始、contention→M2；勿读成已闭环执行；v2 未跑 spike/未写代码、GL-04c 未关闭。
- **O7（低；task-143）**：strict air-gap 未达成、deb 未 clean-VM 装、Rocky 9/10 未跑、仅 TCG/Fedora、GAP-35；EFI 仅可行性/kernel stub 未实现；无 clean/Gate-L/UEFI；task-143 第一批接受（D394），task-154 续（Rocky/deb/air-gap）。
- **O8（低；文本）**：R7/R8 报告日期用“24:3x/22:3x”混合；R6/R8 时间标注；不影响结论。
- **过度声明**：0 正向；无“安全/已验证/clean/关闭/EFI 完成/根因已证”声明；不新开 IR/P0；IR-83 OPEN；非 B9；不发布/P0 不 waiver/L2；不预判 v57。

## 6. 状态/限制

- **当前**：本审计范围 **B13 8/40**（R6 A66、R7 记录、R8 A67）；**交付时 B13 9/40（R9 范围外/未审；不写 R9+ 结果）**；B10 28/B11 6/B12 1 停；GL-07 CLOSED 1/3；GL-05/06 0/2；GL-04c 未关闭（M1 v2；task-147 未开始）；Gate-L NOT_PASSED；1.0 未完成；B9 clean 36/40 不变；IR-83 OPEN；无付费（$0；本地临时 worktree/探针+API 只读；未触发 CI/VM/全量门/锁）；不代签/不关闭/不发布/L2；不预判 v57。
- **本报告证据**：B13-R6/R7/R8 报告；task-148/149 报告；task-152 v2 规格；task-143 Fedora/EFI/矩阵报告与 JSON；D392–D395；独立 R8 构建复测（§1）；CI API（R5/R6 success；R8 in_progress）；b11r4 README/report 已补 R7 文档；matrix 128/A66/A67/evidence 1942/1938。
- **限制**：非 formal verify；R9+ 未写；task-147 未开始；A67/A59 verify 待；DAP 根因未证；外部审计待；R7 记录/task-151 未全完。
