# B18-R28 探针（GAP-25/GL-11j 批 155）：**迭代数值算法（素数试除/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz）4 O 级**

> B18 R1–R40（2026-12-29；Lead D431 派 `b18-mainline` 接 B17 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 155（错编译检测体系化；迭代数值算法（素数试除/整数 sqrt/调和/gcd-lcm/矩阵快速幂/fib/Collatz）4 O 级）**；IR-83 保持 OPEN；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| B1_primes_count | ≤50 素数计数（试除）→ 15 | 15 |
| B2_sum_primes | ≤20 素数和 2+3+5+7+11+13+17+19 | 77 |
| B3_isqrt | 整数平方根（Newton）144 → 12 | 12 |
| B4_harmonic | 调和数 H10*1000=2928 → 低 8 位 112 | 112 |
| B5_prime_factors | 360=2³·3²·5 质因数个数（含重数）→ 6 | 6 |
| B6_gcd_lcm | gcd(48,18)=6、lcm=144 → 6*10+4 | 64 |
| B7_matrix_pow | 2×2 矩阵快速幂 `[[1,1],[1,0]]^5`→r00*10+r11 | 83 |
| B8_fib_iter | 迭代 fib(12)=144 → 144 | 144 |
| B9_collatz | Collatz(27) 步数 → 111 | 111 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：试除素数（`d*d<=n` + `break`）；`≤50`/`≤20` 计数与求和；Newton 整数 sqrt：`y=(x+n/x)/2`、`y>=x` 停；f64 调和级数 `1.0/(i as f64)` → `(h*1000.0) as i64`；质因数分解；`fn gcd(a:i64,b:i64) i64` 欧几里得 + lcm；**struct `Mat` 值语义 + `fn mm(Mat,Mat) Mat` 返回 struct** 做矩阵快速幂（`e%2`/`e/2`）；迭代 fib；Collatz `3n+1`
- **注意**：返回值可 >255（B4=2928）；exit code = 返回值低 8 位（112）；试除 O(n√n) 小规模；未测大素数；f64 调和级数需 `as i64` 截断；未测 NaN/Inf
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
