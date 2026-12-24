# B7-R5：元素/聚合借用族边界回归固化 + 保守口径记录（2026-12-25 凌晨；**非语义变更**）

> **状态**：回归测试/文档完成；全量门/CI 见 §5（回填）；**无新 P0/IR**（B7-R1..R4 的 IR-48/49/50/51 候选仍待 Lead/independent 登记与复核；无新语义改动）；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1..R5 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：仅 `crates/lanc/tests/borrow_soundness.rs`（+1 测试；**`crates/l-borrow` 未改**）；测试 **1806→1807**；`borrow_soundness` 74→**75**；`checks` 406 不变。

## 1. 为什么是边界固化轮
B7-R1..R4 已修「元素/聚合借用生命周期」族 4 个 P0 候选（IR-48..51），同时探测出若干 **保守拒绝**（rustc 允或拒）与 **安全保守允许**（rustc 拒、Man 允且安全）边界。若后续精度轮误改这些边界，可能重新引入 FN/FP。本轮把它们锁成回归 + 文档，明确「已知保守」与「允许」口径；不做语义变更（避免在 IR 待复核期间追加风险）。

## 2. 锁定用例（`element_borrow_boundary_conservative_and_allowed`；6 拒 + 6 允）
**保守拒绝（当前 Man 拒；不声称全与 rustc 一致）**
| 用例 | Man | rustc | 说明 |
|---|---|---|---|
| 数组字段整体替换 `sa.a=[&mut y,&mut w]` while q（K14/S4） | 拒（`&mut y` 重复诊断） | 允 | **保守 FP**（非本轮引入；静态映射 stale：q 早于替换创建却被解析到新 y；待后续精度轮） |
| q 在替换前创建 + 替换后写旧根 z1（T1） | 拒 | 拒 | 方向一致；Man 理由为静态映射保守（误报 `&mut y` 重复） |
| q 在替换前创建 + 替换后写新根 y（T2） | 拒 | 拒 | 同上 |
| 经 `&mut SV` 引用写容器 `r.v=sb.v` while q（M7） | 拒 | 拒 | R3/R4 覆盖 |
| `&mut Vec` 参数 `vec_push(v,..)` while q（K6） | 拒 | 拒 | R2 覆盖 |
| Box 重赋值 `b=box_new(..)` while `&mut *b`（U1） | 拒 | 拒 | 既有 Box 规则 |
**允许**
| 用例 | Man | rustc | 说明 |
|---|---|---|---|
| 引用字段替换 `w.r=&mut y` while `q=&mut *w.r`（K4） | 允 | 允 | 替换引用字段结束旧槽贷款；q 指向栈根 |
| 多字段另一字段 `w.b=&mut y` while q on w.a（K5） | 允 | 允 | 字段 disjoint |
| 数组 sibling 槽写 `sa.a[1]=&mut y` while q on [0]（G2） | 允 | 允 | 数组元素 disjoint（`container_write` 不含数组） |
| 标量字段写 `s.x=9` while q on s.v[0]（G3） | 允 | 允 | 字段 disjoint |
| 未使用 `&mut sv` 后建 q（M2） | 允 | 允 | 未用 `r` 的借用 NLL 结束 |
| `take(sv.v)` 移动容器 while q（M5） | 允 | 拒（E0505） | **安全保守差异**：q 指向栈上被借根（`&mut z1`），不指向 Vec 缓冲区；移动 Vec 不使 q 悬垂；无并发别名（`take` 返前 q 不用） |

## 3. 其它已验证边界（记录，不新增测试）
- **返回引用**：Man v1 一律拒（`函数不能返回引用…v1 没有生命周期`）——含返回局部引用、`return &x`、结构体/容器含引用返回；返回引用悬垂族不可表达（设计边界，非缺陷）。
- **Move 检查**：循环内移动（`while..take(s)`）、条件移动后使用（`if c { take(s) }; take(s)`）→ 拒；两分支各移动一次（`if c {take(s)} else {take(s)}`）→ 允；`&mut` 实参隐式重借用（`g(r); g(r)` / `g(r); *r=5`）→ 允（rustc 亦允）；`let b=a` 复制 `&mut` → 拒；Box 重赋值/取走/移动/`*b=` while 借用 → 拒；`Box` 共享借用 while `&mut *b` → 拒。
- **容器可变性**：`vec_push/clear/pop/set/insert/remove/reverse/truncate/reserve` while q → 拒；`take(sv.v)`/`EV::A(sv.v)` 移动容器 while q → 允（安全保守差异）；动态下标 q（`&mut *sv.v[idx]`）push/替换/兄弟写 → 拒；参数 `&mut Vec`/`&mut SV` 同上；数组 of Vec 的 `av.a[0]=vec_new()`/`arr[0]=..` → 拒；`Vec<Vec<..>>` 下标语法尚不支持（`E-* 元素不是 Copy` 限制，非本轮）。
- **嵌套**：`o.i.v=sb.v`/`o.i=Inner(..)`/`o=Outer(..)`/`o.i.v[0]=&mut y` → 拒；`o.i.x=9` 允；`o.i.v` 经 `&mut` 参数同拒；`Vec<WR>` 元素 `.r` 借用 push → 拒。
- **已知保守 FP（非本轮引入）**：S4 数组字段整体替换（上面）；K14 同；T1/T2 诊断理由不符（但方向保守）。**安全保守允许**：M5/M6（move Vec/enum payload while q）、`&mut` 隐式重借用等。

## 4. 测试/计数
- 新增 `element_borrow_boundary_conservative_and_allowed`（6 拒 + 6 允）；`borrow_soundness` 74→**75**；总测试 1806→**1807**（1811 tests / 6 ignored / 1805 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102；`crates/l-borrow` **未改**（仅测试/文档）。
- 回归：`borrow_soundness` 75/75；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过（修 doc list overindent）。
- `evidence -Update` → 129/1811/6/1805/1807；`-CheckOnly` OK（B2 75、`checks` 406 同步）；`manifest.tests=1807`。

## 5. 全量门/CI（回填）
- 全量门：**通过：尝试1 `00:34:14–00:47:14`（779.4s ≈13.0min；exit 0；1807 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `4b596025`（含 Lead/其他线更新）；**committed crates 仅 `tests/borrow_soundness.rs`（`crates/l-borrow` 零改动）**；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R5 只跑 CI。
- CI：**`5b169732` CI run 51628038047 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **门树差异说明（诚实）**：尝试1 窗口 `4b596025` 的工作树含 5 行 `MAN_DBG_B7R5` 环境守卫调试打印（未设环境变量不生效；用于 S4 诊断定位）；提交前已移除 → 提交树 `5b169732` 与尝试1 树仅差该 5 行死代码；移除后复验 `borrow_soundness` 75/75、`clippy` 0、`evidence -CheckOnly` OK；**CI 在提交树 `5b169732` 上全绿**。
- **无新 P0/IR**；**IR-48/49/50/51 候选**（B7-R1..R4）待 Lead/independent 登记与复核；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7）**；IR-46/43/44/45 CLOSED。
- **C+4（D178）**：冻结留档；暂不做 C+5；**R23–R28/B7-R1..R5 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2；**D179/D180 范围**不变。

## 6. 边界（诚实）
- 本轮**不修** S4/T1/T2 的静态映射 stale 根因（需要「按程序点的字段映射快照/重建」；改动面大，留待独立精度轮 + Lead/independent 复核后做）；仅锁定当前行为并记录。
- 未穷举：闭包捕获 + 容器替换、`&mut` 字段经引用链、枚举载荷内 Vec 替换、`Vec<Vec>`、线程/锁/SMP（GAP-03 余项）、HashMap/Box 整体替换等。
- **GAP-03 仍 OPEN**（FnOnce/自定义迭代器/线程锁 SMP/ISR/SYN/条件 drop 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
