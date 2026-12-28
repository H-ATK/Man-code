# B14-R21（B14 第二十一轮；GAP-25/GL-11j 批 48）——数组 `[T; N]` 4 O 级：字面量/下标赋值/while usize 下标/嵌套数组/结构体数组/`[v; N]`/for + `i as usize`：7 形状 × 4 O 级（12/12/10/5/5/14/60）；**CI：R15 修复 4/4 success、R16 4/4 success 新确认**；B14 21/40——2026-12-28

> **状态（B14-R21，2026-12-29 14:4x）**：**B14 第二十一轮**（D413 连续制）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20；SL-2 未强制；call_once/once_get 未做——Option 前置待 Lead）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 48：数组 4 O 级；R119）
- **新测试**（`crates/lanc/tests/miscompile_probes.rs::b14_r21_array_opt_levels`；归档 `b14r21/` A1–A7 + README）：
  - A1 `let a: [i64; 3] = [3i64, 4i64, 5i64]` → `a[0]+a[1]+a[2]` → **12**；
  - A2 `[1,2,3]`；`a[1] = 9i64` → `a[1]+a[2]` → **12**；
  - A3 `[1,2,3,4]`；`while i < 4usize { acc += a[i]; i += 1usize }` → **10**；
  - A4 `[[1,2],[3,4]]` → `m[0][1] + m[1][0]` → **5**；
  - A5 `struct Pt { x, y }`；`[Pt(1,2), Pt(3,4)]` → `ps[0].x + ps[1].y` → **5**；
  - A6 `[7i64; 4]` → `a[0] + a[3]` → **14**；
  - A7 `[10,20,30]`；`for i in 0i64..3i64 { acc += a[i as usize] }` → **60**；
  - **7 形状 × 4 O 级（`-O0/-O2/-O3/-Os`）= 28 运行、全部 exit 0/值正确、stderr 空**。
- **记录**：数组字面量/重复 `[v; N]`/下标读/下标赋值/嵌套数组/结构体数组/`usize` 下标（while `i: usize`；for 的 i64 用 `i as usize`）均正确；4 O 级一致。
- 结果：`miscompile_probes` 63→**64/64**；探针 `b14r21/`；矩阵 129 行不变；`summary.r119`；矩阵 MD 批 48 记录。

## 2. 验证 / CI / 门
- `miscompile_probes` **64/64**；`clippy --all-targets -- -D warnings` 0；contract-bi **PASS**（0 fail/1 warn/2 info；block_sha256 `06792994…`）；borrow 179 不变；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）；总测试 1979→**1980**；evidence OK（**129/1984/6/1978/1980**）。
- **CI 回填**：B14-R1–R4、R8、R9 → **4/4 success att1**；**R15 `e60d6bb9`（BI 单源同步修复）→ 4/4 success att1（Windows step 13 转绿；已确认）**；**R16 `9367a54b` → completed/success（新确认，4/4）**；**R10–R14 → Windows step 13 failure（BI 漂移，R15 修复前；保留不追溯）**；**R17 `e3221cf6`、R18 `177a3da8`、R19 `4a9184ed`、R20 `d77c80d6` 仍 in_progress（Windows runner 慢）**；R21 本轮 push 触发；R5–R7 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）；**B14 clean 0/40 不变（未跑全量门）**。
- **锁/全量门**：`ai-write.lock` 仍 busy（Lead 并行 verify 占锁）→ **全量门未跑；B14-R21 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 边界（诚实）
- **B14-R21**：只增 4 O 级运行探针（不改编译器语义；binary 未变）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B13 40/40 自停，clean 0/40**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B14 21/40；非 B13/B12/B11/B10/B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（含测试；public 免费；无计费动作）。
- **待 Lead/task-147**：`once_get(&ONCE) -> Option<T>` 需 Option 语言类型（当前无 Option 内建）——call_once/once_get 前置；SL-2 强制（v1 不拦借用后移动整本地，P-384）。
- **下一步（B14-R22+，连续制）**：回填 R17–R21 CI；按 Lead 决策处理 Option/SL-2 或先做 `call_once` HIR 检查（S1 `FnRef`+`!is_decl`）；ISR/CS/`#[no_alloc]`；QEMU/4 O 探针；锁窗口全量门。
