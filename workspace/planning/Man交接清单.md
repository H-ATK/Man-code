# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 231 轮已收口**（项目 **89/90**；目标第 **9/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90；自动轮次运行中）。
> 下一轮：**第 232 轮 = 90/90、目标 10/10 = 额度最后一轮**；需 90 轮收口审计（`docs/l9.5/final-audit-2026-12-18-90.md`），到限后需用户再次续期。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 231 轮**（项目 **89/90**；目标 **9/10**）：**DAP 复合指针表达式**。
  - `(*pp).x`/`(**pp).x`/`(*h.p).x`：括号内 `*`×N + 目标 + 可选 `.field`/`[i]`；先解 N 层，再从得到地址/类型走后缀（`walk_segs`）；`(*pp)` 无后缀返回解引用值/类型；
  - `*p + 1`/`*p * 2`/`*p == 7`：解引用结果须整数/bool/char 标量，拼 `<值> <tail>` 交 `eval_expression`（右侧可含局部变量）；
  - `p.x`/`pp.x`/`h.p.x`/`*h.p.x`：路径每段前若当前类型是指针且有具体 pointee（非 `void *`）自动解一层（至多 8 层；空指针报错）；基目标可为指针局部；
  - 实现：`dap.rs` 新增 `parse_hex_value`；从 `eval_path` 抽出 `walk_segs`；`eval_path` 基目标指针局部；`evaluate` 增 `paren_deref` 分支与非括号 `*` 的 `target + tail` 标量组合；头注释/22 章 GAP-24 更新；
  - 回归 `dap_evaluates_compound_pointer_expressions`（新，dap 第 29 个）：`Point/Inner/Holder` + `x=7, pp=&pt, p=&x, h=Holder(&inner)`（断点第 27 行；exitCode **4**）；`(*pp).x`=3、`(*pp).y`=4、`(*pp)`=摘要；`pp.x`=3；`*p + 1`=8、`*p * 2`=14、`*p == 7`=true；`*h.p.x`=7、`h.p.x`/`(*h.p).x`=`i64 *` 地址；`*pt`/`**pp`→“不是指针”；`p.x`→“没有字段”；**全部 29 个 DAP 测试跑过（既有 28 个无回归）**；
  - dap 28→**29**、全仓 1299→**1300**（checks 336、test_cmd 15 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1300** / 93 行 / **595.7s**（含 Linux musl 交叉 check）；conformance 13 / 152.10s；探针 8 / 14.67s；DAP 29 / 9.82s；test_cmd 15 / 19.37s；checks 336+1 ignored / 161.09s；**门后孤儿 0**；
  - **CI/release**：release run `50232383830` **success**（dev-latest Linux full **173,538,769 B**，digest `b6148971...` 与 SHA256SUMS-linux 一致）；CI run `50232383819` **success**（Windows 1300 项全过 + Ubuntu 绿）。
- 报告：首跑（`6b8ebd4`）13 / 68.36s / 探针 3.03s / wall 74.32s；**收口重跑（`ddbf561`）13 / 67.76s / 探针 3.19s / wall 74.19s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/dap-compound-pointer-2026-12-18.md`、21 §217；代码基线 `ddbf561`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 89/90（剩 1 轮：232 = 额度最后一轮）；目标 9/10（剩 1 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`(*pp).x + 1`/`*p + *q`/`*p.f()` 更复杂组合；浮点/char/寄存器求值；`Vec<*const T>` 元素自动解引用；`Vec` 各层前 8 项；payload 仅一层；>32 数组第 32+ 字段；`Vec` 闭包；词法块隐藏；pause；多帧/CFI；跨平台/裸机；`assert_ne`/字符串/聚合比较/断言宏；`lanc test` 参数化/跨文件 fixture；`&&Vec<T>`/`Vec` 切片/`vec_iter`/`vec_reserve`/`vec_get` owned；聚合 `==`；`&mut str`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 232 轮 = 额度最后一轮）

1. CI run `50232383819`（`ddbf561`）已确认 **success**（Windows 1300 + Ubuntu）；release `50232383830` **success**；直接开始第 232 轮（额度最后一轮）。
2. **最后一轮（232）计划**：
   - 继续小步真实改进（候选：`lanc test` 参数化/跨文件 fixture 可行性评估、`Vec` 切片/`vec_iter`、`&mut str` 目标、`assert_ne`、DAP 剩余）；
   - **90 轮收口审计**：`docs/l9.5/final-audit-2026-12-18-90.md`（逐项诚实清点 81–90 轮：实现/证据/门/CI/release/仍缺/边界；Gate-L 未过、无发布、P0 未清零）；
   - 收口后**自动轮次按额度停止**（项目 90/90；目标 10/10）；在 HANDOFF/待修/滚动清单写明“额度用尽、需用户续期”；`status/manifest.json` 写 auto 状态。
3. **收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目/auto 状态）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步（续期）/ 最新提交与门/测试数/账本”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§217
- 门：`scripts\check.cmd`（基线 **1300 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–230 轮全绿（220 首次红→修复后绿）；`ddbf561` CI `50232383819` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`ddbf561` run `50232383830` **success**（dev-latest 173,538,769 B）；`89c67c6` run `50228695805` success（173,538,877 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；同类型标量；219 两侧值；230 自定义 `&str` 消息）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：`assert_ne`、字符串/聚合/枚举比较、断言宏/格式化消息、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；**231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x + 1`/`*p + *q`/`*p.f()` 更复杂组合、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–231 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 231 轮）

- 代码：`ddbf561`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-compound-pointer-2026-12-18.md`）；22 章 GAP-24；证据 `docs/l6/dap-compound-pointer-2026-12-18.md`、21 §217。
- 本地门：exit 0 / **1300** / 93 result 行 / 诊断码 99 / 全门 595.7s（含 Linux musl 交叉 check）；conformance 13 / 152.10s；探针 8 / 14.67s；DAP 29 / 9.82s；test_cmd 15 / 19.37s；checks 336 + 1 ignored / 161.09s；**门后孤儿 0**。
- 报告：首跑 13 / 68.36s / 探针 3.03s / wall 74.32s；收口重跑 13 / 67.76s / 探针 3.19s / wall 74.19s / commit `ddbf561`；groups 226/226 / ELF true / grammar 4。
- CI/release：`ddbf561` CI `50232383819` **success**（Windows 1300 + Ubuntu），release `50232383830` **success**（dev-latest 173,538,769 B）。
- 账本：项目已用 **89/90**（剩 1 轮：232 = 额度最后一轮）；目标 9/10（剩 1 轮）；下一轮第 232 轮 = 90/90、目标 10/10，需 90 轮收口审计；额度用尽后需用户续期。
