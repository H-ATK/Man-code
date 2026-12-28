# B14-R13（B14 第十三轮；GAP-25/GL-11j 批 47）——`Box<T>` 4 O 级：box_new/box_take（i64/u64/struct/嵌套 Box<Box<i64>>/struct 字段/Box<Vec<i64>>/循环内自动 drop）：7 形状 × 4 O 级（7/12/7/9/5/26/3）；B14 13/40；CI B14-R9 4/4 success——2026-12-28

> **状态（B14-R13，2026-12-28 15:5x）**：**B14 第十三轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9 类型、R10 构造器、R11 move/borrow 语义；spin_lock/guard/call_once/once_get 未做）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 47：Box<T> 4 O 级；R118）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r13_box_opt_levels`；归档 `b14r13/` B1–B7 + README）：
  - B1 `let b: Box<i64> = box_new(7i64); box_take(b)` → **7**；
  - B2 `Box<u64>` box_new(10u64) → take → +2 → **12**；
  - B3 `Box<Pt>` box_new(Pt(3i64,4i64)) → take → p.x+p.y → **7**；
  - B4 `Box<Box<i64>>` box_new(box_new(9i64)) → 两层 box_take → **9**；
  - B5 `struct Hold { b: Box<i64> }`；`Hold(box_new(5i64))`；`box_take(h.b)` → **5**；
  - B6 `Box<Vec<i64>>`：v=[4,6] → box_new(v) → box_take → `vec_len*10 + vec_get(1)` → **26**；
  - B7 `while i<3 { let b = box_new(i); let v = box_take(b); acc += v; i += 1 }` → **3**（循环内自动 drop）；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录**：Box<T> 支持标量/结构体/嵌套 Box/Vec；`Hold(box_new(5i64))` 位置式构造；`box_take(h.b)` 取字段；循环内 box 自动 drop 正常。
- 结果：`miscompile_probes` 62→**63/63**；探针 `b14r13/`；矩阵 129 行不变；`summary.r118`；矩阵 MD 批 47 记录。

## 2. 验证 / CI / 门
- `miscompile_probes` **63/63**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；总测试 1972→**1973**；evidence OK（**129/1977/6/1971/1973**）。
- **CI 回填**：**B14-R9 `6744b442` → 4/4 success att1（新确认）**；B14-R1–R4、R8 4/4 success；**R10 `32f2d220` in_progress；R11 `c462c129` in_progress；R12 `f2b9f61d` in_progress**；R13 本轮 push 触发（下轮回填）；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）；B13 clean 0/40 不变。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑**；**B14-R13 不称 clean**。
- **并行（Lead）**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8 审计：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；HEAD=`f2b9f61d`（本线 R12）。

## 3. 边界（诚实）
- **B14-R13**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 13/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R14+，连续制）**：回到 **GL-04c M1 `spin_lock`/guard**（SpinGuard<T> + CAS acquire 循环 + `*g` copy 读写 + drop→release store + SL 规则；static `&*LOCK`）；`call_once`/`once_get`；SL/OC/ISR/CS；锁窗口全量门；CI 回填 R10–R13。
