# Man 语言暴力测试规划

> **2026-12-23 16:50 校准（清单整理/HOLD）**：工程 **HOLD**（只读核对，不开始干活）。服务器线删除（D108）；聚焦**嵌入式（32/64，无 8/16；Xtensa Tier3 规划）+ 独立生态**（D109）；1.0 = Gate-L + 其余设计清单项（服务器除外，其余无排除项）。**F-04 = CLOSED_WITH_LIMITATIONS（非全过）；F-03/F-02 余项 OPEN；FI-FIND-01 P0/FI-FIND-02 P1（P10 初步）→ C+2 不可 release-ready/C+3 待定；29 FI 15/11/2/1（非 29/29）；H3 未启动；原 22:00 排期取消；待重排；P0 不 waiver；Gate-L NOT PASSED；1.0 未完成；无发布；L2。** 本清单中服务器/发射/旧优先级以 D108/D109 与 `HANDOFF.md`/`Man计划总览-2026-12-23.md` 为准。


> **位置（2026-12-19）**：本清单已迁入 `Man语言开发\规划清单\Man语言暴力测试规划.md`；旧 Desktop 根路径与 `workspace/planning` 镜像已失效。

> 目标：用**独立 AI** 对 Man 语言从源码层到代码层做一次尽可能暴力的测试，找 P0/P1，不是“跑一遍 happy path”。
> 原则：**测试 AI 只读产品源码，不改产品源码**；所有测试产物写到 `C:\Users\20823\Desktop\Man-测试\audit-<日期>\`。
> 基线：以测试当天 `AGENTS.md` + 仓库实际 commit/测试数为准；不要按旧规划猜功能。
> 诚实边界：无法证明“完全没有任何问题”；目标是**零已知 P0 + 覆盖矩阵 + 可复现证据**。

---

## 0. 测试原则

1. **独立 oracle**：不能只用编译器自己验证自己；必须有手算、C/Rust 参考、LLVM verifier、解释器、QEMU 差分。
2. **P0 立即停**：发现静默错值/UB/错编译，停止扩展测试，先交最小复现。
3. **可复现**：每条报告必须有 commit、OS、命令、输入文件、期望/实际、日志。
4. **不改源码**：测试 AI 不修编译器、不改产品目录；只写测试报告/corpus。
5. **不把“未实现”当 bug**：测试前先读 `AGENTS.md`、`CHANGELOG.md`、阶段文档，列出 known unsupported。
6. **随机 + 定向 + 穷举**：fuzz 找崩溃，矩阵找语义错，差分找错编译。
7. **一个 bug 一个最小复现**：不要交“几万行项目崩了”这种报告。

---

## 1. 测试前基线（T0）

- [ ] 记录 `git rev-parse HEAD`、`git status --porcelain`。
- [ ] 记录 `cargo test --workspace` 总数/失败数。
- [ ] 跑 `scripts\check.cmd`，确认起点绿。
- [ ] 记录 `lanc --version`、Rust 版本、LLVM 版本、OS 版本。
- [ ] 读 `AGENTS.md` 当前进度与 known gaps。
- [ ] 读 `docs/l0/01-failure-model.md`、`docs/syntax-changes.md`。
- [ ] 列出“当前已实现/未实现”清单，冻结测试范围。
- [ ] 复制一份只读源码快照（避免测试中途被改）。
- [ ] 建 `Man-测试\audit-<日期>\`：`inputs/`、`logs/`、`reports/`、`corpus/`。

**基线不通过就不进入暴力测试**：先修红。

---

## 2. 范围与非范围

### 在范围内

- lexer / parser / AST / 诊断 / span / 换行 / BOM / CRLF / Unicode。
- HIR / 类型检查 / 布局 / struct/enum/match / 可变性 / 借用 / 能力 / 域。
- MIR / CFG / verifier / Drop / checked op / cast / 数组 / 调用 / asm。
- LLVM 代码生成 / `llvm-as` / O0-O2 / freestanding / QEMU / 链接脚本。
- CLI：`--check`、`--emit=mir/ir`、`-o`、`--run`、`--freestanding`、退出码。
- 包管理 lock/verify、LSP、TUI `lanc edit`（当前已实现部分）。
- 失败语义：溢出、除零、移位、`MIN/-1`、`as`、边界、panic。
- C ABI/no_mangle（仅当前已实现部分）。

### 不在范围内（当前）

- L8/L9：`String`/`Vec`/`Result`/`?`/泛型/trait/方法/切片/dyn/闭包。
- L5b 剩余：`static mut`/`#[interrupt]`/IDT/除零硬件捕获（测试当天若未完成）。
- macOS；自举 L11（可选）。
- Pure 系统、编辑器 GUI、GPU/AI/T 轨道。
- `#[link_section]`/完整 C ABI 导出（未实现就跳过）。

> 测试 AI 必须在报告开头写“本次测试覆盖/未覆盖”，避免把 known gap 当 bug。

---

## 3. 严重度定义

| 级别 | 定义 | 例子 |
|---|---|---|
| **P0** | 静默错值、UB、错编译、布局/类型漂移、ABI 错、内存破坏 | 编译通过但结果错；`match Ty` 漏分支；O0/O2 不一致 |
| **P1** | 合法源码崩溃/挂起；非法源码缺诊断；`--check` 与 codegen 不一致；MIR verifier 漏检 | parser panic；ICE；诊断码错 |
| **P2** | 诊断信息差、CLI 体验、性能回归 | 错误信息无 span；启动慢 |
| **P3** | 文档/示例/格式 | 文档错字 |

**P0 不是“崩溃”**：崩溃通常 P1；静默算错才是 P0。

---

## 4. 测试层

### T1 词法/语法/诊断

- 所有关键字、运算符、字面量、注释、属性、`@`、`@@`、`#`。
- 数字：边界、后缀、前导零、超 u64、负号、十六进制/二进制。
- 字符串：转义、未闭合、NUL、Unicode、CRLF、BOM、超长。
- 换行：LF/CRLF/混合；空行/仅注释。
- 嵌套：深括号/if/match；超深递归；超大文件。
- 错误恢复：缺 token、错 token、重复属性、未知属性。
- 不变量：不 panic、不挂起、span 在源码内、诊断确定性。

方法：

- 手写 corpus + 生成器 + coverage-guided fuzz（cargo-fuzz/AFL）。
- 对每个诊断码至少一个正例/负例/边界。
- 同一输入跑 3 次，输出必须逐字节一致。

### T2 类型/HIR/借用/能力

- 所有标量/复合类型；宽度/符号/对齐矩阵。
- `struct`/`enum`/`match` 穷尽；字段读/写/构造。
- 可变性、移动、`Drop`、未初始化、重复释放。
- 借用冲突、字段拆分、返回引用、生命周期（当前 v1 词法）。
- `#[internal]`/`#[override]`/`#[opaque]`/`#[domain]`/`Cap<T>`。
- 属性契约：`repr(C)/packed/align`、`no_alloc`、`link_section`、`no_mangle`、`used`、`interrupt`、`unsafe(reason)`。
  - 已实现的属性验效果；
  - **未实现但被接受的属性 = P0**；必须报 `E-ATTR-UNSUPPORTED` 或实现，不能静默。
- 布局：`size_of`/`align_of`/`offset_of` 与 clang 交叉验证。
- **类型推断（实现后）**：`let x = 10`→i32、`let y = 3.14`→f64、显式注解覆盖、歧义报错、不隐式拓宽/窄化、不跨函数推断、LSP hover 一致。
- 负例：每个错误码一个；不能“接受但 codegen 拒绝”。

方法：

- 手算期望类型/布局；C `sizeof/offsetof` 对照。
- 类型矩阵：每个 `Ty` 变体至少一个正例；`Ty::ALL` 驱动。
- 错误码契约：诊断码 ↔ 文档双向。

### T3 MIR

- CFG：每块一个终结符；无悬空块；def-use；Phi/临时。
- 检查：`CheckedAdd/Sub/Mul`、除零、移位、cast、drop。
- verifier：故意构造非法 MIR 负例，必须拒绝。
- MIR 打印/解析 roundtrip（如果支持）。
- **DCE（实现后）**：纯死计算可删；`Drop`/`asm!`/`unsafe`/IO 副作用不可删；`let _ = expr` 保留副作用；未使用变量 `W-UNUSED-VARIABLE`；`_` 抑制；O0/O2 语义一致。
- 优化前后 MIR 语义一致（解释器/真跑）。

### T4 代码生成/LLVM

- 每个 Ty/运算符/转换至少一个 IR 形状测试。
- `llvm-as` 全过；`-O0` 与 `-O2` 真跑结果一致。
- ABI：参数/返回/struct 传递；C ABI（若支持）。
- freestanding：入口、链接脚本、段、无动态依赖；QEMU 输出。
- 反汇编检查：`hlt`/`iretq`/`naked` 等。
- 禁止 `infer_*`/`unwrap_or(I64)` 兜底；codegen 不得 `_ =>`。
- 目标：x86_64 当前；aarch64/riscv 未实现就标“未覆盖”。

### T5 运行时/失败语义

- 整数溢出：debug/release；`MAX*2`、`MIN*-1`、u64。
- 除零、取余零、`MIN/-1`、移位越界。
- `as`：宽窄整数、浮点 NaN/越界（当前实现范围）。
- 数组越界、空指针/对齐（当前支持范围）。
- `panic_handler`：panic 路径不返回；QEMU 不复位。
- OOM/栈溢出：若实现，测可见失败；未实现标 skip。
- 期望：要么正确值，要么明确 trap/panic；**不能静默错值**。

### T6 CLI/包/LSP/编辑器

- `--check` 与真实编译退出码一致。
- `--emit=mir/ir` 可读、稳定、可 `llvm-as`。
- `-o` 路径/权限/覆盖；`--run` 退出码。
- `--freestanding` 不链接 libc/CRT；`readelf` 检查。
- 包：lock 确定性、哈希、成环、manifest 错误。
- LSP：初始化/诊断/补全/跳转/hover/关闭；JSON-RPC malformed。
- TUI：`lanc edit` 启动/打开/保存/脚本驱动；不崩终端。
- 跨平台：Windows/Linux 路径、CRLF、BOM。

### T7 安全/对抗

- 恶意源码：超深嵌套、超大 token、超长字符串、OOM、递归。
- 路径：`../`、symlink、junction、绝对路径、workspace 逃逸。
- 包：恶意 manifest、哈希不匹配、lock 篡改、路径穿越。
- LSP：畸形 JSON、超大消息、慢客户端、并发取消。
- 编译器不能执行源码里的任意代码/命令。
- 资源限制：时间/内存/输出大小；不能挂死 CI。
- 测试 AI 不得用恶意代码攻击宿主机；只在隔离 VM/容器。

### T8 差分/oracle

- MIR 解释器 vs 编译产物（若解释器可用）。
- O0 vs O2 vs release/debug。
- Man vs C/Rust 小基准（算术/ABI/布局）。
- clang `sizeof/alignof/offsetof` 对照。
- LLVM verifier/`llvm-as`。
- QEMU 真跑 vs 期望输出/退出码。
- 同一输入重复构建，IR/产物哈希稳定（排除时间戳/路径）。

### T9 性能回归（次要）

- 21 基准；中位数/方差；O0/O2。
- 只记录回归，不作为本次暴力测试主目标；P0 优先。

### T10 集成/真实项目

- 示例项目、`.mans` 库、workspace、包 lock。
- LSP + TUI 编辑器闭环。
- 跨平台路径/编码。
- 不用未实现特性硬凑。

---

## 5. 测试矩阵

| 维度 | 取值 |
|---|---|
| OS | Windows 11 x64、Ubuntu 22.04/24.04 x64、Fedora（容器/VM） |
| 构建 | debug、release；O0、O2 |
| 目标 | x86_64 host、x86_64 freestanding/QEMU；其他标未覆盖 |
| 输入 | 最小、边界、非法、超深、超大、随机 |
| oracle | 手算、C/Rust、clang 布局、LLVM verifier、QEMU、MIR 解释器 |
| 工具 | `cargo test`、`scripts\check.cmd`、`lanc`、`llvm-as`、`readelf`、`objdump`、QEMU |

每个组合不必全跑；高风险组合优先：

1. 每个 P0 语义规则 × O0/O2。
2. 每个诊断码 × 正/负例。
3. 每个 Ty 变体 × 布局/ABI。
4. 每个失败语义 × debug/release。
5. 每个 CLI 模式 × Windows/Linux。

---

## 6. 测试语料库

目录：

```text
Man-测试/audit-<日期>/
  baseline.md
  scope.md
  inputs/
    lexer/
    parser/
    types/
    borrow/
    mir/
    codegen/
    runtime/
    cli/
    security/
  corpus/
    seeds/
    generated/
  logs/
  reports/
  coverage.md
```

每个 case：

```text
case-id/
  input.man
  command.txt
  expected.txt
  actual.txt
  notes.md
  ir/ (可选)
```

规则：

- 最小化：删到不能再删仍复现。
- 命名：`P0-<layer>-<short>`。
- 不把测试文件写进 `Man语言开发/`。
- 生成物/临时文件只放 `Man-测试`。

---

## 7. 执行阶段

### Phase 0：基线

- 跑全量测试/质量门；记录 commit/版本。
- 冻结范围；列 known unsupported。
- 不通过就停。

### Phase 1：静态对照

- 规划/规范 vs 实现：每条语法/类型/失败语义是否有测试。
- 找“语义接受、codegen 拒绝”的路径。
- 列覆盖缺口。

### Phase 2：fuzz/负例

- lexer/parser fuzz；畸形输入。
- 记录所有 panic/hang/OOM；最小化。
- P1 可继续，P0 停。

### Phase 3：语义矩阵

- 类型/布局/借用/能力/域。
- 诊断码正负例。
- clang/手算差分。

### Phase 4：MIR/codegen/运行时

- verifier 负例；IR 形状；O0/O2；QEMU。
- 失败语义矩阵。
- C ABI/链接/段。

### Phase 5：对抗/集成

- 路径/包/LSP 恶意输入；资源限制。
- 示例/workspace/TUI。
- Windows/Linux 差异。

### Phase 6：报告/回归建议

- P0 最小复现；P1 列表；覆盖图。
- 建议新增回归测试；不直接改产品源码。
- 修复后复测同一 corpus。

---

## 8. 报告模板

```text
ID: P0-codegen-001
Severity: P0
Commit: <sha>
OS: Windows 11 / Ubuntu 24.04
Command: lanc ...
Input: <最小文件>
Expected: ...
Actual: ...
Layer: lexer/parser/HIR/type/MIR/codegen/runtime/CLI
Evidence: IR/MIR/asm/log
Repro: 3/3
Root cause guess: ...
Workaround: none
Suggested regression: ...
```

要求：

- 一报告一问题；不合并多个根因。
- 附最小输入；不附整个项目。
- 不修改产品源码；不提交修复。
- P0 先发，不等完整报告。

---

## 9. 通过标准

- [ ] P0 = 0。
- [ ] P1 全部有报告/复现/分诊。
- [ ] 声明的覆盖矩阵有记录；未覆盖项明确列出。
- [ ] fuzz 至少运行规定时长/种子数（建议每层 ≥30 分钟，资源允许）。
- [ ] Windows/Linux 都跑过核心矩阵。
- [ ] O0/O2 差分全绿。
- [ ] 诊断码契约全绿。
- [ ] 测试语料库/报告可复现。
- [ ] 修复后同一 corpus 复测通过。

**不能写“完全没有任何问题”**；只能写“在本矩阵/本时长内未发现 P0/P1”。

---

## 10. 当前 known unsupported（测试 AI 必读）

测试当天以 `AGENTS.md` 为准；当前大致包括：

- `String`/`Vec`/`Result`/`?`/泛型/trait/方法/切片/dyn/闭包（L8/L9）。
- `str` 布局、`print`/`format` B–E。
- L5b-4 除零捕获（若测试当天未完成）；`static mut`/`#[interrupt]`/IDT/`lidt` 已通。
- macOS；自举 L11（可选）。
- Pure 系统、编辑器 GUI、GPU/AI/T。
- 完整 C ABI 导出、`#[link_section]`、shared library（若未实现）。
- **属性契约**：未实现属性现在应报 `E-ATTR-UNSUPPORTED`（`df19dae`）；测试要确认不再静默接受，已实现属性要验效果。
- **x86_64 启动**：M1–M5 已完成（QEMU 输出 `BLM`；默认 freestanding 可启动）；测 IDT/除零时确认目标确实是 x86_64，不要再拿 i386 冒充。
- **局部类型推断 / MIR DCE / 未使用变量诊断**：设计已记录，尚未实现；测试时标“未实现”，不要当 bug；实现后再测。

这些不是 bug；不要浪费 P0 名额。

---

## 11. 测试 AI 的权限与隔离

- 只读 `Man语言开发/`；不写产品目录。
- 可写 `Man-测试/audit-<日期>/`。
- 不修改 git 历史/不提交产品仓库。
- 不联网拉依赖；用已安装工具链。
- 不运行不可信源码在宿主机；用隔离 VM/容器。
- 发现 P0 先报告，不自行改代码。
- 报告交给用户/实现 AI；修复由实现侧做。

---

## 12. 一句话

**这份规划不是“跑一遍测试”，而是“独立 AI 用 fuzz + 矩阵 + 差分 + 对抗输入，从 lexer 到 LLVM 到 QEMU 找 P0/P1，并留下可复现证据”；测试 AI 只读产品源码，测试产物只进 `Man-测试`。**

## 2026-12-23 H3/29 FI 校准

- H3-overnight（IR-24）：HOLD 已取消/未启动（原 22:00 job kill）；清单完成/用户开工后重排；H3 5×/3× 已有；8h overnight 仍缺。
- 29 FI：15/11/2/1（A 7/7；Linux 子集；B07 dnf PASS；非 29/29）；**FI-FIND-01 P0/FI-FIND-02 P1（P10 初步）** → F-02/F-03/C+2 阻断/C+3；E01/E02 P0 需主线/H3；Windows/物理/arm64/C03 待。
- 只读核对（HOLD）；不默认 waiver；P0 不 waiver；不写 29/29。
