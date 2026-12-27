# D325 闭包体元素来源 FN 探针（R34 修复证据）

> 主线 R34（2026-12-27）；Man `lanc --check`（R32 构建 → R34 修复后）；Rust `rustc 1.100.1 --edition=2021`。**修复前 Man 允（FN）/修复后拒**；闭包外同写法 R21 ① 始终拒（F0）。IR-83 保持 OPEN；不写成已验证。

## 结果（修复后 R34 二进制；F0 闭包外对照）
| 用例 | Man（修复前 R32） | Man（修复后 R34） | rustc | 说明 |
|---|---|---|---|---|
| F1 `|| -> i64 { return take_wn(sa.arr[0].inner) }` | 允（FN） | **拒**（E-BORROW-CONFLICT `cap.arr[…].inner`） | E0508 | D325 A26 |
| F2 `|| -> i64 { return take_w2(sa.arr[0]) }` | 允（FN） | **拒**（`cap.arr[…]`） | E0507/E0508 | A26 |
| F3 `|| { if take_wn(sa.arr[0].inner) > 0 {..} }` | 允（FN） | **拒** | E0508 | A26 |
| F4 `|| { print("@{take_wn(sa.arr[0].inner)}") }` | 允（FN） | **拒** | E0508 | A26 |
| F5 `|| { take_o2(O2(sa.arr[0])) }` | 允（FN） | **拒** | E0508 | A26 |
| F6 `|| { let t: (Wn, i64) = (sa.arr[0].inner, 1i64) }` | 允（FN） | **拒** | E0508 | A26 |
| F7 嵌套闭包 `|| { let g = || take_w2(sa.arr[0]); g() }` | 允（FN） | **拒** | E0508 | A26 |
| F8 捕获后移出后 `|| take_w2(sa.arr[0])`（`sa.arr[0]=sa.w`） | 允（FN） | **拒**（闭包捕获规则先命中） | E0505/E0508 | A26/闭包捕获 |
| F9 `|| -> W2 { return sa.arr[0] }` | 拒 | 拒（E-BORROW-ESCAPE） | E0508 | A27 同拒、诊断族不同 |
| F10 `|| -> Wn { return sa.arr[0].inner }` | 拒 | 拒（E-BORROW-ESCAPE） | E0508 | A27 |
| F11 `|| -> i64 { return sa.arr[0].inner.r.a }` | 允 | 允 | 允 | A28 标量读 |
| F12 `|| -> i64 { return take_wn(sa.w.inner) }` | 允 | 允 | 允（闭包按值捕获字段） | A28 字段来源 |
| F0（闭包外）`take_wn(sa.arr[0].inner)` / `take_w2(sa.arr[0])` | 拒 | 拒 | E0508/E0507 | R21 ① 对照 |

**根因**：闭包体 `__closure_N` 无 `Ref` 事实/无引用局部 → 命中 `facts.is_empty()` 早退，绕过 `check_mut_ref_copy_out`（R21 ①）；闭包体 `_1 = _0.*.cap0` 后 `_1.arr[idx].inner` 未检。
**修复（R34）**：`closure_body = f.name.starts_with("__closure")`；`facts.is_empty()` 早退加 `&& !closure_body`；闭包体走完整语句循环，R21 ① 元素来源规则拒绝。
**回归**：`borrow_soundness::closure_body_element_source_rejected_r34`（2 允 + 8 拒）；`loop_reinit_and_multi_cap_closure_r34`（7 允 + 8 拒）。**D325 FN 修复后待 verify 独立复核；C23 FN-DIFF 仍待 Lead。**
