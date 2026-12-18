# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 259 轮已收口**（续期 **100→130**；项目 **117/130**；目标第 **17/30** 轮；自动轮次运行中；剩 13 轮：260–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 259 轮**（续期 **100→130**；项目 **117/130**；目标 **17/30**）：**`str_trim` / `str_rfind` 与 `&mut str` 读重借**（待修 / 100 轮审计 §6“str 剩余”）。
  - `str_trim(s) -> &str`：去两端 **ASCII 空白**（空格 `0x20`/TAB `0x09`/LF `0x0A`/CR `0x0D`；UTF-8 安全；返回原串子视图；不分配、不改原串；空串/全空白→`""`；不裁 Unicode 空白）；
  - `str_rfind(a, b) -> i64`：**最后一个**匹配的字节下标；未找到 -1；空 b → `a` 的长度；b 比 a 长 → -1；
  - **`&mut str` 读重借**：`str_eq`/`str_contains`/`str_starts_with`/`str_ends_with`/`str_find`/`str_rfind`/`str_trim` 与 `==`/`!=`/`<`/`<=`/`>`/`>=` 的 `&str`↔`&mut str` 混合比较均按只读 `&str`（只读操作数登记、不产生新借用事实）；`&mut s`/显式 `&str` 视图活着时写 String 仍 `E-BORROW-CONFLICT`；`m == 1i64` 仍“比较两侧需要 `i64`，却得到 `&mut str`”；
  - `str_trim` 结果不额外登记借用事实（沿用 v1 派生视图/切片词法规则；`str_trim((&s) as &str)` 临时视图接住后马上写源是已知限制）；
  - **运行输出**：**`r=255 q=2047`**（trim 空格/TAB/换行/全空白/空串/无空白/UTF-8；rfind `abcabc` 查 `bc`=4、`abc`=3、`z`=-1、空串=3、空串查空串=0、`abcd`=-1、`aé中aé` 查 `é`=7、find 同串=1；`&mut str` 上 7 内建 + 4 混合比较全真）；
  - **错误**：trim 元数（0/2 参 `E-CALL-ARITY`）、实参 i64/String、返回 i64/`&mut str`、rfind 元数/i64 实参；
  - **借用冲突 3 例**：`str_trim(m)` 后写 `s`（“`&mut s`”）、`str_rfind(m,..)` 后写 `s`（“`&mut s`”）、显式 `v: &str = (&s) as &str` 后 `str_trim(v)` 再写 `s`（“`&s`”）；
  - 实现：`hir.rs` `StringBuiltin` 加 `StrRfind`/`StrTrim`；`resolve.rs`；`check.rs` 新 `is_str_ref_like`（`Ref{inner:Str}` 忽略 mutability）；`str_eq`/谓词/`str_find` 实参改 `is_str_ref_like`；`StrRfind` 臂（2 参→i64）；`StrTrim` 臂（1 参→`&str`）；`==`/排序臂两侧 str-like 放行（lower `is_str_ref` 忽略 mutability → `StrEq`/`StrCmp`）；`mir.rs` `StrRfind`/`StrTrim`；`lower.rs`；`emit.rs` flags + `@__man_str_rfind(ptr,i64,ptr,i64)->i64`、`@__man_str_trim(ptr,i64)->{i8*,i64}`（left/right 循环；`j>i` 保护；`fin` insertvalue）；codegen rfind `(t,"i64")`、trim `(t,"{ i8*, i64 }")`；`l-borrow/check.rs` 读列表 + `collect_refs` 加 `StrRfind`（a,b）与 `StrTrim`（s）；`move_check`/`dce`/`print`/`verify`；13 章 259 段（并更新 255 段 `&mut str` 说明）、10 章借用补充、06 章混合比较口径、手册 §2.3；无新码/无新关键字/无 EBNF 变更；
  - 回归 `str_trim_rfind_and_mutstr_reborrow`（新）：运行 + 3 借用冲突 + 9 负例；**更新旧测试**：255 `str_pred_mutstr`→`str_starts_arity`、246 `ord_mut_mixed`→`r < 1i64`；
  - checks 358→**359**、全仓 1330→**1331**（dap 33、bin 单测 55、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门（首次失败 → 修复后通过）**：首次全量 checks 失败（旧 246 测试 `ord_mut_mixed` 期望 `&mut str` 与 `&str` 混合被拒）→ 更新该负例；重跑 **exit 0 / 1331 / 93 行 / 377.4s**（含 Linux musl 交叉 check）；conformance 13 / 55.12s；探针 8 / 2.60s；DAP 33 / 9.99s（偏慢）；test_cmd 18 / 4.61s；checks 359+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4；
  - 报告：首跑（`21e128f`）13 / 54.44s / 探针 2.58s / wall 59.89s；**收口重跑（`d03f2ff`）13 / 54.63s / 探针 2.60s / wall 59.85s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：**CI run `50396384876` success**（Windows 1331 项全过 + Ubuntu 绿；Windows 21:54:55→22:04:02Z，本轮约 9 分钟偏慢）；**release run `50396384805` success**（`dev-latest` Linux full **173,587,305 B**，digest `912acb79...` 与 `SHA256SUMS-linux` 一致）。
- 证据：`docs/l6/str-trim-rfind-mutstr-reborrow-2026-12-18.md`、21 §245；代码基线 `d03f2ff`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **117/130**（剩 13 轮：260–272）；目标 17/30（剩 13 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`str_trim` 只去 ASCII 空白（无 `trim_start`/`trim_end`/`trim_matches`/Unicode 空白/自定义字符集）；`str_rfind` 单 needle（无起始位置/多 needle）；`str_split`/`replace`/`repeat`/按字符迭代、`str` `Hash`/`match`/`sort`/`min`/`max`；`&mut str` 写入、`assert_eq(m, 与 &str 混用)`；`vec_retain`/`vec_iter`/`vec_swap_remove`/`vec_sort`/`vec_contains`/`extend`；`&mut vec[i]`/`&mut a[i]` 单元素引用；`&mut Vec` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；`Vec`/`String` 真实 OOM 注入；`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`char` `Hash`/移位右侧/`i as char`；`match` 分支块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`String` 排序、`&[T]`/结构体排序；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`char` 字面量/运算、寄存器、函数调用、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、词法块隐藏、跨平台/裸机）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 260 轮起，继续优先待修清单）

1. CI/release 已闭环：`d03f2ff` CI `50396384876` **success**、release `50396384805` **success**；直接开始第 260 轮。
2. **待修主线（剩 13 轮：260–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片/引用**：`vec_retain`（fn 指针/闭包回调）、`vec_iter`/`drain` 迭代器、`vec_swap_remove`、`vec_sort`（整数/`&str`/结构体）、`vec_contains`/`vec_position`/`extend`；`&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut Vec` 第一参；`&mut [T] as &[T]`；非 Copy 元素切片；OOM 注入/allocator 注入/`try_with_capacity`；
   - **String/str**：`string_replace`/`find`/`split`/`trim`/`reverse`、`&mut String` 写穿；`str_split`/`str_replace`/`str_repeat`/按字符迭代/`Hash`/`match`/`sort`/`min`/`max`、`&mut str` 写入；`String` 排序；
   - **match/char**：`match` 块体/守卫/择一/区间/嵌套/字符串/浮点模式与可达性；`char` `Hash`/移位右侧/`i as char`；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/str-trim-rfind-mutstr-reborrow-2026-12-18.md`、`docs/l6/vec-reverse-drain-truncate-2026-12-18.md`、`docs/l6/string-pop-remove-insert-2026-12-18.md`、`docs/l6/match-literal-patterns-2026-12-18.md`、`docs/l6/str-predicates-and-find-2026-12-18.md`、`docs/l6/dap-float-expressions-2026-12-18.md`、`docs/l6/string-push-char-truncate-shrink-2026-12-18.md`、`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§245
- 门：`scripts\check.cmd`（基线 **1331 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：**改 EBNF 必须把 `workspace/design/language/05-…md` 镜像同 commit 提交**（CI `grammar_contract` 读仓库镜像；本地 sync-workspace 后工作树绿 ≠ HEAD/CI 绿，P-17）；**`check.ps1` 含中文注释必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；**CI 基础设施会抖**（LLVM/QEMU 下载 `LLVM download failed: 7`/github 连接失败 → Tests 未跑；重跑即可）；**`str_trim`/`str_rfind` + `&mut str` 读重借：`check.rs` 用 `is_str_ref_like`（`Ref{inner:Str}` 忽略 mutability）接受 `&mut str`；lower 的 `is_str_ref` 本就忽略 mutability（`StrEq`/`StrCmp` 解 `{i8*,i64}`）；`str_trim` 返回 `(t,"{ i8*, i64 }")`（`insertvalue` 构造）；`trim` helper 的 `%j` 由 `right` phi 定义、`fin` 被 `right` 支配；`str_rfind` 空 b 返回 `alen`；更新旧负例（255 `str_pred_mutstr`、246 `ord_mut_mixed`）**；**`Vec` 编辑内建：`collect_drop_types` 必须加 `VecDrain`/`VecTruncate` 的 elem；`vec_reverse` 条件 `(len-i)>1 && i<j`；`vec_drain` 的 `cnt==0` 跳过 memmove；`vec_pop` 从末尾取**；**`String` 编辑内建：`declare @llvm.memmove` 独占一行（`\n`）；pop/remove 返回 char 用 `(t,"i32")`；`idx` 是 usize（显示 `u64`）；`string_pop(s)` 裸语句报 `E-UNUSED-RESULT`**；**`match` 字面量模式：`SwitchInt` 判别式须 Copy 局部；`verify` 允许 `Char`；枚举 match 遇 `HirArmPat::Lit` 兜底跳过**；**DAP `evaluate` 浮点：tokenizer 先扫数字/小数/指数再扫后缀；`EvalValue::Float` 统一 f64；改 DAP 测试时别用全局替换行号**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走**；**`==` 分胖瘦引用**；**`&str` 排序用 `@__man_str_cmp`**；**`char` 排序走无符号整数比较**；**`@{}` 的 `&str` 走 `FormatPart::Str`**；**`lanc test --fail-fast`：`AtomicBool stop`**；**`&str` 切片查 UTF-8 边界**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`d03f2ff` CI `50396384876` **全绿**（Windows 1331 项全过 + Ubuntu 绿）；`21e128f` CI `50392491248` success；`d487243`/`6ba9940` 曾因 EBNF/镜像不同步失败（P-17，`30beb68` 修复）；`f1f9b07` 曾因 LLVM/QEMU 下载网络抖动失败（Tests 未跑，`08dc0da` 重跑绿）；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`d03f2ff` run `50396384805` **success**（dev-latest 173,587,305 B）；`9cbc90a` run `50390691514` success（173,586,422 B）；`aeb987b` run `50383816575` success（173,584,551 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/浮点表达式（254）/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()` 方法调用、`char` 字面量与运算、寄存器/函数调用、`Vec` 各层前 8、payload 多层、>32 数组第 32+、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ `vec_reverse`/`vec_drain`/`vec_truncate`（258）+ 切片（243/244/250/251）；`str`：`str_eq`/`str_cmp`、`str_find`/`str_rfind`（255/259）、`str_trim`（259）、`str_contains`/`starts_with`/`ends_with`（255）、`&mut str` 读重借（259）；`String`：容量/清空/字符/截断/缩容/编辑（252/253/257）；`match` 字面量模式（256）；`char` 排序（248）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`str` `split`/`replace`/按字符迭代/`Hash`/`match`、`&mut str` 写入、`vec_retain`/`vec_iter`/`vec_swap_remove`/`vec_sort`、`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String` 写穿、`String` `replace`/`find`/`split`/`trim`/`reverse`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；253 `string_push_char`/`truncate`/`shrink_to_fit` 写 String 地点；255 `str_contains`/`starts_with`/`ends_with`/`find` 只读 `&str` 实参；257 `string_pop`/`remove`/`insert` 写 String 地点；258 `vec_reverse`/`drain`/`truncate` 写 Vec 地点；259 `str_trim`/`str_rfind` 只读实参、`&mut str` 读重借（`str_*` 与 `==`/排序混合）、`str_trim` 不登记新事实（v1 派生视图限制）；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–259 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 259 轮）

- 代码：`d03f2ff`（`crates/l-hir/src/{hir,resolve,check}.rs`；`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`；`crates/l-codegen-llvm/src/emit.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/tests/checks.rs`；`docs/l6/str-trim-rfind-mutstr-reborrow-2026-12-18.md`）；规范：13 章 259 段 + 更新 255 段、10 章借用、06 章混合比较、手册 §2.3；证据 `docs/l6/str-trim-rfind-mutstr-reborrow-2026-12-18.md`、21 §245。
- 本地门：**首次全量 checks 失败**（旧 246 测试 `ord_mut_mixed`，期望 `&mut str` 与 `&str` 混合被拒）→ 更新负例后重跑 **exit 0 / 1331 / 93 result 行 / 诊断码 99 / 全门 377.4s**（含 Linux musl 交叉 check）；conformance 13 / 55.12s；探针 8 / 2.60s；DAP 33 / 9.99s；test_cmd 18 / 4.61s；checks 359 + 1 ignored / 159.07s；**门后孤儿 0**；clippy 0；`grammar_contract` 4/4。
- 报告：首跑 13 / 54.44s / 探针 2.58s / wall 59.89s；收口重跑 13 / 54.63s / 探针 2.60s / wall 59.85s / commit `d03f2ff`；groups 226/226 / ELF true / grammar 4。
- CI/release：`d03f2ff` CI `50396384876` **success**（Windows 1331 项全过 + Ubuntu 绿）；release `50396384805` **success**（dev-latest 173,587,305 B，digest `912acb79...` 与 `SHA256SUMS-linux` 一致）；`21e128f` CI `50392491248` success。
- 账本：项目 **117/130**；目标 **17/30**；自动轮次运行中（剩 13 轮：260–272）；下一轮第 260 轮 = 118/130、目标 18/30。
