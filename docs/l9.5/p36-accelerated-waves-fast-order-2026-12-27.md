# P36 加速波次 + 全项目最快开发顺序（D320；2026-12-27）

> 用户 2026-12-27 15:1x 批准：按方案 A（合批波次 + Rust 差分矩阵 + 接受低价值保守 FP）执行，并按全项目最快顺序推进。
> 不降：P0 不 waiver、L2、每波全量门 `scripts\check.cmd`、CI 4/4、独立复核、verify、证据保留、失败尝试保留、不发布。

## 1. 当前起点
- B9：R1–R30 clean；R31 收口（`4bd0e45c`/回填 `5e65507f`；门 954.0s/1893；CI `52069690900` 4/4；borrow 161；未 clean，verify R31 待）；R32 修复 `e22917c6`（闭包捕获路径精确，D318 FP 收口；门运行中）；R33–R40 待。
- P35 终稿 `e5dcab73` 验收；docs task-109 完成（`f17cad11`）；P36 tasks 110/111/112；R32 之后不再逐轮 9 次门/CI，改为 3 波。

## 2. 波次（每波一次全量门 + CI + 独立复核/verify + 回填；失败保留）
| 波次 | 覆盖 B9 轮次 | 内容 | 收口 |
|---|---|---|---|
| **P36a** | R31–R32 | 完成既有 R31/R32 收口（R31 门/CI/回填、R32 修复/门/CI/回填）；Rust 差分矩阵**先交**；verify R31/R32 | R31/R32 clean；不追加 R33 |
| **P36b** | R33–R36（4 轮合 1 波） | 先交 `p36-rust-diff-matrix`（闭包/容器/部分移动/索引/解引用/分支循环/return-ref）；一次修完**必修**（FN/P0/未验证）+ 高价值 FP；接受 FP 冻结；一次门/CI/复核/verify | R33–R36 clean |
| **P36c/final** | R37–R40（4 轮合 1 波） | 差分复扫 + 残余修复；最终门/CI/verify/independent；P36 终稿 + B9 40/40；P36 docs 一批 | R37–R40 clean；B9 40/40 |

- 每波必须保留：定向预检、全量门、CI 4/4、独立复核、verify、回填、失败记录；**禁止跳过**；P0 不 waiver。
- 轮次映射在 P36a/P36b/P36c 报告中逐轮写清；clean 记在波次验收后；不伪造通过。
- Rust 差分矩阵：`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}` + 探针/脚本；由主线/独立/verify 共同准备；先测出全部差异再合批修；FN 优先。

## 3. 必修 vs 接受（冻结；不写成已验证）
**必修（W2/W3 前必须处理）**
- 任何 FN/unsound/P0 候选（新 P0 族/新 IR 仍先报 Lead；不自行关闭 IR）；
- `HashMapInsert`/`HashMapGetOrInsert` 字段来源：先独立验证；若未支持即按缺口修或明确限制（不得写成已验证）；
- `Vec-of-agg`/`HashMapGet`/`vec_get` 可变/写/`vec_extend`：先分类；若为 FN 必修；若为保守 FP 可冻结；
- 任何新差分扫出的 FN、运行时错值、内存/别名漏洞。

**接受并文档化（不再逐轮磨；记 IR-83/P36 final；不写成已验证）**
- 嵌套闭包、FnMut 捕获/写、间接 env/函数调用读 env；
- 共享读同一捕获字段、根 `&mut` 写、捕获/重初始化复杂路径（R31/R32 已收窄部分除外）；
- `vec_extend(v1,v2)` 值传递保守；Vec-of-agg、`HashMapGet`（确认无 FN 时）；
- 复杂/循环重初始化、闭包 env 细分、未覆盖 Rvalue 变体；
- `return t.0`/`return w` = v1 无生命周期 GAP（设计限制，不是普通 FP）；
- `E-NOT-A-PLACE` 结构规则（写探针）单列，不算普通 FP/FN。
- 残 FP/GAP → R41+ / post-Gate-L；IR-83 保持 OPEN；不新开/不关闭；P0 不 waiver。

## 4. 全项目最快顺序（用户批准）
1. **B9 P36a → P36b → P36c/final** → B9 40/40 + P36 终稿 + P36 docs（R31–R40）；
2. **Gate-L 其他关键块**（并行 docs/verify）：GL-11 其余（a/c/d/e/f..k）、GL-04、GL-08/09/10；同时 GL-01/CI、GL-05/06/07/COMMON-01；
3. **Gate-L 验收**；
4. **Gate-E 编辑器**；
5. **Gate-S Pure/驱动/UI/嵌入式**。
- 下游（编辑器/Pure/驱动/UI/嵌入式）不提前开工；不新增 Gate/不发布/P0 不 waiver/L2；Gate-L 仍 NOT_PASSED、1.0 未完成。
- 预算：B9 剩 R31–R40 用 P36a/P36b/P36c 三波（代替 R33–R40 逐轮门/CI）；低价值 FP 不磨；不做“全量重写”；余额优先 B9 收口 + Gate-L 其他块。

## 5. 任务/角色
- 主线：R31/R32 收口 → Rust 差分矩阵 → P36b R33–R36 合批 → P36c R37–R40；每波门/CI/回填；不逐轮抢门。
- independent task-110：P36a R31–R32；P36b R33–R36；P36c R37–R40；同族 IR-83 直记；P0/新 IR 报 Lead；不自行关 IR。
- verify task-111：同上；私仓 CI 用本机凭据；不代签。
- docs task-112：**B9 40/40 + P36 终稿后一批**（R31–R40/P36 终稿/verify R31–R40/IR-83 残留→R41+）；减小批次；不写 R41+。
- Lead：验收每波 clean；不写 Man 代码；P0/IR 决策；预算/顺序协调。

## 6. D325 新增确认 FN（IR-83 同族；必修；P36b 内修）
- **FN（非新 P0 族/非新 IR）**：闭包体内“元素来源”按值复制/移出未被拒（Man 允 / Rust E0507/E0508）；至少 R24–R32 预存；R32 构建实测；闭包外同一写法已正确拒；不属 R31/R32 回归；**矩阵“FN 无已确认”更正为 FN=1 族**。
- **风险**：复制含 `&mut` 聚合出数组元素、源仍可用→别名（unsound）；**必须修**。
- **要求**：**R34–R36（P36b）内修**（R34 当前仅 borrow_soundness 测试；需 check.rs 修复）；独立/verify 复现并核修复；**在修好+CI 4/4 前不得 clean/P36b 不得收口**；IR-83 保持 OPEN；不新开 IR；P0 不 waiver；冻结 FP 清单不包含 FN。
- **矩阵**：2B 更正 FN=1 族；保留必修清单；CI 仍账单阻塞；P36a 仍阻塞。

## 7. D326/D327 补充（2026-12-27）
- **编辑器首期（D326）**：Gate-L 后编辑器先只做 **嵌入式/驱动/库** 三界面（+项目中心）；ISO/应用暂缓（设计保留、不删除、不标可选）；语言 Gate-L 全量不变；函数定位条草案见 `docs/l9.5/editor-scope-and-function-locator-bar-2026-12-27.md`（未实现/未冻结；3 点待确认）；不提前写编辑器；不发布。
- **矩阵 2B（D327，`434974e9`）**：FN §9.1（闭包体元素来源）必修 R34–R36；C12 等 FP 冻结；R34 WIP 已改 check.rs；修好+CI 前不 clean；IR-83 OPEN。

## 8. D330 矩阵 2C 更正（2026-12-27；`32cf8fa2`）
- **C12 更正**：循环/while 重初始化 = Rust E0499 → Man 拒，**对齐，不是 FP**；从冻结 FP 移出。
- **多 cap 移出更正**：clean 多 cap 移出 = Man/Rust 均允，**对齐，不是 FP**；独立 2B 的 FP 系探针基数 `w2` 已先移入 `vv` 的错误；从冻结 FP 移出。
- **冻结 FP 剩余**：A13 捕获后共享读、A14 嵌套闭包、A15 FnMut、A16/D10 直接 `&mut` 字段移出、A17 间接 env（窄化）、A18 根 `&mut` 写、B6/B7、B13/B14、剩余复杂重初始化（未穷尽）。
- **C23/C23b**：Rust 保守差异（E0499），Man 允；逐次无重叠/g 每轮 drop→无真实别名/运行时问题；非 Man FN/P0；接受文档化不修（独立复核确认）。
- **R34 FN**：独立复核 16/16 例 R32=0→R34=1，零回归；R34 起已确认 FN=0（待 P36b verify）；IR-83 仍 OPEN。

## 9. D332 新确认 FN + 真实运行时别名（IR-83 同族；P0 级；必修）
- **现象**：FnOnce 闭包可重复调用/可复制（`let g=f`）→ 同一含 `&mut` 聚合被重复移出 → 两个独占别名；独立 `--run` 实测：`let f=|| -> i64 { vec_push(vv, sa.w); return 0i64 }; f(); f();` → `a0=33 a1=33 b1=99`（`vv[0]`/`vv[1]` 同指一个 `&mut Pair`；写 vv[0] 后 vv[1] 也变）；Rust 等价 E0382（use of moved value `f`）。`let g=f; f(); g()` 同；`|| take_w2(sa.w); f(); f()` 同（无持久别名）；单次调用正常；只读闭包两次调用允（Fn 对齐）。
- **范围/性质**：预存 R24–R35；R35 构建实测；非 R35 回归；**真实运行时别名/unsoundness**（非 Rust 保守差异）；同族 IR-83 aliasing（新机制 FnOnce 消费/复制）。
- **Lead 判定（D332）**：**属 IR-83 同族，不新开 IR/不新开 P0 族**；IR-83 保持 OPEN；P0 不 waiver；**必修**；**优先 R36 内修，否则 P36c（R37–R40）修**；修好+CI 前 R35/R36/P36b 不得 clean；R34 起“FN=0”更正为 FN=2 族（D325 族已修；FnOnce 族未修）。
- **修法要求（建议）**：闭包调用后标记闭包已消费（FnOnce）；`let g=f` 移动闭包并标记 f 已移；调用已消费/已移闭包拒；回归只读闭包两次调用/单次 move 闭包/`let g=f; g()`/两闭包移同字段；独立/verify 复现+核修；矩阵 2D 记录；不写成已验证。
- **R35/R36**：R35 `d07cb22b` 收口、未 clean（A29 修复；H7/H8=Rust 保守差异，C23 类）；R36 波末报告初稿已现、全量门运行中、CI 账单阻塞；R36 未 clean；R32 未 clean/P36a 阻塞；B9 35/40；31/40 clean。

## 10. D333 矩阵 2D / R36 波末不 clean / FN-2 移至 P36c R37
- 矩阵 2D `bcd84427`：R35 A29 修复零回归；**FN-2（FnOnce 闭包真实运行时别名）确认；IR-83 同族；FN=2 族（FN-1 已修 R34；FN-2 open）**；C23/C23b/H7/H8 Rust 保守差异接受。
- **R36 波末全量门在 R35 树运行（不含 FN-2 修）→ P36b 不 clean**；R36 未收口/未 clean；R35 未 clean。
- **FN-2 必修移至 P36c 首轮 R37**；修好+CI 4/4 前 B9/P36b/P36c 不 clean；P36c=R37–R40；P36a 仍阻塞于 R32 CI 账单；不跳 CI/不 waiver/不伪造。

## 11. D335 P36b 复核 / R36 收口 / R37 FN-2 WIP
- P36b 复核 `dd83f02f`：技术核通过；**P36b 不 clean**（CI 账单 + FN-2 OPEN 必修 R37 + R35/R36 verify 待）；R36 收口 `7c731280`/回填 `2cf26403`；门 758s PASS（R35 树）；B9 36/40、31/40 clean；矩阵 99 行；FN=2 族（FN-1 修 R34；FN-2 OPEN）；FN-DIFF C23/C23b/A32 接受。
- R37 WIP（check.rs；verify FN-2 探针已开始）；R38–R39 矩阵收尾/verify；R40 final（门/CI/P36 终稿+B9 40/40）；P36a 仍阻塞；CI 账单；不 clean 直到 FN-2 修好+CI。

## 12. D337 verify R35/R36 + FN-2 线性化缺口（2026-12-27）
- R35/R36 verify `498e5196`：R35 40/40、零回归；R36 波末核；P36b 不 clean（CI+FN-2）；R35/R36 未 clean；R37 WIP。
- FN-2 真实别名独立复现；**4 线性化缺口**（`f(); let g=f; g()`、`let g=f; f()`、`let g=f; f(); g()`、`let g=f; g(); let z=f()`）R37 应拒；只读/共享两次、`let g=f;g()`、只读 move 允；两闭包同字段/闭包内重复移动拒；Rust 14=8+6。
- 观察保守 FP `let f=|| take_wn(sa.w.inner); sa.w=W2(...); f()`（调用前重赋值）Man 拒/Rust 允→接受冻结不修；H7/H8 为 FN-DIFF 接受差异。
- R37→R38–R39→R40；IR-83 OPEN。

## 13. D339 R37 收口（FN-2 修复）/ D338 函数定位条定稿
- R37 `1fa3347d`：FN-2 闭包消费/线性化；4 线性化缺口全拒；A40 保守 FP；borrow 166/1898；R37 未 clean（CI 账单；波内；verify 待）；B9 37/40；R38–R39 矩阵/verify；R40 final；P36b 不 clean；P36a 阻塞。
- D338：当前 fn 演示确认；只高亮 fn 声明行；独立系统窗口左键不关闭、Esc 可关、记住位置/大小；失焦不关；默认轻节流/删除关闭/改名更新/滚动保持可行。

## 14. D340 矩阵 2E（R37 FN-2 修复独立确认；A40 族 FP 冻结；R38 WIP）
- 矩阵 2E `907f0b9e`：R37 FN-2 修复独立确认（旧例 R35=0→R37=1；rt_dc_* check/run 拒）；FN=2 族均已修（R34/R37）；R37 起 FN=0 待 verify；A40 族（if/else 分支调用/提前返回守卫）Man 拒/Rust 允→保守 FP，Lead 冻结文档化不修（R38/R39 可选路径敏感，不阻塞）；R38 WIP；R38–R39 矩阵/verify；R40 final；P36b 不 clean；P36a 阻塞；CI 账单。

## 15. D344 R38 残留 FN A43（FnA/FnB）——FN-OPEN 0 更正；R39/R40 必修
- FnA 外层闭包内同一可消费内层闭包两次；FnB 别名链后嵌套；`--run` 真实别名 `a0=33 a1=33 b1=99`；Rust E0382；R37–R38 预存；非 R38 回归；IR-83 同族、不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；R39/R40 必修；修好+CI 前不 clean；R39 WIP；R40 final；P36b 不 clean；P36a 阻塞。

## 16. D345 矩阵 2F / R38 复核（A43 嵌套修复确认；FnA/FnB 残留）
- 矩阵 2F `814ea1de`：R38 A43 嵌套修复 K1/K2/K5/K8/K10 0→1、零回归；FnA/FnB 真实别名仍在；R38 未 clean；R39 WIP（check.rs）；R40 final；FN-OPEN≥2；IR-83 OPEN；P0 不 waiver；修好+CI 前不 clean；若 R40 未修好则 P36c/B9 40/40 不能 clean。

## 17. D346 B9 40/40 收口 / P36 终稿验收（clean 31/40；P36 不 clean；CI 唯一阻塞）
- P36 终稿 `9b03b5a3` + verify `d2f5814e` 验收；R37–R40 verify 完成；R40 门 765s/1904 PASS；B9 40/40 收口；clean 31/40；R32–R40 9 轮未 clean 全因 CI 账单 D321；P36a 阻塞/P36b/P36c 不 clean；P36 不 clean；FN-OPEN 0；IR-83 OPEN；P0 不 waiver。
- 唯一剩余阻塞=CI 方案 A/B/C/D 待用户；CI 恢复后重跑 R32–R40/P36a/b/c 再判 clean；之后 Gate-L 其他关键块→Gate-L→Gate-E→Gate-S；docs task-112 可写但须标注 clean 31/40、P36 不 clean（CI）。

## 18. D347 用户选 CI 方案 A（保持私有）；待修复后重跑 P36a/b/c 3 个 head
- 用户修 GitHub 账单/spending limit；不改可见性；待“账单好了”重跑：R32 `e22917c6`、R36 `7c731280`、R40 `545d8bff`（3 波次 head；失败/账单记录保留）；成功后 P36a/b/c clean 复核 → B9 clean 40/40/P36 clean → IR-83 关闭时机复核 → Gate-L 其他关键块；不跳 CI/不 waiver/不伪造；docs task-112 等。
