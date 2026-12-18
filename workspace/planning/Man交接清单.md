# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 257 轮已收口**（续期 **100→130**；项目 **115/130**；目标第 **15/30** 轮；自动轮次运行中；剩 15 轮：258–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 257 轮**（续期 **100→130**；项目 **115/130**；目标 **15/30**）：**`String` 编辑内建 `string_pop`/`string_remove`/`string_insert`**（待修 / 100 轮审计 §6“str 写入/String 内建剩余”；`string_push_char`/`string_truncate` 的对应操作）。
  - `string_pop(s) -> char`：移除并返回最后一个 UTF-8 字符；空串 panic；只改 len、不分配；
  - `string_remove(s, byte_idx) -> char`：移除 `byte_idx` 起一个字符；`idx >= len` 或落在续字节 → panic；memmove 左移、不分配；
  - `string_insert(s, byte_idx, ch)`：在 `byte_idx` 处插入一个字符；`idx > len` 或落在续字节 → panic；reserve 增长 + memmove 右移；可能分配；
  - `idx` 为 `usize` **字节下标**（多字节字符只能从首字节处删/插；remove `idx < len`、insert `idx <= len`）；`s` 须 `let mut` String 地点；`char` 返回可 `== '中'`/`as i64`；
  - **运行输出**：**`c1=128512 c2=20013 l1=3 c3=233 eq1=true eq2=true eq3=true l2=6 c4=20013 eq4=true l3=4 c5=128512 l4=0 c6=97 c7=102 eq5=true eq6=true gl=30 geq=true`**（`"Aé中😀"` pop 😀/中、remove é、insert 中/é；空串 insert/pop 😀；`"abcdef"` 首尾删除；`"中"` 前/中/尾插；空串 10×`'中'` 插入增长 `gl=30`）；
  - **panic 6 例**（exit 9）：空串 pop、remove `idx==len`、remove 切续字节、insert `idx>len`、insert 切续字节、空串 insert idx 1；
  - **错误**：不可变地点“要修改字符串，第一参必须是可变地点”；元数 `E-CALL-ARITY`（1/2/3）；`idx` i64 → “需要 `u64`，却得到 `i64`”；`ch` i64 → “需要 `char`”；首参非 String；返回 `char`→i64；
  - **借用**：pop/insert 与 `s[0..1]` 切片、remove 与 `(&s) as &str` 视图 → `E-BORROW-CONFLICT`“无法写入 `s`：它正被 `&s` 借用”；
  - 实现：`hir.rs` `StringBuiltin` 加 `Pop`/`Remove`/`Insert`；`resolve.rs` 名字；`check.rs` 共享臂；`mir.rs` `StringPop`/`StringRemove`/`StringInsert`；`lower.rs`；`emit.rs` flags `need_pop`/`need_remove`/`need_insert`（insert 同时置 `need_str_reserve`）；helper `@__man_string_pop(ptr) -> i32`（空串 trap；回扫续字节找首字节；解码 1–4 字节；`len=i`）、`@__man_string_remove(ptr, i64) -> i32`（越界/续字节 trap；解码 + memmove 左移；`len-=n`）、`@__man_string_insert(ptr, i64, i32)`（越界/续字节 trap；编码 `[4 x i8]` + phi n；`call @__man_string_reserve`；重载指针；memmove 右移；逐字节写；`len+=n`）；`declare @llvm.memmove` 按需发射一次（`\n` 转义修正）；codegen 臂 pop/remove `(t,"i32")`、insert void；`l-borrow/check.rs` `check_write_place` + 读操作数 + `collect_refs`；`move_check`/`dce`/`print`/`verify`（CS 效果加 `StringInsert` 可能分配）；13 章 257 段、10 章借用补充、手册 §2.3；无新码/无新关键字/无 EBNF 变更；
  - 回归 `string_pop_remove_insert_run_and_borrow`（新）：运行 + 6 panic + 3 借用冲突 + 10 负例；
  - checks 356→**357**、全仓 1328→**1329**（dap 33、bin 单测 55、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：**一次通过** exit 0 / **1329** / 93 行 / **376.3s**（含 Linux musl 交叉 check）；conformance 13 / 57.98s；探针 8 / 2.60s；DAP 33 / 2.74s；test_cmd 18 / 6.35s；checks 357+1 ignored / 159.05s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4；
  - 报告：首跑（`08dc0da`）13 / 55.09s / 探针 2.63s / wall 59.87s；**收口重跑（`aeb987b`）13 / 55.02s / 探针 2.64s / wall 59.85s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：**CI run `50383816339` success**（Windows 1329 项全过 + Ubuntu 绿；Tests 5m08s）；**release run `50383816575` success**（`dev-latest` Linux full **173,584,551 B**，digest `711266ed...` 与 `SHA256SUMS-linux` 一致）。
- 证据：`docs/l6/string-pop-remove-insert-2026-12-18.md`、21 §243；代码基线 `aeb987b`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **115/130**（剩 15 轮：258–272）；目标 15/30（剩 15 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`string_replace`/`string_find`/`string_split`/`string_trim`/`string_reverse`；`string_pop` 无 Option 返回（空串 panic）；`remove`/`insert` 的 `idx` 是字节下标（无字符序号换算）；`&mut String` 写穿/`&mut str` 写入；`str` 的 `Hash`/`match`、`str_split`/`str_trim`/`str_rfind`/按字符迭代、`str` `sort`/`min`/`max`、`&mut str` 读重借；`char` `Hash`/移位右侧/`i as char`；`match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`String` 排序、`&[T]`/结构体排序；`&mut vec[i]`/`&mut a[i]` 单元素引用；`&mut [T] as &[T]`；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`Vec`/`String` 真实 OOM 注入；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 258 轮起，继续优先待修清单）

1. CI/release 已闭环：`aeb987b` CI `50383816339` **success**、release `50383816575` **success**；直接开始第 258 轮。
2. **待修主线（剩 15 轮：258–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **String**：`string_replace`/`find`/`split`/`trim`/`reverse`；`&mut String` 写穿、`&mut str` 写入；`String` 排序；
   - **match/char/str**：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；`str` `Hash`/`match`/`split`/`trim`/`rfind`/按字符迭代/`sort`/`min`/`max`、`&mut str` 读重借；
   - **Vec/切片/引用**：`&mut vec[i]`/`&mut a[i]` 单元素可变引用、`drain`/`retain`/`vec_iter`/`try_with_capacity`、OOM 注入/allocator 注入、`&mut Vec` 第一参、非 Copy 元素切片、`&mut [T] as &[T]`；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/string-pop-remove-insert-2026-12-18.md`、`docs/l6/match-literal-patterns-2026-12-18.md`、`docs/l6/str-predicates-and-find-2026-12-18.md`、`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§243
- 门：`scripts\check.cmd`（基线 **1329 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：**改 EBNF 必须把 `workspace/design/language/05-…md` 镜像同 commit 提交**（CI `grammar_contract` 读仓库镜像；本地 sync-workspace 后工作树绿 ≠ HEAD/CI 绿，P-17）；**`check.ps1` 含中文注释必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；**CI 基础设施会抖**（LLVM/QEMU 下载 `LLVM download failed: 7`/github 连接失败 → Tests 未跑；重跑即可，不是代码问题）；**`match` 字面量模式：`SwitchInt` 判别式须 Copy 局部（先把 scrutinee 求值进临时）；`verify` 已允许 `Char`；整数位模式按 scrutinee 位宽截断（负数补码）——`SwitchInt` targets 用 u64 位模式；枚举 match 遇到 `HirArmPat::Lit` 要兜底跳过；旧测试 `l-hir::match_expr::matching_a_non_enum_is_rejected` 已更新（标量现在合法）**；**`String` 编辑内建（pop/remove/insert）：新 rvalue 要同时进 `check.rs`/`lower.rs`/`emit.rs`/`l-borrow/check.rs`（`check_write_place` + 读操作数 + `collect_refs`）/`move_check`/`dce`/`print`/`verify`（`rvalue_ty` + used locals + CS 效果）；`string_insert` 同时置 `need_str_reserve`；`declare @llvm.memmove` 必须独占一行（Rust 字符串 `\n`，别写成 `\\n`，否则 `expected top-level entity`）；pop/remove 返回 char 用 `(t,"i32")`；`idx` 是 usize（错误消息显示 `u64`）；`string_pop(s)` 裸语句会报 `E-UNUSED-RESULT`（用 `let _c = ...`）**；**`str` 新只读 rvalue（`StrPred`/`StrFind`）：同时进只读双操作数 + `collect_refs`、`move_check`、`dce`、`print`、`verify`；新 MIR 枚举（`StrPredOp`）在 `l-mir/src/lib.rs` 再导出；helper 用 `need_*` 按需发射；`str_*` 实参只收 `&str`（`&mut str` 仍拒绝）**；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀；`EvalValue::Float` 统一 f64；改 DAP 测试时别用全局替换行号**；**String 内建：`push_char` 同时置 `need_push`；`shrink` 的 `len==0` 分支 free+ptr=null+cap=0**；**`&mut base[a..b]` 走 `VecSlice{mutable:true}`；`place_mutability(base)` 必须在 infer 之后取**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走**；**`==` 分胖瘦引用**；**`&str` 排序用 `@__man_str_cmp`**；**`char` 排序走无符号整数比较**；**`@{}` 的 `&str` 走 `FormatPart::Str`**；**`lanc test --fail-fast`：`AtomicBool stop`**；**`&str` 切片查 UTF-8 边界**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`aeb987b` CI `50383816339` **全绿**（Windows 1329 项全过 + Ubuntu 绿）；`08dc0da` CI `50379378272` success；`d487243`/`6ba9940` 曾因 EBNF/镜像不同步失败（P-17，`30beb68` 修复）；`f1f9b07` 曾因 LLVM/QEMU 下载网络抖动失败（Tests 未跑，`08dc0da` 重跑绿）；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`aeb987b` run `50383816575` **success**（dev-latest 173,584,551 B）；`d487243` run `50374244280` success（173,580,059 B）；`e7760e3` run `50369344001` success（173,582,279 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()` 方法调用、`char` 字面量与运算、寄存器/函数调用、`Vec` 各层前 8、payload 多层、>32 数组第 32+、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`match` = 枚举变体/绑定/`_` + 字面量模式（整数/`bool`/`char`；须 `_`；256）；`String` = `from`/`len`/`free`/`push_str`/`push_char`/`truncate`/`shrink_to_fit`/`reserve`/`try_reserve`/`clear`/`capacity`/`pop`/`remove`/`insert`/`string_eq`/`string_eq_str`（257 完成编辑三件套；无 replace/find/split/trim/reverse）；`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（243/244/250/251）+ `&str` 内容 `==`/排序/`assert_eq`/`@{}`/`str_contains`/`starts_with`/`ends_with`/`str_find`（239/246/240/247/255）+ `char` 排序（248）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String`/`&mut str` 写穿、`str` `Hash`/`match`/`split`/`trim`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；253 `string_push_char`/`truncate`/`shrink_to_fit` 写 String 地点；255 `str_contains`/`starts_with`/`ends_with`/`find` 只读 `&str` 实参；257 `string_pop`/`remove`/`insert` 写 String 地点；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–257 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 257 轮）

- 代码：`aeb987b`（`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`；`crates/l-codegen-llvm/src/emit.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/tests/checks.rs`；`docs/l6/string-pop-remove-insert-2026-12-18.md`）；规范：13 章 257 段、10 章借用、手册 §2.3；证据 `docs/l6/string-pop-remove-insert-2026-12-18.md`、21 §243。
- 本地门：**一次通过** exit 0 / **1329** / 93 result 行 / 诊断码 99 / 全门 **376.3s**（含 Linux musl 交叉 check）；conformance 13 / 57.98s；探针 8 / 2.60s；DAP 33 / 2.74s；test_cmd 18 / 6.35s；checks 357 + 1 ignored / 159.05s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4。
- 报告：首跑 13 / 55.09s / 探针 2.63s / wall 59.87s；收口重跑 13 / 55.02s / 探针 2.64s / wall 59.85s / commit `aeb987b`；groups 226/226 / ELF true / grammar 4。
- CI/release：`aeb987b` CI `50383816339` **success**（Windows 1329 项全过 + Ubuntu 绿；Tests 5m08s）；release `50383816575` **success**（dev-latest 173,584,551 B，digest `711266ed...` 与 `SHA256SUMS-linux` 一致）；`08dc0da` CI `50379378272` success。
- 账本：项目 **115/130**；目标 **15/30**；自动轮次运行中（剩 15 轮：258–272）；下一轮第 258 轮 = 116/130、目标 16/30。
