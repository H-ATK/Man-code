# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 258 轮已收口**（续期 **100→130**；项目 **116/130**；目标第 **16/30** 轮；自动轮次运行中；剩 14 轮：259–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 258 轮**（续期 **100→130**；项目 **116/130**；目标 **16/30**）：**`Vec` 原地编辑内建 `vec_reverse` / `vec_drain` / `vec_truncate`**（待修 / 100 轮审计 §6“Vec/切片：`try_reserve`/`drain`/`retain`、`vec_iter`……”）。
  - `vec_reverse(v)`：原地反转任意 `T`（整数/`String`/结构体；`i<j` 时栈缓冲按元素字节交换；不分配、不析构；空/单元素 no-op）；
  - `vec_drain(v, start, end)`：移除 `[start, end)`（owned 元素区间内逐个析构、`memmove` 尾部左移、`len -= end-start`；`0<=start<=end<=len` 否则 panic；`start==end` 空操作；不分配）；
  - `vec_truncate(v, new_len)`：`new_len < len` 析构 `[new_len,len)` 并截断；`new_len >= len` no-op；不分配；
  - `v` 须可变 `Vec<T>` 地点；`start`/`end`/`new_len` 为 `usize`；CS 内 reverse 允许、drain/truncate 仅当元素 drop glue 可能释放堆内存时报 `E-CS-EFFECT`（`drop_glue_allocs` 判定）；
  - **运行输出**：**`r=11 l1=3 l2=2 l3=2 l4=2 l5=0 l6=1 l7=1 eqs=true`**（i64 `[1..5]` 反转→drain(1,3)→truncate(2)→truncate(9) no-op→drain(0,0) no-op；空 Vec 三项 no-op；`Vec<String>` 反转+pop（从末尾取 `a`）+drain 析构 `c`+pop `b`；truncate(1) 析构 y,z+pop `x`）；
  - **panic 3 例**（exit 9）：drain start>end、end>len、空 Vec end 越界；
  - **错误**：不可变 Vec“要修改 Vec，第一参必须是可变地点（`let mut`）”；元数 `E-CALL-ARITY`（1/2/3）；`start` i64“vec_drain 的起始下标需要 `u64`，却得到 `i64`”；`new_len` i64“vec_truncate 的新长度需要 `u64`…”；首参非 Vec“第一个参数必须是 `Vec<T>`”；
  - **借用**：reverse/truncate 与 `v[0..2]` 切片、drain 与 `&Vec` → `E-BORROW-CONFLICT`“无法写入 `v`：它正被 `&v` 借用”；
  - 实现：`hir.rs` `VecBuiltin` 加 `Reverse`/`Drain`/`Truncate`；`resolve.rs`；`check.rs` 共享臂；`mir.rs` `VecReverse`/`VecDrain`/`VecTruncate`；`lower.rs`；`emit.rs`：`collect_drop_types` 加 drain/truncate elem（生成 `__man_drop_<id>`）；`emit_vec_helpers` sets `reverses`/`drains`/`truncates` + helper `@__man_vec_reverse_<id>(ptr %v)`（`tmp=alloca [size x i8]`；循环 `(len-i)>1 && i<j`——**修两次**：仅 `rem>1` 在 len=5 换回去、仅 `i<j` 在 len=0 下溢 u64::MAX 访问 null 崩溃）、`@__man_vec_drain_<id>(ptr,i64,i64)`（`start>end||end>len`→panic；owned 循环 `call @__man_drop_<id>`；memmove 左移；**`cnt==0` 跳过 memmove**（空 Vec null 指针，修 exit 5）；`len-=end-start`）、`@__man_vec_truncate_<id>(ptr,i64)`（`new_len>=len` ret；owned 循环析构；`len=new_len`）；codegen 三臂；`l-borrow/check.rs` `check_write_place` + 读操作数 + 读列表 + `collect_refs`；`move_check`/`dce`/`print`/`verify`（rvalue_ty/used locals/CS 效果 `drop_glue_allocs`）；13 章 258 段、10 章借用补充、手册 Vec 段；无新码/无新关键字/无 EBNF 变更；
  - 回归 `vec_reverse_drain_truncate_run_and_borrow`（新）：运行 + 3 panic + 3 借用冲突 + 9 负例；
  - checks 357→**358**、全仓 1329→**1330**（dap 33、bin 单测 55、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：**一次通过** exit 0 / **1330** / 93 行 / **376.0s**（含 Linux musl 交叉 check）；conformance 13 / 55.66s；探针 8 / 4.16s；DAP 33 / 3.55s；test_cmd 18 / 5.01s；checks 358+1 ignored / 159.11s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4；
  - 报告：首跑（`d8e5d23`）13 / 71.73s / 探针 2.69s / wall 76.95s（偏慢）；**收口重跑（`9cbc90a`）13 / 54.73s / 探针 2.69s / wall 59.89s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：**CI run `50390691538` success**（Windows 1330 项全过 + Ubuntu 绿；Tests 5m17s）；**release run `50390691514` success**（`dev-latest` Linux full **173,586,422 B**，digest `ec6afc3a...` 与 `SHA256SUMS-linux` 一致）。
- 证据：`docs/l6/vec-reverse-drain-truncate-2026-12-18.md`、21 §244；代码基线 `9cbc90a`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **116/130**（剩 14 轮：259–272）；目标 16/30（剩 14 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`vec_retain`（谓词回调；需 fn 指针/闭包调用 ABI）、`vec_iter`/`drain` 迭代器、`vec_swap_remove`、`vec_sort`（整数/`&str`/结构体排序）、`vec_contains`/`vec_position`、`vec_concat`/`extend`；`vec_drain` 越界直接 panic（无 Option/Result）；`vec_truncate` 对 `> len` 静默 no-op；`vec_reverse` 用栈 `alloca [elem_size]`；`&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut Vec` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入/allocator 注入；`try_with_capacity`；`String` `replace`/`find`/`split`/`trim`/`reverse`、`&mut String`/`&mut str` 写穿；`str` 的 `Hash`/`match`/`split`/`trim`/`rfind`/按字符迭代/排序/`&mut str` 读重借；`char` `Hash`/移位右侧/`i as char`；`match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`String` 排序、`&[T]`/结构体排序；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 259 轮起，继续优先待修清单）

1. CI/release 已闭环：`9cbc90a` CI `50390691538` **success**、release `50390691514` **success**；直接开始第 259 轮。
2. **待修主线（剩 14 轮：259–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片/引用**：`vec_retain`（fn 指针/闭包回调）、`vec_iter`/`drain` 迭代器、`vec_swap_remove`、`vec_sort`（整数/`&str`/结构体）、`vec_contains`/`vec_position`/`extend`；`&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut Vec` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；OOM 注入/allocator 注入/`try_with_capacity`；
   - **String**：`string_replace`/`find`/`split`/`trim`/`reverse`；`&mut String` 写穿、`&mut str` 写入；`String` 排序；
   - **match/char/str**：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`str` `Hash`/`match`/`split`/`trim`/`rfind`/按字符迭代/`sort`/`min`/`max`、`&mut str` 读重借；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/vec-reverse-drain-truncate-2026-12-18.md`、`docs/l6/string-pop-remove-insert-2026-12-18.md`、`docs/l6/match-literal-patterns-2026-12-18.md`、`docs/l6/str-predicates-and-find-2026-12-18.md`、`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§244
- 门：`scripts\check.cmd`（基线 **1330 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：**改 EBNF 必须把 `workspace/design/language/05-…md` 镜像同 commit 提交**（CI `grammar_contract` 读仓库镜像；本地 sync-workspace 后工作树绿 ≠ HEAD/CI 绿，P-17）；**`check.ps1` 含中文注释必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；**CI 基础设施会抖**（LLVM/QEMU 下载 `LLVM download failed: 7`/github 连接失败 → Tests 未跑；重跑即可）；**`Vec` 编辑内建（reverse/drain/truncate）：`collect_drop_types` 必须加 `VecDrain`/`VecTruncate` 的 elem（否则 `__man_drop_<id>` 未定义）；helper 在 `emit_vec_helpers` 里按 elem 生成；`vec_reverse` 循环条件要同时防 len=0 下溢（`(len-i)>1 && i<j`）；`vec_drain` 的 `cnt==0` 必须跳过 `memmove`（空 Vec data=null）；`vec_drain` 的 `start>end||end>len` 先校验再析构；`truncate` 对 `new_len>=len` 早退；`vec_pop` 从末尾取——反转后 pop 顺序也反；CS 效果用 `drop_glue_allocs(types, elem)`；新 rvalue 仍要进 check/lower/emit/borrow/move_check/dce/print/verify`**；**`match` 字面量模式：`SwitchInt` 判别式须 Copy 局部；`verify` 已允许 `Char`；整数位模式按 scrutinee 位宽截断；枚举 match 遇到 `HirArmPat::Lit` 兜底跳过**；**`String` 编辑内建：`declare @llvm.memmove` 必须独占一行（`\n`，别写成 `\\n`）；pop/remove 返回 char 用 `(t,"i32")`；`idx` 是 usize（错误消息显示 `u64`）；`string_pop(s)` 裸语句会报 `E-UNUSED-RESULT`**；**`str` 新只读 rvalue 同时进只读双操作数 + `collect_refs`、`move_check`、`dce`、`print`、`verify`；`StrPredOp` 在 `l-mir/src/lib.rs` 再导出**；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀；`EvalValue::Float` 统一 f64；改 DAP 测试时别用全局替换行号**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走**；**`==` 分胖瘦引用**；**`&str` 排序用 `@__man_str_cmp`**；**`char` 排序走无符号整数比较**；**`@{}` 的 `&str` 走 `FormatPart::Str`**；**`lanc test --fail-fast`：`AtomicBool stop`**；**`&str` 切片查 UTF-8 边界**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`9cbc90a` CI `50390691538` **全绿**（Windows 1330 项全过 + Ubuntu 绿）；`d8e5d23` CI `50386113567` success；`d487243`/`6ba9940` 曾因 EBNF/镜像不同步失败（P-17，`30beb68` 修复）；`f1f9b07` 曾因 LLVM/QEMU 下载网络抖动失败（Tests 未跑，`08dc0da` 重跑绿）；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`9cbc90a` run `50390691514` **success**（dev-latest 173,586,422 B）；`aeb987b` run `50383816575` success（173,584,551 B）；`d487243` run `50374244280` success（173,580,059 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()` 方法调用、`char` 字面量与运算、寄存器/函数调用、`Vec` 各层前 8、payload 多层、>32 数组第 32+、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ **`vec_reverse`/`vec_drain`/`vec_truncate`（258）** + 切片（243/244/250/251）+ `&str` 内容 `==`/排序/`assert_eq`/`@{}`/`str_contains`/`starts_with`/`ends_with`/`str_find`（239/246/240/247/255）+ `char` 排序（248）+ `match` 字面量模式（256）+ `String` 容量/清空/字符/截断/缩容/编辑（252/253/257）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`vec_retain`/`vec_iter`/`vec_swap_remove`/`vec_sort`、`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String`/`&mut str` 写穿、`str` `Hash`/`match`/`split`/`trim`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；253 `string_push_char`/`truncate`/`shrink_to_fit` 写 String 地点；255 `str_contains`/`starts_with`/`ends_with`/`find` 只读 `&str` 实参；257 `string_pop`/`remove`/`insert` 写 String 地点；258 `vec_reverse`/`drain`/`truncate` 写 Vec 地点；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–258 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 258 轮）

- 代码：`9cbc90a`（`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`；`crates/l-codegen-llvm/src/emit.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/tests/checks.rs`；`docs/l6/vec-reverse-drain-truncate-2026-12-18.md`）；规范：13 章 258 段、10 章借用、手册 Vec 段；证据 `docs/l6/vec-reverse-drain-truncate-2026-12-18.md`、21 §244。
- 本地门：**一次通过** exit 0 / **1330** / 93 result 行 / 诊断码 99 / 全门 **376.0s**（含 Linux musl 交叉 check）；conformance 13 / 55.66s；探针 8 / 4.16s；DAP 33 / 3.55s；test_cmd 18 / 5.01s；checks 358 + 1 ignored / 159.11s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4。
- 报告：首跑 13 / 71.73s / 探针 2.69s / wall 76.95s；收口重跑 13 / 54.73s / 探针 2.69s / wall 59.89s / commit `9cbc90a`；groups 226/226 / ELF true / grammar 4。
- CI/release：`9cbc90a` CI `50390691538` **success**（Windows 1330 项全过 + Ubuntu 绿；Tests 5m17s）；release `50390691514` **success**（dev-latest 173,586,422 B，digest `ec6afc3a...` 与 `SHA256SUMS-linux` 一致）；`d8e5d23` CI `50386113567` success。
- 账本：项目 **116/130**；目标 **16/30**；自动轮次运行中（剩 14 轮：259–272）；下一轮第 259 轮 = 117/130、目标 17/30。
