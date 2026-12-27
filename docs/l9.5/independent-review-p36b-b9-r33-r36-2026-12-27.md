# 独立评审 P36b：B9 R33–R36（P36b 波次 R33–R36）**技术核通过（A26/A29 修复 + 波末门）**；**P36b 不 clean**（CI 账单阻塞 + **FN-2 OPEN**〔FnOnce 闭包重复调用/复制→真实运行时别名；必修 R37〕+ R35/R36 verify 待）；**IR-83 [P0] 保持 OPEN**；B9 36/40（31/40 clean：R1–R31）；v56（不预判 v57）（2026-12-27；D320–D334）

> 角色：独立评审 AI `independent-review`（P36 task-110；L2 只读；只写 `docs/l9.5/independent-review-*`）。触发：D320 加速波次（P36a=R31–R32；P36b=R33–R36；P36c/final=R37–R40）；D333/D334：R36 波末收口（门 758s PASS；CI 账单阻塞；FN-2 登记 A34/A35；矩阵 99 行；P36b 不 clean；FN-2 必修 R37）。
> **P36b 判定（R33–R36）**：
> - **R33–R36 收口 36/40**；**R33/R34/R35/R36 均未 clean**（波次制：门/CI 于 R36）；**R31 仍为唯一 clean 的 P36 轮**（R32 未 clean）。
> - **技术核通过**：R33 差分矩阵 + HashMap N/A（独立复核）；R34 **A26 FN 修复**（闭包体元素来源；我独立复测 **16/16 例 R32=0→R34=1**；零回归）；R35 **A29 FN 修复**（闭包体按值移出字段→外层再用；G1/G2 + 8 变体 R34=0→R35=1；零回归）；R36 波末**全量门 758s PASS**（R35 树 `d07cb22b`；1897 预期/1895 cargo-passed/6 ignored；QEMU 8/8；TOTAL 34；contract-all warn=1；EVIDENCE COUNTS OK）。
> - **P36b 不 clean（3 因）**：① **CI 账单阻塞**（run `52078613675` 等 4 jobs 0 steps；最后成功仍 R31 `52069690900`）；② **FN-2 OPEN**（新确认；FnOnce 闭包重复调用/复制→**真实运行时别名**；`--run` 实测 `a0=33 a1=33 b1=99`；Rust E0382；**IR-83 同族；非新 IR/P0 族**；预存 R24–R35；非 R35 回归；**必修 R37**；R36 门在 R35 树、未含修）；③ R35/R36 verify 待补。
> - **FN=2 族**：FN-1（D325 A26）**FIXED R34**；FN-2（D332）**OPEN R35–，R37 必修**；D325 同族 A29 **FIXED R35**；FN-DIFF C23/C23b（R34）/A32 H7/H8（R35）=Rust 保守差异（D329/D330/D333 接受文档化、不修；我复核未见真实别名）；**无新 P0 族/无新 IR**；IR-83 OPEN、不自行关、不自行开。
> - **P36a 仍阻塞**：R32 未 clean（CI 账单）；R31 clean。**P36c=R37–R40**：首轮 R37 修 FN-2；R40 终稿 + B9 40/40 摘要；CI 恢复前 B9/P36b/P36c 不 clean。

## 1. P36b 逐轮总表（R33–R36）

| 轮 | fix/回填 | 内容 | 门/CI | 计数 | 独立评审/verify | 状态 |
|---|---|---|---|---|---|---|
| R33 | `bf79a639`/`2750cf3c` | 主线 P36 差分矩阵（69 行）+ H33 HashMap 值聚合 N/A（仅 `i64,i64`；W2/Wn E-UNSUPPORTED）；无运行时改动 | 无（波次制；预检） | 1894/162 | 我复核 H33 + 矩阵分类一致（2A `6f867300`） | 收口（未 clean） |
| R34 | `5319ccc9`/`9ef46b62` | **A26 FN 修复**：闭包体元素来源（`closure_body` 不复用 `facts.is_empty()` 早退→R21 ① 生效）；循环/分支/多 cap 差分；C23 FN-DIFF 上报 | 无（波内） | 1896/164 | 我独立 16/16；verify `b365ac13`/`344e6b95`；C23 复核无真实别名 | 收口（未 clean） |
| R35 | `d07cb22b`/`7e347e36` | **A29 FN 修复**：闭包体按值移出字段→外层源字段移出（`closure_capture_moves`+`env_cap_moves`）；H7/H8 FN-DIFF | 无（波内） | 1897/165 | 我独立 G1/G2+8 变体；零回归；H7/H8 复核；verify R35 进行中/待补 | 收口（未 clean） |
| R36 | `92fdbcb6`/`7c731280`/`2cf26403` | P36b 波末：门/CI/矩阵 99 行/FN-2 登记 A34/A35/探针 N1–N6/报告/回填 | **门 758s PASS**（R35 树）；**CI 账单阻塞**（`52078613675` 等） | 1901/6 ignored（门）；borrow 165 | verify R36 待；P36b 不 clean | 收口（不 clean） |

- **B9**：36/40 收口；**31/40 clean**（R1–R31）；R32–R36 未 clean（R32 CI；R33–R36 波次 CI/FN-2）；**B9 40/40 待 R37–R40（P36c）**。
- **矩阵 R36 版（主线 99 行）**：`CLOSED 76 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 2 / FN-OPEN 2`；A34/A35=FN-2 OPEN；A26/A29=FIXED；C23/C23b/A32=FN-DIFF；C12 对齐；B18/B19=N/A。独立矩阵 `8b4d800a`/`434974e9`/`32cf8fa2`/`bcd84427` 与之一致（含 2C/2D 更正）。

## 2. 独立复核结果（P36b；R33–R36）

- **R33（HashMap N/A）**：我独立复跑 `docs/l9.5/p36-rust-diff-probes/H33_*`（R32 构建）：`HashMap<i64,i64>` 基线/`get_or_insert` 允；`HashMap<i64,W2>`/`<i64,Wn>`/聚合 `get_or_insert` → `E-UNSUPPORTED`（HashMap 第一刀仅 `i64,i64`）→ **B18/B19=N/A**（非 FN、非已验证；未来 HashMap 聚合值另立 GAP；R26 防御性代码保留）；主线 69 行分类与独立矩阵一致。
- **R34（A26 修复）**：我建 R34 `5319ccc9` 临时构建——**16/16 FN 例 R32=0→R34=1**（`ir-p36b-closure-fn{,2,3,4}` + `mustverify D_closure_elem_arg_reject`）；闭包外/绑定/vec_push/`*r`/赋值保持拒；合法闭包字段源/标量读保持允；**零回归**（R21–R32 gate、b9r31/32、P35a–j、ir-p36a 全 0 diff）；R34 borrow 164/测试 1896；verify `b365ac13`/`344e6b95` 已核。
- **R35（A29 修复）**：我建 R35 `d07cb22b` 临时构建——G1/G2（R35 探针 0→1）+ 我 8 变体（`let h: Wn=sa.w.inner`、tuple、`take_o2(O2(sa.w))`、闭包未调用、`sa.arr[1]=sa.w`、源绑定、`take_w2(w2)`、分支内调用后外层用）R34=0→R35=1；**零回归**（全部旧探针 0 diff）；闭包内同体重复移动拒/Rust E0382 对齐；只读/共享闭包两次调用允对齐；`let g=f; g()` 允对齐；H7/H8=Man 允/Rust E0499（同 C23 类；无真实别名；接受文档化不修）；R35 borrow 165/测试 1897；verify R35 待补。
- **R36（波末门）**：全量门 `16:01:20` 启动（R35 树 `d07cb22b`）；日志显示 `QUALITY GATE PASSED`（R36 报告 758s；1897 预期/1895 cargo-passed/6 ignored；QEMU 8/8；TOTAL 34；contract-all warn=1；EVIDENCE COUNTS OK）。**门通过但树不含 FN-2 修**（FN-2 16:03 发现/登记；R36 无代码改动）→ R36 门不能作为 FN-2 修复的验证。
- **FN-2 独立确认（D332/D333）**：R35 构建 `--run` `rt_dc_push`/`rt_dc_copy` → `a0=33 a1=33 b1=99`（两 `W2` 共享同一 `&mut Pair`；写 `vv[0]` 后 `vv[1]` 可见）；Rust E0382；单次调用正常；只读/共享两次、`let g=f; g()`、单次 move、两闭包同字段拒、闭包内同体重复移动拒均对齐；**预存 R24–R35**；矩阵 2D `bcd84427` 记录；**R37 必修**。
- **更正记录（2C/2D）**：循环/while 重初始化=Rust E0499→Man 拒**对齐（非 FP）**；clean 多 cap 移出=对齐（原 FP 系探针基数错误）；C23/C23b、H7/H8=Rust 保守差异接受；`A16/D10` 直接移出 `&mut` 字段=FP（`&mut *`/方法替代允）；`vec_get` 写=E-NOT-A-PLACE 结构规则；剩余未验证/复杂重初始化不写成已验证。

## 3. P36b 收口条件核对（诚实）

| 条件 | 状态 |
|---|---|
| ① 全量门绿（R33–R36 树） | **R36 门 758s PASS**（R35 树；**不含 FN-2 修**）→ 对 FN-2 修复不构成验证 |
| ② CI 4/4 绿 | ❌ 账单阻塞（run `52078613675` 等；4 jobs 0 steps；最后成功 R31）；**不跳 CI/不 waiver/不伪造** |
| ③ 独立复核/verify 无新 FN/P0/未验证必修 | ❌ **FN-2 OPEN（必修 R37）**；R35/R36 verify 待补；R34/R35 修复复核通过；R33 无代码 |
| ④ 回填 | ✅ R36 回填 `7c731280`/`2cf26403` |
→ **P36b 不 clean**；R33–R36 均未 clean；R31 唯一 clean；R32 未 clean/P36a 阻塞。

## 4. P36c（R37–R40）与后续

- **R37（首轮；必修）**：FN-2 修复（闭包线性化：调用消费；`let g=f` 移动；已移/已消费再使用或调用拒；**回归**：`rt_dc_push`/`rt_dc_copy` 拒、`f(); f()`/`let g=f; f()` 拒、只读/共享闭包两次允、`let g=f; g()` 允、单次 move 允、两闭包同字段拒、闭包内同体重复移动拒）；我将在 R37 落地后独立复测 + 全探针零回归 + Rust 对照。
- **R38–R39**：差分矩阵收尾/剩余未验证抽验（FN-DIFF 复核；A16/D10 冻结确认）；R35/R36 verify 补全。
- **R40（final）**：最终全量门 + CI 尝试 + 独立复核/verify + **P36 终稿 + B9 40/40 复核汇总**；CI 未恢复则不 clean。
- **CI 恢复后**：R32 CI 重跑 → P36a；R33–R36 head CI + verify 补全 → P36b 再判；R37–R40 → P36c。
- **待用户**：CI 方案（A 修账单保持私有 / B 临时公开需授权 / C 替代 CI）；A16/D10 冻结确认；C+4/C+5 等范围；无明确同意不发布/不 waiver。

## 5. 状态/边界/签署

- **P36b 判定**：**技术核通过（R33 矩阵/HashMap N/A；R34 A26 修复 16/16；R35 A29 修复零回归；R36 波末门 758s PASS）；P36b 不 clean（CI 账单阻塞 + FN-2 OPEN 必修 R37 + R35/R36 verify 待）**；R31 clean；R32 未 clean/P36a 阻塞；B9 36/40 收口、31/40 clean；R37–R40 待（P36c）；**P36 终稿与 B9 40/40 复核汇总待 R40**。
- **FN/IR**：**FN=2 族**（FN-1 已修 R34；FN-2 OPEN→R37 必修）；FN-DIFF C23/C23b/H7/H8 接受（Rust 保守差异；无真实别名）；**IR-83 [P0] 保持 OPEN（不关闭；不新开 IR/P0 族）**；无新 P0 族/新 IR；冻结 FP 不含 FN；P0 不 waiver。
- **v56 保持**：83 发现；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 45/41；B8 归档 29/40；B7 归档 29/40；不预判 v57。
- **边界**：C+4 冻结/D178；C+5=A；D193–D334 仅记录；D326/D331/D334 编辑器/函数定位条仅设计记录（EMB/DRV/LIB 首期；ISO/APP 暂缓；语言 Gate-L 不变；未实现）；教程 v0.3.2；verify task-100/101（R31 已核；R32 待 CI；R34 FN 已核；R35/R36 待；P35 终稿已核）；docs task-105/108 完成/task-109；R20 HOLD；无发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成；task-110 in_progress。
- 本报告为独立评审 L2 只读（P36b；task-110）：汇总 R33–R36 + 独立探针/构建/verify 记录；不代签/不关 IR/不发布；未改被审/WIP/锁；未跑全量门（复用 R36 门日志 + 临时构建/探针；CI 经已存凭据只读查询、未打印令牌）；R36 门在 R35 树、未含 FN-2 修；不写成已验证。
