# IR-83 [P0] 含 `&mut` 嵌套聚合按值复制出地点 → 两个独占别名 FN（B9-R21 发现；R21 WIP 保守部分收口；残留裸局部 + 保守 FP；**OPEN**）

- **登记**：Lead 2026-12-27 08:1x（D282）；来源：B9-R21 报告 §1/§4（`docs/l9.5/b9-r21-aggregate-mut-copy-out-2026-12-27.md`）、independent P35 候选报告；**OPEN [P0]**；**R21 WIP 保守部分收口、未提交/未收口/未复核；不关闭**；v56。
- **现象（FN）**：含 `&mut` 的嵌套聚合（如 `Wn`/`W2`）按值复制/移动出地点 → 源与副本都可用 → 两个独占别名；Rust 拒（E0508/E0507/E0382）：
  - 元素/数组复制（旧 Man exit 0；rustc 拒）：`let h: Wn = sa.arr[0].inner`；`let h: W2 = sa.arr[0]`；`a[0]`；`take_val(sa.arr[0].inner)`；`(sa.arr[0].inner, 1i64)`。
  - 本地字段/元组复制（旧 Man 复制且源仍可用；若源再用即别名）：`let h: Wn = sa.w.inner`；`let h: W2 = sa.w`；`let h: Wn = w2.inner`；`let h = t.0`。
  - **残留**：裸局部同型含 `&mut` 聚合整体复制/移动（`let h: W2 = w2; h.inner.r.bump(1); w2.inner.r.bump(1)`）旧/R21 仍允（rustc E0382）→ 建议 R22+。
- **根因**：`check_mut_ref_copy_out` 只查裸 `&mut` 与直接字段/元素；嵌套聚合从地点复制未递归判含 `&mut` → MIR `_h = copy _place` 未拒/无借用事实。
- **R21 WIP 收口（未提交；待门/CI/回填/复核）**：`crates/l-borrow/src/check.rs` 新增 `ty_agg_contains_mut_ref`（沿非堆聚合递归；跳过 Vec/Box/HashMap/String/闭包）+ `check_mut_ref_copy_out` 两处拒（投影来源/具名局部目标 ← 投影来源）；元素/字段/元组/本地数组/实参投影来源拒；**残留裸局部整对象仍允（FN）**；**保守 FP**：合法本地部分移动（源不再用）`let h=sa.w.inner`/`sa.w`/`w2.inner`/`t.0`/`take_val(sa.w)` 转拒（rustc 允）→ R22+。
- **测试/范围（WIP，待收口核）**：仅 `l-borrow/src/check.rs` + `lanc/tests/borrow_soundness.rs`；新增 `aggregate_mut_copy_out_of_place_rejected_r21`（4 允+9 拒）；`borrow_soundness` 151；测试 1883；无新其它 FP/FN；R7–R20 保持；R-12/回归待门。
- **状态**：**OPEN [P0]**；R21 WIP 未提交/未收口/未 clean/未独立复核；verify R21 待；**残留裸局部 + 保守 FP→R22+**；IR-83 **不因 R21 部分收口而关闭**；不预判 v57；P0 不 waiver；L2。
- **v56**：83 findings；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；OPEN 8（P0 4：IR-01/02/03/83；P2 4：IR-28/29/35/38；P1 0）；closed 67；P0 45/41；IR-78/79/80/81/82 保持 CLOSED_BY_REVIEW；B9 20/40（R21 WIP）；B8 归档 29/40；B7 29/40；GAP-35 OPEN；不预判 v57；不发布；C+4 冻结/C+5=A；Gate-L NOT PASSED；1.0 未完成。
- **证据**：`docs/l9.5/b9-r21-aggregate-mut-copy-out-2026-12-27.md`；independent P35 候选；R21 WIP（`check.rs`/`borrow_soundness.rs`）；Rust 对照 E0508/E0507/E0382；R21 门/CI/回填/verify 待。

## P35a/R21 追加残留（D283；2026-12-27 08:2x；IR-83 保持 OPEN；不新开 IR）

- **R21 已收口**：`968b7b7c`/回填 `70a53ce5`；门 905.3s/1883 PASS；CI `52029651798` success 4/4 attempt1；borrow 151；B9 21/40；**R21 未 clean/未独立复核**（P35a 报告/verify R21 待）；**R21 为 IR-83 保守部分收口，不关闭 IR-83**。
- **P35a 发现的同族残留 FN（R20/R21 同行为；报告未列）**：
  1. **字段/元素目标 ← 数组元素来源**：`sa.w = sa.arr[0]`、`sa.arr[0] = sa.arr[1]`、跨局部 `sa.w = sb.arr[0]`/`sa.arr[0] = sb.arr[1]` → Man 允；Rust **E0508**（源不用也拒）→ 复制出元素互斥别名。
  2. **字段/元素目标 ← 裸局部聚合**：`sa.w = w`、`sa.arr[0] = w`（W2 源再用）、`sa.w.inner = w`（Wn 源再用）→ Man 允；Rust E0382（源不用时 Rust 允，Man 亦允=OK）。
  3. **裸局部 Wn 复制（独立根）**：`let w=Wn(&mut p,&mut q); let h:Wn=w; h.r.bump; w.r.bump` → Man 允；Rust E0382；报告称「`let h: Wn = w` 旧已拒」实为构造冲突（C1/C2 复用 p/q）；独立根下同属残留 FN；`let h: W2 = w2` 残留确认（0/0；E0382）。
- **P35a 追加 FP**：`sa.w = t.0` R21 拒、Rust 允（源不用；保守 FP，报告未列）；既有 `sa.w.inner`/`sa.w`/`w2.inner`/`t.0`/`take_val(sa.w)`。
- **处置（D283）**：均为 IR-83 同族（含 `&mut` 聚合按值复制/移动 → 别名/源再用），**不新开 IR**；**IR-83 保持 OPEN [P0]**；R22+ 一并覆盖「元素来源→字段/元素目标」「裸局部→字段/元素目标」「裸局部 move 跟踪」及 FP 收口；不预判 v57；P0 不 waiver；L2。

## verify R21（`8532d40b`；D284）：R21 clean 由 Lead 记；更正 `sa.w=t.0` 非 FP；4 FP / 5 残留确认

- **R21 verify**：`8532d40b`（task-107）——R21 `968b7b7c`/回填 `70a53ce5`；门 905.3s/1883 PASS；CI `52029651798` success 4/4 attempt1；borrow 151/151；R-12 11/11；21 探针×R20/R21=**42/42**；Rust **21=11 拒+10 允**；回归 R20..R1/B8 171/B7 55/54/66 全 0 diff；**R21 无新其他 FP/FN**。
- **6 真 FN 收口**（R20 允→R21 拒；Rust E0508/E0507）：`let h: Wn112 = sa.arr[0].inner`（含源再用）、`let h: W2112 = sa.arr[0]`、本地数组 `a[0]`、实参 `take_val(sa.arr[0].inner)`、元组 `(sa.arr[0].inner,1i64)`（6 项含变体；R21 gate 13=9 拒+4 允）。
- **更正（verify 实测；P35a/D283 曾误记）**：**`sa.w = t.0` R21 允 + Rust 允 = 非 FP**；真正保守 FP 为元组→具名局部 `let h = t.0`。
- **4 保守 FP（→R22+；Rust 允）**：`sa.w.inner`、`sa.w`、`w2.inner`、`let h=t.0`；R21 转拒。
- **5 残留 FN 确认（IR-83 OPEN；→R22+）**：裸局部 W2/Wn 整对象复制（源再用；E0382）；`o.w=sa.arr[0].inner`（元素→字段；E0508）；`o.w=w`（裸局部→字段，源再用；E0382）；`a[0]=sa.arr[0].inner`（元素→元素；E0508）；另含独立根裸 Wn 复制（E0382）。
- **R21 clean（Lead D284）**：门/CI/回填/P35a/verify R21 齐；6 真 FN 收口、4 FP、5 残留（IR-83 OPEN）；无新其他 FP/FN；**IR-83 保持 OPEN、不新开 IR**；R22+ 覆盖残留/move/FP；v56 不变；不预判 v57。

## R22 收口（22/40）与 P35b 追加（D285）：残留 2/5 收口；更正残留②；新 FN A/B；IR-83 保持 OPEN

- **R22 收口**：`57d4ac22`/回填 `9bc74c9f`；门 850.7s/1884 PASS；CI `52032601148` success 4/4 attempt1；borrow 152/152；R-12 11/11；R22 gate 10 探针（7 拒+3 允）；R21 13/R20 19/R19 12 0 diff；**R22 未 clean**（P35b 报告/verify R22 待）。
- **已修**：裸局部 W2/Wn 移出后源再用（let/O2/tuple/读/写/return/链/二次移出；E0382）；合法移动/移动链/闭包 env 保持；**P35b 实测 R22 另已修 `sa.w=w`、`sa.arr[0]=w`、`sa.w.inner=w`（裸局部→字段/元素目标、源再用；R21 0→R22 1）**。
- **更正（R22 报告 §4 过保守/不准确）**：`o.w=w` 列为残留②不成立（R22 已修）；残留应为 ① 元素来源→字段/元素目标（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、跨局部；Rust E0508）与 ③ 元素来源→元素目标（`a[0]=sa.arr[0].inner`；E0508）。
- **P35b 新发现 FN（IR-83 同族；R22 仍允；Rust 拒；→R23+）**：
  - **(A) 调用实参移动未跟踪**：`take_w2(w2); w2...`、`let z=take_w2(w2); w2...`、`take_w2(w2); let h:W2=w2`（Rust E0382）；R22 只记 Use/Aggregate 移动，未记 Call args。
  - **(B) 条件/循环重初始化清 moved 过宽**：`let h=w2; if c { w2=W2(...) } w2...`、`while c { w2=W2(...); c=0 } w2...`（Rust E0382）；线性扫描无条件 `moved.remove`；`if c { let h=w2 } else { w2... }` 为 FP（Rust 允；路径不敏感，报告已列）。
- **处置（D285）**：均为 IR-83 同族 → **IR-83 保持 OPEN [P0]；不新开 IR；不关闭**；**R23+ 覆盖 A/B + ①③ + move 路径敏感（或保守分支 join）；R21 4 FP 保持**；R22 报告加 Lead correction；v56 不变；不预判 v57。

## verify R22（`9b5dc63a`）与 P35b 2A（`f771757f`；D286）：R22 clean 由 Lead 记

- **verify R22**：`9b5dc63a`——29 探针×R21/R22=**58/58**；Rust **29=20 拒+9 允**；11 收口/更正（裸局部 W2/Wn 移出后源再用、`O113(w2)`/元组、读写已移动字段、二次移出、`sa.w=w2`、`sa.arr[0]=w2`、`sa.w.inner=w`、`a=b` 后源再用；**P35b 更正核实：残留②实际已修**）；残留①③ 4 例（`sa.w=sa.arr[0]`、`sa.arr[0]=sa.arr[1]`、`o.w=sa.arr[0].inner`、`a[0]=sa.arr[0].inner`；Rust E0508）；P35b 新 FN A 3 例（调用实参移动未跟踪；E0382）、B 2 例（if/while 重初始化清 moved 过宽；E0382）；路径 FP + R21 4 FP；回归 R21 3 diff 预期、R20..R1/B8/B7 0 diff；R-12 11/11；borrow 152/152。
- **R22 clean（Lead D286）**：门 850.7s/1884；CI `52032601148` success 4/4 attempt1；回填 `9bc74c9f`；P35b `ebe12520`/2A `f771757f`；verify R22 `9b5dc63a` 齐；**IR-83 保持 OPEN、不新开 IR**；R22+ 残留（①③ + A/B + 路径敏感/分支 join）→R23+；v56 不变；不预判 v57。

## R23 收口（23/40）与 P35c 追加（D287）：残留 5/5 + A/B 收口；新残留 C；FP 具体化；IR-83 保持 OPEN

- **R23 收口**：`650a1863`→门尝试1 失败（`sort_heap` 误伤）→`622dd121` 修→**门尝试2 通过（905.1s/1885/0/6/146；QEMU 8/8）**；CI 尝试1 `52035541707` 失败（linux-full+windows-latest `sort_heap`）→`52037024022` success 4/4；回填 `6c0454e1`；AGENTS fix `7766f340`；borrow **153**；测试 **1885**；R-12 11/11；R23 gate 13=5 允+8 拒；R22 10/R21 13/R20 19/R19 12 0 diff；**R23 未 clean**（P35c 报告/verify R23 待）。
- **R23 已修**：①③ 元素来源→字段/元素目标（5 例） + P35b A 调用实参移动（3 例；E0382） + P35b B if/while 重初始化（3 例；E0382）；合法调用移动/入口重初始化/合法移动保持；`sort_heap --check` 0；`real_bench` 定向通过；`b9r23_vec_i64_index_allowed` 允许。
- **新残留 C（P35c；IR-83 同族；→R24+）**：**元素目标 ← 字段来源（同局部源再用）**：`sa.arr[0] = sa.w; …; sa.w.inner.r.bump(1)` → R22/R23 仍允；Rust **E0382**（R23 ① 仅拒 Index 来源→投影目标；字段来源→元素目标未覆盖；源不用 `sa.arr[0]=sa.w` 允；`sa.arr[0]=sa.w.inner`、跨局部 `sa.arr[0]=sb.w` 已拒）；**“残留 5/5”更正为 6/6（含 C）**。
- **FP（→R24+）**：入口块外重初始化 `if/else`、`if` 后、`loop {…break}`、`{…}` 后 `w2…` R23 拒/Rust 允；分支移出/else 用（含 call 移动）R23 拒/Rust 允；R21 4 FP 保持；既存小 FP `return t.0`、`fn f(w: W2) W2 { return w }` 被拒（Rust 允）。
- **处置（D287）**：C 归 IR-83；**IR-83 保持 OPEN [P0]；不新开 IR；不关闭**；R24+ 覆盖 C + 入口块重初始化/路径敏感 + 容器 API 移动 + FP；v56 不变；不预判 v57。

## verify R23（`18a2c67c`）+ R24 进展（`7948b14d`；D289）：R23 clean 由 Lead 记；容器 API FN 确认；C→R24 修复；R24 WIP

- **verify R23**：`18a2c67c`——R23 最终 `622dd121`/回填 `6c0454e1`；门尝试1 `650a1863` 679.5s FAIL（1401/1/5；`real_bench` `sort_heap --check` E-BORROW-CONFLICT：`v:&mut Vec<i64>` 根含 `&mut`→`v[i]` 误伤）→`622dd121` 修→**门尝试2 905.1s/1885 PASS**；CI 尝试1 `52035541707` 失败→**尝试2 `52037024022` success 4/4**；borrow 153/153；R-12 11/11；`real_bench` 定向复跑 1 passed；28 探针×R22/R23=**56/56**；Rust **28=13 拒+15 允**；①③ 元素来源→字段/元素 6 例（E0508）+ A 调用实参移动（E0382）+ B if/while 重初始化（E0382）；R22 探针 9 diff 预期；R21 2 diff 预期；R20..R1/B8/B7 0 diff。
- **P35c 更正核实**：`sa.arr[0]=sa.w.inner` 系类型不匹配；干净 `aw[0]=sa.w.inner` 允；跨局部 `sa.arr[0]=sb.w` 源不用允、源再用拒；**C 仅同局部**；残留计数 5/5→6/6。
- **新确认 FN（→R25+）**：**容器 API 移动未跟踪**——`vec_push(vv,w2); w2` 源再用 R23 仍允（Rust E0382；合法 `vec_push`+读 `vv[0]` 允；R24 报告 ack 为 FP→R25+）；R24 仅覆盖 C（元素目标←字段来源，同/跨局部源再用）+ CFG 路径敏感 may-moved；容器 API（VecPush/VecSet/HashMapInsert 等）仍 FP→R25+。
- **R24 进展**：fix `7948b14d`；报告 `b9-r24-path-sensitive-field-move-2026-12-27.md`；C 收口 + CFG 路径敏感（分支/循环/join/`loop` 重初始化 FP 收窄）；测试 1886；borrow 154；**R24 未 clean/门/CI 待**；仍 FP：R21 4、`return t.0`/`return w`、容器 API、块序线性/复杂路径、部分 Rvalue 变体保守忽略；IR-83 保持 OPEN、不新开 IR；v56 不变。

## R24 收口（24/40）与 P35d 追加（D290）：C + CFG 路径敏感收口；字段路径线性 FP (a)(b)(c)；IR-83 保持 OPEN

- **R24 收口**：`7948b14d`/回填 `425bf856`；门 **871.4s/1886 PASS**；CI `52039860571` success 4/4；borrow **154/154**；R-12 11/11；`real_bench` 定向通过；R24 gate 12=7 允+5 拒（8 变化）；`b9r24-probe` 5 变化；R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；**R24 未 clean**（P35d 报告/verify R24 待）；B9 **24/40**；R25 WIP。
- **R24 已修**：C 元素目标←字段来源（同局部源再用）0→1（`sa.arr[0]=sa.w; …; sa.w…`；E0382）；目标/兄弟字段使用保持允；CFG 路径敏感收窄：双分支/join/`loop`/分支互斥（含 call）/`if c { return 1 } else { w2=… } w2…` 等 R23 拒→R24 允；`while`/`loop`/分支移出后 join 使用等仍拒（Rust E0382 一致）；无新 FN。
- **P35d 新 FP（同族；R24 拒/Rust 允；→R25+）**：字段路径按块序线性/重初始化未清字段——(a) `if c { sa.arr[0]=sa.w } else { sa.w.inner.r.bump(1) }`；(b) `if c { sa.arr[0]=sa.w } else { sa.arr[0]=sa.w }`（两分支各移一次、无再用）；(c) `sa.arr[0]=sa.w; sa.w=W2(…); sa.w.inner.r.bump(1)`（重写已移动字段本身后使用；写入允许但后续使用仍拒）。
- **处置（D290）**：均为 IR-83 同族 → **IR-83 保持 OPEN [P0]；不新开 IR；不关闭**；R25+ 覆盖字段路径线性/重初始化 FP (a)(b)(c) + 容器 API FN + R21 4 FP + `return t.0`/`return w`；v56 不变；不预判 v57。

## verify R24（`3135f624`；D292）：R24 clean 由 Lead 记；C 收口 5 + CFG 6 确认；容器 API FN 仍残留

- **verify R24**：`3135f624`——R24 `7948b14d`/回填 `425bf856`；门 871.4s/1886 PASS；CI `52039860571` success 4/4；borrow 154/154；R-12 11/11；`real_bench` 定向复跑 1 passed；29 探针×R23/R24=**58/58**；Rust **29=11 拒+18 允**；C 收口 5（`sa.arr[0]=sa.w` 后源再用、`o.w=sa.w` 后源再用；跨局部源再用对齐拒）；CFG FP 收窄 6（分支互斥/双分支重初始化/join/`loop`/call 分支/双分支移出）；保持拒 6、合法保持 9；R23 28 探针 5 diff 预期、R22 29 探针 1 diff 预期；R21 21/R20 19/R19 12/R18 13/R17 13/R16 13/R15 22/R14 24/R13 22/R12 20/R11 19/R10..R1、B8 171、B7 55/54/66 全 0 diff。
- **残留/FP→R25+**：**容器 API FN** `vec_push(vv,w2); w2` 再用（R24 仍允；Rust E0382；合法 `vec_push`+读 `vv[0]` 允）；字段路径线性/复杂路径；R21 FP 保持；`return t.0`/`return w` 结构性 FP；**IR-83 不关闭、不新开 IR**。
- **R24 clean（Lead D292）**：门/CI/回填/P35d `7e682e8f`/verify R24 `3135f624` 齐；**B9 24/40**；R25 WIP；v56 不变；不预判 v57。

## R25 收口（25/40）与 P35e 追加（D295）：R21 4 FP + a/b/c + 裸局部容器 API 收口；容器 API 字段/元素来源 FN (A–E)→R26+

- **R25 收口**：`c91b5f27`/回填 `5325e630`/AGENTS fix `2f3bc8f6`；门 820.3s/1887 PASS；CI `52043234024` success 4/4；borrow 155/155；R-12 11/11；R24 gate 12/R23 13/R22 10/R20 19/R19 12 0 diff；R21 13 仅 4 变化（4 FP 修复）；b9r25-probe 20:8 变化；**R25 未 clean**（P35e 报告/verify R25 待）；**R26 WIP**；B9 25/40。
- **R25 已修（P35e 核）**：R21 4 FP（字段/元组部分移动 `let h=sa.w.inner`/`sa.w`/`w2.inner`/`t.0` 允；源再用/祖先/根/二次移出拒）；P35d a/b/c（分支互斥字段/两分支各移/字段重初始化后使用→允；branch join/单分支重初始化→拒）；容器 API 裸局部 `vec_push`/`vec_set`/`vec_insert` 源再用拒；`*r` 移出/元素来源局部移动拒；无新 FN。
- **P35e 新残留 FN（IR-83 同族；R25 仍允；Rust 拒；→R26+；按 D293 直接写）**：**容器 API 字段/元素来源实参未跟踪**：(A) `vec_push(vv, sa.w); …; sa.w…`（E0382）；(B) `vec_push(vv, sa.w.inner)`（`Vec<Wn>`）后源再用（E0382）；(C) `vec_push(vv, sa.arr[0])`（元素来源入容器；Rust E0508，源不用也拒=FN/别名）；(D) `vec_set(vv,0,sa.w)` 后源再用（E0382）；(E) `vec_insert(vv,0,sa.w)` 后源再用（E0382）。根因：容器 API 仅跟踪裸局部值聚合；字段/元素来源实参未跟踪；R21 ① 不覆盖容器内建调用。源不用时合法 push/set（字段/裸局部）允。
- **FP（ack）**：R21 ① 实参/聚合字段投影来源 `take_wn(sa.w.inner)`、`(sa.w.inner,5)` 仍拒（Rust 允）；`return t.0`/`return w` 返回引用 GAP。
- **处置**：A–E 归 IR-83；**IR-83 保持 OPEN、不新开 IR、不关闭**；R26+ 覆盖容器 API 字段/元素来源实参跟踪；R25 未 clean；verify R25/P35e 报告待；v56 不变；不预判 v57。

## R26 收口（26/40）与 P35f 追加（D300）：A–E + R21 ① 全部收口验证；无新残留 FN；R25/R26 待 clean；R27 待

- **R26 收口**：`58bb550b`/回填 `0dbc5d5b`/AGENTS `33d57227`；门 796.1s/1888 PASS；CI `52045956329` success 4/4；borrow 156/156；R-12 11/11；R25 gate 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；b9r26-probe 5 变化；R25→R26 探针：A–E 6 变化、R21 ① 2 变化；**R26 未 clean**（P35f 报告/verify R25/R26 待）；**R27 待**；B9 26/40。
- **P35f（R26 复核）**：R26 保守部分收口通过；**P35e A–E 容器 API 字段/元素来源 + R21 ① 实参/聚合字段部分移动全部收口验证**（`vec_push/vec_set/vec_insert` 字段来源复用/元素/解引用来源入容器/`Vec<Wn>` 字段复用→拒；`take_wn(sa.w.inner)`/`(sa.w.inner,5)`/`O2(sa.w)`/`take_w2(t.0)` 允；源再用/祖先/根/同语句重复移出→拒；元素/解引用进实参/容器保持拒；字段/容器 CFG 重初始化与子字段重初始化对照）；33 例探针与 Rust 一致；**无新残留 FN**。
- **残留 ack→R27+**：`return t.0`/`return w` 返回引用 GAP；`VecExtend`/`VecGet`/`HashMapGet` 等未跟踪；复杂/循环重初始化；闭包 env 字段；R21 ① 元素/解引用保持正确拒；R25/R26 未 clean；verify R25/R26 待；P35f 报告随后写。
- **处置**：**IR-83 保持 OPEN、不新开 IR、不关闭**；R27+ 覆盖上述残留；v56 不变；不预判 v57。

- **P35f 报告入库（D300 补充）**：`5c4ea5c7`（`docs/l9.5/independent-review-p35f-b9-r26-2026-12-27.md`）；R27 WIP；verify R25/R26 待；残留 ack 补充：**HashMap 字段来源未独立验证**；IR-83 OPEN、不新开/不关闭；v56。

## verify R25–R26 批次（`7fecac60`；D301）：R25/R26 clean 由 Lead 记；IR-83 仍 OPEN；残留→R27+

- **verify**：`7fecac60`（task-107；D293 每 2 轮一批）——R25 `c91b5f27`/回填 `5325e630`：门 820.3s/1887 PASS；CI `52043234024` success 4/4；borrow 155/155；R-12 11/11；`real_bench` 1 passed；30 探针×R24/R25=60/60；Rust 30=12 拒+18 允；R21 4 FP + P35d a/b/c + 容器裸局部 FN 修复；保持拒 11/合法 10；回归 R24 3/R23 3/R22 2/R21 4 diff、其余 0。
- **R26**：`58bb550b`/回填 `0dbc5d5b`；门 796.1s/1888 PASS；CI `52045956329` success 4/4；borrow 156/156；R-12 11/11；`real_bench` 1 passed；30 探针×R25/R26=60/60；Rust 30=13 拒+17 允；P35e A–E + R21 ① 修复；保持拒 6/合法 11；回归 R25 1 diff（R21 ① FP 修复）、其余 0；无新残留 FN。
- **IR-83 保持 OPEN [P0]、不新开 IR、不关闭**；残留 ack→R27+：return-ref GAP（`return t.0`/`return w`）、`VecExtend`/`VecGet`/`HashMapGet` 未跟踪、复杂/循环重初始化、闭包 env、**HashMap 字段来源未独立构造验证**；v56 不变；不预判 v57。
- **R25/R26 clean（Lead D301）**：门/CI/回填/P35e `91a797bd`/P35f `5c4ea5c7`/verify `7fecac60` 齐；**B9 26/40**；R27 WIP；R28–R40 待。

## R27 收口（27/40）与 P35g 追加（D304）：vec_get 值聚合元素 + Format/Print 字段读取收口；无新残留 FN；R27 未 clean；R28 待

- **R27 收口**：`5037e4ca`/回填 `e91b498e`/AGENTS fix `5d5b83d3`；门 895.4s/1889 PASS；CI `52048421279` success 4/4；borrow 157/157；R-12 11/11；R26 gate 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R27 gate 11=6 允+5 拒；b9r27-probe 3 变化；**R27 未 clean**（P35g 报告/verify R27 待）；**R28 待**；B9 27/40。
- **P35g（R27 复核）**：R27 保守部分收口通过；**vec_get 值聚合元素**（Vec<W2>/Vec<Wn>/Vec<(W2,i64)>；使用/忽略/实参/格式化）0→1 拒（Rust E0507）；`Vec<i64>` vec_get、`vec_remove`/`vec_pop` 聚合、`&mut *vec_get` 正确重借用保持允；**Format/Print 字段读取**：字段移出/实参移动/容器写入/整 w 移出后 print 0→1 拒；目标/兄弟/重初始化后/分支互斥/纯调用移出保持允；`take_wn(sa.w.inner)` 后再格式读、`take_w2(vec_get(vv,0))` 拒；29 例探针与 Rust 一致；**无新残留 FN**。
- **FP ack→R28+**：`let z: i64 = vec_get(vv,0).inner.r.a` 读字段/格式化读仍拒（Rust 允；Man 按 VecGet 复制整聚合保守拒）；`return t.0`/`return w` 返回引用 GAP；`VecExtend`/`VecGet` 嵌套/`HashMapGet` 未跟踪；复杂重初始化；闭包 env 字段。
- **处置**：**IR-83 保持 OPEN、不新开 IR、不关闭**；R28+ 覆盖上述 FP/GAP；R27 未 clean；verify R27/P35g 报告待；v56 不变；不预判 v57。

- **P35g 报告入库（D304 补充）**：`24efdd55`（`docs/l9.5/independent-review-p35g-b9-r27-2026-12-27.md`）；R27 保守通过、无新残留 FN；`A27_vec_get_ref_ok` 探针无效已记录（正确重借用形式允）；R28 WIP；verify R27 待；IR-83 OPEN、不新开/不关闭；v56。

## P35h/R28 预报告（门/CI/回填待；D306 待）：`vec_extend` 聚合切片收口；闭包整根 env FP 细化→R29+

- **R28 修复**：`f0c8a803`（门已完；CI/回填待；**R28 未 clean**；R29 未动）；`vec_extend(v1,&sa.arr)`/`&sw.arr`（W2/Wn 字段切片）、本地 `[Wn;2]`、`&v2`（Vec<W2>）0→1 拒（E0507/E0508）；`&sa.arr` 忽略亦拒；`vec_extend(v1,v2)`（Vec 值）保守拒（复制语义；Rust extend 移动允）；标量 `&si.a`/`&local [i64;2]`/`&[1,2]` 允；闭包正常读/其他根允；移出后源读/先捕获后移出/arg-move 后源读拒；无新 FN；R-12 11/11；borrow 158/158；R27 gate 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R28 gate 10=4 允+6 拒（4 变化 0→1）；b9r28-probe 2 变化。
- **新 FP/边界（→R29+）**：闭包整根 env——`sa.arr[0]=sa.w` 后闭包读**目标** `sa.arr[0]` **及兄弟** `sa.arr[1]` R28 均拒（Rust 2021 不相交捕获允）；报告仅列目标；**兄弟/arg-move 后读同属该 FP 类**；`vec_extend(v1,v2)` 值传递保守拒；`return t.0`/`return w` GAP；Vec-of-agg/复杂重初始化/闭包 env 其余→R29+。
- **状态**：B9 27/40（R28 未 clean；门已完、CI/回填待；P35h 报告待回填后写）；verify R27/R28 待；R29 未动；IR-83 OPEN v56；不新开/不关闭；不预判 v57。

## verify R27（`da260a35`；D307）：R27 clean 由 Lead 记；R28 仍待 CI；IR-83 保持 OPEN

- **verify R27**：`da260a35`（task-107）——R27 `5037e4ca`/回填 `e91b498e`；门 895.4s/1889 PASS；CI `52048421279` success 4/4 attempt1（私仓后经本机已存 git 凭据查询；令牌未打印/未落盘）；borrow 157/157；R-12 11/11；`real_bench` 1 passed；28 探针×R26/R27=56/56；Rust 28=10 拒+18 允；回归 R26 30/R25 30/R24 29/R23 28/R22 29/R21 21/R20 19/R19 12/R18 13/R17 13/R16 13/R15 22/R14 24/R13 22/R12 20/R11 19/R10..R1、B8 171、B7 55/54/66 全 0 diff。
- **R27 收口核**：`vec_get` 值聚合元素 4 例（Vec<W2> 忽略/使用、Vec<Wn>、`take_w2(vec_get(vv,0))`；E0507）；Format/Print 字段读取 2 例；合法保持：未移动/目标/兄弟格式读、标量 vec_get、vec_remove/pop、`Vec<&mut i64>` 重借用、`vec_push(vv,sa.w)` 源不用；保守 FP `vec_get(vv,0).inner.r.a` 读→R28+；A27 无效探针已核实。
- **R27 clean（Lead D307）**：门/CI/回填/P35g `24efdd55`/verify `da260a35` 齐；**B9 27/40 clean**；R28 未 clean（CI linux-full 磁盘满；清盘修复 `2f97fb82` 运行中）；R29 未起；IR-83 OPEN v56；不新开/不关闭；不预判 v57。

## R28 收口（28/40）与 P35h 2A（D309）：R28 回填 `5ffd80d2`；门 929.2s/1890；CI 清盘后 52055687562 4/4；待 verify R28 clean；R29 未起

- **R28 收口**：`f0c8a803`/回填 `5ffd80d2`/AGENTS fix `5a5e08cf`；门 929.2s/1890 PASS（QEMU 8/8；contract-all warn=1）；CI 清盘修复 `2f97fb82` → run `52055687562`（`41b8d0ff`）success 4/4；`f0c8a803` run `52051057658` 失败保留（Windows DAP 偶发 + linux-full 磁盘满/LLVM；attempt3 `No space left on device`；D306）；**R28 未 clean**（verify R28 待；P35h 2A c1318172 已入库）；**R29 未起**（12:35 观察无 WIP）；B9 28/40。
- **P35h 2A**：`c1318172`——并入 R28 §6/D308；R28 保守部分通过；`vec_extend` 聚合切片收口；闭包边界一致；无新 FN；FP：闭包整根 env 目标+兄弟+arg-move 后读（Rust 2021 允）→R29+；`vec_extend(v1,v2)` 值传递保守；return-ref GAP；Vec-of-agg/复杂重初始化/闭包 env 其余。
- **处置**：IR-83 OPEN v56、不新开/不关闭；R28 待 verify R28 后 clean；R29+ 覆盖 FP/GAP；v56 不变；不预判 v57。

## P35i/R29 预报告（D311）：P35g FP `vec_get(vv,0).inner.r.a` 收口；无新 FN；R29 CI windows DAP 偶发未 clean；R30 未起

- **R29 修复**：`9f29ef6b`（门 10=5 允+5 拒；b9r29-probe 16（6 变化）；R-12 11/11；borrow 159；R28 gate 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff）；**P35g FP 修复验证**：`vec_get(vv,0).inner.r.a` 读/格式化/`+1`/共享标量引用/实参/return/if/两次读/tuple/`Vec<Wn>` 读 R28 1→R29 0（Rust 允）；绑定整体/字段、`take_wn(vec_get(...))`、`vec_get(...).inner.r.bump`、`&mut *vec_get(...)`、写标量、无使用、复制 `&mut`、format 整体保持拒；**无新残留 FN**。
- **保守 FP→R30+**：`vec_get(vs,0).arr[0].inner.r.a`（字段后 Index）拒（Rust 允）；`vec_get(...).inner.r.bump`/`&mut *vec_get`/写标量拒（Rust 允；复制 &mut 保守）；闭包整根 env；`return t.0`/`return w` GAP；Vec-of-agg/HashMapGet/复杂重初始化。
- **R29 CI**：run `52059086531`（`9f29ef6b`）failure，但**仅 windows-latest DAP 偶发**：`dap_pause_during_step_in_into_long_call_then_continue`（`dap.rs:15998`；106 passed; 1 failed）；linux-full **success**、ubuntu/arm success；同族偶发（R28 attempt1/R22 P-18/R13 attempt1）；**R29 未 clean**，需重跑 windows/新 run；新 run `52060732333`（`f1c06c70`）in progress。
- **状态**：B9 28/40；R28 未 clean（verify R28 待）；R29 未 clean（CI 重跑/回填待；P35i 报告待）；R30 未起；IR-83 OPEN v56、不新开/不关闭；D310 命名无异议；不预判 v57。

- **R29 CI 补充（D311）**：R29 代码已有绿 CI——`f1c06c70`（含 `9f29ef6b` R29 修复 + D310）run `52060732333` **success 4/4**；`1a26b2d8` run `52060903034` 仅 windows-latest 失败，为 **`boot_image_runs_the_man_kernel_in_long_mode`（`crates/lanc/tests/boot.rs:272`；9 passed/1 failed）QEMU 启动偶发**（非 DAP、非 R29 代码）；`9f29ef6b` run `52059086531` attempt2 windows in_progress；**R29 回填仍 ⏳、未 clean**；R30 未起；R28/R29 verify 待。

## R29 收口（29/40）与 P35i 复核（D312）：回填 `7cad988a`；门 928.6s/1891；CI attempt2 52059086531 4/4；R29 未 clean；R30 待

- **R29 收口**：`9f29ef6b`/回填 `7cad988a`/AGENTS fix `77754499`；门 928.6s/1891 PASS（QEMU 8/8）；CI attempt2 `52059086531` 4/4 + `f1c06c70` run `52060732333` 4/4；attempt1 windows DAP 偶发保留；borrow 159/159；R-12 11/11；R28 gate 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R29 gate 10=5 允+5 拒；b9r29-probe 16（6 变化）；**R29 未 clean**（verify R29 待；P35i 报告待）；**R30 待**；B9 29/40。
- **P35i 复核（代码层）**：P35g FP `vec_get(vv,0).inner.r.a` 读/格式化/+1/共享标量引用/实参/return/if/两次读/tuple/`Vec<Wn>` 读 R28 1→R29 0；绑定整体/字段、`take_wn(vec_get(...).inner)`、`take_w2(vec_get(...))`、`vec_get(...).inner.r.bump`、`&mut *vec_get`、写标量等保持拒；索引读保持允；无新残留 FN。
- **保守 FP→R30+**：`vec_get(vs,0).arr[0].inner.r.a`（字段后 Index）；`vec_get(...).inner.r.bump`/`&mut *vec_get`/写标量（复制 &mut 保守）；闭包整根 env；return-ref GAP；Vec-of-agg/HashMapGet/复杂重初始化/闭包 env 其余。
- **处置**：IR-83 保持 OPEN v56、不新开/不关闭；R29 待 verify clean；R28 待 verify clean；R30 待；不预判 v57。

- **P35i 报告入库（D312 补充）**：`9911e336`（`docs/l9.5/independent-review-p35i-b9-r29-2026-12-27.md`）；R29 保守通过、无新 FN；37 例探针与 Rust 一致；R28/R29 未 clean（verify 待）；R30 WIP（`l-borrow/check.rs` 修改中，未收口）；IR-83 OPEN、不新开/不关闭；v56。

## verify R28–R29（`16839a90`；D313）：R28/R29 clean 由 Lead 记；B9 29/40 clean；R30（P35 最后一轮）WIP；IR-83 仍 OPEN

- **verify**：`16839a90`（task-107；每 2 轮一批）——R28 `f0c8a803`/回填 `5ffd80d2`：门 929.2s/1890 PASS；CI `52055687562`（`41b8d0ff`）4/4；borrow 158/158；R-12 11/11；real_bench 通过；25 探针×R27/R28=50/50；Rust 25=7 拒+18 允；`vec_extend` 聚合切片 4 例收口；闭包边界一致；回归 R27 28..R1/B8/B7 0 diff。R29 `9f29ef6b`/回填 `7cad988a`：门 928.6s/1891 PASS；CI attempt2 `52059086531` 4/4 + `f1c06c70` `52060732333` 4/4；borrow 159/159；R-12 11/11；real_bench 通过；24 探针×R28/R29=48/48；Rust 24=5 拒+19 允；`vec_get` 共享标量读链 5 例收口；回归 R28 25 1 diff（FP 修复）/R27 28 1 diff、其余 0；无新残留 FN。
- **R28/R29 clean（Lead D313）**：门/CI/回填/P35h `1a0c1830`/2A `c1318172`/P35i `9911e336`/verify `16839a90` 齐；**B9 29/40 clean**；R21–R29 clean；R30 WIP（`2a3996de`：`vec_get` 只读链 Index 读，P35 最后一轮；门/CI/回填/P35j 待）；R31–R40 待。
- **残留 ack→R30+**：闭包整根 env FP；`vec_get` 字段后 Index/可变 bump；`vec_extend(v1,v2)` 保守；return-ref GAP；嵌套 `Vec<Vec<W2>>`/HashMapGet；复杂重初始化；未覆盖 Rvalue；**IR-83 保持 OPEN、不新开/不关闭**；v56 不变；不预判 v57。

- **P35h/P35i 2A 入库（D313 补充）**：`89376923`——并入 verify R28–R29 `16839a90`；P35h/P35i 与 verify 一致；R28/R29 clean（D313）保持；**R30 门运行中**（`2a3996de`；`vec_get` 只读链 Index 读；P35 最后一轮）；R30 未 clean；P35j/P35 终稿待 R30；v56。

## P35j/R30 预报告（D314）：P35i FP 收口、无新 FN；R30 门已完；CI 绿已见 0d5d9356/89376923；回填待；P35 终稿待 R30 clean/verify

- **R30 修复** `2a3996de`（P35 最后一轮）：`vec_get(vv,0).arr[0].inner.r.a` 读/格式化/`+1`/共享标量引用/实参/return/第二元素/直接字段/动态下标/两次读/读后 remove/写后读 R29 1→R30 0（Rust 允）；`ix[1]`/`w.inner.r.a` 保持允；绑定元素聚合/整体/字段聚合、传参、`bump`、`&mut *vec_get`、写元素/标量数组、无使用、`arr` 整体、format 整体、复制 `&mut`、读后再整体绑定保持拒；R29 gate 10/R28 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R30 gate 10=5+5；b9r30-probe 2 变化；30 例与 Rust 一致；**无新残留 FN**。
- **门/CI**：门已完 **13:56:40**（回填 ⏳）；CI 绿已见 `0d5d9356` run `52065047575` **4/4**、`89376923` run `52065010855` **4/4**（均含 R30 代码）；`2a3996de` run `52064220697` attempt2 windows in_progress（linux/ubuntu/arm success）；`7e0dbbee` run `52064918161` failure（未查；非 R30 代码；可能 windows 偶发）；**R30 未 clean/回填待**；**R31–R40 待（P36）**。
- **FP/边界→R31+（P36）**：`vec_get(...).arr[0].inner.r.bump`/`&mut *vec_get`/写 `vec_get(...).arr[0].inner.r.a = 9`（复制 &mut 保守）；闭包整根 env；`vec_extend(v1,v2)` 值传递保守；return-ref GAP；Vec-of-agg/HashMapGet/VecExtend/复杂重初始化/闭包 env 其余；`HashMapInsert`/`HashMapGetOrInsert` 字段来源仍未独立验证。
- **状态**：B9 29/40 clean；R30 未 clean；R31–R40 待（P36）；P35j/P35 终稿待 R30+verify R30；IR-83 OPEN v56、不新开/不关闭；不预判 v57。

- **P35j 报告入库（D314 补充）**：`d82aa4ba`（`docs/l9.5/independent-review-p35j-b9-r30-2026-12-27.md`）；R30 代码层通过、无新残留 FN；**非终稿**；P35 终稿待 R30 回填/verify R30/Lead clean；R30 §6 回填仍 ⏳；`2a3996de` run `52064220697` attempt2 windows 仍 in_progress（13:58→14:18；linux/ubuntu/arm success）；CI 绿已见 `0d5d9356`/`89376923` 4/4；R30 未 clean；R31 未起；IR-83 OPEN、不新开/不关闭；v56。

## R30 收口（30/40）与 P35j 2A（D315）：回填 `2b6f35ea`；门 967.2s/1892；CI attempt2 52064220697 4/4；P35 终稿待 verify R30；R31–R40 属 P36

- **R30 收口**：`2a3996de`/回填 `2b6f35ea`/hash fix `aca2be32`/P35j 2A `f4b4f19a`；门 967.2s/1892 PASS（QEMU 8/8；contract-all warn=2）；CI attempt1 windows DAP 偶发→attempt2 `52064220697` 4/4；`0d5d9356`/`89376923` 4/4 含 R30 代码；borrow 160；**R30 未 clean**（verify R30 待）；**P35=B9 R21–R30 完成、终稿（10/10）待 verify R30/Lead clean**；**R31–R40 属 P36**（14:22 未起）；B9 30/40。
- **P35j 2A**：R30 代码层结论不变——P35i FP 读链收口；无新残留 FN；FP/ack→R31+/P36（`vec_get` 可变/写、闭包整根 env、`vec_extend` 值传递、return-ref、Vec-of-agg/HashMapGet/复杂重初始化、HashMap 字段来源未验证）；IR-83 OPEN、不新开/不关闭。
- **状态**：B9 30/40；R21–R29 clean；R30 待 verify clean；P35 终稿待；R31–R40 P36；v56 不变；不预判 v57。

## verify R30（`ba776101`；D316）：R30 clean 由 Lead 记；P35 R21–R30 verify 10/10；P35 终稿待；R31–R40 属 P36

- **verify R30**：`ba776101`——R30 `2a3996de`/回填 `2b6f35ea`/hash fix `aca2be32`；门 967.2s/1892 PASS；CI attempt2 `52064220697` 4/4；23 探针×R29/R30=46/46；Rust 23=5 拒+18 允；P35i FP 收口（Index 读/格式化/+1）；合法 11；保持拒 5（E0507）；回归 R29 1 diff 预期（FP 修复）/其余 0 diff；borrow 160/160；R-12 11/11；real_bench 20.22s；**无新 P0/新 IR/新残留 FN**；写探针 `E-NOT-A-PLACE` 结构规则（非 FN/普通 FP；→R31+ ack）。
- **R30 clean（Lead D316）**：门/CI/回填/P35j `d82aa4ba`/2A `f4b4f19a`/P35j 2A `1c013655`/verify `ba776101` 齐；**B9 30/40 clean（R21–R30 clean）**；**P35=R21–R30 verify 10/10**；**P35 终稿（10/10）待 independent 出**；**R31–R40 属 P36（R31 WIP；P36 tasks 110–112 建）**。
- **残 FP/ack→R31+/P36**：`vec_get` 可变 bump/写、闭包整根 env、`vec_extend(v1,v2)` 值传递、return-ref GAP、Vec-of-agg/HashMapGet/复杂重初始化、HashMap 字段来源未独立验证；IR-83 保持 OPEN、不新开/不关闭；v56 不变；不预判 v57。

## P36/R31 预报告（D318）：闭包 env 精确捕获（P35h/P35j FP 收口）；无新 FN；新 FP 捕获后移出不相交字段/嵌套闭包/FnMut→R32+；R31 未 clean

- **R31 修复** `4bd0e45c`（P36 首轮）：闭包 env 精确捕获（按闭包体字段路径；Rust 2021 不相交捕获）——`sa.arr[0]=sa.w` 后闭包读目标 `sa.arr[0]`/`sa.arr[1]`/format→允（R30 拒→R31 允）；`let h=sa.w.inner` 后闭包读 `sa.arr[0]`/`sa.w.r.a`→允；target+其他根、共享标量引用、目标作实参→允；源读/源+目标/捕获后移出被捕获 arr/`take_sa(sa)` 整根/`take_wn(sa.w.inner)`/elem 绑定/源写→保持拒（Rust E0382/E0505/E0506/E0507 一致）。
- **回归/证据**：R30 gate 10/R29 10/R28 10/R27 11/R26 20/R25 20/R24 12/R23 13/R22 10/R21 13/R20 19/R19 12 0 diff；R31 gate 9=4 允+5 拒；b9r31-probe 11（4 变化）；旧探针仅闭包 FP 5 例 1→0；28 例与 Rust 一致；**无新残留 FN**。
- **新保守 FP→R32+**：**捕获后移出不相交字段**——`let f=|| sa.arr[0].inner.r.a; let h=sa.w.inner; f()` R31 拒（Rust 允；报告「捕获后移出」过宽，仅被捕获字段移出才 E0505/E0506）；**嵌套闭包** `|| { let g=|| sa.arr[0]...; g() }` 拒（Rust 允）；**闭包内写目标/FnMut** 拒（Rust 允；既有 check_closure_mut_capture）；`&[W2;2]` 索引/闭包无返回类型为探针构造/现有语法限制（非 R31 回归）。
- **状态**：R31 门已完（§6 回填/CI 待）；**R31 未 clean**；**R32 未起**；P36a 待 R31–R32 批次；verify R31 待；B9 30/40；docs task-109 WIP（未提交）；IR-83 OPEN v56、不新开/不关闭；不预判 v57。

- **D325 新确认 FN（IR-83 同族；2026-12-27 15:3x；独立复核）**：闭包体内“元素来源”按值复制/移出未被拒（Man 允 / Rust E0507/E0508）；例：`let f=|| -> i64 { return take_wn(sa.arr[0].inner) }; f()`、`|| take_w2(sa.arr[0])`、`if take_wn(sa.arr[0].inner)>0`、`print("@{take_wn(sa.arr[0].inner)}")`、`take_o2(O2(sa.arr[0]))`、元组 `(sa.arr[0].inner,1i64)`、嵌套闭包、捕获后移出后 `take_w2(sa.arr[0])`；至少 R24–R32 预存，R32 构建实测；**闭包外同一写法已正确拒**（R21 ①/E-BORROW-CONFLICT）；非 R31/R32 回归；根因疑似闭包体 MIR 的 Index 被拆成 temp/字段，R21 ① 元素来源检查未覆盖闭包体/`cap.arr[…]` 链。**矩阵“截至 R32 无已确认 FN”更正为 FN=1 族**；**必须 R34–R36 内修**（R34 当前仅 borrow_soundness 测试，需 check.rs）；独立/verify 复现+核修复；**不 clean 直到修好+CI**；IR-83 保持 OPEN；不新开 IR；P0 不 waiver；冻结 FP 不包含 FN。

- **D332 新确认 FN-2（IR-83 同族 aliasing；真实运行时别名；预存 R24–R35；非 R35 回归；2026-12-27 16:0x 独立复核）**：FnOnce 闭包可重复调用/可复制（`let g=f`）→ 同一含 `&mut` 聚合被重复移出→两个独占别名。实测：`let f=|| -> i64 { vec_push(vv, sa.w); return 0i64 }; f(); f();` → `--run` `a0=33 a1=33 b1=99`（vv[0]/vv[1] 同指一个 `&mut Pair`；写 vv[0] 后 vv[1] 变 99）；Rust E0382；`let g=f; f(); g()` 同；`|| take_w2(sa.w); f(); f()` 同；只读闭包两次调用允对齐；单次调用正常；R35 构建 `d07cb22b` 实测；**根因**：FnOnce 闭包调用不消费闭包、闭包变量可复制（env 每次调用复制字段含 &mut）。**Lead 判定：IR-83 同族，不新开 IR/P0 族；P0 不 waiver；必修（优先 R36，否则 P36c）；修好+CI 前不 clean；IR-83 OPEN；矩阵 2D 记录；R34 起 FN=0 更正为 FN=2 族（D325 已修，FnOnce 未修）**。修法：闭包调用后标记已消费；`let g=f` 移动并标记 f 已移；调用已消费/已移闭包拒；回归只读闭包两次调用/单次 move 闭包/`let g=f; g()`/两闭包移同字段。

- **D333 矩阵 2D / FN-2 处置**：`bcd84427` 独立确认 `rt_dc_push`/`rt_dc_copy` 运行时别名（`a0=33 a1=33 b1=99`；Rust E0382）；R35 A29 修复独立复核零回归；**R36 波末门在 R35 树运行（不含 FN-2 修）→ P36b 不 clean**；**FN-2 必修移至 P36c 首轮 R37**；修好+CI 4/4 前不 clean；IR-83 OPEN；FN=2 族；不新开 IR/P0 族；P0 不 waiver。

- **D344 R38 残留 FN（A43 同族；IR-83 同族；真实运行时别名；R37–R38 预存；非 R38 回归）**：FnA 外层闭包内同一可消费内层闭包调用两次（`let f=...vec_push...; let g=||{let a=f(); let b=f(); a+b}; g()` → `--run a0=33 a1=33 b1=99`）；FnB 别名链后嵌套（`let f=...; let g=||f(); let x=g; let h=||x(); h(); h()` → `a0=33 a1=33 b1=99`）；Rust E0382；根因=闭包体内可消费 cap 使用未计数 + 别名/嵌套不动点未合并；**Lead：IR-83 同族、不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；R39/R40 必修；FN-OPEN 0 更正为 FN-OPEN≥2 族；修好+CI 前不 clean**；独立/verify 复现+核修。

- **D372 B10-R12 A57（Lead 判 FN；IR-83 同族；非 B9；B10 14+ 必修）**：A18d/A18h FnMut 闭包 env 持 `&mut p5`，外部又写 `p5.a`；Man 允（run=9/18）、Rust E0506；**Lead 按 FN 处理（不是 FN-DIFF）**：运行时顺序写通过不证明双 `&mut` 别名安全；IR-83 同族、不新开 IR/P0 族；IR-83 OPEN；P0 不 waiver；B10 14+ 优先修复/收紧或给可验证安全模型+independent/verify 复核后再议；不写成安全；B10 非 B9；B9 clean 36/40 不变；FN-OPEN（B10）>0；不预判 v57。
