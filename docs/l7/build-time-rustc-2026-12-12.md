# 22 对编译时间：`lanc` vs `rustc`（2026-12-12 第 52 轮）

> 关闭冻结清单 #2 的「**编译 ≤2× rustc**」缺口。此前只有 C 代理
> （`build-metrics-2026-12-12.md`），现在补上 22 个 Rust 等价程序与实测。

## 1. 口径

- 命令：`scripts\compile-bench.ps1`（本机 Windows x86_64，LLVM 23.1.7，rustc 1.100.1）
- Man：`target\debug\lanc.exe -O2 -o <out> bench\<name>.man`（含 clang + ld.lld 子进程）
- Rust：`rustc -O -o <out> bench\rust\<name>.rs`（`-O` = `-C opt-level=2`，含链接）
- 每个基准各跑 **3 次取最小值**（进程启动与链接都算在内）
- 判定：`man_ms / rustc_ms <= 2.0` 即过（门限来自 17 章 §3.6.2 #2）

源码：`bench\rust\<name>.rs` 与 `bench\<name>.c` 一一对应、同算法；退出码 22/22 与 C 一致
（低 8 位；`cond_sum`/`memops`/`ref_axpy`/`iter_fib` 另用插桩副本比过完整 64 位累加值）。

## 2. 结果

| bench | Man ms | rustc ms | Man/rustc |
|---|---:|---:|---:|
| arr2d | 176.0 | 241.8 | 0.73 |
| bitops | 157.1 | 211.6 | 0.74 |
| branches | 156.6 | 209.5 | 0.75 |
| bytecopy | 166.8 | 214.1 | 0.78 |
| bytescan | 172.6 | 215.1 | 0.80 |
| call_heavy | 162.2 | 215.6 | 0.75 |
| cond_sum | 176.1 | 233.2 | 0.76 |
| divmod_var | 160.0 | 210.0 | 0.76 |
| fib | 165.8 | 209.2 | 0.79 |
| hash_bytes | 166.5 | 221.6 | 0.75 |
| iter_fib | 163.0 | 216.1 | 0.75 |
| loop_mix | 161.5 | 213.6 | 0.76 |
| matvec | 164.9 | 248.5 | 0.66 |
| memops | 166.1 | 240.1 | 0.69 |
| mul_chain | 160.6 | 214.5 | 0.75 |
| nested_if | 167.8 | 218.9 | 0.77 |
| popcount | 156.5 | 225.9 | 0.69 |
| ptrchase | 161.7 | 260.2 | 0.62 |
| ref_axpy | 250.6 | 243.8 | **1.03** |
| shifts | 169.1 | 213.7 | 0.79 |
| sieve | 173.3 | 234.1 | 0.74 |
| sort_small | 165.7 | 223.5 | 0.74 |

- **中位 0.75×**；**最差 1.03×**（ref_axpy）——门限 2× 下**全部通过**。
- 与 C 代理（中位 1.05× C、最差 1.60×）相比，rustc 编译更慢，所以 Man 的相对比值更小；
  两组数字口径不同，不要混着引用。

## 3. Rust 等价程序的已知偏离（必须写明）

1. **iter_fib**：C 的 `static int64_t buf[3]` 在 `i >= 5` 时读 `buf[i-2]`/`buf[i-1]`
   （下标到 88）是**越界读（UB）**；clang -O2 实测越界位置落在零初始化的 `.bss`。
   Rust 用 `[0i64; 90]` 零初始化复现同一内存语义，循环体/写入位置/累加逐字一致，
   `acc = 0` 与 C 相同。
2. **hash_bytes**：C 的 `h * 1099511628211LL` 溢出 `int64_t`（UB，clang 实际二补数回绕）；
   Rust 用 `wrapping_mul` 固化同一回绕语义，完整累加值与 C 相同。
3. **iter_fib 的 `acc +=`**：同理由 `wrapping_add` 固化（C 侧 30 万次后溢出属 UB，实测 0）。
4. **ref_axpy**：C 的裸指针参数改为安全的 `&mut [i64]`；两数组不重叠，取值与 C 一致。
5. **大数组存放**：C 的 `static` 大数组在 Rust 里按大小落位（≤64KB 用栈数组，
   sieve 20MB 等用 `vec![0; N]`），都零初始化，与 `.bss` 初值等价。
6. **循环计数器**：少数纯下标用 `usize`/`i32`（只作边界、不参与结果），值运算仍是 `i64`。

## 4. 复现

```powershell
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build -p lanc
.\scripts\compile-bench.ps1 -Runs 3
```

## 5. 结论

- 冻结清单 #2 的「编译 ≤2× rustc」**已实测通过**（22/22，中位 0.75×，最差 1.03×）。
- 体积部分不变：仍是用 C 作代理（最大 100.5%），**不是** rustc 体积对比；
  如果要更严，可再补 22 个 Rust 产物的体积对比（本轮未做）。
- 本轮只测**编译时间**，不测 rustc 的编译内存/峰值；也不代表 Man 生成的代码质量。
