# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 256 轮已收口**（续期 **100→130**；项目 **114/130**；目标第 **14/30** 轮；自动轮次运行中；剩 16 轮：257–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 256 轮**（续期 **100→130**；项目 **114/130**；目标 **14/30**）：**`match` 字面量模式**（整数/`bool`/`char`；待修“`char` `Hash`/`match`”与 `match` 现状）。
  - **scrutinee**：枚举（原变体模式不变）或整数/`bool`/`char`；其它类型 → `E-TYPE-MISMATCH`“`match` 的对象必须是枚举，或整数/`bool`/`char`（字面量模式）”；
  - **整数模式**：`1i64`/`-1i64`/`2u8`/无后缀（无后缀按 scrutinee 整数类型落位：`let x = 5i32; match x { 5 => ... }`）；有后缀须与 scrutinee 同型；**`bool`**：`true`/`false`；**`char`**：`'a'`；
  - **穷尽性**：字面量 match **统一要求 `_ => ...` 兜底**（缺 → `E-MATCH-NON-EXHAUSTIVE`“`match` 的字面量模式必须带 `_ => ...` 兜底…”；`bool` 也先要求 `_`）；枚举 match 仍按覆盖全部变体/`_`；
  - **范围/符号**：`300i8` → `E-LIT-RANGE`“字面量 300 超出 `i8` 的范围”；`-129i8` → “字面量 `-129` 超出 `i8` 的范围”；`-1u8` → “负数字面量 `-1` 不能匹配无符号类型 `u8`”；
  - **互斥**：枚举 match 写字面量 → “枚举 `match` 里不能用字面量模式（用变体名或 `_`）”；标量 match 写变体 → “枚举变体模式只能用于枚举类型的 `match`”；`-x` 模式 → `E-PARSE-TOKEN`“`-` 后面需要整数字面量模式（如 `-1i64`）”；重复字面量按不可达处理、不报错；
  - 分支体仍是表达式（`{ ... }` 块体仍未支持；多语句先写 helper）；
  - 运行输出 **`a=20 b=100 c=7 e=1 f=11 g=21 h=32 i=42 j=51 k=61 m=9`**（整数/负数/表达式 scrutinee `2i64 + 1i64`/`u8`/`i32` 无后缀/`bool`/`char`/`match str_find("abcabc","bc") { 1i64 => 42,... }`/`i8` `-1i8`/枚举回归 `Msg::Go(9)`）；
  - 实现：`ast.rs` `MatchPat` 加 `Int{value,suffix,negative,span}`/`Bool`/`Char`；`parser.rs::parse_match_pat`（含 `-`+整数）；`dump.rs::pat_text`；`hir.rs` `HirArmPat::Lit{kind:HirArmLit,ty,value}`+`HirArmLit`（`lib.rs` 导出）；`resolve.rs`；`check.rs` `HirExprKind::Match` 重写（枚举/标量双路径；类型/范围/位模式；Variant/字面量互斥；穷尽性）；`lower.rs` 新 `lower_match_literals`（scrutinee 求值进临时→`SwitchInt` 按位模式（负数补码、按位宽截断）→分支体写 result→join；无 `_` wildcard `Unreachable`）；`verify.rs` `SwitchInt` 允许 `TyData::Char`；EBNF `MatchPat` + 05 §4.1.1 逐字镜像 + §4.1/§3.10/§4.7/§4.8 + 08 §5.3/表/G-08-11 + 03 + 手册 §4.5（规则数仍 64；`grammar_contract` 4/4）；
  - 回归 `match_literal_patterns_run_and_check`（新）：运行 + 12 负例；`l-hir::match_expr` 旧测试更新（标量 `1i64` 可用、`&str` 仍拒）；
  - checks 355→**356**、全仓 1327→**1328**（dap 33、bin 单测 55、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门（首次失败 → 修复后通过）**：首次 `check.cmd` 失败于 31.5s（旧测试 `l-hir/tests/match_expr.rs::matching_a_non_enum_is_rejected` 期望 i64 match 报 E-TYPE-MISMATCH，与新语义冲突）→ 更新该测试（标量 `1i64` 可用；`&str` scrutinee 仍拒）；重跑 **exit 0 / 1328 / 93 行 / 409.4s**（含 Linux musl 交叉 check）；conformance 13 / 56.66s；探针 8 / 2.68s；DAP 33 / 2.99s；test_cmd 18 / 4.74s；checks 356+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4；
  - 报告：首跑（`f97d850`）13 / 55.73s / 探针 2.61s / wall 60.85s；**收口重跑（`d487243`）13 / 55.81s / 探针 2.72s / wall 60.88s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：**CI `50374244323`（`d487243`）Windows Tests 失败**（`grammar_doc_copy_is_in_sync_with_machine_readable_copy`：EBNF 已改但 `workspace/design/language/05-…md` 镜像未同 commit；本地因 sync-workspace 绿）→ 镜像并入文档提交 `30beb68` → **CI `50375922990` success**（Windows 1328 项全过 + Ubuntu 绿；Tests 5m49s）；`6ba9940` 同因失败；`f1f9b07`（指针提交）CI 失败于步骤 6 LLVM/QEMU 下载网络抖动（Tests 未跑）→ 重跑；release `50374244280` **success**（`dev-latest` 173,580,059 B，digest `1acf5a16...`；仅代码提交触发）；登记 `KNOWN_PITFALLS.md` P-17。
- 证据：`docs/l6/match-literal-patterns-2026-12-18.md`、21 §242；代码基线 `d487243`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **114/130**（剩 16 轮：257–272）；目标 14/30（剩 16 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`match` 分支块体/多语句、守卫 `if`、择一 `|`、区间 `..=`、嵌套模式、字符串/浮点字面量模式、`&str`/数组/结构体模式、不可达分支警告；`bool` `true`+`false` 全覆盖仍要求 `_`；重复字面量不报错；`char` 只能与 `char` 模式匹配（`match c { 97 => }`/`match n { 'a' => }` 不支持）；`char` `Hash`/移位右侧/`i as char`；`str` 的 `Hash`/`match`、`str_split`/`str_trim`/`str_rfind`/按字符迭代、`str` `sort`/`min`/`max`、`&mut str` 读重借；`string_pop`/`remove`/`insert`、`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]`/`&mut a[i]` 单元素引用；`&mut [T] as &[T]`；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`Vec`/`String` 真实 OOM 注入；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 257 轮起，继续优先待修清单）

1. CI 已闭环：`d487243` 的 CI `50374244323` 曾失败（P-17），`30beb68` 修复后 CI `50375922990` **success**；release `50374244280` **success**；直接开始第 257 轮。
2. **待修主线（剩 16 轮：257–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **match/char/str**：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`str` `Hash`/`match`/`split`/`trim`/`rfind`/按字符迭代/`sort`/`min`/`max`、`&mut str` 读重借；
   - **String**：`string_pop`/`string_remove`/`string_insert`、`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；
   - **Vec/切片/引用**：`&mut vec[i]`/`&mut a[i]` 单元素可变引用、`drain`/`retain`/`vec_iter`/`try_with_capacity`、OOM 注入/allocator 注入、`&mut Vec` 第一参、非 Copy 元素切片、`&mut [T] as &[T]`、`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`；
   - **DAP 剩余**：`*p.f()`、`char` 字面量/运算、寄存器/函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/match-literal-patterns-2026-12-18.md`、`docs/l6/str-predicates-and-find-2026-12-18.md`、`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§242
- 门：`scripts\check.cmd`（基线 **1328 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：**改 EBNF 必须把 `workspace/design/language/05-…md` 镜像同 commit 提交**（CI `grammar_contract` 读仓库镜像；本地 sync-workspace 后工作树绿 ≠ HEAD/CI 绿，P-17）；`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract` 逐字比对，且读的是 `workspace/` 镜像——改完 Desktop 05 要先 `sync-workspace` 再跑；规则名不增删则规则数保持 64）；**`match` 字面量模式：`SwitchInt` 判别式须 Copy 局部（先把 scrutinee 求值进临时）；`verify` 已允许 `Char`；整数字面量位模式按 scrutinee 位宽截断（负数补码）——`SwitchInt` targets 用 u64 位模式；字面量 match 必须 `_`；枚举 match 遇到 `HirArmPat::Lit` 要兜底跳过（checker 已拒）；更新旧测试 `l-hir::match_expr::matching_a_non_enum_is_rejected`（标量现在合法）**；**`str` 新只读 rvalue（如 `StrPred`/`StrFind`）：同时进 `l-borrow/check.rs` 的只读双操作数列表 + `collect_refs`、`move_check`、`dce`、`print`、`verify`；新 MIR 枚举（如 `StrPredOp`）要在 `l-mir/src/lib.rs` 再导出；helper 用 `need_*` 按需发射；`str_*` 实参只收 `&str`（`&mut str` 仍拒绝）**；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀；`EvalValue::Float` 统一 f64；改 DAP 测试时别用全局替换行号**；**String 内建：新 rvalue 要同时进 `check.rs`/`lower.rs`/`emit.rs`/`l-borrow`/`move_check`/`dce`/`print`/`verify`；`push_char` 同时置 `need_push`；`shrink` 的 `len==0` 分支 free+ptr=null+cap=0**；**`&mut base[a..b]` 走 `VecSlice{mutable:true}`；`place_mutability(base)` 必须在 infer 之后取**；**`String` 切片复用 `__man_str_slice`**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走**；**`==` 分胖瘦引用**；**`&str` 排序用 `@__man_str_cmp`**；**`char` 排序走无符号整数比较**；**`@{}` 的 `&str` 走 `FormatPart::Str`**；**`lanc test --fail-fast`：`AtomicBool stop`**；**`&str` 切片查 UTF-8 边界**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`d487243` CI `50375922990` **全绿**（`30beb68` 修复后）；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`d487243` run `50374244280` **success**（dev-latest 173,580,059 B）；`e7760e3` run `50369344001` success（173,582,279 B）；`2e2b1e2` run `50364080189` success（173,573,580 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()` 方法调用、`char` 字面量与运算、寄存器/函数调用、`Vec` 各层前 8、payload 多层、>32 数组第 32+、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`match` = 枚举变体/绑定/`_` + **字面量模式（整数/`bool`/`char`；须 `_`；第 256 轮）**；`match` 分支体是表达式；`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（243/244/250/251）+ `&str` 内容 `==`/排序/`assert_eq`/`@{}`/`str_contains`/`starts_with`/`ends_with`/`str_find`（239/246/240/247/255）+ `char` 排序（248）+ `String` 容量/清空/字符/截断/缩容（252/253）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`string_pop`/`remove`/`insert`、`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String`/`&mut str`/`String` 切片写穿、`str` `Hash`/`match`/`split`/`trim`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；253 `string_push_char`/`truncate`/`shrink_to_fit` 写 String 地点；255 `str_contains`/`starts_with`/`ends_with`/`find` 只读 `&str` 实参；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–256 轮门后均 0（256 首次门失败后修复重跑门后 0）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 256 轮）

- 代码：`d487243`（`crates/l-frontend/src/{ast,parser,dump}.rs`；`crates/l-hir/src/{hir,lib,resolve,check}.rs` + `tests/match_expr.rs`；`crates/l-mir/src/{lower,verify}.rs`；`crates/lanc/tests/checks.rs`；`docs/spec/man-grammar.ebnf`；`docs/l6/match-literal-patterns-2026-12-18.md`）；规范：05 §4.1.1/§4.1/§3.10/§4.7/§4.8、08 §5.3/表/G-08-11、03、手册 §4.5；证据 `docs/l6/match-literal-patterns-2026-12-18.md`、21 §242。
- 本地门：**首次失败**（旧 `l-hir::match_expr::matching_a_non_enum_is_rejected`，31.5s/25 行）→ 更新测试后 **exit 0 / 1328 / 93 result 行 / 诊断码 99 / 全门 409.4s**（含 Linux musl 交叉 check）；conformance 13 / 56.66s；探针 8 / 2.68s；DAP 33 / 2.99s；test_cmd 18 / 4.74s；checks 356 + 1 ignored / 159.07s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4。
- 报告：首跑 13 / 55.73s / 探针 2.61s / wall 60.85s；收口重跑 13 / 55.81s / 探针 2.72s / wall 60.88s / commit `d487243`；groups 226/226 / ELF true / grammar 4。
- CI/release：**CI `50374244323`（`d487243`）失败**（Windows `grammar_contract`：EBNF 与 `workspace/` 05 镜像不同步）→ 镜像并入 `30beb68` → **CI `50375922990` success**（Windows 1328 + Ubuntu）；release `50374244280` **success**（dev-latest 173,580,059 B，digest `1acf5a16...`）；`f97d850` 文档 CI `50371610610` success；`301d199` CI `50370089471` success；P-17 已登记。
- 账本：项目 **114/130**；目标 **14/30**；自动轮次运行中（剩 16 轮：257–272）；下一轮第 257 轮 = 115/130、目标 15/30。
