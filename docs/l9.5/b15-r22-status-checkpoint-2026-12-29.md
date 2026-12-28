# B15-R22 阶段盘点（B15 R1–R22；B15 22/40；D413 连续制）——**22 轮：M1 退出审计 + QEMU 单核 4 O + x86_64 asm 断言 + 18 批 GL-11j 探针（批 53–68）**；tests 1992→**2010**；miscompile 68→**84/84**；**M1 仅剩 §9-7 verify+independent+全量门+CI 4/4**；CI B15 成功 10 轮（R2–R5/R7–R9/R11–R13）；clean 0（锁 busy）；不关闭 GL-04c——2026-12-29

> **状态（B15-R22，2026-12-29 20:xx）**：**B15 22/40**（B14 40/40 收口后 D413 连续制接批；goal active；不自行 complete）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 22 轮一览（B15 R1–R22）
| 轮 | 主题 | 结果 |
|---|---|---|
| R1 | GL-04c M1 **OC-5 探测**（probe-only） | init 除零→panic→`on_panic loop {}`→`call_once` 永不返回（>6s timeout kill；state 留 1；非 cargo 测试）；OC-5 →「部分：探测证据」 |
| R2 | 批 53 嵌套容器 4 O | 9 形（7/14/5/14/14/5/7/7/7）；**一次未定性 -Os 异常（复跑不复现；不登记 FN）** |
| R3 | 批 54 Result 路径 4 O | 9 形（3/9/5/100/7/6/8/5/6）；嵌套泛型需内层注解 |
| R4 | 批 55 Box 组合 4 O | 8 形（3/4/5/7/5/4/5/5）；`vec_pop` 返回元素值；`Vec<Box>` vec_get 不支持 |
| R5 | 批 56 trait 对象 4 O | 8 形（12/12/15/17/12/14/16/17） |
| R6 | **M1 退出标准对照审计（v2 §9）**（docs-only） | 硬缺口：QEMU 单核 4 O、asm、verify+independent+全量门+CI 4/4；**M1 未达退出标准** |
| R7 | **§9-2 QEMU 单核非竞争 4 O**（新测试 `gl04c_m1_qemu`） | QEMU x86_64 无 `-smp`；7 断言；4 O 串口 `BLK` 一致（22.28s）；**§9-2 关闭**；tests 1997 |
| R8 | **§9-4 x86_64 asm 断言**（新测试 `gl04c_m1_asm`） | `--target x86_64-unknown-none --emit-asm` 4 O；`lock cmpxchgl`（L/O/T）、`#MEMBARRIER` ≥2、无 `lfence`/`sfence`/`malloc`/`pthread`、`movl $0, L(%rip)`、`movl $2, O/T(%rip)`、`L+8(%rip)`；**§9-4 关闭**；tests 1998 |
| R9 | 批 57 trait 进阶 4 O | 9 形（30/30/23/123/23/15/6/10/32）；trait 默认方法/关联函数不支持 |
| R10 | B15 中期盘点（docs-only） | 10 轮汇总；CI R38 success 回填；M1 §9 状态更新 |
| R11 | 批 58 闭包进阶 4 O | 9 形（12/9/8/3/14/3/5/15/12）；`move` 闭包不支持 |
| R12 | 批 59 方法组合 4 O | 9 形（7/15/42/14/24/103/17/6/92）；递归 `Box<List>`/`Tree` 不支持 |
| R13 | 批 60 HashMap 算法组合 4 O | 9 形（14/15/55/17/17/153/63/38/55）；`hashmap_remove` 返回 bool；exit code 低 8 位截断 |
| R14 | 批 61 复合赋值 4 O | 9 形（70/42/20/2/12/10/13/10/104）；`&=`/`|=`/`^=`/`<<=`/`>>=` 不支持；guard `*g +=/*=` 可用 |
| R15 | 批 62 数组算法 4 O | 9 形（23/123/12/41/92/32/11/21/7）；usize 下标、`break`/`&&` |
| R16 | 批 63 引用参数与可变借用 4 O | 9 形（7/17/12/18/10/21/13/6/4）；`&mut s.n`/重借用/嵌套可用；`&mut [i64;4]` 下标不支持 |
| R17 | 批 64 enum 上的 impl 方法 4 O | 9 形（2/31/25/21/6/34/4/20/7）；enum impl 方法可用 |
| R18 | 批 65 嵌套元组/结构体 4 O | 9 形（6/5/9/18/123/21/10/10/15）；**首次运行瞬态 lld-link permission denied（重跑全过；印证 R2 异常；P-408 补记）** |
| R19 | 批 66 控制流组合 4 O | 9 形（25/10/13/15/6/5/18/8/21）；`if` 表达式不支持；**C9 首次 -O2 rc=1 系瞬态（累计第 3 次；复跑全 8）** |
| R20 | 批 67 String 操作 4 O | 9 形（3/4/7/16/2/13/13/12/3）；`string_pop/remove` 返回 char 须绑定；`insert` 第三参 char |
| R21 | 批 68 `const fn` + `static` 初始化 4 O | 9 形（5/39/25/7/30/49/16/6/42）；static 初始化器不能读另一 static（`*const i64`）；`&N`→`&*const i64`；unsafe 块非表达式 |
| R22 | **本盘点**（docs-only） | 22 轮汇总；CI 回填；继续项 |

## 2. 数值（B14 终 → B15-R22）
- tests **1992 → 2010**（+18：`miscompile_probes` 68→**84**（+16：批 53–68 共 16 个测试）；`gl04c_m1_qemu` +1；`gl04c_m1_asm` +1）；evidence OK：**bins 131 / 快照 tests 2014 / ignored 6 / cargo passed 2008 / 门预期 2010**。
- `const_static` **23 passed**（17 `gl04c_m1_*`；未改）；`miscompile_probes` **84/84**；矩阵 **129 行**（不变；summary r124–r139；MD 批 53–68）；borrow **179**；R-12 **11/11**（`AADCC60594F1B8FA` 沿用）；BI sha **`58cd568f…`** 不变（CheckOnly PASS）；clippy **0**。
- **B15 探针目录 16 个**（`b15r2,3,4,5,9,11,12,13,14,15,16,17,18,19,20,21`）共 **142 `.man`**（b15r4/b15r5 各 8，其余各 9；各带 README）；`gl-04c-m1-oc5-probe-2026-12-29/`（2 `.man` + README）；新测试文件 `crates/lanc/tests/gl04c_m1_qemu.rs`、`gl04c_m1_asm.rs`；报告 14 篇（R1–R5、R7、R8、R10、R11–R21、本盘点）+ 审计 `gl-04c-m1-exit-criteria-audit`；B15 台账 `mainline-40-rounds-2026-12-29-b15.md`；P-407..P-428。
- 3 次瞬态观测（R2 -Os rc=1；R18 lld-link permission denied；R19 C9 -O2 rc=1）均**非错编译、不登记 FN**（两次复跑全过；R18 捕获 stderr 确认 lld-link 类）；后续 probe 统一捕获 stderr。

## 3. GL-04c M1 退出标准（v2 §9）当前状态（R22）
| # | 要求 | 状态 |
|---|---|---|
| 1 | spikes S1/S2/S3 | ✅（报告在案；待 Lead 入 task-147 验收） |
| 2 | API/RAII/非竞争 4 O（含 QEMU 单核） | ✅ API/host 4 O；**QEMU 单核 4 O ✅（R7）** |
| 3 | 静态契约 SL-1..9 / OC-1..7 | ⚠→✅ 近似（17 M1 测试；`E-STATIC-NOT-SYNC` 不可达；guard 逐项负例近似） |
| 4 | IR + asm 断言（x86_64） | ✅ IR；**asm ✅（R8）** |
| 5 | 回归 | ✅（tests 2010；miscompile 84/84；矩阵 129；borrow 179；R-12 11/11；无新 IR/P0；IR-83 OPEN） |
| 6 | 文档/BI | ⚠ 本线 18 §7 + BI JSON Sync（58cd568f…）；**23 章/03/教程/手册同步与 v2 一致性复核待 Lead** |
| 7 | **验收链：verify + independent + 全量门 + CI 4/4** | ❌ **未完成**（全量门未跑（锁 busy）；CI 未全绿；task-147 verify/independent 未做） |
| 8 | 非宣称边界（O5） | ✅ 明示不称互斥/HB/多核/安全 |

- **结论：M1 仅剩 §9-7 验收链（+§9-6 Lead 文档同步/复核）；未达退出标准；不称 M1 完成/安全/多核；不关闭 GL-04c；不写 1.0 就绪。**

## 4. CI / 门 / 锁（R22 查询）
- **success**：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36 `c456ccc2`**、**R38 `9bd2a952`**、**R39 `bc359746`**、**B15-R2 `a80b29cb`、R3 `19b0e8d7`、R4 `a5f44d70`、R5 `2c1159d0`、R7 `460a9739`、R8 `da1f1e91`、R9 `a0869353`、R11 `efd3546e`、R12 `f903e633`、R13 `abfec8cb`**。
- **failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；不追溯；补提交 success 验证修复）。
- **仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、B15-R14 `431efae0`、R15 `d400ef64`、R16 `3895aa95`、R17 `9132215c`、R18 `5cd23bef`、R19 `2168326e`、R20 `d05d3c55`、R21 `db5084da`；R37/R40/B15-R1/R6/R10/R22 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑；B14 clean 0/40、B15 0/22；不称 clean**。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 5. 继续项（B15-R23+）
- **§9-7 验收链**（Lead）：verify + independent（task-147）+ 锁窗口全量门 + CI 4/4（回填 R27/R29/B15-R14–R21 等）。
- **GL-11j 批 69+**；SL-2 一般 borrow（P-384；待 Lead）；性能数字（GAP-13；待 Lead）；`E-STATIC-NOT-SYNC` 负例（不可达）；CS 单独负例；Option 其它形态。
- **23 章/03/教程/手册同步**、v2 一致性复核（§9-6；Lead 批准范围）。
- 锁窗口：`scripts\check.cmd` 全量门（D407 先例核后回收过期锁）。
- 待用户：D398 glibc 边界；发布/编辑器等。
- **B15 40/40 后仍按 D413 连续制 → 下一批/下一 Gate-L 关键块（不自行停；不自行 complete goal）。**
