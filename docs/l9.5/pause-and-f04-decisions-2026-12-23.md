# 暂停与 F-04/支持边界决策记录（用户 2026-12-23 14:03–14:05）

> **用户 14:05：所有 AI 本轮结束后先暂停。** 本记录只固定决策/状态，不新建任务；恢复由用户指示。

## 1. 用户决策（2026-12-23 14:03–14:04）

1. **F-04 关闭口径：带限制关闭（用户签核）**。限制项：物理/真机 ENV_BLOCKED、arm64 clean VM 未跑（GHA arm test 仅有）、Inno 内部未读、硬断电/磁盘满（F-02 余项）、clean Win11 同一 VM/无 checkpoint；**另加 RHEL/Rocky 9 支持边界（见 2）**。**不写 F-04“全过”**；实际关闭记录待 Rocky 10 结果 + 最终证据 + independent 最终复核后落库；**F-03 仍受 F-02 余项/H3-overnight/IR-22/29 FI（0/29）/P0 等约束**。
2. **RHEL/Rocky 支持边界（用户接受并文档化）**：**RHEL/Rocky 10+（glibc ≥ 2.39）支持；RHEL/Rocky 9（glibc 2.34）不支持**。真实发现：C/C+1/C+2 Linux full 构建于 Ubuntu 24.04（glibc 2.39）；`lanc` 需 `GLIBC_2.39`；bundled `llvm-as`/`clang`/`ld.lld` 需 `GLIBC_2.38`/`GLIBC_2.36`（bundled libstdc++）/`GLIBCXX_3.4.30`；Rocky 9 clean VM 可装、可运行 lanc 版本/`new hello`，但 LLVM/doctor/hello build 不可用；Rocky 9 首测 rpm 失败为 overlay rpmdb 污染（非包缺陷），清理后可装。**不为此开 C+3/旧 glibc 构建**（用户未选）。
3. **下一步优先（用户多选）**：P0/GAP-25/GL-11（主线优先）、29 例故障注入（0/29）、H3 8h overnight（IR-24）、F-02 余项（断电/磁盘满/clean Windows/arm64/Inno）。**因 14:05 暂停，均未启动/未排程。**

## 2. 当前状态（暂停时）

- **C+2 冻结**：E2=`be292d70`（源 F2b=`dee27428`；base C+1 E=`6881e9a3`）；载体归档 `Man大文件\candidate-c2-be292d70`；C/C+1 保留；B5 不入 C+2；**C+2 非 release-ready/未发布**。
- C+2：release `51250121568` success/9 项/Strict/audit/WSL rpm 23/clean-SDK/repair smoke/clean Win11/P8 `dcc6f47f`/verify `33c65cbb`；**C+2 clean Linux VM 59/0/2**（verify `24cfcc93`；run1 48/11 为脚本 bug 已如实留证）；clean Win11 持久重启/真实包升级回滚（fix-482 E↔C+2 E2；同版本 0.1.0；Lead `807e1c08`）；E2 CI `51249876607` success、release jobs/run 已回填。
- **RHEL/Rocky**：Rocky 9.9（glibc 2.34）真实不兼容（见 1.2；`verify-f04-rocky9-clean-vm-raw/diag`）；**Rocky 10.3（glibc 2.39+）clean VM 正在 verify 当前轮**（用户暂停；完成当前轮后提交/暂停）；Rocky 10 通过则 RHEL 10 等效可运行；RHEL 9 不支持。
- **F-04/F-03/F-02/H3（IR-24）/29 FI（0/29）/P0（IR-01/02/03）仍 OPEN**；F-01 保持 CLOSED_BY_REVIEW（元数据）；IR-26/27/25 closed；IR-28 open；IR-29（D16/F-02 smoke 口径）待 independent 最终复核；IR-22/04/08/16 FIXED_AWAITING；IR-12/16 残余。
- **主线**：B5-R23 `16ee179d`（GAP-03 引用复制/`&mut` 复制修复；测试 1770；门 1770/0/6/146/1240.1s + QEMU 8/8）；B5-R24 WIP（`crates/l-mir/src/verify.rs` 等，未提交）；B5 不入 C/C+1/C+2。
- **Gate-L NOT PASSED；1.0 未完成；无发布；P0 不 waiver；L2；VM≠真机**。

## 3. 暂停口径/恢复后顺序

- **暂停**：verify 只收尾当前 Rocky 10 轮（写/提交证据后暂停，不启动 29 FI/H3/关闭/新任务）；mainline 完成当前 B5-R24 轮后暂停；independent/repair 暂停；docs 暂停；Lead 记录后暂停。**不启动 H3 8h、29 FI、F-04/F-03 最终关闭、F-02 新任务；不部署 H3 定时任务。**
- **恢复后优先**：
  1. Rocky 10 结果 + RHEL/Rocky 边界证据落库；**F-04 带限制关闭记录**（用户已签核；列明全部限制；不写全过）→ independent 最终 F-04/F-03 复核（含 IR-29/D16、F-02 余项、29 FI、P0、H3）；F-03 仍需 F-02/H3/29 FI/P0 等。
  2. **H3 8h overnight**（IR-24）——用户已选；需安排空闲/夜间时段（C+2 worktree 或指定树；8h；记录 JSON/环境；不冒充多晚）。
  3. **29 例 FI（0/29）**——verify/主线准备执行计划，区分可执行/ENV_BLOCKED/需演练；F-02 断电/磁盘满配合。
  4. **P0/GAP-25/GL-11（主线优先）**：主线 B5-R24+；P0 IR-01/02/03；GAP-25/H3；29 FI；Gate-L 仍远。
  5. F-02 余项/IR-29/D16 文档/测试对齐；arm64/physical 限制；F-04 关闭记录；C+2 冻结保持、非 release-ready/无发布。

## 4. Rocky 10/9 收尾（verify `c67acac3`；本轮结束，已暂停）

- **Rocky 10.3（RHEL 10 等效；glibc 2.39+；clean fresh overlay；QEMU TCG；离线；C+2 资产 E2）→ 33 PASS / 0 FAIL / 1 NOTE**：rpm 原生 `rpm -ivh` exit0、30 路径、`%{LICENSE}`=MITNC、`rpm -q/-V`、`/usr/bin/lanc --version`=E2+LLVM 23.1.7、doctor 0/0、manifest E2、SBOM 两路径一致 MITNC、LICENSE MITNC、`rpm -e` 零残留、用户文件保留；tar install/version/LLVM/doctor/SBOM/new hello/uninstall 零残留；NOTE：lanc run hello TCG 环境。→ **RHEL/Rocky 10+ 支持**（用户已接受边界）。
- **Rocky 9.9（RHEL 9 等效；glibc 2.34）→ 不支持（真实兼容性边界，双证）**：lanc weak GLIBC_2.39 not found；bundled LLVM/libstdc++ 需 GLIBC_2.38/2.36；doctor 1 error；可装/new/卸载但 LLVM 不可用；rpm 首测失败为 overlay rpmdb 污染（非包缺陷）。→ **RHEL/Rocky 9 不支持并文档化**；不为此开 C+3（用户未选）。
- 证据：`verify-f04-rocky-rhel-clean-vm-2026-12-23.{md,json}` + raw/diag/images（`c67acac3`）；镜像 9.9 `4f88f420…`/10.3 `68eae06d…` 官方 CHECKSUM 匹配；P5 §22/事实索引 §5.21 `rhel_rocky`。
- **F-04 关门口径（用户已签核“带限制关闭”）**：限制=arm64 clean VM 未跑、物理/真机、物理 air-gap、Inno 内部未直接读、硬断电/磁盘满（F-02）、clean Win11 同一 VM/无 checkpoint、**RHEL/Rocky 9 不支持（文档化）**；**实际 F-04 关闭记录待恢复后落库 + independent 最终复核**；不写 F-04“全过”；**F-03 仍 OPEN**（F-02/H3/29 FI/P0 等）。
- **verify 已暂停**（本轮结束；自有 QEMU/overlay 已清；无待提交；HEAD/远端 `c67acac3`；锁 absent）；**全部 AI 本轮结束并暂停**；Lead 记录后暂停。恢复后：F-04 带限制关闭记录 → independent F-04/F-03 最终复核（含 IR-29/D16）→ H3 8h overnight → 29 FI → P0/GAP-25/GL-11（主线 B5-R24+）→ F-02 余项。
