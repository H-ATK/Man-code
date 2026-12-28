# B14-R12（B14 第十二轮；GAP-25/GL-11j 批 46）——数值转换 4 O 级：i64↔f64、f64 截断/负数截断、i32 符号扩展、u32 零扩展、char→i64、i64→u8 截断：7 形状 × 4 O 级（7/3/8/5/4/10/44）；B14 12/40——2026-12-28

> **状态（B14-R12，2026-12-28 14:2x）**：**B14 第十二轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9 类型、R10 构造器、R11 move/borrow 语义；spin_lock/guard/call_once/once_get 未做）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 46：数值转换 4 O 级；R117）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r12_casts_opt_levels`；归档 `b14r12/` C1–C6/C9 + README）：
  - C1 `let x: i64 = 7i64; let f: f64 = x as f64; let y: i64 = f as i64` → **7**；
  - C2 `let f: f64 = 3.9; f as i64` → **3**（向零截断）；
  - C3 `let f: f64 = 0.0 - 2.9; let y = f as i64; y + 10` → **8**（-2+10；负数向零截断）；
  - C4 `let a: i32 = 0i32 - 5i32; let b: i64 = a as i64; b + 10` → **5**（符号扩展）；
  - C5 `let a: u32 = 4000000000u32; let b: i64 = a as i64; b / 1000000000i64` → **4**（零扩展）；
  - C6 `let c: char = 'A'; c as i64 - 55` → **10**；
  - C9 `let x: i64 = 300i64; let y: u8 = x as u8; y as i64` → **44**（低位截断）；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录**：`as` 显式转换（不隐式）；f64→i64 向零截断（-2.9→-2）；i32→i64 符号扩展；u32→i64 零扩展；i64→u8 低位截断（300→44）；char→整数值（'A'=65）。
- 结果：`miscompile_probes` 61→**62/62**；探针 `b14r12/`；矩阵 129 行不变；`summary.r117`；矩阵 MD 批 46 记录。

## 2. 验证（B14-R12；binary sha `AADCC60594F1B8FA` 沿用——无编译器改动）
- `miscompile_probes` **62/62**；`clippy --all-targets -- -D warnings` 0；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA`）；总测试 1971→**1972**；evidence OK（**129/1976/6/1970/1972**）。
- **CI 回填（本轮查询）**：B14-R1–R4、R8 4/4 success att1；**R9 `6744b442` in_progress；R10 `32f2d220` in_progress；R11 `c462c129` in_progress**；Lead docs run 52225539913 `151fd5a0` success；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）；B13 clean 0/40 不变。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑**；**B14-R12 不称 clean**。
- **并行（Lead）**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8 审计：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10；HEAD=`c462c129`（本线 R11）。

## 3. 边界（诚实）
- **B14-R12**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 12/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **后续（B14-R13+，连续制）**：回到 **GL-04c M1 `spin_lock`/guard 第一刀**（`SpinGuard<T>` + CAS acquire 循环 + `*g` copy 读写 + guard drop→release store + SL 规则；static 用 `&*LOCK`，或 builtin 接受 `&*const SpinLock<T>`）；`call_once`/`once_get`；SL/OC/ISR/CS；锁窗口全量门；CI 回填 R9–R12。
