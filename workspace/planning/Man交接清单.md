# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 252 轮已收口**（续期 **100→130**；项目 **110/130**；目标第 **10/30** 轮；自动轮次运行中；剩 20 轮：253–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 252 轮**（续期 **100→130**；项目 **110/130**；目标 **10/30**）：**`String` 容量/清空内建**（`string_capacity`/`string_reserve`/`string_try_reserve`/`string_clear`；待修 §6“`String` reserve/try_reserve”，并补 capacity 可观察与 clear）。
  - `string_capacity(s) -> usize` 读 cap（只读不分配；`&mut s` 活着时读 `s` → `E-BORROW-CONFLICT`）；
  - `string_reserve(s, additional)` 保证 `cap >= len + additional`（`additional: usize`；`len+add` 溢出/OOM → panic；够用不分配；不足 `newcap=max(4, need, cap*2)`）；
  - `string_try_reserve(s, additional) -> bool` 不 panic（溢出/malloc 失败 → `false` 且 String 内容/容量不变；成功/已够 → `true`）；
  - `string_clear(s)` 置 `len=0`（保留容量、不分配）；之后可继续 `string_push_str`；
  - 运行输出 **`c0=5 c1=105 l1=5 c2=53 c2b=53 c3=1000003 l2=0 c4=1000003 l3=1 a=101`**；`string_reserve(s, u64::MAX)` 溢出 → panic exit 9；
  - 写 String 地点走借用检查（`clear`/`reserve`/`try_reserve` 遇活跃切片/`&s` 视图/`&mut s` → `E-BORROW-CONFLICT`）；`s` 须可变地点（不可变 → `E-TYPE-MISMATCH`“可变地点”）；`additional` 非 `usize` → “需要 `u64`，却得到 `i64`”；`string_clear(1i64)` → “参数必须是 `String`”；`string_capacity(&s)` → “却得到 `&String`”；元数错 → `E-CALL-ARITY`；
  - 效果：`string_reserve`/`string_try_reserve` 计入“可能分配”（CS `E-CS-EFFECT`、`#[no_alloc]` 拒绝）；`string_clear`/`string_capacity` 不分配；
  - 实现：`hir.rs` `StringBuiltin` 加 `Reserve`/`TryReserve`/`Clear`/`Capacity`；`resolve.rs` 名字；`check.rs` 四臂；`mir.rs` 新 rvalue；`lower.rs`；`emit.rs` 新 helper `@__man_string_reserve`（panic 版）与 `@__man_string_try_reserve -> i1`（按需发射）、`StringCapacity` 取第 3 字段、`StringClear` 内联 `store i64 0` 到 `s+8`；`l-borrow` 写/读检查；`move_check`/`dce`/`print`/`verify`；`verify::alloc_usage` 标“可能分配”；13/10/手册更新；
  - 回归 `string_capacity_reserve_clear_run_and_borrow`（新）：运行 + 溢出 panic + 4 借用冲突 + 8 负例；
  - checks 352→**353**、全仓 1322→**1323**（test_cmd 18、dap 32、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1323** / 93 行 / **427.3s**（含 Linux musl 交叉 check）；conformance 13 / 60.83s；探针 8 / 2.59s；DAP 32 / 4.66s；test_cmd 18 / 4.78s；checks 353+1 ignored / 159.36s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`7fa88d0`）13 / 60.39s / 探针 2.60s / wall 65.91s；**收口重跑（`bdf33f0`）13 / 55.55s / 探针 2.59s / wall 60.82s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50352287091` **success**（Windows 1323 + Ubuntu）；release run `50352287156` **success**（`dev-latest` Linux full **173,569,518 B**，digest `1f41e871...`）。
- 证据：`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、21 §238；代码基线 `bdf33f0`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **110/130**（剩 20 轮：253–272）；目标 10/30（剩 20 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`string_push_char`；`string_pop`/`string_truncate`/`string_shrink_to_fit`/`string_insert`/`string_remove`；`&mut String` 写穿（内建第一参须 String 地点）；`String` 排序、`&[T]`/结构体排序；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`char` `Hash`/`match`/移位右侧；`Vec`/`String` 真实 OOM 未强制触发、OOM 注入/allocator 注入/`Region`/`PlatformSpec`；`&mut vec[i]`/`&mut a[i]` 单元素可变引用；`&mut [T] as &[T]`；`&mut Vec<T>` 作 Vec 内建首参；`drain`/`retain`/`vec_iter`/`try_with_capacity`；非 Copy 元素切片；`Use(copy r)` 引用复制不传播；v1 词法借用（无 NLL）；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 253 轮起，继续优先待修清单）

1. CI run `50352287091`（`bdf33f0`）已确认 **success**（Windows 1323 + Ubuntu）；release `50352287156` **success**；直接开始第 253 轮。
2. **待修主线（剩 20 轮：253–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **String/字符**：`string_push_char`、`string_pop`/`truncate`/`shrink_to_fit`/`insert`/`remove`、`&mut String` 写穿；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序；`char` `Hash`/`match`/移位右侧；
   - **Vec/切片/引用**：`&mut vec[i]`/`&mut a[i]` 单元素可变引用、`drain`/`retain`/`vec_iter`/`try_with_capacity`、OOM 注入/allocator 注入、`&mut Vec` 第一参、非 Copy 元素切片、`&mut [T] as &[T]`、`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`；
   - **DAP 剩余**：`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机、`&mut str` 显示；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/string-capacity-reserve-clear-2026-12-18.md`、`docs/l6/mut-slice-views-2026-12-18.md`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§238
- 门：`scripts\check.cmd`（基线 **1323 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**String 内建：新 rvalue 要同时进 `check.rs`/`lower.rs`/`emit.rs`/`l-borrow/check.rs`（写地点 + 操作数列表 + collect_refs）/`move_check`/`dce`（读标记 + 纯列表）/`print`/`verify`（rvalue_ty + used locals + alloc_usage）；helper 按需发射（`need_*` 扫描）；`string_reserve` 失败 panic、`string_try_reserve` 失败返回 false 不改 String；`string_capacity` 只读不分配**；**`&mut base[a..b]` 走 `VecSlice{mutable:true}`（独占：`check_write_place` + Mut 事实）；`&base[a..b]` 与 `base[a..b]` 同义；`Unary Ref|RefMut(Slice)` 在 lower 直接产切片 rvalue，不走 `ref tmp`；`place_mutability(base)` 必须在 infer 之后取**；**`String` 切片复用 `__man_str_slice`（`String` 的 ptr@0/len@8 与 `&str` 胖指针前两字段同布局；`&String`/`&mut String` 逐层 Deref 到 String 值）**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走；可变只挂一个持有者、优先最靠后具名目标；`&mut s as &mut str` 现在按词法借用保护 `s`**；**DAP `evaluate` 链式解引用：`expand_dap_derefs` 只替换“求值为标量”的解引用项，其余原样交回既有路径；`2 * 3` 的 `*` 前一字符是操作数 → 乘法；`(*pp)` 聚合/`*pp` 地址靠返回 None 保留旧行为；`walk_segs` 返回 `(String,String)` 不是 Option**；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**`&str` 排序用 `@__man_str_cmp`（-1/0/1）+ `icmp`+`zext`；不落通用 `icmp`**；**`char` 排序走既有无符号整数比较（`signedness(Char)=None`）**；**`@{}` 的 `&str` 走既有 `FormatPart::Str`（读 `{ptr,len}`）；只改 check 的 Format 臂**；**`lanc test --fail-fast`：`AtomicBool stop` + 结果 `None` 在 fail-fast 下算 skipped；`--jobs 1` 严格停**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`bdf33f0` CI `50352287091` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`bdf33f0` run `50352287156` **success**（dev-latest 173,569,518 B）；`dac493a` run `50347523989` success（173,566,699 B）；`0ca6546` run `50342648907` success（173,569,066 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244）、`String`/`&String`/`&mut String`（250）、`&mut base[a..b]` → `&mut [T]`（251）；`&a[a..b]`≡`a[a..b]`）；`&str`/`&mut str` 内容 `==`/`!=`（239）、排序（246）、`assert_eq`/`assert_ne`（240）、`@{}` 插值（247）；`char` 排序（248）；`String` 容量/清空内建（252：`string_capacity`/`string_reserve`/`string_try_reserve`/`string_clear`）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`string_push_char`、`&mut vec[i]`/`&mut a[i]` 单元素引用、`&mut String`/`&mut str`/`String` 切片写穿、`str` `Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实；251 `&mut base[a..b]` 独占（Mut 事实）；252 `string_reserve`/`try_reserve`/`clear` 写 String 地点、`string_capacity` 读；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–252 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 252 轮）

- 代码：`bdf33f0`（`crates/l-hir/src/hir.rs`、`resolve.rs`、`check.rs`；`crates/l-mir/src/{mir,lower,dce,print,verify}.rs`；`crates/l-codegen-llvm/src/emit.rs`；`crates/l-borrow/src/{check,move_check}.rs`；`crates/lanc/tests/checks.rs`；`docs/l6/string-capacity-reserve-clear-2026-12-18.md`）；规范：13/10 章、手册；证据 `docs/l6/string-capacity-reserve-clear-2026-12-18.md`、21 §238。
- 本地门：exit 0 / **1323** / 93 result 行 / 诊断码 99 / 全门 427.3s（含 Linux musl 交叉 check）；conformance 13 / 60.83s；探针 8 / 2.59s；DAP 32 / 4.66s；test_cmd 18 / 4.78s；checks 353 + 1 ignored / 159.36s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 60.39s / 探针 2.60s / wall 65.91s；收口重跑 13 / 55.55s / 探针 2.59s / wall 60.82s / commit `bdf33f0`；groups 226/226 / ELF true / grammar 4。
- CI/release：`bdf33f0` release `50352287156` **success**（dev-latest 173,569,518 B，digest `1f41e871...`）；CI `50352287091` **success**（Windows 1323 + Ubuntu）；`7fa88d0` 文档 CI `50349640261` success；`d4ec0f1` CI `50348242915` success。
- 账本：项目 **110/130**；目标 **10/30**；自动轮次运行中（剩 20 轮：253–272）；下一轮第 253 轮 = 111/130、目标 11/30。
