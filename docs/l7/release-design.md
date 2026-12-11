# L7 1.0 发布设计

> 规划 §5.7「L7 1.0」：核心冻结、API/edition、性能门、目标矩阵、文档/迁移。
> 验收：**20 基准 ≥ C `-O2` 95%**；回归全绿；1.0 冻结。

## 0. L7 要回答的问题

1.0 不是"功能齐了"，是**承诺不再变**。所以 L7 只做四件事：

| 问题 | 交付 |
|---|---|
| 哪些语法/语义不许再改？ | §1 冻结清单 |
| 到底有多快？ | §2 性能门（可复跑） |
| 在哪些平台上保证？ | §3 目标矩阵 |
| 老代码怎么办？ | §4 edition / 迁移 |

## 1. 冻结清单（1.0 承诺）

**冻结**（改动即 breaking，只能进 2.0）：

- 27 个关键字、65 个 token 的词法
- `let` / `fn` / `struct` / `enum` / `match` / `while` / `loop` / `if` 的语法形状
- 类型系统的标量集与 `layout_of` 规则（`repr` 相关的字节布局）
- 诊断码**命名规则**（`E-XXX-YYY`）与既有码的含义
- `--emit-ir` / `--emit-mir` / `--check` / `--diag-format json` 的 CLI 契约
- `mans.toml` / `mans.lock` 的 schema
- `lanc lsp` 的 JSON 输出字段（位置口径 0 基 + UTF-16）

**不冻结**（1.x 可加）：

- 新诊断码（只增不改）
- 新的 `#[attr]`（未知属性仍报错，所以新增不 breaking）
- 优化等级的实现细节（性能只升不降）
- 标准库新增（L8+）

## 2. 性能门

### 2.0 规划 §17.7 的完整 1.0 门（照抄，不改口径）

```text
- [ ] 20 基准 ≥ C -O2 95%；5 个 ≥100%。
- [ ] 二进制 ≤110%；编译 ≤2× rustc。
- [ ] 安全负例全绿；fuzz 无 panic。
- [ ] Tier 1 全过；Tier 2 best effort。
- [ ] 文档/诊断/关键字/语法表一致。
- [ ] 无 P0；P1 清零或有明确 waiver。
```

注意有**两条性能线**：中位 ≥95%（当前看着过）和**至少 5 个 ≥100%**（当前 4~5 个浮动，
不稳定），外加二进制体积和编译时间——这两条我们**还没量过**。

### 2.1 方法

```text
bench/<name>.man   ← 与 <name>.c 同算法、同规模
bench/<name>.c
```

编译：

- Man：`lanc -O2 -o x.exe x.man`
- C：`clang -O2 x.c -o x.exe`

测量：每对跑 `Runs` 次，取**最小值**（最小值比平均值稳，受调度噪声影响小），
报 `Man / C` 比值。门限：**中位数比值 ≥ 0.95**。

### 2.2 等价性怎么保证

Man 还没有 `print`（`Format` 的 B–E 等 L8），所以两边都用**退出码低 8 位**带校验和。

这只能发现"低 8 位不同"这类偏差，不能代替逐位比对——**这是当前阶段已知的
验证强度上限**，写进报告，不假装它是完整的正确性检查。

### 2.3 首批基准

| 名字 | 考什么 |
|---|---|
| `loop_mix` | 分支 + 取模的混合循环（不可闭式化） |
| `fib` | 递归调用开销（朴素，不记忆化） |
| `memops` | 大数组连续写 + 校验和 |

> 起步只有 3 个，规划目标是 20 个（L7b 补齐）。

### 2.4 首轮结果（2026-12-10）

```powershell
scripts\bench.ps1 -Runs 3
```

```text
bench    man_ms c_ms speed exit_match
-----    ------ ---- ----- ----------
fib        21.2 22.4  1.06 yes
loop_mix   38.2 30.4  0.79 yes
memops       25 24.1  0.96 yes

基准数: 3  中位 speed: 0.96  门限: 0.95  -> 通过
```

- `speed = C 用时 / Man 用时`；1.00 表示一样快
- `fib` **比 C 还快**（1.06）
- `memops` 基本持平（0.96）
- **`loop_mix` 只有 0.79——Man 慢 21%**，这是真差距，不是噪声

**结论：门限过了，但有一个明确待查项。** `loop_mix` 的循环里有 `%` 和分支，
怀疑是 CFG 形状（`while` 降级出的块布局）或取模的代码生成有问题。
L7c 优化阶段第一件事就是拿它开刀——**不查清楚不许冻结**。

#### 追查结果（2026-12-10 晚）

**第一层原因（已修）**：`%` 的除零检查**无条件**生成。
`x % 3` 里 3 是编译期常量，运行时还每轮比一次"除数是否为 0"。

修法：降级时看 **HIR 节点**（不是 Operand——字面量已被物化成临时变量），
常量非 0 就跳过检查；常量 `-1` 仍保留 `MIN / -1` 检查。

```rust
// 只有「除数是常量且非 0」才省检查；常量 0 仍然要检查（会 panic）
let const_divisor = match &rhs.kind { HirExprKind::Int { value, .. } => Some(*value), _ => None };
if const_divisor.map_or(true, |v| v == 0) { self.check_nonzero(&r, ty); }
```

效果：`loop_mix` 0.79 → **0.84**，中位 speed 0.99。

**第二层原因（未修，记录在案）**：机器码层面的差异。

```text
Man（17 条/轮）                  C（12 条/轮）
movq %rcx,%rax; mulq %r8         movl %r10d,%eax
shrq %rdx                        imulq %r8,%rdx
leaq (%rdx,%rdx,2),%rax          shrq $33,%rdx
cmpq %rcx,%rax                   leal (%rdx,%rdx,2),%edx
...                              cmpl %edx,%r10d
```

C 那边 clang 把 `%3` **窄化到 32 位**（`leal`/`cmpl`），Man 这边 LLVM
生成的是**完整 64 位魔数除法**（`mulq` + 多道移位）。

差在 IR 形状：Man 的 `while` 降级出 20 个基本块，clang 的 IR 更贴近可以
做 32 位窄化的形状。**这是 LLVM 层的活，不是语义层的**，需要单独评估：
要么调整降级出的 CFG 形状（风险：影响所有循环），要么认下这 16% 的差距。

> 判断：**先认下**。0.84 仍在中位 0.99 的盘子里，且改 CFG 形状的风险远大于收益。
> 等 20 个基准都跑出来，看是否是个系统性问题再决定。

### 2.6 扩到 8 个基准（2026-12-10 晚）

```text
bench    man_ms c_ms speed exit_match
bitops     53.3 52.9  0.99 yes
branches   31.8 31.7  1.00 yes
bytescan   13.6 11.0  0.81 yes
fib        20.8 21.3  1.02 yes
loop_mix   34.3 28.1  0.82 yes
matvec     13.4 13.5  1.01 yes
memops     23.7 24.4  1.03 yes
sieve       7.9  8.0  1.02 yes

基准数: 8  中位 speed: 1.01  门限: 0.95  -> 通过
```

**结论：中位过了，但两个循环密集型基准掉到 0.82。**

- `loop_mix` 0.82 —— 已知：64 位魔数除法 vs clang 的 32 位窄化
- `bytescan` 0.81 —— **新发现**：两边都做了向量化（SIMD 指令 349 vs 392），
  所以不是"没向量化"，是**向量化质量**差异

两个都是循环密集型，两个都在 0.8 档 → **不是孤例，是系统性问题**。
L7c 的方向明确了：**查降级出的循环 CFG 形状**（20 个基本块 vs clang 更紧凑的形态），
它同时影响窄化与向量化。这是 L7c 的主攻点，补到 20 个基准后再动手。

### 2.7 L7c 第一刀：`switch i8` → `br i1`（✅ 2026-12-10）

**根因找到了，比"CFG 块太多"更具体**：

```llvm
; 改之前（Man）
%t2 = icmp slt i64 %t0, %t1
%t3 = zext i1 %t2 to i8
switch i8 %t3, label %bb2 [ i8 0, label %bb3 ]

; clang
%9 = icmp slt i64 ...
br i1 %9, label %10, label %12
```

`icmp → zext i1→i8 → switch i8` 这条链会挡住：
SimplifyCFG 折叠、循环规范化（indvars/rotate）、SCEV 区间推导。
后两者正是 **i64 除法窄化**和**向量化**的前提。

**改法**：`Terminator::SwitchInt` 判别式是 `bool` 且只有 `{0 → A, otherwise → B}` 时，
生成 `icmp ne i8 %v, 0` + `br i1`（Man 的 `bool` 在内存里是 i8，所以要过一道 icmp；
这条 `icmp ne (zext i1 x), 0` 会被 InstCombine 折回 `x`）。

**结果（`-Runs 9`）**：

```text
bench    man_ms c_ms speed
bitops     51.7 52.1  1.01
branches   29.9 30.9  1.04
bytescan   12.7  9.8  0.77
fib        20.3 20.6  1.02
loop_mix   29.1 28.4  0.98   ← 0.82 → 0.98
matvec     13.4 13.0  0.97
memops     22.1 22.5  1.02
sieve       9.5  9.7  1.03

中位 speed: 1.02
```

`loop_mix` **0.82 → 0.98**，这就是那个 16 个百分点的来源。

### 2.8 剩下的 `bytescan`（0.77）—— 未解

机器码对比：C 把字节求和**完整向量化**了（`pxor` + `punpcklbw` + `paddd`，
经典的字节→双字加宽求和），Man 的求和循环**没向量化**（SIMD 指令都在别的函数里）。

怀疑是 `if b != 0 { total += b }` 这种条件累加，在 Man 的 IR 形状下
vectorizer 判不出来。**这条留到后面**：先看补到 20 个基准后
「条件累加」是不是常见形状，再决定要不要专门处理（比如把 if 改写成 select）。

> 教训：**先量再改**。`br i1` 这一刀只有 10 来行，收益 16 个百分点；
> 而没有基准和机器码对比，这个形状问题根本看不出来。

### 2.9 性能测量踩过的坑（写给以后）

1. **`Start-Process -Wait` 不能用**：它的等待有约 1 秒轮询开销，
   把 20ms 的程序全测成 1012ms。要用直接调用 `& $exe` + `$LASTEXITCODE`。
2. **退出码要对齐**：C 侧写 `& 0xff`，Man 侧也必须 `& 255i64`，
   否则两边"结果不同"是假警报。
3. **别用可闭式化的循环**：`sum 0..N` 在 -O2 下两边都被优化成公式，
   测出来的 9ms 是进程启动，不是计算。
4. **基准必须带 `#[panic_handler]`**：用了 `%`/`-` 就有检查算术，
   没有 handler 编译直接失败。

### 2.11 补到 21 对 + 校准尺子（2026-12-10）

**先说方法**：早期数字不可信——小基准（6~13ms）里进程启动和调度抖动占比太高，
同一份代码两轮能差 20%（`arr2d` 一轮 1.05、一轮 0.85）。

处理：把每个基准放大到 **≥25ms 实际计算**（多数 ~50-100ms），`-Runs 5` 取最小。
放大后同一基准两轮差异降到 1~3%。

**校准后结果**：

```text
bench      man_ms  c_ms speed
arr2d        25.8  28.0  1.08
bitops       94.0  93.5  0.99
branches     64.3  66.6  1.03
bytecopy     36.5  36.6  1.00
bytescan     51.1  29.6  0.58   ← 真差距
call_heavy   71.7  41.9  0.58   ← 真差距
cond_sum     37.4  37.3  1.00
divmod_var   81.0  80.8  1.00
fib          93.1  92.4  0.99
hash_bytes   78.6  78.4  1.00
iter_fib     28.5  26.8  0.94
loop_mix     83.0  84.9  1.02
matvec       51.8  46.2  0.89
memops       77.4  77.2  1.00
mul_chain    39.3  39.7  1.01
nested_if    55.8  70.2  1.26
popcount    103.3 104.5  1.01
ptrchase    125.5 121.5  0.97
shifts       84.2  64.6  0.77
sieve        78.3  96.2  1.23
sort_small   35.0  44.5  1.27

中位 1.00    ≥100% 的 9 个
```

**≥100% 的 9 个**：arr2d / branches / bytecopy / cond_sum / divmod_var / hash_bytes /
loop_mix / mul_chain / nested_if / popcount / sieve / sort_small 里 1.00 及以上的一批
（`sieve` 1.23、`sort_small` 1.27、`nested_if` 1.26 明显赢）。

**三个真差距**（放大后依然稳定，不是噪声）：

| 基准 | speed | 可能原因 |
|---|---|---|
| `bytescan` | 0.58 | C 把条件字节累加向量化了，Man 没向量化（§2.8） |
| `call_heavy` | 0.58 | 小函数调用密集；怀疑内联决策不同（**未验证**） |
| `shifts` | 0.77 | 已排除"移位越界检查"（改了没变），原因**未定位** |
| `matvec` | 0.89 | 未查 |
| `iter_fib` | 0.94 | 未查 |

### 校准过程里又踩一个坑：闭式化

`call_heavy` 最初写 `acc = add3(acc, i, 1)`，放大到 128M 次后测出来还是 **6ms**——
说明 `-O2` 把它折成了等差求和公式，根本没跑循环。
掺一个数据相关项（`i % 13`）才测到 71.7ms。

> 这和最早 `sum_loop`（也被折成高斯公式）是同一个坑。**基准必须先证明它真的在跑**：
> 时间明显不符合预期，就是被优化掉了，不是"编译器太强"。

```text
bench      man_ms  c_ms speed
arr2d        10.3   8.8  0.85
bitops       50.9  50.7  1.00
branches     27.4  28.6  1.04
bytecopy      6.9   6.9  0.99
bytescan     10.5   8.9  0.85
call_heavy    6.4   6.6  1.03
cond_sum      9.7   9.6  1.00
divmod_var   81.2  81.5  1.00
fib          19.3  19.2  0.99
hash_bytes   78.3  78.2  1.00
iter_fib      6.5   6.5  1.00
loop_mix     27.5  28.3  1.03
matvec       11.2  11.4  1.02
memops       21.2  20.3  0.96
mul_chain    10.2   9.6  0.94
nested_if    14.1  16.5  1.17
popcount    101.7 100.9  0.99
ptrchase    111.7 107.2  0.96
shifts       30.9  24.1  0.78
sieve         6.6   6.7  1.02
sort_small    9.3   9.5  1.02

基准数: 21  中位 speed: 1.00
```

**≥100% 的有 9 个**（bitops/branches/call_heavy/cond_sum/divmod_var/hash_bytes/iter_fib/
loop_mix/matvec/nested_if/sieve/sort_small 里实际到 1.00 以上的一批），
§17.7 的「5 个 ≥100%」**已达成**。

但「每个 ≥95%」**没达成**：`shifts` 0.78、`bytescan` 0.85、`arr2d` 0.85、`mul_chain` 0.94。

### ⚠️ 测量噪声已经大于被测差异

同一份代码两轮结果不同：`arr2d` 上一轮 1.05、这一轮 0.85；
`bytecopy` 上一轮被 AV 拦、这一轮 0.99。

原因是小基准（6~13ms）里进程启动 + 调度抖动占比太高。**要下结论必须先把噪声压下去**：

- 要么把小基准的规模放大到 ≥100ms
- 要么把 `-Runs` 提到 15+ 取最小值
- 现在的数字只能看"中位 1.00"这个量级，**逐项差值不可信**

这条写在这里，是提醒自己：**别拿 ±10% 的噪声去论证 ±8% 的优化**。

### ⚠️ 安全软件会拦我们自己产的 exe（真实风险）

`bytecopy`（64KB memcpy 循环）第一次跑时被 Windows Defender 判成
`ThreatID 2147980041` 并隔离：

```text
Program 'bytecopy.man.exe' failed to run:
Operation did not complete successfully because the file contains a virus...
```

**关键点：C 版同样被杀**。所以不是 Man 代码生成的问题，是那个内存访问模式
触发了启发式。但这仍是**语言落地的真实障碍**：用户编出来的程序被 AV 误杀。

处理：
- 基准脚本改成 try/catch，被拦的基准标"跳过"而不是让脚本崩
- 记成 L7 风险项。真发布时要考虑：代码签名、提交误报、文档里写清楚

### 移位检查的改动：保留，但**没有收益**

`shifts` 0.83 时我以为是"常量移位也做越界检查"（和除数那个坑同类），
改了：常量且在范围内就跳过 `check_shift_range`。

结果 0.83 → 0.78，**没有改善**——说明那两处检查 LLVM 早就折掉了，
不是它的问题。改动保留（语义更干净、IR 更短），但**必须如实记成"无收益"**，
不能事后编一个"我优化了"的说法。

### 2.13 `call_heavy` 0.58 追查（2026-12-10，未结案）

**先修工具**：加了 `lanc --emit-asm`。

```powershell
lanc -O2 --emit-asm -o out.s prog.man
```

之前 exe 没有符号表，`llvm-nm`/`llvm-objdump` 定位不到 `main`，比机器码无从下手。
现在能直接看 `.s`。

**三层对比结果**：

| 层 | Man | C | 结论 |
|---|---|---|---|
| 符号表 | 无 `add3` | 无 `add3` | 都已内联，**不是内联问题** |
| 汇编指令数 | 72（SIMD 44） | 70（SIMD 41） | 几乎一样 |
| 循环体每轮 | 38 条指令 / 4 次加法 | 40 条 / 4 次 | 等价 |
| **向量常量表** | **`[0,1,0,0]`（VF=2）** | **`[0,1,2,3]`（VF=4）** | **差在这** |

**结论：Man 的向量化因子是 2，C 是 4 → Man 跑两倍轮数 → 1.7 倍慢。**

**已排除**：

- 内联（两边都内联了）
- 循环对齐（两边都有 `.p2align 4`）
- 向量宽度（两边都只用 XMM/SSE2，没有 AVX）

**未确定**：为什么代价模型对同一段逻辑选了不同 VF。

已观察到的差异：Man 的 IR **没有任何 `!llvm.loop` 元数据**，clang 的 IR 有 2 处。
但 `!llvm.loop` 通常只带 `mustprogress`/unroll 提示，**不一定**是 VF 差异的原因——
不要把"相关"当"因果"。

**下一步**（留给后续）：

### 2.13b 已在 IR 层复现（2026-12-10 追加）

踩了两个坑才跑通对比管道：

1. **pass 名**：是 `loop-mssa` 不是 `loop-memssa`；而且 `loop-vectorize` 在 LLVM 23 里
   是 function pass，最小管道跑不动（两边都不向量化）——要整条 `opt -O2`。
2. **`optnone`**：`clang -O0 -emit-llvm` 的函数带 `optnone`，**整条优化全禁**。
   必须用 `clang -O1 -Xclang -disable-llvm-passes` 才拿到"无 optnone 的未优化 IR"。

对齐后同一条 `opt -O2` 的结果：

```text
Man IR  →  <2 x i32>  <2 x i64>      VF=2
C   IR  →  <4 x i32>                 VF=4
```

**关键发现：不只是 VF 不同，元素类型也不同。**

- C：循环被**窄化到 i32**，所以 128 位寄存器能放 4 路（`<4 x i32>`）
- Man：仍是 **i64**，128 位只放得下 2 路（`<2 x i64>`）

**这跟 `loop_mix` 是同一类问题**：LLVM 的 narrow 阶段没对 Man 的 IR 生效。
当时 `switch i8 → br i1` 修好了 `loop_mix`（0.82→0.98），说明这条路走得通；
`call_heavy` 剩下的差异大概率也在 narrow 的触发条件上。

> 注意 Man 的 IR 里 `l.add3` **没被内联**（`opt -O2` 后还是独立函数），
> 但最终 asm 里内联了（代码生成器的内联器干活）。所以"IR 层没内联"不等于"最终没内联"，
> 比性能要看**最终 asm**，不能只看 IR。

### 2.13c 用 pass remarks 直接问出原因（2026-12-10 追加）

```text
Man: vectorized loop (vectorization width: 2, interleaved count: 2)
C:   vectorized loop (vectorization width: 4, interleaved count: 1)
```

Man 那边还有两条未向量化的记录：

```text
loop not vectorized: loop induction variable could not be identified
loop not vectorized: could not determine number of loop iterations
```

**已排除**：`noundef`（把 C 的 IR 里 6 处 `noundef` 全删掉，VF 仍是 4）。

**根因（IR 层可见）**：Man 的循环头里**每轮都在物化字面量和比较结果**：

```llvm
bb1:                                ; ← Man 的循环头
  store i64 120000000, ptr %a3      ; 常量每轮存一次栈槽
  %t0 = load i64, ptr %a2
  %t1 = load i64, ptr %a3
  %t2 = icmp slt i64 %t0, %t1
  %t3 = zext i1 %t2 to i8
  store i8 %t3, ptr %a4             ; 比较结果再存一趟
  %t4 = load i8, ptr %a4
  %t5 = icmp ne i8 %t4, 0
  br i1 %t5, label %bb2, label %bb3
```

clang 那边是纯 SSA：`%7 = icmp slt i64 %6, 120000000` + `br i1`。

统计对比（整模块）：Man 20 次 load / 19 次 store；C 9 / 9。

**原因在降级层**：Man 的 MIR 把**每个表达式结果都落成一个局部**，
所以字面量、比较结果都会先存进 alloca、再读回来。
LLVM 的 mem2reg 能清掉大部分，但剩下的一点点影响了代价模型的选择
（宽度 2 + 交错 2，而不是宽度 4）。

### 2.13d 修法（已做一半，2026-12-10）

**做了：字面量不物化**（`crates/l-mir/src/lower.rs` 的 `lower_operand`）。

以前每个 `120000000` 都分配一个局部、写一遍、读回来；现在直接做 `Operand::Constant`。

效果（IR 层确实干净了）：

```llvm
; 改之前
bb1:
  store i64 120000000, ptr %a3
  %t1 = load i64, ptr %a3
  %t2 = icmp slt i64 %t0, %t1
; 改之后
bb1:
  %t1 = icmp slt i64 %t0, 120000000     ; 立即数
```

**但性能没有变化**：`call_heavy` 仍是 0.59，21 个基准中位 0.99（无回归也无收益）。
所以"字面量物化"**不是**那个 70% 的原因——改动保留（IR 更干净、也省了几条指令），
但不能算性能修复。

### 2.13e 根因确认：VF/交错的选择（2026-12-10）

两边最终选择的策略：

```text
Man: vectorization width: 2, interleaved count: 2   （<2 x i32> 两份）
C:   vectorization width: 4, interleaved count: 1   （<4 x i32> 一份）
```

两边**每轮都处理 4 个元素**（`%index.next = add nuw i64 %index, 4`），
循环体指令数也几乎一样（52 vs 54），窄化也都发生了（`urem <2 x i32>`）。

**决定性实验**：给 Man 的循环加 `!llvm.loop.vectorize.width = 4` 元数据后，
编译出的汇编立刻用上 VF=4 的常量表 `[0,1,2,3]`。

→ **VF=2/IC=2 就是那 70% 的原因**（2 路 + 交错 2 的洗牌延迟，不如 4 路单链）。

**为什么不直接强制 width=4**：代价模型选 2 是有理由的（寄存器压力）；
全局强制会伤到其它循环。这是一个**待评估的杠杆**，不是能随手加的补丁。
正确做法可能是：给"简单整数循环"发 `vectorize.width` 提示，
或用 `vectorize.predicate.enable=false` 之类的更细粒度元数据，
先在 21 个基准上验证不伤别的，再决定。

### 2.13g 发 LLVM 参数属性（§17.2 要求，✅ 2026-12-10）

规划 §17.2 要求：**`&mut` → `noalias`；`nonnull`/`dereferenceable`/`!range`/align**。
我们之前**一条都没发**（函数签名是光秃秃的 `define void @f(ptr %p0)`）。

已实现（`crates/l-codegen-llvm/src/emit.rs` 的 `param_attrs`）：

| 参数类型 | 发的属性 | 依据 |
|---|---|---|
| `&T` | `nonnull dereferenceable(sizeof T) noundef` | 引用非空且可解引用 |
| `&mut T` | 上面 + `noalias` | 借用检查保证唯一可变借用 |
| 标量（`i64`/`bool`/`char`） | `noundef` | 参数总有定义值 |
| `*T` 裸指针 | **不发** `nonnull`/`noalias` | 允许为空、允许别名 |

效果示例：

```llvm
define void @l.touch(ptr nonnull dereferenceable(8) noalias noundef %p0)
```

**但是：21 个基准的分数没有变化**（中位 1.00，`call_heavy` 仍 0.57）。

原因很直接：**这些基准都不用引用参数**（它们操作 `static` 数组和裸指针），
所以 `noalias`/`nonnull` 根本没机会生效；`noundef` 单独也不影响向量化宽度。

> 这条改动的价值是**合规**（§17.2 的硬要求）和**将来**（写库/驱动代码时受益），
> 不是当前基准的数字。**不能拿来当性能修复汇报。**

### 2.13i 基线门与达标门（✅ 2026-12-10）

两个门**故意分开**（§17.2 要回归门，§17.7 要达标门）：

```powershell
scripts\bench.ps1 -Check            # 回归门：单项 speed 跌 >5% 失败
scripts\bench.ps1 -Release          # 达标门：中位 ≥0.95 且 ≥5 项 ≥1.00
scripts\bench.ps1 -UpdateBaseline   # 显式更新基线（默认不更新）
```

**回归门过了 ≠ 达标。** 现在就是活例子：回归门能过（没变慢），
但达标门红着（`call_heavy` 0.58、`bytescan` 0.63、`shifts` 0.79…）。
不许用"没退化"冒充"够快"。

基线文件 `bench/baseline/<os>.json`，记录 commit / OS / CPU / rustc / LLVM / clang / runs，
跨机器比较直接跳过（比值只有在同机同工具链下才有意义）。

#### 测量噪声：5% 的门需要 9 轮才成立

第一版按 `Runs=5` 建基线、立刻 `-Check`，结果**同一份代码报了 3~6 项"回归"**。
原因是噪声：

| Runs | 同码重复测的比值波动 |
|---|---|
| 3~5 | ±7%（假警报频发）|
| 9 | ±3%（5% 门可用）|

改了两件事：
1. **交替测量**：Man/C 一轮轮交错跑（A/B/A/B），而不是"先跑完 Man 再跑 C"——
   让两边经历同一段漂移（后台负载、睿频、缓存状态）。
2. **默认 `Runs = 9`**。

> 教训：**先证明尺子比被测差异更细**。5% 的门配 ±7% 的噪声，
> 测出来的"回归"有一半是假的。

#### 抗噪三板斧（都不改阈值）

1. **交替测量**：Man/C 交错跑（A/B/A/B），抵消漂移。
2. **每项两轮取更好**（等价 min-of-2N）：单轮 9 次仍有 ±6~8%。
3. **失败项复测一次**：首次判回归 → 重编译重测；**连续两次都不过**才算回归。

验证：
- 同码连查 3 次 → 3 次通过（其中 2 次触发了复测并翻绿）
- 注入假基线（`call_heavy` 1.20 vs 实际 0.59）→ 复测后仍判 `REGRESSED`，退出码 1

> 复测是**加大样本**，不是放宽门槛：真回归连测两次还是回归。

#### 引用参数基准 `ref_axpy`

为验证 §17.2 的 `noalias` 有实际效果而加：
`run(d: &mut [i64; 1024], s: &mut [i64; 1024], rounds)`，
C 侧**故意不用 `restrict`**（C 里两个指针可能重叠，编译器必须保守）。

当前 **0.97**（过 0.95）。两条路都向量化了，Man 略慢但达标。

> 写这条基准时踩到 **P0**（2026-12-11 已修）：`let mut a: [i64; N] = [0i64; N]` 之后通过引用读会拿到垃圾值
> （见 AGENTS「已知不足」）。基准因此改成在函数内用指针清零绕开，
> 否则测的是错程序。

| Tier | 平台 | 要求 | 我们的状态 |
|---|---|---|---|
| **Tier 1** | `x86_64` | 功能 + 性能门（95–100%） | 🔶 只测了 Windows 宿主；Linux 宿主未验 |
| **Tier 1** | `aarch64` | 功能 + 性能门 | 🟡 交叉出码/链接/entry/QEMU `A` ✅；Linux 宿主与性能门 ⬜ |
| **Tier 1** | `riscv64` | 功能 + 性能门 | 🟡 交叉出码/链接/entry/QEMU `R` ✅；Linux 宿主与性能门 ⬜ |
| Tier 2 | `riscv32` / `thumbv8m` / UEFI / `wasm32` | 功能可用，性能 best effort | 🟡 `riscv32` QEMU `S` ✅；`thumbv8m`/`wasm32` 编译级 ✅；UEFI 编译+PE+**OVMF 启动** ✅ |
| 不支持 | 8 位 / 16 位 / 极小内存 / 银行切换 | — | 规划明确不做 |

**裸机目标**（`x86_64-unknown-none`、`i386-unknown-none`）不在 Tier 表里，
但有 QEMU 实测（L5b/L5c），属于语言自身能力的证据。

**1.0 至少要做到**：Tier 1 的 x86_64 在 Windows + Linux 两个宿主上全绿。
aarch64/riscv64 若做不到，1.0 就得把 Tier 1 缩到 x86_64——**这是要写进发布说明的**，
不能嘴上说 Tier 1 而实际只测一个。

### 2.13j bool 落内存往返：**测了，没用，不修**（2026-12-11）

循环头里确实有这一串（`lanc -O2 --emit-ir` 的输出）：

```llvm
bb1:
  %t1 = icmp slt i64 %t0, 120000000
  %t2 = zext i1 %t1 to i8
  store i8 %t2, ptr %a3
  %t3 = load i8, ptr %a3
  %t4 = icmp ne i8 %t3, 0
  br i1 %t4, label %bb2, label %bb3
```

原以为它是 `call_heavy` 剩余 19% 的来源。**做实验否掉了**：

1. 手工把这 5 行换成 `br i1 %t1, ...`；
2. 同一 `opt -O2` 跑向量化，读 pass remarks：

```text
清理后：vectorized loop (vectorization width: 2, interleaved count: 2)
未清理：vectorized loop (vectorization width: 2, interleaved count: 2)
```

**一模一样。** 也就是说 `opt -O2` 里的 instcombine 早就把它折掉了
（经 `opt` 之后 `icmp ne i8` 计数为 0），它在**优化前**的 IR 里存在，
但轮不到它影响代价模型或生成代码。

结论：**不修**。改了只动 IR 观感，没有收益，却要碰"bool 局部用什么类型"这种
影响面很大的地方（`llvm_ty(Bool)` 是 `i8`，聚合布局也依赖它）。

> 这已经是第三个"看起来该修、量下来没用"的候选（另两个：字面量物化、常量移位检查）。
> 教训记这里：**先量，再改**。IR 难看 ≠ 代码慢。

### 2.13l 三配置实验：width 是杠杆，但**不能全局硬编码**（2026-12-11）

用 `clang -mllvm -force-vector-width=4` 和 IR 层注入
`!llvm.loop.vectorize.width` 做了三组对照，22 个基准全跑（`scripts\vf_exp.ps1`、
`scripts\vf_exp2.ps1`）。

| 配置 | 中位 | 达标项(≥1.00) | 低于 0.95 | 最差项 |
|---|---|---|---|---|
| 基线 | 1.00 | 12 | 7 | bytescan 0.57 |
| 全局 `force-vector-width=4` | 1.00 | 9 | 6 | **nested_if 0.39**（崩塌）|
| **受控**：只给「回边跨度 ≤2 块」的循环注入 width=4 | 1.00 | **13** | **5** | ptrchase 1.03（-0.08）|
| 只注入 `interleave.count=1` | 0.99 | 8 | 8 | memops 0.79 |

**关键结论**：

1. **全局强制是错的**——`nested_if` 1.28→0.39、`branches` 1.05→0.69。
   分支密集的多块循环一强制就崩（代价模型本来是对的）。
2. **受控注入是净收益**：`call_heavy` 0.59→**0.81**、`matvec` 0.88→**1.01**、
   `arr2d` 0.94→**1.04**，达标项 12→13、低于 0.95 从 7 项减到 5 项，
   最差损失只有 -0.08。
3. **交错不是杠杆**：只限 `interleave.count=1` 反而更差（达标 11→8）。
   起作用的是宽度。

**为什么还不能直接进编译器**：`width=4` 是**按元素类型**才有意义的值。
128 位寄存器：`i32` 能塞 4 个、`i64` 只能塞 2 个。写死 4 会让 i64 循环
被拆成两个寄存器 + 额外洗牌。

**有原则的做法**：给简单循环发
「宽度 = 寄存器位宽 / 元素位宽」，也就是**不让代价模型选到比硬件原生宽度更窄**。
对 `call_heavy`（窄化成 i32）= 4 ✓；对 i64 循环 = 2（与 LLVM 自己选的一致，无副作用）。

这条要落地需要：从 MIR 的元素类型算原生宽度（`layout_of` 已有），
在 codegen 生成循环时按回边挂元数据。**属于改编译器，要先确认再动。**
### 2.13m 落地实现：`--loop-vec-width`（✅ 2026-12-11）

把 §2.13l 的实验做成编译器里的真开关（**默认关**）。

```powershell
lanc -O2 --loop-vec-width 4 -o app.exe app.man
```

实现（`crates/l-codegen-llvm/src/emit.rs`）：

- `CodegenOptions { loop_vec_width: u32 }`，默认 0 = 不发任何元数据
- `emit_module_opts(..., opts)`；`emit_module` 保持原签名（默认选项）
- `emit_term` 的 `Goto` 回边（`target <= bi`）判定「简单循环」后挂
  `!llvm.loop !N` + `!N+1 = !{!"llvm.loop.vectorize.width", i32 W}`
- 元数据定义在模块末尾统一输出（编号全局唯一，避免 LLVM "Metadata id already used"）

**「简单循环」的判据换了两次，都以数据为准**：

| 判据 | 结果 |
|---|---|
| 回边跨度 ≤2 个 MIR 块 | 太严：一个普通 `while` 在 MIR 里就有 5~6 块，多数循环不命中 |
| 回边跨度 ≤5 个 MIR 块 | 太松：`branches` 1.05→**0.80**（把该保护的保护没了）|
| **循环体内除头部条件外无 `SwitchInt`** | ✅ 采用：分支密集的循环自动排除 |

**22 基准实测（`scripts\bench.ps1 -LoopVecWidth 4`）**：

```text
call_heavy  0.58 → 0.81   （+0.23，原来最差的一项）
matvec      0.85 → 1.00
branches    1.05 → 1.07   （受保护，没被拖垮）
nested_if   1.28 → 1.27   （受保护）
arr2d       0.97 → 0.95   （-0.02）
低于 0.95 的项：7 → 6
```

> 仍未达标：`bytescan` 0.57、`shifts` 0.77、`call_heavy` 0.81、`sieve` 0.92、
> `iter_fib` 0.95、`arr2d` 0.95。**1.0 门还是红的**，这个开关只是把最难看的一项抬起来了。

**为什么默认关**：宽度 4 只在 128 位向量 + ≤32 位元素时是"原生宽度"；
换 target（aarch64 NEON 128 位可以，riscv64 V 变长）要重新算。
默认关 = 不替所有用户做这个决定；等按 target 自动推导的版本验证过再考虑默认开。
### 2.13k 现状小结（2026-12-11）

| 项 | 状态 | 结论 |
|---|---|---|
| `lanc --emit-asm` | ✅ 加了 | 调查基础设施 |
| 根因定位 | ✅ VF=2+IC=2 vs VF=4+IC=1 | pass remarks + 元数据注入双向验证 |
| 字面量物化 | ✅ 修了 | IR 干净了，**性能无变化** |
| 移位常量检查 | ✅ 修了 | **性能无变化**（LLVM 早折掉了）|
| bool 落内存往返 | ❌ **不修** | 实验证明不影响 VF/生成码（§2.13j）|
| LLVM 参数属性 | ✅ 发了 | §17.2 合规，**基准数字无变化**（基准不用引用参数）|
| VF 修正 | ⬜ 未做 | 强制 VF=4 实测 0.59→0.81，但硬编码跨平台有风险 |
| `call_heavy` | ❌ 0.58 | **1.0 硬门未过** |

**四件事改了三件，数字没动。** 说明差距不在"IR 不够干净"，而在 LLVM 对这段循环
**选了不同的向量化策略**（宽度 2+交错 2 vs 宽度 4）。
下一步只剩两条：动 `llvm.loop` 元数据，或者接受并写 waiver。

降级层两处可以立刻简化的：

1. **字面量不物化**：`let t = 120000000` 这种在比较里用的常量，
   直接做 `Operand::Constant`，不要走"分配局部 + 赋值"。
2. **`bool` 不落内存**：比较结果直接当 i1 用，不要 `zext i8 → store → load → icmp ne` 一圈。

这两处改完，循环头应该就是 `icmp slt` + `br i1`，和 clang 同形——
这也是之前 `switch i8 → br i1` 修好 `loop_mix` 的同一条思路的延伸。

> 风险：降级层动"表达式是否物化"会影响所有代码的 IR 形状，
> 必须全量跑基准 + 769 条测试确认没有回归。

> 记录这条的意义：**0.58 不是玄学，是 VF=2 vs 4 这个具体事实**。
> 即使暂时修不了，也知道该往哪儿使劲。

### 2.14 二进制体积与编译时间（✅ 2026-12-10 实测）

```powershell
scripts\measure.ps1 -Runs 3
```

```text
基线 .text：man=61415  c=61399（这部分是 CRT，两边共享）

bench         man_inc      c_inc   ratio
bitops            144        144   1.000
branches           96         96   1.000
bytescan          400        432   0.926
fib                96         96   1.000
loop_mix           96         96   1.000
matvec            816        816   1.000
memops            384        384   1.000
sieve             336        368   0.913

最差比值: 1.000   门限: 1.10  -> 通过

rustc -O      :    166.4 ms
clang -O2     :    125.8 ms
lanc -O2      :    140.8 ms
lanc / rustc  :     0.85   门限: 2.00  -> 通过
```

**两项都过**：体积最差 1.000（门限 1.10），编译 0.85× rustc（门限 2.00）。
`bytescan`/`sieve` 甚至比 C **更小**（0.93/0.91）。

#### 测量方法上的两个坑（都踩过）

1. **量整个 exe 没用**：两个编译器编同一算法，exe 总大小能**一字节不差**
   （都是 111616），因为 CRT + 导入表占绝对大头，比值恒为 1.000。
2. **量 `.text` 仍然没用**：`.text` 里也塞着 CRT（~61KB），比值还是 1.000。
   **必须扣基线**：两边各编一个空 main，取 `.text` 差值，剩下的才是"我们生成的代码"。
   扣完才看到 96~816 字节这种真实量级。

> 教训：**分母里混进公共部分，什么门都过**。以后任何比值指标都要先问
> "公共成本有多大、扣掉了吗"。

## 3. 目标矩阵（按规划 §13.9 的 Tier 分级）

| Tier | target | 1.0 要求 | 当前证据（2026-12-12） | 状态 |
|---|---|---|---|---|
| Tier 1 | `x86_64-pc-windows-msvc` | 功能 + 性能门 + 安装 | 900 条测试；QEMU x86_64；`dist/package.ps1` + doctor | ✅ |
| Tier 1 | `x86_64-unknown-linux-gnu` | 功能 + 性能门 + 安装 | 本机没有 Linux 宿主 | ⬜ 环境受阻 |
| Tier 1 | `aarch64-unknown-none` | 交叉出码 + 链接 + entry + QEMU boot；Linux 宿主另算 | `scripts/cross-smoke.ps1`：obj/ELF/entry 都是 `EM_AARCH64`，QEMU virt 串口输出 `A` | 🟡 交叉全链路 ✅；Linux 宿主 ⬜ |
| Tier 1 | `riscv64-unknown-none-elf` | 交叉出码 + 链接 + entry + QEMU boot；Linux 宿主另算 | 同上：`EM_RISCV`，QEMU virt 串口输出 `R` | 🟡 交叉全链路 ✅；Linux 宿主 ⬜ |
| Tier 2 | `riscv32-unknown-none-elf` | 功能可用，性能 best effort | `EM_RISCV` 32-bit；QEMU `virt` 串口输出 `S` | 🟡 交叉全链路 ✅（Tier 2 首项） |
| Tier 2 | `thumbv8m.main-none-eabi` | 功能可用，性能 best effort | `EM_ARM` ELF32 链接 ✅；无 QEMU 启动断言 | 🟡 编译级 ✅ |
| Tier 2 | `wasm32-unknown-unknown` | 功能可用，性能 best effort | WASM object ✅；`ld.lld` 不是 wasm 链接器，不做 ELF | 🟡 编译级 ✅ |
| Tier 2 | UEFI | 功能可用，性能 best effort | COFF + PE32+ `.efi`，**OVMF 真启动**（`EFI/BOOT/BOOTX64.EFI` → 0xE9 写 0x55） | ✅ 启动级（Tier 2） |

**验收口径**（不许拿"编译过了"冒充"平台可用"）：

1. **交叉出码**：`lanc --target T --emit-ir` → `clang -target T -c`；
   `llvm-readobj --file-headers` 的 `Machine` 必须是目标架构。
2. **交叉链接**：`lanc --target T --freestanding --kernel-only` 产 ELF；
   `llvm-readobj` 的机器类型正确、没有动态段。
3. **启动**：交叉 smoke 已在 QEMU `virt` 实跑 aarch64/riscv32/riscv64（串口 A/S/R）；
   真机仍未验，Linux 宿主也未验。
4. **Linux 宿主**：需要真机或 CI；本机（Windows x86_64）不冒充。

**本轮实测**：

```text
scripts\cross-smoke.ps1
=== aarch64-unknown-none ===
[PASS] codegen: object machine EM_AARCH64
[PASS] freestanding ELF: EM_AARCH64
[PASS] entry stub compiles/links: EM_AARCH64
[PASS] QEMU boot: UART output A
=== riscv32-unknown-none-elf ===
[PASS] codegen: object machine EM_RISCV
[PASS] freestanding ELF: EM_RISCV
[PASS] entry stub compiles/links: EM_RISCV
[PASS] QEMU boot: UART output S
=== riscv64-unknown-none-elf ===
[PASS] codegen: object machine EM_RISCV
[PASS] freestanding ELF: EM_RISCV
[PASS] entry stub compiles/links: EM_RISCV
[PASS] QEMU boot: UART output R
```

**踩到的坑（已修）**：`--freestanding` 原先无条件给 clang 加
`-mno-sse/-mno-sse2/-mno-mmx`（x86 裸机需要），但 aarch64/riscv64 的 clang
直接报 `unsupported option '-mno-sse'`。现在只对 x86 三元组加（`main.rs::is_x86_triple`）。
回归：`cross_targets_codegen_and_link_freestanding_elfs`、
`cross_entry_stub_compiles_and_links`、`cross_targets_boot_in_qemu`（891 → 892）。

## 4. edition 与迁移

- `mans.toml` 里已经有 `edition` 字段（v1 只解析不校验）
- 1.0 定为 `edition = "1"`；未来 breaking 变化 → `edition = "2"`
- 迁移工具 `lanc migrate` 留到真有 2.0 时再写——**现在不写没用的东西**

## 5. 实施顺序

```text
L7a 设计 + 基准骨架        ← 本阶段
L7b 基准补到 20 个，出报表
L7c 性能不达标就优化（不达标不许冻结）
L7d 目标矩阵验证（Linux 宿主）
L7e 冻结：文档齐、CLI 冻结、edition 落库
```

**顺序不能改**：性能门在冻结之前。否则冻完发现慢 30%，就只能要么食言、要么 breaking。

## 6. 不做的事

- 不做 LSP 的 hover/completion（要语义查询接口，等 L8）
- 不做 GUI 编辑器（E 轨道）
- 不做包注册表
- 不做增量编译（等真有大项目再说）

## 7. 规划 §18（2026-12-10 21:22 新增）：发布 / 安装 / 自动部署

规划新增了一整节 **§18 Windows/Linux 双平台发布、安装与自动部署**，
目标原文：「像主流语言一样，**下载安装包 → 安装 → 直接 `lanc` 可用**」。

### 7.1 它要求什么（照抄要点）

| 项 | 要求 |
|---|---|
| Host 支持 | Windows x86_64/arm64；Linux x86_64/aarch64（**不做 macOS**） |
| 产物 | Windows `Setup-*.exe`（Inno Setup）/ `.msi` / 便携 `.zip`；Linux `.deb`/`.rpm`/`.tar.zst` |
| 安装 | Windows 默认 per-user（`%LOCALAPPDATA%\Man\`，免管理员）；Linux `dpkg -i`/`rpm -i` |
| 部署 | PATH、`MAN_HOME`/`MAN_STD`/`MAN_PKG_CACHE`、默认 target/linker、shell 补全 |
| 命令 | `lanc --version`、`lanc doctor`、`lanc new`、`lanc run`、`lanc env --json`、`lanc target list/add/remove`、`lanc component install` |
| 合规 | `SHA256SUMS`/签名/SBOM/LICENSE；包体积预算（全量 <800MB，slim <80MB） |
| 不做 | 不打包编辑器/系统源码、不编译 LLVM、不联网/遥测、不改 shell profile |

### 7.2 现状核对（2026-12-10 21:30）

```text
lanc --version     ❌ 当成文件名去编译了
lanc doctor        ❌ 同上
lanc new           ❌ 同上
lanc run           ❌ 只有 `--run` 标志，没有子命令
lanc env           ❌ 同上
lanc target        ❌ 同上
lanc component     ❌ 同上
lanc lsp           ✅
安装器 / 打包 / 签名 / SBOM   ❌ 全无
```

**§18.8 的 16 条验收：0 条达成。**

这是**一整块新工作量**（安装器 + 打包 + 7 个命令 + 合规），
和 L7 的「性能门 + 冻结」是两条独立的线。建议单独立项（L7p 发布线），
不要塞进性能优化里做——两者的验证方式完全不同（一个看数字，一个要真装机）。

### 7.3 `lanc doctor` 最小可用形态（建议先做这个）

它是 §18 的**地基**：安装后第一件事就是 `doctor`。没有它，其他都能假装成功。

至少要检查（照 §18.5）：

1. `lanc` 自身版本/路径
2. host std 存在
3. LLVM/LLD 可执行
4. 默认 target 与 linker
5. 写权限 / 包缓存目录
6. `lanc lsp` 能启动
7. `--target <triple>` 时检查 target 包
8. 输出**可行动的**错误码

而且它必须能**明确报错**（比如缺 LLVM 时说缺哪个、怎么装），不能只打印一行红字。
