# B14-R8 探针（GAP-25/GL-11j 批 45）：原子操作 4 O 级运行值——load/store seq_cst、fetch_add ×2、xchg、cmpxchg 成功/失败、u32 fetch_add、release→acquire 配对、fetch_add acq_rel

> B14（2026-12-28 起；新批 40 轮；连续制 D413）；Man `lanc --check/--run`（B13 终稿构建，binary 未变）；**GAP-25/GL-11j 批 45（错编译检测体系化；原子内建 4 O 级——GL-04c M1 基线）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位；全部 `unsafe` + `static mut AtomicU64/AtomicU32`）
| 用例 | 说明 | run |
|---|---|---|
| A1_store_load_seqcst | store_u64(42,4)；load_u64(4) | 42 |
| A2_fetch_add_twice | store(10,4)；fetch_add(5,4)→10；fetch_add(5,4)→15；x+y | 25 |
| A3_xchg | store(7,4)；xchg(9,4)→7；load→9；old+now | 16 |
| A4_cmpxchg_success_then_fail | L32=0；cmpxchg(L,0,1,3)→0；cmpxchg(L,0,1,3)→1；o1+o2*10 | 10 |
| A5_u32_fetch_add | store_u32(5,0)；fetch_add(3,0)→5；load→8；old+now | 13 |
| A6_release_acquire_pair | store_u64(77,2=release)；load_u64(1=acquire) | 77 |
| A7_fetch_add_acqrel | store(1,2)；fetch_add(2,3=acq_rel)→1；load(1)→3；old+now | 4 |

## 记录
- 原子内建 API：`atomic_load_u64/u32(A, order)`、`atomic_store_u64/u32(A, v, order)`、`atomic_fetch_add_u64/u32(A, v, order)`、`atomic_xchg_u64/u32(A, v, order)`、`atomic_cmpxchg_u64/u32(A, expected, new, order)`；order 0=relaxed/monotonic、1=acquire、2=release、3=acq_rel、4=seq_cst；`cmpxchg` 返回旧值（成功当旧==expected）。
- 访问 `static mut` 原子需 `unsafe`（E-UNSAFE-REQUIRED 若缺）；单线程运行值固定。
- 测试：新 `miscompile_probes::b14_r8_atomics_opt_levels`（7 形状×4 O 级）；`miscompile_probes` 60→**61**。
- 不写成已验证/通用安全/多核；不新开 IR/P0 族；IR-83 OPEN；B14 非 B13/B12/B11/B10/B9；不预判 v57。
