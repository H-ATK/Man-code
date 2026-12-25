# B7-R22（新发现 P0 候选，暂记 **IR-66 候选**，待 Lead 登记）：`match` 枚举 payload 移动取出的 `&mut` 绑定别名漏挂事实 → 写被借根漏报（2026-12-25）

> **状态**：实现/测试完成；门/CI（回填 §5）；**IR-63 保持 OPEN（P0；P28 `92502d10`/D198；R19 部分修复；R20 补 YD；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；R19/R20 未独立复核；P29 复核通过 R20；R21–R24 待）**；**IR-64 OPEN（P0；Lead D199；R20 修复；P29 复核通过；G5 回归；G7 探针）**；**IR-65 候选（B7-R21；R21 `52274c2c` 提交/门 902.3s/1823/0/6/146+QEMU 8/8；CI 回填见 R21 记录）**；**IR-66 OPEN（P0；Lead D201；v41 66/CLOSED 46/OPEN 11；P0 7；P0 28/21 闭；R22 `f5dea3b0` 提交/门 1088.0s/1824；CI 待回填；R22 未独立复核；verify task-78 已核；R23–R24 待）**；**R21/R22 未独立复核**；**D197 恢复**；**D200/P29 更正**已对齐（R20 10 拒+5 允；G5 回归；G7 探针）；GAP-03/GL-11c/GAP-07/25 仍 OPEN；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R22 不进 C+4；**D179/D180**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；测试 **1823→1824**；`borrow_soundness` 91→**92**；`checks` 406 不变；诊断码 102。

## 1. 缺陷（B7-R22 边界探测；R21 `52274c2c` 代码；rustc 1.100.1 拒）
```man
enum EV { A(&mut i64), B(&mut i64) }
let e: EV = EV::A(&mut z1)
let r: &mut i64 = match e { EV::A(q) => q, EV::B(q) => q }   // payload 移动取出 &mut 绑定
z1 = 5i64          // Q2g：r 存活期间写被借根 → rustc E0506；旧 exit 0（FN）
*r = 7i64
```
- **Q2g**（e=A(z1)，写 z1）、**Q2k**（e=B(z2)，写 z2）→ 旧 exit 0（FN；rustc E0506）；**Q2j or-pattern**（`EV::A(q) | EV::B(q) => q`）Man **解析不支持**（`E-PARSE-TOKEN` 于 `|`）→ 两臂 Q2g/Q2k 覆盖（D202/verify 更正：Q2j 不属 FN）。
- 根因：`match e { EV::A(q) => q, ... }` 经 `EnumPayload` → `_8` → `_7` → `r` 临时链；B6-R4/R27 只更新 `ref_bases`/`ref_candidates`（供 `&mut *r` 重借），**未为取出的 `&mut` 绑定 `r` 建立借用事实**；`&mut z1` 进入 `e` 的旧事实（holder=临时 `_4`）随 `e` 移动结束 → 写 `z1` 无 fact 命中；`*r` 经 `r` 写允许（holder=r）。
- **回归（非新 FN）**：Q2b `e` 存活时写 z1、Q2o 共享 `&i64` 枚举写根（R21/R22 均拒）；`let r = q` 直接复制 `&mut`（R9 `&mut` 不能直接复制）；Q5 `match` 臂 `sv.v[0]` copy-out 拒；S1/S2 直接复制 ref 局部拒。
- **允许（不得误报）**：Q2e/Q2p r 最后一次使用后写根/读根；Q2n `*r=7` 后写无关 z2；Q2 正常 `*r=7` 后写 z1（r 已死）；Q2n/Q2p 合法 NLL。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 事实构建循环结束后新增补事实段：对**具名 mut-ref 局部** `target`（`Ref{mutable:true}` 且名非 `tmp`）由 `Rvalue::EnumPayload` 或临时链（`Rvalue::Use(tmp)`）赋值的语句：
  - 取基：`ref_candidates[target]`（非空则全取；多候选覆盖 A/B 两臂）否则 `ref_bases[target]` 单基；
  - 过滤：候选基的 `ancestors` 含 `TyData::Enum` 局部（或语句本身是 `EnumPayload`）——限定枚举 payload 路径，避免影响 R14/R17 既有 match 引用路径；
  - 每个基建设事实：root=基 root、path=基 path、kind=Mut、holder=`target`、祖先=基 ancestors+[target]；`killed_by` 记 root 与 target，`stmt_new` 记账；已存在同 (holder,root,path) 事实则跳过。
- **效果**：Q2g/Q2j → `无法写入 z1：它正被 &mut z1 借用`；Q2k → `无法写入 z2`；Q2e/Q2p/Q2n/Q2 保持允；Q2b/Q2o 保持拒；R14/R17 既有 match 引用（QA/QA4/RB/RC/RF 等）不回归。
**不改**：R1–R21 既有语义；`EnumPayload` 基映射（B6-R4/R8）；`&mut *r` 重借；非枚举匹配臂（R14/R17 原路径）；其它 crates/诊断码/语法。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R21 | B7-R22 | rustc |
|---|---|---|---|
| Q2g e=A(z1)；r=match；`z1=5` while r live | 允（FN） | **拒**（无法写入 `z1`） | E0506 |
| Q2k（e=B(z2)；写 z2） | 允（FN） | **拒**（无法写入 `z2`） | E0506 |
| Q2j or-pattern `A(q)|B(q)` | — | **Man 解析不支持** | E0506（对照） |
| Q2e/Q2p r 死后写根 / `*r=7` 后 return z1 | 允 | **允** | 允 |
| Q2n `*r=7` 后写无关 z2 | 允 | **允** | 允 |
| Q2 正常 `*r=7` 后写 z1 | 允 | **允** | 允 |
| Q2b e 存活时写 z1 | 拒 | 拒（回归，非新 FN） | E0506 |
| Q2o 共享 `&i64` 枚举写根 | 拒 | 拒（回归，非新 FN） | **E0506**（报告写 E0502 更正） |
| S1/S2/W3 直接复制 `&mut` / `w.r` copy-out | 拒 | 拒（保持） | E0507 |
| R14/R17 match 臂（QA/QA4/RB/RC/RF 等） | 允/拒 | 保持 | — |
| R20 F/G/H、R21 N3/M1/M3/M4 | 拒/允 | 保持 | — |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r22.json`；binary sha `EED086CD…`） | — |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） | — |

## 4. 测试
- 新增 `enum_payload_match_mut_ref_root_write_rejected`（**4 拒 + 4 允**）：Q2g/Q2k/Q2b/Q2o → 拒；Q2e/Q2p/Q2n/Q2 → 允。
- `borrow_soundness` 91→**92**；总测试 1823→**1824**（1828 tests/6 ignored/1822 cargo-passed/+2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 92/92；`checks ref` 32/`vec_` 38；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`enum_elements` 3、`hashmap` 5 全过；`clippy --all-targets -- -D warnings` 通过；`evidence -CheckOnly` OK（B2 92/checks 406）。
- 探针保留（`%TEMP%\b7r22-probe`）：Q/S/W/P 系列（S1/S2/W1–W3/Q2b–Q2p/P1–P7）。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `13:22:17–13:40:29`（1088.0s ≈18.1min；exit 0；1824 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS（warn=1）；孤儿 0）**；开跑 HEAD `52274c2c`（B7-R21 收口）；窗内无提交（HEAD 恒定）；B7-R22 只跑 CI。
- CI：attempt1 `f5dea3b0` run `51735550568`：**linux-full failure**——`crates/manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`（P-18 偶发族；manc audit 输出断言；**非 R22 范围/非 l-borrow**；同 run ubuntu/arm success）；**重跑 `78ec2668`（docs-only；代码同 `f5dea3b0`）CI run `51736958315` = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；linux-full 恢复绿 → attempt1 `51735550568` 失败确认为 P-18 偶发 `manc/tests/audit.rs:1103 u64_values_are_compared_as_unsigned`，非 R22 回归）**；**R22 CI/回填完成**；B7 起仅 `ci`（`release.yml` 已停 `56b9f52b`；D121–D138 发布冻结）；无发布；P0 不 waiver；L2。
- **偶发说明（P-18 族）**：`manc` audit 的 `run_built` 已带重试；R20/R21 linux-full 同测试绿；本 R22 仅改 `l-borrow`+`borrow_soundness`，不涉及 `manc`；**重跑 `51736958315` 绿 → 确认偶发；R22 CI/回填完成；R22 未 clean/独立复核待（D205 暂停；R23 未开始）**。
- **IR-63 保持 OPEN（P0；P28 `92502d10`/D198；R19 部分修复；R20 补 YD；v40 64/CLOSED 46/OPEN 9；P0 5：IR-01/02/03/63/64；P2 4；P0 26/21 闭；R19/R20 未独立复核；R21–R24 待）**；**IR-64 OPEN（P0；Lead D199；R20 修复；P29 复核通过；G5 回归；G7 探针）**；**IR-65 候选（B7-R21；`52274c2c` 提交/门 902.3s/1823/0/6/146+QEMU 8/8；CI 待核/回填）**；**IR-66 候选（B7-R22）待 Lead 登记与独立复核**；IR-48..62 CLOSED（P27 `b4dd78e5`/D190/v38）；IR-47 CLOSED（P26 `80d14220`/v36）；P0 不 waiver。
- **D197** 恢复；**D200/P29** 更正已对齐；**D178** C+4 冻结/暂不做 C+5；R23–R28/B7-R1..R22 不进 C+4；C+3/C+2 未动；R20 HOLD；**D179/D180**；无发布；L2。

## 6. 边界（诚实）
- 新事实限定「具名 mut-ref 目标 + EnumPayload/临时链 + 候选基链含 Enum 祖先」；共享 `&i64` 枚举（Q2o）走既有路径；直接复制 `&mut`（S1/S2/W3）仍由 copy-out 规则拒。
- **D202/verify 更正**：真新 FN=Q2g/Q2k（2）；Q2b/Q2o 回归（R21/R22 均拒；非新 FN）；Q2j or-pattern Man 解析不支持（`E-PARSE-TOKEN`）；Q2o Rust 实际 E0506（非 E0502）；测试 4+4（Q2g/Q2k/Q2b/Q2o；Q2e/Q2p/Q2n/Q2）。
- 多候选 A/B 两臂保守覆盖两根基（Q2n 中 z2 写若在 r 存活期间也会拒；r 死后允——与 rustc 保守一致；Q2n 当前允因 r 已死）。
- `match` 臂块 `=> { ... }` 语法不支持（Q2l/Q2m 解析错），非本轮范围；`if` 表达式不支持（Q4/Q6 解析错）。
- 动态元素基快照/枚举 payload 基映射为既有 B6-R4/R8；GAP-03 余项（FnOnce/迭代器/线程锁 SMP/ISR/SYN/条件 drop）仍 OPEN；**GAP-03/GL-11c/GAP-07/25 仍 OPEN**；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2；**R22 未独立复核**。
