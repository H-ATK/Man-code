# IR-43 [P0] 独立复核（verify；task-48）：C+4 pinned lanc 上 C1–C3 被接受（unsound FN）、L1 正确拒；rustc E0506/E0499 — 2026-12-24 17:4x（D176）

> 触发：Lead（D176）要求**如可独立复核 IR-43 C1–C3/L1**（用 R22/C+4 lanc；C+4 installer/lanc = pinned）。**只用 C+4 pinned 二进制**：archive `candidate-c4-7539ff37` 的 portable zip `man-lang-0.1.0-x86_64-pc-windows-msvc-portable.zip` → `bin/lanc.exe`（sha256 `377eba0557a4c5d9dba04abdcb36d181538b3506c72c6808d7c57590284deb92`；`lanc 0.1.0 (commit 7539ff37ec5d…); LLVM 23.1.7; host x86_64-pc-windows-msvc`；mtime 13:39）。**未用 `target/debug/lanc.exe`**（现 mtime 17:33、`commit unknown` = R23 WIP 未提交构建，非 R22/C+4）。不改核心/不重打 C+4/C+3/C+2/不动 R23 WIP；只写 verify 证据。脚本 `scripts/verify-ir43-repro.ps1`；探针 `scripts/verify-ir43-cases/`（9 个，来自 mainline 审计探针；复制不改）；JSON `docs/l9.5/verify-ir43-repro-2026-12-24.json`。**不代签/不关闭 IR-43；P0 不 waiver；L2。**

## 1. 结果（C+4 pinned `lanc.exe --check`；`scripts/verify-ir43-repro.ps1`）

| 探针 | 场景 | 期望（Rust 语义） | Man C+4 实际 | 判定 |
|---|---|---|---|---|
| **C1** | flag=false；push `&mut b3`；`q=&mut *sv.v[0]`；写 `b3`；`*q` | 拒（E0506） | **rc=0（接受）** | **UNSOUND_FN** |
| **C2** | flag=true；push `&mut a3`；q；写 `a3`；`*q` | 拒（E0506） | **rc=0（接受）** | **UNSOUND_FN** |
| **C3** | push 两候选；q；写 `a3` 与 `b3`；`*q` | 拒（E0506） | **rc=0（接受）** | **UNSOUND_FN** |
| **L1** | while 单候选 push `a3`；q；写 `a3`；`*q` | 拒（E0499） | **rc=1 `error[E-BORROW-CONFLICT]: \`&mut a3\` 与 \`&mut a3\` 冲突：同一处不能同时有两个可变借用`** | **AS_EXPECTED（循环单候选保守拒；方向安全，非 FP）** |
| A1 | 只通过 q 写 | 允许 | rc=0 | AS_EXPECTED |
| A2 | q 失效后再写 a3 | 允许 | rc=0 | AS_EXPECTED |
| A3 | 单候选 b3 写 b3 | 允许 | rc=0（W-UNUSED-VARIABLE b3） | AS_EXPECTED |
| A4 | 单候选 a3 写 a3 | 拒 | rc=1 `error[E-BORROW-CONFLICT]: 无法写入 \`a3\`：它正被 \`&mut a3\` 借用` | AS_EXPECTED |
| B1 | 条件后写（R18-like） | 允许 | rc=0（W-UNUSED-VARIABLE c3） | AS_EXPECTED |

- 脚本汇总：**`ir43_reproduced=true`；FN = `C1,C2,C3`；`l1_direction_safe_reject=true`；`controls_ok=true`**；`scripts/verify-ir43-repro.ps1` 输出 `VERDICT: ir43_reproduced=True ...`。
- 探针文件：`scripts/verify-ir43-cases/C1_cond_push_else_b3_write.man`（397B）、`C2_...`（396B）、`C3_...`（410B）、`L1_...`（348B）、A1–A4/B1；sha 见 JSON / `verify-ir43-repro-2026-12-24.json`。
- **Rust 对照（独立复跑）**：`rustc 1.100.1 (20ddd0171 2026-11-25)`；等价 Rust（`struct SV<'a>{v:Vec<&'a mut i64>}`）：
  - C1/C2/C3 → **`error[E0506]`（cannot assign to `a3`/`b3` because it is borrowed）**，rc=1；
  - L1 → **`error[E0499]` + `error[E0506]`**（a3 在循环中可变借用 + 写 a3），rc=1。
  - 与 independent P22 的 rustc 对照一致（C1–C3 E0506；L1 E0499）。
- **结论：IR-43 在 C+4 pinned 构建上独立复现**——条件多候选 `vec_push` + 重借用后写任一候选基被接受（unsound FN）；循环单候选为保守拒（正确方向）；A/B 对照符合预期。**`target/debug/lanc.exe` 现为 R23 WIP 构建（17:33，`commit unknown`），不作为 R22/C+4 证据。**

## 2. 影响/口径（与 D176、independent P22/P22b、docs task-54 对齐）

- **IR-43 [P0] OPEN**；**R22 代码含 IR-43；C+4 pinned `7539ff37` 含 R22 代码 → C+4 受影响**：**不可验收 / 非 release-ready / 不可关闭**；**C+4 final DEFERRED**（待 R23 修复/用户决定是否新候选 C+5）；**不重打 C+4**；**R23 授权为修复轮（不进 C+4）**；**P0 不 waiver**；不发布；L2；C+3 冻结/C+2 只读；R20 HOLD；R23 WIP 不改不提交。
- verify 的 C+4 证据（Windows P20b+图标 PASS 4/4、archive audit PASS 24/24、Linux clean VM 安装/卸载/SBOM/零残留、29FI 28/1、readiness 4/24）**仍为事实证据**，但**不构成 C+4 验收/通过/关闭**；C+4 最终验收按 D176 deferred；**不写 C+4 已验收/已通过/已关闭**。
- 限制：仅 C1–C3/L1 + A/B 对照（条件多候选 `Vec<&mut i64>` + i64）；非全量 fuzz/非全部条件循环形态；Man 探针来自 mainline 审计；binaries/探针 sha 已记；C+4 portable lanc = pinned；`target/debug` 非 pinned（未用）；不修改产品/不重打。
- `verify-ir43-repro-2026-12-24.json`：`ir43_reproduced=true`、`fn_cases=[C1,C2,C3]`、`l1_direction_safe_reject=true`、`controls_ok=true`；二进制 sha `377eba05…`；case sha 逐项。
- 待：R23 修复（mainline）→ independent 复核；C+4 最终/后续由 Lead/用户（C+5 与否）；IR-43 关闭须修复+复核，不由 verify 关闭。
