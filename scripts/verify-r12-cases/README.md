# verify-r12-cases — R-12 / IR-42 FP+FN 回归用例（verify 只读复现；2026-12-24）

> 来源：独立评审 P20（`a78dbcee`）§1.3 与 `%TEMP%\ir_r12\`（P20 临时复现文件；P20 未入库）；verify 原样复制 11 个 `.man` 用于**可重复的 R21 修复复验**（仅 `--check` 只读执行；不构建、不跑 cargo/门/CI）。**不是新增语义/规范**；如与主线回归测试重叠，以主线 R21 提交的正式回归测试为准。

## 预期语义（正确行为）
- **Allow**：`exit=0`（允许；可带 W-UNUSED 警告）。
- **Reject**：非零 + `E-BORROW-CONFLICT`（拒绝；不得接受/不得 panic 101）。

| 用例 | 语义 | 预期 | R20（P20 实测） | R21 WIP 快照（12:26:41 二进制） |
|---|---|---|---|---|
| `K_priorq_r18_q3_olda3.man` | prior Vec 元素借用 + R18 字段到字段 Vec，写**旧 a3** | Allow | **Reject（FP 误报）** | Allow（正确） |
| `B_priorr16q_then_r18.man` | prior R16 `v=w`+q + R18 写旧 a3 | Allow | **Reject（FP）** | Allow（正确） |
| `P2_priorq_neg.man` | prior q + R18 负例，写**新 b3**（q3 活跃） | Reject | **Allow（unsound FN）** | Reject（正确） |
| `P4_prior_r16_neg.man` | prior R16 `v=w`+q + R18 负例 | Reject | **Allow（FN）** | Reject（正确） |
| `P7_priorq_b3_before_q3.man` | b3 写于 q3 前 | Reject | **Allow（FN）** | Reject（正确） |
| `P11_priorq_neg_print.man` | P2 + print(q3 使用) | Reject | **Allow（FN）** | Reject（正确） |
| `P6_r18_alone_neg.man` | R18 单独负例（对照） | Reject | Reject（正确） | Reject（正确） |
| `P10_split_neg.man` | 拆函数负例（对照） | Reject | Reject（正确） | Reject（正确） |
| `C_r18_alone.man` | R18 单独正例（对照） | Allow | Allow（正确） | Allow（正确） |
| `E_only_vw_q.man` | 仅 `v=w`+q 无 R18（对照） | Allow | Allow（正确） | Allow（正确） |
| `F_r18_then_r16.man` | R18 正例→R16（对照） | Allow | Allow（正确） | Allow（正确） |

- R20 二进制=`target/debug/lanc.exe` 11:53:00（R20 门所用实现期构建；现已被 12:26:41 的 R21 WIP 构建覆盖，verify 无法重跑 R20 二进制；R20 行为以 P20 矩阵为准）。
- R21 WIP 快照=`target/debug/lanc.exe` 12:26:41（sha `43c2706a…`；check.rs 当时 WIP +45/-2，未提交）→ 11/11 全部正确（**临时观察，不是验收**；R21 需提交+正式回归测试+门/CI+independent）。
- 复跑：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify-r12-ir42-repro.ps1 -Lanc target\debug\lanc.exe -Label R21`。
- 边界：不写 29/29；不关 F-03/F-02；P0 不 waiver；L2；不发布。
