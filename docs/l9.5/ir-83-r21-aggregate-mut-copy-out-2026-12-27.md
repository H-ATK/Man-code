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
