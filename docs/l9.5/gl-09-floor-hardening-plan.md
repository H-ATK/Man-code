# GL-09 地基硬化实施计划（语言/编译器可信）

> 状态：⬜ **未开始**；本文件只排顺序、证据与出口，不代表已实现。
> 规范：`Man语言设计文档/17` §3.2.16.1（门定义）、`22` §4.0（地基清单/GAP-01..26）；Gate 清单 **GL-09**（v2 补丁）。
> 规则：GL-09 不替代 GL-01..08，是"语言/编译器/运行时可信"的**补充门**；**P0（GAP-01/02/03/07/25）不得 waiver**；GAP-26（形式化/认证）不进 Gate-L；不写工期，只认证据。
> 边界：库/驱动/板卡/网络/FS/GPU/UI/教程/Windows 集成**不在地基表**，是地基之上的建筑。

## 0. 九项地基与现状（2026-12-14 第 130 轮核对）

| # | 地基项 | 对应 GAP/GL | 现状（真） | 第一刀（可先做） |
|---|---|---|---|---|
| G9-a | 语义健全性 | GAP-01/02/04/08 | 🟡 部分：GAP-01/02 已关闭、D70 全检查、借用检查在；**第 161 轮补漏**：数组越界检查在地点/操作数路径（`return a[i]`/`a[i]=v`/`g(a[i])`）被绕过（P0），已修 + QEMU/MIR 回归；**未证明**借用 vs `noalias` 一致；无 conformance；无 provenance/未初始化/部分 move 规则 | 写 GAP-01 负例集（UB 4 类）+ 借用/参数属性一致性测试；建 `tests/conformance/` |
| G9-b | 并发/ISR | GL-04c、GAP-03/18；23 章 | 🟡 原子/fence 指令已发（x86 运行级）；无 `Send`/`Sync`/线程/happens-before/ISR 借用检查；**GAP-18 已关闭（第 141 轮：cld/red zone/符号审计/ISR fxsave-fxrstor + QEMU 浮点往返）** | 剩余：23 章并发负例集 + `Send`/`Sync`（GAP-03） |
| G9-c | 能力/地址空间 | GL-04d、GAP-07/23 | 🟡 `Cap` 不可复制/域检查在；**无撤销/epoch/UserPtr/独立页表/CR3/syscall ABI** | UserPtr 类型 + syscall copy/validate 契约（24 章）先行；Cap 撤销设计进 10/12 章 |
| G9-d | 生命周期/分配 | GL-04a 剩余、GL-08、GAP-06/17/20 | 🟡 **G8-0 第一刀**：String/Vec/`alloc` OOM→panic（第 130 轮）；Drop 显式+隐式主体已落地；缺 Drop trait/pattern binding/泛型 move/panic=abort；无 `try_*`/allocator 注入/`PlatformSpec` | Drop trait + `panic=abort` 规则；`try_*` 与 freestanding 分配器注入（G8-0 剩余） |
| G9-e | ABI/FFI | GAP-10 | 🟡 `extern "C"`/`#[no_mangle]` 最小可用；无版本化结构体/回调互测/对齐负例 | Man↔C 双向互测 + `repr(C)` 版本化规则 |
| G9-f | 工程模型 | GAP-22/11 | ⬜ 无多包 workspace/`#[cfg]`/目标选择/确定性构建/增量 | 多包 workspace 最小工程 + 确定性产物哈希 |
| G9-g | 调试/可观测 | GAP-24 | 🟡 第 162 轮：`lanc dap` Windows x64 行断点/单帧/寄存器 + **标量局部变量/参数**（`-g` `dbg.declare`、`DW_OP_fbreg`、DAP Locals）；无 CFI/多帧/运行中 pause/聚合变量/跨平台/裸机（`docs/l6/dap-locals-2026-12-15.md`） | CFI/多帧回溯 + 裸机 panic/串口帧协议 + 跨平台 DAP |
| G9-h | 编译器正确性 | GAP-25（+GAP-08） | 🟡 **第 159–172 轮**：`tests/conformance.rs` 常驻 **13 测试**——正例 100 例 × `-O0..-O3/-Os` 五档、负例 111 例预期诊断码、**Man↔C 差分 smoke 6 例退出码 + 2 例 stdout（第 166 轮）**、IR/MIR 确定性、**宿主 exe 可复现（`/Brepro`；`-g` 第 165 轮修复）**、**freestanding 内核/裸内核 ELF 可复现**、**7 target × 五档 IR smoke**、**目标机 QEMU 运行（3 target × `-O0/-O2`，第 167 轮；`target_runs=6`）**、**错编译探针集 `miscompile_probes.rs`（8 测试：7 个 IR/运行/诊断探针 + 第 168 轮失败最小化归档 10 例；P0-13/19/23/26/11/14+161/bool 插值 + P0-20/21；P0-24 由 l-mir 回归覆盖）**；**第 164 轮修 2 个 P0**：f32↔f64 `as` 非法 `bitcast`（改 fpext/fptrunc）、重复结构体字段未拒绝（`E-RESOLVE-DUPLICATE`）；**第 165 轮修 `-g` 宿主 exe 可复现**（`/debug:none` + `/debug:dwarf`，不产 PDB、保留 DWARF）；**第 166 轮落证据脚本 `scripts/conformance-report.ps1` + 报告 `docs/l9.5/conformance-report.json` + H2 stdout + 跨目标五档**；**第 168 轮落失败最小化归档（`tests/regressions/` 10 例 + 归档测试）**；**第 169 轮落机器可读文法/判定规则（`docs/spec/man-grammar.ebnf` 64 规则 + `grammar-decisions.json` 12 条/11 优先级 + `grammar_contract.rs` 2 测试）**；**第 170 轮落 parser 代表样本 26 条 + 05 §4.1.1 回填 + extern 声明返回类型修复（契约测试 4 个）**；**第 171 轮落 conformance 系统分组（9 类 / 211 例 / min_total 全过）**；**第 172 轮落 Linux/ELF 目标产物 clean rebuild 哈希一致 + Alpine quick smoke**；计划 `docs/l9.5/gap-25-compiler-correctness-plan.md`；仍缺 parser 与文法完整等价性（26 条样本非证明）、Linux 宿主原生全量构建/测试、**真机运行**（QEMU 3 target×2 已做）、CI 实跑、证据进 CI | CI 矩阵（Windows/Linux x64；多 O 级）实跑 + 可复现构建哈希 + 错编译回归 |
| G9-i | 规范/手册/契约 | GL-05/06/07 | 🟡 诊断码生成（84）；手册/dogfood/属性/CLI 契约未做 | 参考手册骨架 + `gen-diag-list -CheckOnly` 修成可 CI（planned-code 允许名单） |
| — | 认证（可选） | GAP-26 | ⬜ 不进 Gate-L | 不做/1.x |

## 1. 顺序与依赖

```text
G9-a 语义健全性（GAP-01/02 负例 + noalias 一致性）      ← P0，先做
  → G9-b 并发/ISR（GAP-18 已关闭；剩余 GAP-03/GL-04c：Send/Sync/ISR 借用/负例集）→ GL-04c 并发
  → G9-d Drop 剩余与 G8-0 剩余（try_*/allocator 注入）→ GL-04d Cap/UserPtr（GAP-07/23）
  → G9-e ABI/FFI（GAP-10）→ G9-f 工程模型（GAP-22/11）
  → G9-g 调试（GAP-24）→ G9-h 编译器正确性（GAP-25）→ G9-i 手册/dogfood/契约
```

理由：P0 语义/借用正确性是"编译器可信"的地基；启动契约与并发是 Pure 入口；Drop/分配是编辑器/Pure 的共同前置；ABI/工程/调试/正确性可并行但都必须在 Gate-L 前有证据；G9-i 依赖前面特性的手册化。

## 2. 关键交付与证据（每条必须落到命令/产物/CI/签核）

### G9-a 语义健全性（P0，不得 waiver）\n\n> 进度（2026-12-14 第 132 轮）：**P17-5 已修**——`TyData::ALL_KINDS` + 穷尽 `kind()` + `l-types/tests/matrix.rs` 25/25 矩阵（`is_copy`/`needs_drop`/布局 + `Format` 无布局 panic 负例）；硬规则 3 达成。**第 133 轮：GAP-01（P0）已关闭**——返回引用 `E-BORROW-ESCAPE`（保守）、引用算术 `E-REF-ARITH`、负移位 trap、返回型 panic handler `E-PANIC-HANDLER-RET`、越界既有检查；5 条回归（含 QEMU 负移位 trap），诊断码 87。**剩余**：GAP-02 路径敏感数据流/经投影读、GAP-04/08、部分 move/provenance。**第 134 轮**：GAP-02 部分修复——读-写/移走冲突已查、`noalias`/`nonnull`/`dereferenceable` 默认关（`--param-attrs=on` 实验性）、反例集；**第 135 轮**：`asm!` 输入/输出参与借用检查（34 例反例）；**第 136 轮**：借用检查按块数据流 + join；**第 137 轮**：投影读写 provenance-lite + 临时借用语句作用域；**第 138 轮：枚举读纳入检查，GAP-02 关闭**（42 例反例；范围=安全子集；属性仍默认关）。**第 139 轮**：GAP-18 部分——freestanding 内核符号/动态依赖审计进 CI（x86_64+i386）；**第 140 轮**：ISR 已用 fxsave/fxrstor 保存 x87/XMM（CR4.OSFXSR），IR + QEMU boot/interrupt 通过；浮点 QEMU 专项往返仍未做。
- 负例集：越界、整数溢出、悬垂引用、未初始化、部分 move、负移位、`MIN/-1`（GAP-01 的 UB 4 类 + 11 章失败语义）。
- 借用 vs `noalias`：`&mut` 的 `noalias` 属性与词法借用/临时引用规则一致性测试（IR 断言 + 运行级）。
- 退出：负例全绿 + 无"语义接受/出码拒绝"（硬规则 2）+ 借用/属性矩阵。

### G9-b 并发/ISR（GL-04c）

> 进度（2026-12-14 第 131 轮）：**GAP-18 第一刀已落地**——x86 `_start` 桩先 `cld` 再 `rep stosb`；x86_64 裸机 clang 加 `-mno-red-zone`（`image.rs` 与 `main.rs` 共用 `freestanding_x86_cflags`）；回归 `emit.rs::entry_stub_clears_direction_flag_before_bss` 与 `main.rs::freestanding_x86_flags_disable_red_zone_on_64bit`。**第 139 轮**：`llvm-nm -u` 空 / 无 `NEEDED`/`.dynamic`（x86_64+i386）。**第 140 轮**：ISR 保存 x87/XMM（CR4.OSFXSR + fxsave/fxrstor）。**第 141 轮**：修 FXSAVE 区地址错位（保存/恢复相差 512B = 假恢复）+ QEMU 浮点往返 `crates/lanc/tests/fp_context.rs` → **GAP-18 关闭**。**第 142 轮**：ISR-1/2/3/6 静态检查（`E-ISR-RET`/`E-ISR-REF-SIGNATURE`/`E-ISR-ALLOC`）+ 原子序 IR/x86-64 指令证据（`crates/lanc/tests/atomics.rs`）；诊断码 90。**第 143 轮**：ISR-7 非原子 `static mut` 检查（`E-ISR-STATIC-MUT`，调用图；Atomic/只读 static 放行，`#[unsafe(reason)]` 显式豁免）+ QEMU ISR/主上下文共享测试（`crates/lanc/tests/isr_shared.rs`，`BLSOD`，单核）；诊断码 91。**第 144 轮**：R-09 原子指针对齐（运行期 `ptr & (align-1) != 0 → panic`，静态全局免查；QEMU+IR）；**第 145 轮**：静态 `#[repr(align(N))]` 不得小于自然对齐（`E-ATTR-VALUE`）+ 15 条并发规则负例；**第 146 轮**：`asm!` 默认 `~{memory}`（`pure`/`nomem` 除外；`clobber("memory")` 接受）+ DCE 不删原子/volatile 的 IR 回归；**第 147 轮**：`Send`/`Sync` 自动推导（`l-types` `is_send`/`is_sync`，SS-1..SS-8）+ 不可变 `static` 必须 `Sync`（`E-STATIC-NOT-SYNC`）；**第 148 轮**：ISR-9 理由强制（`E-ISR-REASON`）+ 属性叠写 + PIT 异步 IRQ/irqsave/嵌套 ISR QEMU 证据（`isr_async.rs`）；**第 149 轮**：`#[interrupt]` 仅 x86 目标（非 x86 → `E-ISR-TARGET`，修跨目标错发 x86 ISR 桩）+ 12 章现状同步；**第 150 轮**：`CriticalSection` 令牌/RAII（`critical_section_enter()`；非 Copy/Send/Sync、析构恢复先前 IF、可嵌套；QEMU `BLSAFRNQD`）+ `let _x` 局部不再报未使用；**第 151 轮**：`#[blocking]` 属性 + ISR-4 阻塞调用图（`E-ISR-BLOCKING`）+ ISR-8 ISR 内嵌套 CS（`E-ISR-CS`）+ CS 析构不误报分配（`no_alloc`/ISR-3 精度）；诊断码 96，1174 绿；**第 152 轮**：SYN-3 第一刀 `Shared<T>` 令牌门控（`TyData::Shared`；`shared_new`/`shared_read`/`shared_write` 必须 `&CriticalSection` → 无令牌 `E-TYPE-MISMATCH`；v1 标量 T；QEMU `shared.rs` `BLV`；矩阵 25→26/26）；1178 绿；**第 153 轮**：`CriticalSection` 类型可命名/防伪造（未初始化 `let`/`const`/`static`/返回引用拒绝；helper 可持 `&CriticalSection`）+ 聚合/容器 move 补齐（`[s,s]`/`[cs,cs]`/`H(cs)`/`vec_push` 后源不可再用 → `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`）；BI-24（24 条内建名）；1180 绿；**第 154 轮**：ISR 调用图内禁止间接调用（fn 指针/`dyn`/闭包）→ 新码 `E-ISR-INDIRECT`（诊断码 97）+ `#[no_alloc]` 拒间接调用（`E-UNSUPPORTED`）；1182 绿；**第 155 轮**：`Shared<T>` 放宽到 Copy 纯数据 T（Copy 结构体/数组/元组整值 volatile 读写；非 Copy/引用/令牌载荷仍 `E-UNSUPPORTED`；QEMU `Pair` `BLV`）；1183 绿；**第 156 轮**：`CriticalSection` 临界区内效果检查（新码 `E-CS-EFFECT`，诊断码 98）：令牌持有期间禁止分配/释放、`print`/`kprint`、`#[blocking]`（含经调用链）、未知外部/间接调用；`drop(cs)` 后解除；1184 绿。**第 157 轮（GAP-07 第一刀）**：`cap_from_mmio`/`cap_mmio_read`/`cap_mmio_write` 进 03/18 内建名 BI-25；`lanc audit unsafe` 审计 `cap_from_mmio` 构造点与 `unsafe fn`；Cap 反伪造/反复制（`[cap,cap]`/`take(cap);take(cap)`/含 Cap 结构体复制 → `E-USE-AFTER-MOVE`；未初始化/`static`/`const`/含 Cap 聚合 → `E-UNSUPPORTED`）；1187 绿、诊断码 98 不变；**第 158 轮（GAP-03 收口）**：ISR/`#[no_alloc]` 调库函数或无函数体 `extern "C"` 声明 → `E-ISR-EXTERN`（诊断码 99）/`E-UNSUPPORTED`；`unknown_external_usage` 不动点；1188 绿；**第 159 轮（GAP-25 第一刀）**：`crates/lanc/tests/conformance.rs` 常驻——语义 conformance 27 例 × `-O0/-O2`、Man↔C 差分 smoke 6 例、IR/MIR 确定性、7 target IR smoke；计划 `docs/l9.5/gap-25-compiler-correctness-plan.md`；1192 绿、诊断码 99 不变；**第 160 轮（GAP-25 第二刀）**：正例 32 例 × 五优化级（`-O0/-O1/-O2/-O3/-Os`）+ 负例 23 例预期诊断码 + 宿主 exe 可复现（`/Brepro`；两次构建逐字节相同）+ 差分/确定性/多目标保留；1194 绿、诊断码 99 不变；**第 161 轮（P0 修复）**：数组运行期越界检查在地点/操作数路径（`return a[i]`/`a[i]=v`/`g(a[i])`）被绕过（静默越界）→ `try_place` 数组 Index 补 `check_array_bounds`；QEMU 3 内核 + MIR 3 路径回归；GAP-01 关闭后补漏 / GAP-25 错编译回归首例；1196 绿、诊断码 99 不变。**未做**：ISR 借用深层规则/Send-Sync/`CriticalSection`/happens-before/ISR-4/8/QEMU SMP/litmus/≥10 并发负例（GAP-03/GL-04c）。
- 23 章负例 ≥10（数据竞争、非 Send 跨线程、ISR 借用、原子序误用）；启动契约：✅（`cld`、x86_64 `-mno-red-zone`、`llvm-nm -u` 空、ISR 浮点往返；GAP-18 已关闭）。
- 退出：并发负例 + QEMU SMP/中断 + ISR 契约测试；**未过不得开工编辑器/Pure**。

### G9-c 能力/地址空间（GL-04d、GAP-23）
- `UserPtr<T>` 不可直接解引用；syscall 边界 copy/validate；Cap 撤销/epoch/派生失效；独立页表/CR3（Pure Gate-S 前置）。
- 退出：能力负例（E-CAP-REVOKED 等）+ 用户态隔离负例 + syscall ABI 版本/参数校验。

### G9-d 生命周期/分配（GL-04a 剩余 + GL-08）
- Drop trait、pattern binding、泛型 move、`panic=abort` 规则；`try_*`/OOM 注入/allocator 注入/`PlatformSpec`。
- 退出：Drop/move 回归 + OOM 注入测试 + freestanding allocator 预算测试。

### G9-e ABI/FFI（GAP-10）
- C ABI 子集、版本化结构体、回调 ABI、对齐/packed 负例、Man↔C 双向互测。
- 退出：真实 host C 互测；版本不匹配有定义错误。

### G9-f 工程模型（GAP-22/11）
- 多包 workspace/`#[cfg]`/目标选择/包依赖/确定性构建入口；增量/缓存（LSP 复用基线）。
- 退出：多包内核工程构建 + 同输入产物哈希一致；LSP 10k 行 <200ms/次（GAP-11 目标）。

### G9-g 调试/可观测（GAP-24）
- DWARF 变量位置、CFI、多帧回溯；跨平台 DAP；裸机 panic/串口帧协议。
- 退出：变量/多帧/QEMU 调试证据（DAP 命令/产物）。
> 进度（2026-12-15 第 162 轮）：**DAP 标量局部变量/参数**已落地——`-g` 发 `DILocalVariable`/`DIBasicType` + `llvm.dbg.declare`（参数+用户 `let`，只标量），LLVM 出 `DW_OP_fbreg`（-O0，frame base RSP）；`lanc dap` 解析 `.debug_info`，`scopes` 加 Locals(ref=2)，`variables` 读 `RSP/RBP+off` 并按类型格式化；可见性按声明行（参数入口可见、局部声明行之后、同名取最大声明行）；顺手修 `parse_functions` 的 `DW_TAG_` 匹配 bug。证据 `docs/l6/dap-locals-2026-12-15.md`；`dap.rs` 单元 5 条 + `checks.rs::debug_info_emits_scalar_locals_and_skips_aggregates` + `dap_shows_scalar_locals_and_params_at_breakpoint`（端到端 a=3,b=4,c=7 → next → d=14）。仍缺：聚合/指针/字符串变量、`evaluate`、词法块隐藏、`pause`、多帧/CFI、跨平台/裸机、`stopOnEntry` 边界。

### G9-h 编译器正确性（GAP-25，P0）
- conformance 套件；Man↔C 差分（H2 扩量）；错编译检测；多目标/多 O 级 CI；可复现构建哈希。
- 退出：CI 矩阵全绿 + 错编译回归 + 同输入哈希一致；P0 不得 waiver。
- **进度（2026-12-15 第 172 轮）**：conformance 正例 100/负例 111（≥200 规模达标）；探针 8 测试（含失败最小化归档 10 例；P0-20/21 已补；P0-24 由 l-mir 回归覆盖）；文法契约 4 测试（64 规则/12 决策/11 优先级/26 样本/05 同步）；系统分组 9 类 / 211 例（min_total 全过）；Linux-target musl ELF clean rebuild 哈希一致 + Alpine quick smoke；第 164 轮修 2 个 P0（f32↔f64 `as` 非法 bitcast；重复结构体字段静默接受）；freestanding 内核镜像+`--kernel-only` ELF 两次构建逐字节相同；第 165 轮修 `-g` 宿主 exe 可复现（Windows `/debug:none` + `/debug:dwarf`）；**第 166 轮**：`scripts/conformance-report.ps1` 产出 `docs/l9.5/conformance-report.json`（12 tests / 100 正 + 111 负 / 探针 7），H2 stdout 差分 2 例，跨目标五档（7×5）；**第 167 轮**：目标机 QEMU 运行（aarch64/riscv64/riscv32 × `-O0/-O2`，6 次串口计算断言；13 tests；`target_runs=6`）；**第 168 轮**：失败最小化归档（`tests/regressions/` 10 例 + 归档测试；`regression_cases=10`）；**第 169 轮**：机器可读文法/判定规则（64 规则/12 决策/11 优先级；契约测试 2 个）；**第 170 轮**：26 条 parser 代表样本 + 05 §4.1.1 回填 + extern 声明返回类型修复（契约测试 4 个）；**第 171 轮**：conformance 系统分组（9 类 / 211 例）；**第 172 轮**：Linux/ELF 目标产物 clean rebuild 哈希一致 + Alpine quick smoke；仍缺 parser 完整等价性、Linux 宿主原生全量构建/测试、真机运行、CI 实跑、证据进 CI。**（G9-h 未过）**

### G9-i 规范/手册/契约（GL-05/06/07）
- 参考手册（只读文档能写代码）、首个 UART 驱动教程、不变量清单；dogfood ≥5k 行；属性/CLI 生成 + CI `git diff --exit-code`。
- 退出：手册可写代码 + dogfood 记录 + 生成式契约 CI 绿。

## 3. 与既有计划的关系

- `docs/l9.5/implementation-plan.md`：GL-04a..f（G9-d/c/b 的主体）。
- `docs/l9.5/gl-08-platform-contract-plan.md`：GL-08（G9-d 的平台/分配部分）。
- `docs/l7/dogfood-plan.md` / `contract-generation-plan.md`：G9-i。
- GL-09 的 **P0 项不得 waiver**；P1 waiver 必须写影响面+补救（17 §3.2.16.1）。

## 4. 诚实边界

- 本文件是**计划**；GL-09 当前**未过**，任何"地基已强"的表述都违规。
- GAP-26（形式化/认证）可选、不进 Gate-L；不得拿它当 1.0 阻塞项。
- 不写工期；所有 ✅ 必须有命令/产物/CI/签核，不接受"本地绿"代替。
