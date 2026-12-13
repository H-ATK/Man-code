# 暴力测试规划：Fuzzing & Stress（D66）

> 状态：规划（2026-12-13）  
> 适用：`Man语言开发` 的编译器/前端/MIR/LLVM 后端  
> 关系：替代“随机生成 10 万份文件 + 裸跑压力测试”的粗放方案；1.0 门见 §6。  
> 现有基线：`scripts/fuzz-long.ps1` + `tests/fuzz_smoke.rs` 的确定性 smoke；**不是 coverage-guided fuzz**。

---

## 1. 原则

1. **Fuzzing 不是“随便生成乱码”**：没有 oracle 的随机输入只能证明“没崩”，不能证明“算对”。
2. **按层做**：先前端健壮性，再差分正确性，再规模压力；不要把 10 万文件当一次门。
3. **每条失败都要最小化 + 回归**；不允许“重跑就过”的 flaky。
4. **生成器必须能到后端**：语法合法但类型错误的输入只测前端；要测 MIR/codegen，必须生成类型正确的程序。
5. **资源隔离**：超时、内存上限、临时目录、无网络、不要求管理员；随机程序只在沙箱/受控环境运行。
6. **1.0 先做 H0–H3；H4 coverage-guided 按 OQ-U-02 放 1.x**（稳定版 rustc 没有 `-Zsanitizer=fuzzer`）。

---

## 2. 分层

| 层 | 名称 | 频率 | 目标 | 是否 1.0 门 |
|---|---|---|---|---|
| **H0** | 确定性 fuzz smoke | 每次 `check.cmd` | 固定种子、无 panic/挂死；现有 3 条 | ✅ 是 |
| **H1** | 结构化语法 fuzz | 夜间/发布前 | parser/类型检查错误恢复、栈/超时 | ✅ 是（一轮） |
| **H2** | 差分正确性 | 夜间/发布前 | 静默错值、O0/O2 不一致 | ✅ 是（子集） |
| **H3** | 规模压力 | 夜间/发布前 | 大函数/大结构体/大 CFG 的时间/内存红线 | ✅ 是（预算） |
| **H4** | coverage-guided fuzz | 1.x nightly | 深层路径、语料增长 | ⬜ 1.x |

---

## 3. H0：确定性 fuzz smoke（已有，保留）

- `tests/fuzz_smoke.rs`：front-end / HIR / MIR 三条。
- 固定种子；默认 3000/1200/600 例；`scripts/fuzz-long.ps1` 可放大到 50k/20k/10k。
- 断言：**不 panic、不挂死、退出码可解释**；不是“覆盖率”。
- 每次 `scripts/check.cmd` 必跑；改动 parser/HIR/MIR 时必须跑长跑。

**不做什么**：不把 H0 说成“真 fuzz”；它只是确定性回归网。

---

## 4. H1：结构化语法 fuzz

> **状态（2026-12-13 第 124 轮）**：已落地 crates/lanc/tests/fuzz_h1.rs——check.cmd 每次跑
> 默认 120 例（MAN_H1_CASES 可调）；夜间/发布前用 scripts/fuzz-long.ps1 跑 2000 例
> （#[ignore] 长跑）。生成器：if/while/嵌套块/helper 函数/算术表达式，
> 混 30% 非法 token/未配对括号/超长标识符；每例 lanc --check 只允许退出码 0/1/2，
> 禁止 101(panic)/超时(>5s)；失败用例自动落盘 	ests/fuzz-regressions/。


### 生成器

- 基于语法生成 AST/文本：`if/while/for/match`、嵌套块、函数、struct/enum、表达式优先级；
- 合法与非法混合；嵌套深度 0–200；
- 超长标识符、重复定义、错误 token 插入；
- 对能到后端的用例，生成**类型正确**的版本（否则只测前端）。

### 执行

- `lanc --check`（不生成机器码），每例：
  - 超时 2s；
  - 内存上限 256MB（Windows Job Object / Linux `ulimit -v`）；
  - 临时目录在 `Man大文件`/`%TEMP%`，不写仓库。
- 通过标准：
  - 退出码 0/1/2（成功/编译错误/用法错误）；
  - **不允许 101 / panic / 超时 / OOM / 挂死**；
  - JSON 诊断必须是合法 JSON（如启用 `--diag-format json`）。

### 规模

- 每次夜间 1,000–5,000 个**高质量**用例；不是 100,000 个重复文件。
- 语料库按失败/覆盖 seed 增长；每个失败最小化后进 `tests/fuzz-regressions/`（小文件）。
- 覆盖率工具可用时，以新增边覆盖为准入，不盲目堆数量。

---

## 5. H2：差分正确性（抓静默错值）

### 5.1 先做 C/rustc 差分（便宜）

> **状态（2026-12-13 第 125 轮）**：已落地 crates/lanc/tests/fuzz_h2.rs（#[ignore]，scripts/fuzz-long.ps1 跑）。
> 生成器只产**有定义行为**的纯整数/分支/循环程序（每步 & 1023 掩码防溢出、除数恒非零、
> 移位量 <8、循环定界），同逻辑生成 Man 与 C；每例跑 Man --run -O0/-O2 + clang -O0/-O2，
> **四路退出码必须一致**；不一致自动落盘 	ests/fuzz-regressions/。
> **成本高**（每例 2 次 Man 编译 + 2 次 clang）：默认夜间 30 例（约 6 分钟），不进 check.cmd；
> 扩到 500 例/夜需先做编译复用（OQ：缓存同一程序的多优化级产物）。

- 生成**语义有定义**的纯整数/布尔/分支/循环程序；
- 同时生成等价 C（或 Rust）程序；
- 跑：
  - Man `--run` O0；
  - Man `--run` O2；
  - C `clang -O0/-O2`；
- 比较：退出码 + 标准输出（规范化换行/格式）；
- 不一致 → 最小化 → 人工判定是 Man 错、C UB、还是测试 bug。

**限制**：只使用有定义行为；禁止依赖未定义/实现定义行为（溢出、越界、未初始化、指针算术越界）。

### 5.2 MIR 参考解释器（后置，不作为 1.0 前置）

- 只覆盖标量、分支、循环、简单内存；
- 用同一份 MIR 跑解释器 vs LLVM；
- 解释器自身必须有独立测试；否则会把解释器 bug 当编译器 bug；
- 放在 1.x，不阻塞 1.0。

### 5.3 规模

- 夜间 500–1,000 个程序；每个 5s/512MB；
- 先做算术/控制流子集，再扩到切片/结构体/字符串；
- 每个 mismatch 都进回归。

---

## 6. H3：规模压力（定红线，不追求无限）

> **状态（2026-12-13 第 126 轮）**：crates/lanc/tests/stress_h3.rs（#[ignore]，scripts/stress-h3.ps1；MAN_H3_SCALE 可缩放）。实测（本机 debug 构建、lanc --emit-ir）：
> 
> | 场景 | 实测 | 目标 | 结果 |
> 
> | 1 万函数 | **3.0s / 145MB** | ≤10s / ≤1GB | ✅ |
> | 1 万字段 struct | **0.5s** | ≤10s / ≤512MB | ✅ |
> | 10 万行单函数 | **3.3s / 17MB** | ≤10s / ≤2GB | ✅ |
> | 200 层嵌套 | **0.5s 报 E-NEST-DEPTH** | ≤2s、不栈溢出 | ✅（v1 上限 128 层） |
> 
> 压测抓到并修掉两个真问题（KNOWN_PITFALLS P-08/P-09）：
> ① line_of 每次从头数换行 → O(n²)，1 万函数 --emit-ir 曾 **5 分钟+**；预计算 line_starts 二分后恢复近线性；
> ② ~90 层嵌套栈溢出（0xC00000FD）；改为 64MiB 编译线程栈 + parser 128 层上限（E-NEST-DEPTH），超限报错而不是崩溃。

| 场景 | 目标（暂定，记录基线后调整） | 通过标准 |
|---|---|---|
| 10,000 个函数 | ≤30s、≤1GB | 不崩、不爆栈、不超时 |
| 10,000 字段 struct | ≤10s、≤512MB | 布局正确、不 O(n²) 爆炸 |
| 100,000 行单函数 | ≤60s、≤2GB | 不崩、不爆栈、可诊断 |
| 深嵌套 200 层 | ≤2s | 报错或成功，不栈溢出 |

- 超预算要记录基线/优化项，不直接当“错误值”；
- 资源失败必须是**明确诊断**，不是静默退出/崩溃；
- 生成文件放外部临时目录，跑完清理；不入库。

---

## 7. H4：coverage-guided fuzz（1.x）

- 目标：lexer/parser/MIR verifier；夜间 `cargo fuzz`/libFuzzer；
- 需要 nightly 或独立 fuzz 构建；不要求 1.0 用户安装 nightly；
- 语料 + 崩溃最小化 + 回归；
- 与 OQ-U-02 一致：1.0 只要求 H0–H3，H4 列 1.x。

---

## 8. 失败处理协议

1. **分类**：panic / hang / timeout / OOM / wrong-value / diagnostic-invalid。
2. **最小化**：删无关代码，保留触发条件；记录命令、版本、平台。
3. **判定**：编译器 bug？测试生成器 bug？C UB？LLVM 上游 bug？
4. **修复 + 回归**：能进 `tests/` 的进测试；不能的进 fuzz corpus。
5. **不 waiver**：panic/错值不允许“已知问题”长期挂；必须修或明确不在支持范围。
6. **记录**：每轮 H1–H3 的用例数、耗时、峰值内存、失败数；写 `docs/l7/fuzz-stress-YYYY-MM-DD.md`。

---

## 9. 脚本与目录（规划）

```text
scripts/
├─ fuzz-long.ps1          # 已有：H0 长跑
├─ fuzz-structured.ps1    # H1：语法/类型生成 + 超时/内存
├─ fuzz-diff.ps1          # H2：Man vs C，O0/O2
└─ stress.ps1             # H3：1 万函数/字段/10 万行

tests/
├─ fuzz_smoke.rs          # 已有 H0
└─ fuzz-regressions/      # 最小化失败用例（小文件）
```

- 生成器/驱动优先 Rust 测试库，减少进程启动；
- 需要跑 `lanc` 二进制的场景用 batch/临时目录；
- Windows 用 Job Object 限制内存/时间；Linux 用 `ulimit`/cgroup；
- 随机程序不在宿主机上无隔离运行。

---

## 10. 1.0 门（D66）

发布 1.0 前至少完成：

- [ ] H0 全绿（每次 check；长跑记录）；
- [ ] H1 一轮 1,000–5,000 例：无 panic/挂死/超时/OOM；
- [ ] H2 子集 500–1,000 例：Man O0/O2 vs C 无 mismatch（有定义行为）；
- [ ] H3 四项压力：不崩/不爆栈，记录耗时/内存基线；超预算有明确诊断；
- [ ] 失败全部最小化 + 回归；无未解释的 panic/错值；
- [ ] H4 coverage-guided 不在 1.0 门（1.x，OQ-U-02）。

> 这比“只跑确定性 smoke”强，但**不假装**是完整 coverage-guided fuzz。  
> 如果 H1–H3 发现大量问题，先修；不要用“已经跑过 10 万文件”掩盖错值。
