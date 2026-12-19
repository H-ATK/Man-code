# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 263 轮已收口**（续期 **100→130**；项目 **121/130**；目标第 **21/30** 轮；自动轮次运行中；剩 9 轮：264–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`-90.md`；80 轮：`-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 263 轮**（续期 **100→130**；项目 **121/130**；目标 **21/30**）：**`vec_contains` / `vec_position` 只读线性查找**（待修 / 100 轮审计 §6“Vec/切片：`vec_contains`/`vec_position`”）。
  - `vec_contains(v, x) -> bool`：线性查找是否存在等于 `x` 的元素；不分配；
  - `vec_position(v, x) -> i64`：返回**首个**等于 `x` 的元素下标（重复元素返回第一个；未找到 `-1`）；不分配；
  - **只读**：`v` 可为不可变局部；`&v` 活跃时查找不冲突；CS 内允许（无分配/无析构/无回调）；`v` 须是 `Vec<T>` 地点；首参非 `Vec<T>` → “`vec_contains` 的第一个参数必须是 `Vec<T>`”；元数 2（`E-CALL-ARITY`）；
  - **元素与比较**：整数（`icmp eq`）、`bool`、`char`（码位）、`&str`（按内容 `@__man_str_eq`；`&mut str` 元素同；查找值 `&str`/`&mut str`/`&String`/`&mut String` 隐式转 `&str`，如 `vec_contains(names, &target)`）；`f64`/`f32`/`String`/结构体/枚举/`Vec`/数组/元组 → `E-UNSUPPORTED`“`vec_contains` 只支持整数/`bool`/`char`/`&str` 元素，`Vec<T>` 不支持”（help：浮点/`String`/结构体/枚举查找未实现；可手写循环或用 `str_contains`/`str_find`）；查找值类型不符 → `E-TYPE-MISMATCH`（“vec_contains 的查找值需要 `i64`，却得到 `i32`”；“需要 `&str`，却得到 `i64`”）；
  - **运行输出**：**`r=11111 c1=true p1=1 p3=-1`**（`Vec<i64>` `[10,20,30,20]`：contains 20=true/99=false、position 20=1（首个）/30=2/99=-1；空不可变 Vec false/-1；`Vec<bool>` `[true,false]`；`Vec<char>` `['a','é','z']`；`Vec<&str>` `[pear,apple,fig,apple]` contains `fig`=true、position `apple`=1、`kiwi` false/-1；`&String` 查找值）；
  - **只读性/CS 验证**：`&Vec` 活跃时 `vec_contains(v, 1)` 编译通过；`critical_section_enter()` 内两项编译通过；
  - **负例 7 个**：`Vec<f64>`/`Vec<String>` → `E-UNSUPPORTED`；元数 1/3；首参 `i64`；`i32`/`i64` 查找值类型不符；
  - 实现：`hir.rs` `VecBuiltin` 加 `Contains`/`Position`；`resolve.rs`；`check.rs` 共享臂（元数 2；首参 `Vec<T>`；元素白名单 `Int|Bool|Char|Ref<Str>` 否则 `E-UNSUPPORTED` + help；`&str` 查找值 `infer`+`coerce_ref_string_to_str`+`is_str_ref_like`/mismatch；其它 `expect`；返回 bool/i64）；`mir.rs` `VecContains`/`VecPosition { vec, value, elem, ret }`；`lower.rs`；`emit.rs`：`need_eq` 扫描为 `VecContains/VecPosition{&str}` 置位；sets `contains`/`positions` + 扫描；helper `@__man_vec_contains_<id>(ptr %v, {ty} %x) -> i1` 与 `@__man_vec_position_<id>(ptr %v, {ty} %x) -> i64`（`entry` 读 len/datap；`&str` 预取 `%xd`/`%xl`；`loop` `%i` phi；`body` `%val = load {ty}`；标量 `%eq = icmp eq {ty} %val, %x`、`&str` `@__man_str_eq`；`found` true/`ret i64 %i`；`miss` false/-1）；codegen 臂（`i1`/`i64`）；`l-borrow/check.rs` `check_place_read(..., Shared, ...)` + `check_read_operand`；只读列表 + `collect_refs` 加 value；`move_check`：`check_place`+`check_operand`；`dce`：`mark_place_read` + `mark_operand`、纯 `operand_is_pure(value)`；`print`；`verify`（rvalue_ty/used locals）；13 章 263 段、10 章借用补充、手册 §2.3；无新码/无新关键字/无 EBNF 变更；
  - 回归 `vec_contains_position_run_and_borrow`（新）：运行 + 2 只读/CS 编译 + 7 负例；
  - checks 362→**363**、全仓 1335→**1336**（dap 34、bin 单测 55、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：**一次通过** exit 0 / **1336** / 93 行 / **395.0s**（含 Linux musl 交叉 check）；conformance 13 / 56.99s；探针 8 / 2.57s；DAP 34 / 3.09s；test_cmd 18 / 4.80s；checks 363+1 ignored / 159.05s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4；
  - 报告：首跑（`c57dc36`）13 / 57.31s / 探针 2.58s / wall 62.84s；**收口重跑（`844f3a3`）13 / 54.22s / 探针 2.59s / wall 58.94s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：**CI run `50416138515` success**（Windows 1336 项全过 + Ubuntu 绿；Windows 00:11:28→00:19:14Z，约 7m46s）；**release run `50416138633` success**（`dev-latest` Linux full **173,597,904 B**，digest `08254144...` 与 `SHA256SUMS-linux` 一致）。
- **注（CI 偶发）**：规则提交 `5448aed`（仅 AGENTS.md）CI `50417323006` 失败于旧 `manc` crate 的 `audit.rs::deref_reads_the_value_behind_the_pointer`（stdout 非 42）；同代码 `844f3a3`/`bdcf218` CI 均绿、本地通过 → 环境偶发，见 KNOWN_PITFALLS P-18；不据此宣称 CI 全绿。
- 证据：`docs/l6/vec-contains-position-2026-12-18.md`、21 §249；代码基线 `844f3a3`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **121/130**（剩 9 轮：264–272）；目标 21/30（剩 9 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`vec_contains`/`vec_position` 仅整数/`bool`/`char`/`&str`（浮点/String/结构体/枚举/数组/元组查找未做）；无自定义谓词（`vec_any`/`vec_find`）；无起始偏移/末次（`rposition`）；线性 O(n)；`&Vec<T>` 作第一参不支持；`vec_iter`/`drain` 迭代器、`vec_concat`/`extend`、`vec_try_with_capacity`；`vec_sort` 浮点/结构体/自定义比较器/更优复杂度；`vec_retain` 闭包/`&dyn Fn` 谓词与 owned 元素；`vec_swap_remove` 不保序；`&mut Vec<T>` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入；`str_split`/`str_replace`/`str_repeat`/按字符迭代、`str` `Hash`/`match`/`min`/`max`、`&mut str` 写入、`str_trim` 仅 ASCII 空白；`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`String` 排序、`&[T]`/结构体排序；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（函数调用/方法调用、寄存器、`as`、char 算术、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 264 轮起，继续优先待修清单）

1. CI/release 已闭环：`844f3a3` CI `50416138515` **success**、release `50416138633` **success**；直接开始第 264 轮。
2. **待修主线（剩 9 轮：264–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **match/char**：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；
   - **Vec/切片/引用**：`vec_iter`/`drain` 迭代器、`vec_concat`/`extend`、`vec_try_with_capacity`；`vec_sort` 浮点/结构体/自定义比较器/更优复杂度；`vec_contains`/`vec_position` 浮点/结构体/谓词；`vec_retain` 闭包/`&dyn Fn` 谓词与 owned 元素；`&mut Vec` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；OOM 注入/allocator 注入；
   - **String/str**：`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`str_split`/`str_replace`/`str_repeat`/按字符迭代/`Hash`/`match`/`min`/`max`、`&mut str` 写入；`String` 排序；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`；
   - **DAP 剩余**：函数调用/方法调用（`*p.f()`）、寄存器、`as`、char 算术/位运算、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/vec-contains-position-2026-12-18.md`、`docs/l6/dap-char-literals-and-comparisons-2026-12-18.md`、`docs/l6/vec-sort-2026-12-18.md`、`docs/l6/vec-retain-swap-remove-2026-12-18.md`、`docs/l6/str-trim-rfind-mutstr-reborrow-2026-12-18.md`、`docs/l6/vec-reverse-drain-truncate-2026-12-18.md`、`docs/l6/string-pop-remove-insert-2026-12-18.md`、`docs/l6/match-literal-patterns-2026-12-18.md`、`docs/l6/str-predicates-and-find-2026-12-18.md`、`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§249
- 门：`scripts\check.cmd`（基线 **1336 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：**改 EBNF 必须把 `workspace/design/language/05-…md` 镜像同 commit 提交**（P-17）；**`check.ps1` 含中文注释必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；**CI 基础设施会抖**（LLVM/QEMU 下载失败 → 重跑即可）；**`vec_contains`/`vec_position`：`need_eq` 扫描（emit_string_helpers 有 types）为 `VecContains/VecPosition{&str}` 置位；helper 返回 `i1`/`i64`；`&str` 查找值先 `extractvalue` 出 `%xd`/`%xl`，循环里 `%val` 解包；标量 `icmp eq {ty} %val, %x`；借用用 `check_place_read(f, vec, BorrowKind::Shared, facts, state)`（只读；`&Vec` 活跃可查）；dce 用 `mark_place_read`；verify 的 used locals 要加 vec.local + value；只读操作数列表（`get_read_operands` 风格 match）要加 `VecContains/VecPosition => out.push(value)`**；**DAP char：`EvalValue` 加 `Char(char)` 后所有 match 补 Char 臂；`format_eval_char` 与 `format_scalar("char", ..)` 一致；tokenizer 多字节用 `len_utf8()`；测试 evaluate 表达式嵌 JSON：`"n == '\\\\n'"`**；**`vec_sort`：`emit_string_helpers` 签名含 `types`；`VecSort` 只读列表 `=> {}`**；**`vec_retain`/`vec_swap_remove`：fn 指针返回 bool 是 i8；`fn(T) -> bool` 用 `intern(TyData::Fn{params:[elem],ret:bool})`；闭包不隐式转 fn 指针；`vec_len` 返回 usize（显示 `u64`）**；**fn 指针类型语法是 `fn(i64) -> bool`（带 `->`）**；**Man 无裸 `{ }` 块语句，收窄借用用 `if true { }` 或函数**；**`&mut v[i]`/`&mut a[i]`/`&mut p.x`/`&mut s[i]` 已可用（260 核实）**；**`Vec` slice 不能 `&v as &[T]`，用 `v[0..2]`**；**`vec_pop` 从末尾取**；**`Vec` 编辑内建：`collect_drop_types` 必须加 `VecDrain`/`VecTruncate` 的 elem**；**`String` 编辑内建：`declare @llvm.memmove` 独占一行（`\n`）；pop/remove 返回 char 用 `(t,"i32")`；`idx` 是 usize（显示 `u64`）；`string_pop(s)` 裸语句报 `E-UNUSED-RESULT`**；**`match` 字面量模式：`SwitchInt` 判别式须 Copy 局部；`verify` 允许 `Char`；枚举 match 遇 `HirArmPat::Lit` 兜底跳过**；**`str_trim`/`str_rfind`：`is_str_ref_like` 接受 `&mut str`；lower 的 `is_str_ref` 忽略 mutability；`str_trim` 返回 `(t,"{ i8*, i64 }")`；`str_rfind` 空 b 返回 `alen`；更新旧负例 255 `str_pred_mutstr`、246 `ord_mut_mixed`**；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀；`EvalValue::Float` 统一 f64**；**`==` 分胖瘦引用**；**`@{}` 的 `&str` 走 `FormatPart::Str`**；**`lanc test --fail-fast`：`AtomicBool stop`**；**`&str` 切片查 UTF-8 边界**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`844f3a3` CI `50416138515` **全绿**（Windows 1336 项全过 + Ubuntu 绿；约 7m46s）；`c57dc36` CI `50413282349` success；`d487243`/`6ba9940` 曾因 EBNF/镜像不同步失败（P-17，`30beb68` 修复）；`f1f9b07` 曾因 LLVM/QEMU 下载网络抖动失败（Tests 未跑，`08dc0da` 重跑绿）；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`844f3a3` run `50416138633` **success**（dev-latest 173,597,904 B）；`3ee5a96` run `50411810332` success（173,601,768 B）；`c9481e3` run `50407552486` success（173,594,520 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/char 字面量/变量/解引用/比较（262）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：函数调用/方法调用（`*p.f()`）、寄存器、`as`、char 算术/位运算、`Vec` 各层前 8、payload 多层、>32 数组第 32+、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ `vec_reverse`/`vec_drain`/`vec_truncate`（258）+ `vec_retain`/`vec_swap_remove`（260）+ `vec_sort`（261）+ `vec_contains`/`vec_position`（263）+ 切片（243/244/250/251）+ `&mut v[i]`/`&mut a[i]`/`&mut p.x`/`&mut s[i]` 单元素可变引用（260 核实）；`str`：`str_eq`/`str_cmp`、`str_find`/`str_rfind`、`str_trim`、`str_contains`/`starts_with`/`ends_with`、`&mut str` 读重借（255/259）；`String`：容量/清空/字符/截断/缩容/编辑（252/253/257）；`match` 字面量模式（256）；`char` 排序（248）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`vec_iter`、`str_split`/`str_replace`/按字符迭代/`Hash`/`match`、`&mut str` 写入、`&mut String` 写穿、`String` `replace`/`find`/`split`/`trim`/`reverse`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252–257 String 编辑写地点；258 Vec 编辑写地点；259 `str_trim`/`str_rfind` 只读、`&mut str` 读重借、`str_trim` 不登记新事实（v1 派生视图限制）；260 `vec_retain`/`vec_swap_remove` 写 Vec 地点、`&mut v[i]` 词法（`r` 活着时读 `v` 冲突）；261 `vec_sort` 写 Vec 地点、只读列表空、CS 允许；263 `vec_contains`/`vec_position` 只读地点 `check_place_read(Shared)` + 读查找值；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–263 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 263 轮）

- 代码：`844f3a3`（`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`；`crates/l-codegen-llvm/src/emit.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/tests/checks.rs`；`docs/l6/vec-contains-position-2026-12-18.md`）；规范：13 章 263 段、10 章借用、手册 §2.3；证据 `docs/l6/vec-contains-position-2026-12-18.md`、21 §249。
- 本地门：**一次通过** exit 0 / **1336** / 93 result 行 / 诊断码 99 / 全门 **395.0s**（含 Linux musl 交叉 check）；conformance 13 / 56.99s；探针 8 / 2.57s；DAP 34 / 3.09s；test_cmd 18 / 4.80s；checks 363 + 1 ignored / 159.05s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4。
- 报告：首跑 13 / 57.31s / 探针 2.58s / wall 62.84s；收口重跑 13 / 54.22s / 探针 2.59s / wall 58.94s / commit `844f3a3`；groups 226/226 / ELF true / grammar 4。
- CI/release：`844f3a3` CI `50416138515` **success**（Windows 1336 项全过 + Ubuntu 绿）；release `50416138633` **success**（dev-latest 173,597,904 B，digest `08254144...` 与 `SHA256SUMS-linux` 一致）；`c57dc36` CI `50413282349` success。
- 账本：项目 **121/130**；目标 **21/30**；自动轮次运行中（剩 9 轮：264–272）；下一轮第 264 轮 = 122/130、目标 22/30。
