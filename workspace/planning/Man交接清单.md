# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 254 轮已收口**（续期 **100→130**；项目 **112/130**；目标第 **12/30** 轮；自动轮次运行中；剩 18 轮：255–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 254 轮**（续期 **100→130**；项目 **112/130**；目标 **12/30**）：**DAP `evaluate` 浮点表达式**（GAP-24/DAP 剩余项“`*p + 1.5` 浮点表达式”）。
  - 浮点字面量 `1.5`/`1e3`/`1.5e-3`/`1.5f64`/`2.5f32`；`f32`/`f64` 局部参与表达式（纯变量仍按原类型显示：`h32`→`f32 1.5`）；
  - 指针解引用浮点：`*fp`→`1.5`、`*fp + 1.5`→`3`、`*fp + *fp`→`3`、`(*fp) * 2 + 1`→`4`、`*fp * *fp`→`2.25`、`*fp == 1.5`/`*fp < 2.5`→bool；
  - 整数/浮点混合观察求值：`*p + f`→`8.5`、`f + 1.5 == 3`→`true`、`1.5 + 2 * 2`→`5.5`、`-1.5 + 2`→`0.5`、`3 / 2.0`→`1.5`、`7 / 2`→`3`（i64）；结果统一报 `f64` 并按 `format!("{}", f)` 显示（观察用不复制 Man 精确类型规则）；
  - 错误：`1.0 / 0.0`/`f / 0`/`4 / 0`→“表达式除以零”；`f % 0`→“表达式取余零”；`1.5 && true`→“两边必须是 bool”；`1.5f16`→“无法识别浮点字面量”；既有整数/指针表达式保持（`*p + 1 + *q`→12、`(*pp).x + *q`→6）；
  - **实测确认（非新做，仅记录）**：`*v[0] + 1`/`*v[0] + *v[1]`/`**vv[0]`（`Vec<*const *const i64>`）/`*arr[0] + 1`/`*arr[0] + *arr[1]` 已可用（249 轮 `expand_dap_derefs` target 允许 `.`/`[`/`]` + 238 轮 `eval_path` 下标）；
  - 实现：`dap.rs` `EvalExpr`/`EvalTok`/`EvalValue` 加 `Float(f64)`；`tokenize_eval` 数字分支重写（整数+可选小数+可选指数+可选 `f32`/`f64` 后缀；整数仍走 `eval_literal` 既有进制/后缀/范围检查）；`parse_primary`；`eval_operand` 加 `f32`/`f64`（解析显示值；不支持类型消息改“仅整数/浮点/bool；聚合/char/指针未做”）；新 `eval_num_f64`（int/float→f64、bool 拒绝）；`eval_ast`：一元 `-`/`+` 浮点、`==`/`!=` float/混合提升、`< <= > >=` 整数 i128 或 f64、`+ - * / %` Int-Int 既有 `checked_*` 或 f64（`/`/`%` 除零报错）；`eval_expression` Float→`(format!("{f}"), "f64")`；头注释/14 章 DAP 行/17 章 GAP-24 进度更新；
  - 回归：`tests/dap.rs::dap_evaluates_float_expressions`（新；程序含 `f64`/`f32` 局部、`*const f64`、`Vec<*const f64>`；26 成功 + 纯变量原类型 + 4 错误）；单元 `dap::tests::evaluates_float_expressions_and_errors`（19 成功 + 6 错误）；
  - `dap` 32→**33**、`cargo test --bin lanc` 54→**55**、全仓 1324→**1326**（checks 354+1 ignored、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1326** / 93 行 / **367.3s**（含 Linux musl 交叉 check）；conformance 13 / 62.01s；探针 8 / 2.62s；DAP 33 / 4.30s；test_cmd 18 / 5.58s；checks 354+1 ignored / 159.27s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`8c246d8`）13 / 61.38s / 探针 2.64s / wall 67.05s；**收口重跑（`2e2b1e2`）13 / 60.94s / 探针 2.62s / wall 65.95s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50364080291` **success**（Windows 1326 + Ubuntu）；release run `50364080189` **success**（`dev-latest` Linux full **173,573,580 B**，digest `42bfe892...`）。
- 证据：`docs/l6/dap-float-expressions-2026-12-18.md`、21 §240；代码基线 `2e2b1e2`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **112/130**（剩 18 轮：255–272）；目标 12/30（剩 18 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：DAP `*p.f()` 方法调用/函数调用求值、`char` 字面量与 char 运算（`c == 'a'`）、寄存器求值；`Vec` 各层仅前 8 项、payload 仅一层、>32 数组第 32+ 字段展示；词法块隐藏、CFI/多帧、pause、跨平台/裸机；浮点结果统一 `f64`（f32 表达式结果不保留 f32；观察用不复制 Man 精确类型规则；`%` 浮点按 Rem 观察求值）；`evaluate` 不执行副作用/赋值/下标写/读内存；语言侧：`char` `Hash`/`match`/移位右侧/`as` 互转/迭代；`String` 字符迭代/`find`/`split`/`trim`/`sort`/`min`/`max`；`string_pop`/`remove`/`insert`；`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]`/`&mut a[i]` 单元素引用；`&mut [T] as &[T]`；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 255 轮起，继续优先待修清单）

1. CI run `50364080291`（`2e2b1e2`）已确认 **success**（Windows 1326 + Ubuntu）；release `50364080189` **success**；直接开始第 255 轮。
2. **待修主线（剩 18 轮：255–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **String/字符**：`char` `Hash`/`match`/移位右侧/`as` 互转/迭代；`String` 字符迭代/`find`/`split`/`trim`/`sort`/`min`/`max`；`string_pop`/`string_remove`/`string_insert`、`&mut String` 写穿；`String` 排序、`&[T]`/结构体排序；
   - **Vec/切片/引用**：`&mut vec[i]`/`&mut a[i]` 单元素可变引用、`drain`/`retain`/`vec_iter`/`try_with_capacity`、OOM 注入/allocator 注入、`&mut Vec` 第一参、非 Copy 元素切片、`&mut [T] as &[T]`、`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`；
   - **DAP 剩余**：`*p.f()`、`char` 字面量、寄存器/函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§240
- 门：`scripts\check.cmd`（基线 **1326 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀（整数仍交 `eval_literal`）；`EvalValue::Float` 统一 f64 结果、混合 int/float 观察提升；`/`/`%` 除零报错；改 DAP 测试时别用全局替换行号——`line 14/16` 在多个既有测试里各有含义（本轮曾误改 `dap_evaluates_pointer_arithmetic_combinations`/`dap_shows_struct_field_slice` 的断点行为后又还原）**；**String 内建：新 rvalue 要同时进 `check.rs`/`lower.rs`/`emit.rs`/`l-borrow/check.rs`（写地点 + 操作数列表 + collect_refs）/`move_check`/`dce`（读标记 + 纯列表）/`print`/`verify`（rvalue_ty + used locals + alloc_usage）；helper 按需发射（`need_*` 扫描）；`push_char` 需要同时置 `need_push`（调 push_str helper）；`truncate` 查续字节 `(b & 0xC0)==0x80`；`shrink` 的 `len==0` 分支 free+ptr=null+cap=0（与 `string_new` 状态一致）**；**`&mut base[a..b]` 走 `VecSlice{mutable:true}`（独占：`check_write_place` + Mut 事实）；`&base[a..b]` 与 `base[a..b]` 同义；`Unary Ref|RefMut(Slice)` 在 lower 直接产切片 rvalue，不走 `ref tmp`；`place_mutability(base)` 必须在 infer 之后取**；**`String` 切片复用 `__man_str_slice`（`String` 的 ptr@0/len@8 与 `&str` 胖指针前两字段同布局；`&String`/`&mut String` 逐层 Deref 到 String 值）**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走；可变只挂一个持有者、优先最靠后具名目标；`&mut s as &mut str` 现在按词法借用保护 `s`**；**DAP `evaluate` 链式解引用：`expand_dap_derefs` 只替换“求值为标量”的解引用项，其余原样交回既有路径；`2 * 3` 的 `*` 前一字符是操作数 → 乘法；`(*pp)` 聚合/`*pp` 地址靠返回 None 保留旧行为；`walk_segs` 返回 `(String,String)` 不是 Option**；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**`&str` 排序用 `@__man_str_cmp`（-1/0/1）+ `icmp`+`zext`；不落通用 `icmp`**；**`char` 排序走既有无符号整数比较（`signedness(Char)=None`）**；**`@{}` 的 `&str` 走既有 `FormatPart::Str`（读 `{ptr,len}`）；只改 check 的 Format 臂**；**`lanc test --fail-fast`：`AtomicBool stop` + 结果 `None` 在 fail-fast 下算 skipped；`--jobs 1` 严格停**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`2e2b1e2` CI `50364080291` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`2e2b1e2` run `50364080189` **success**（dev-latest 173,573,580 B）；`76caacf` run `50356797546` success（173,575,615 B）；`bdf33f0` run `50352287156` success（173,569,518 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()` 方法调用、`char` 字面量与运算、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244）、`String`/`&String`/`&mut String`（250）、`&mut base[a..b]` → `&mut [T]`（251）；`&a[a..b]`≡`a[a..b]`）；`&str`/`&mut str` 内容 `==`/`!=`（239）、排序（246）、`assert_eq`/`assert_ne`（240）、`@{}` 插值（247）；`char` 排序（248）；`String` 容量/清空内建（252：`string_capacity`/`string_reserve`/`string_try_reserve`/`string_clear`）+ 字符/截断/缩容（253：`string_push_char`/`string_truncate`/`string_shrink_to_fit`）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`string_pop`/`remove`/`insert`、`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String`/`&mut str`/`String` 切片写穿、`str` `Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；253 `string_push_char`/`truncate`/`shrink_to_fit` 写 String 地点；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–254 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 254 轮）

- 代码：`2e2b1e2`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-float-expressions-2026-12-18.md`）；规范：14 章 DAP 行、17 章 GAP-24 进度、dap 头注释；证据 `docs/l6/dap-float-expressions-2026-12-18.md`、21 §240。
- 本地门：exit 0 / **1326** / 93 result 行 / 诊断码 99 / 全门 367.3s（含 Linux musl 交叉 check）；conformance 13 / 62.01s；探针 8 / 2.62s；DAP 33 / 4.30s；test_cmd 18 / 5.58s；checks 354 + 1 ignored / 159.27s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 61.38s / 探针 2.64s / wall 67.05s；收口重跑 13 / 60.94s / 探针 2.62s / wall 65.95s / commit `2e2b1e2`；groups 226/226 / ELF true / grammar 4。
- CI/release：`2e2b1e2` release `50364080189` **success**（dev-latest 173,573,580 B，digest `42bfe892...`）；CI `50364080291` **success**（Windows 1326 + Ubuntu）；`8c246d8` 文档 CI `50359801996` success；`d6c1472` CI `50357474763` success。
- 账本：项目 **112/130**；目标 **12/30**；自动轮次运行中（剩 18 轮：255–272）；下一轮第 255 轮 = 113/130、目标 13/30。
