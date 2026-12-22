# GAP-25（P0）解析器 token 移动与 clone 消除——readall 解析段 0.174→0.150–0.154s（B5-R17，2026-12-23 凌晨）

> 性质：**GAP-25（P0 编译器正确性/性能）主线增量**；B5 批第 17 轮（夜间 20 轮内）。readall 40k（`--emit-mir`，`MAN_PHASE_TIME=1`）：R16 树 parse **0.174s**（此前实测；R7 树 parse 0.174、总 0.91）；解析器每消费/窥视一个 token 就 `peek().clone()`——readall 中 `Ident(String)` 在 `parse_unary`/`parse_postfix`/`parse_primary`/`parse_stmt`/`ident` 被反复克隆（每标识符 2–4 次堆串克隆）。
> 改动：`crates/l-frontend/src/parser.rs`（**仅解析器内部**；语法/诊断码/AST/错误恢复/CST 输出不变）：① `bump()` 改为 `mem::replace` **移动**当前 token 的 kind（占位 `Eof`，`span` 保留给 `prev_span`）——解析器只前进不回溯（`pos` 仅 `+=1`；`peek_at(n)` 只看 `n>=1`；进度守卫用 `before = pos`），已消费 token kind 不再被读；② `ident()` 先 `matches!` 再 `bump()` 移动；③ `parse_unary` 先判一元前缀集合再移动匹配；④ `parse_postfix` 循环先判继续符（`(`/`.`/`[`/`?`）再移动匹配（`.` 后数字字段改 `matches!` + `bump()`）；⑤ `parse_primary` 先处理不消费入口（`|`/`||`/`asm`/`match`）→ `known` 判定 → `bump()` 移动匹配（`Str`/`Int`/`Float`/`Char`/`True`/`False`/`Ident`/`[`/`(`）；未知 token 仍**不消费**并报同一 `E-PARSE-EXPR`「这里需要表达式，却看到…」；⑥ `parse_stmt` 先判消费型语句起始（`let`/`unsafe`/`if`/`while`/`for`/`loop`/`break`/`continue`/`return`/`unchecked {`）→ `bump()` 移动匹配；非消费型走搬出的 `parse_stmt_expr_tail`（旧 `_` 分支原样）；`let` 变量名 `Ident` 无克隆（`_` 仍 `Pat::Wild`；错误路径不消费）。
> 测试数不变 **1764**（bins 129、ignored 6、cargo-passed 1762、门预期 1764）；诊断码 102 不变；`evidence-counts -CheckOnly` 预期 OK。

## 1. 结果（readall 40k，`MAN_PHASE_TIME=1`，同机 3 次）
| 阶段 | R16 树（0.168；R7 树 0.174） | 本轮 3 次 | 段变化 |
|---|---|---|---|
| **parse** | 0.168（R7 树 0.174） | **0.150 / 0.151 / 0.154** | **−0.014~−0.024（−8%~−14%；对 R7 树 −12%~−14%）** |
| resolve（累计） | 0.353 | 0.331–0.336 | 约 −0.017（同树噪声/缓存） |
| verify2（总） | 0.730 | **0.712–0.725** | −0.005~−0.018（≈−1~2.5%） |
- 诚实边界：parse 段占 readall 总时 ~23%（0.150/0.65 不含 parse 的累计？注：阶段累计含 parse），本轮只动解析器、**未动 lexer**（剩余 parse ≈ 词法 + AST 构造）；resolve/lower 波动含机器噪声；readall 为合成最坏例；未做 `-O2` 编译时间对比；未做 base binary MIR 逐字节 A/B（解析器只决定 AST；AST 语义不变由全量测试 + 既有 MIR 断言测试覆盖；`--emit-mir` 的 MIR 由 lower 产生，解析器 token 所有权不影响 AST 形状——逻辑等价：每个 token 值/span/顺序相同，仅移动代替克隆）。
- 语义等价论证：① `bump` 移动的 token 就是旧代码 `clone()` 的那一个；`Eof` 占位只影响旧位置 kind，而旧位置仅 `prev_span`（读 `span`，未改）与可能的 `peek_at`（只读 `pos+n, n>=1`，不读已消费位置）会访问；② 所有 `take`/`known` 判定与旧 `match` 的 arm 条件一一对应（含 `unchecked {` 上下文关键字：仅 `Ident("unchecked")` 且下一 token 为 `{`）；③ 未知 token 路径不消费、诊断 span/文案不变。

## 2. 验证
- `cargo test -p l-frontend` 全过（解析器/词法单测 15 项）；`checks match_*` 8/8；`checks vec_*` 32/32；全量门覆盖全部 1764 测试 + conformance + H1 + QEMU 8/8（gate）。
- `evidence-counts -CheckOnly` OK（1764 不变；B2-R30 `checks` 396 不变）。
- **全量门（含 QEMU 8/8）`2026-12-23 03:36:53–03:49:19`（746.5s ≈12.4min；exit 0；**1764 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `e7a03dd6`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1764 = 门 1764 + 0**。
- CI/release：R15（`dfb05d06`）ci/release success；**R16（`e7a03dd6`）release success；CI：linux-full / ubuntu / ubuntu-arm 通过，windows-latest `test` job 的 `Tests` 步失败一次——`manc` 测试 `struct_pointer_reads_and_writes_the_same_memory`（`crates/manc/tests/audit.rs:837`，`(*q).y = 77` 指针写回读输出不符）**；R16 未改 manc/codegen，本地全量门（含 manc 36/36）与 Linux/ARM 均过 → 记为**待观察 flake**（R17 CI 复跑观察；若再现则排查 clang/UB 或测试环境）；**R17（`f4b1949e`）ci success（linux/ubuntu/arm/windows-latest 全绿）+ release success**（dev-latest=R17 提交；C 仍 b1d569b8 归档）；R18 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：lexer 优化（readall lex 段仍在 parse 内）；`parse_type`/`parse_attr`/`parse_match_pat`/`parse_asm` 等剩余 `peek().clone()`（readall 热点已覆盖；类型/属性低频）；parser 结构级优化（AST 预留容量等）；resolve/lower/verify1 段（本轮未动）；readall `-O2` 编译；多机/真实负载。
- 不声称 GAP-25 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1764。
