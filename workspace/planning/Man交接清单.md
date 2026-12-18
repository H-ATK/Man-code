# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 250 轮已收口**（续期 **100→130**；项目 **108/130**；目标第 **8/30** 轮；自动轮次运行中；剩 22 轮：251–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 250 轮**（续期 **100→130**；项目 **108/130**；目标 **8/30**）：**`String` 直接切片 + 两处借用洞修复**（待修 §6“`String` 直接切片”；实现中发现两处 safe 代码可悬垂 `&str` 的真问题，一并修）。
  - **`String` 直接切片**：`let s = string_from("hello"); let t = s[1..4]` → `&str` `"ell"`；基也可 `&String`/`&mut String`/引用链；字节偏移 + 运行期 `a<=b<=len` 且 **UTF-8 字符边界**（`string_from("héllo")[1..5]`=`"éll"` len 4；`[2..3]` 续字节 → panic exit 9）；基须地点（临时 `string_from("hi")[0..1]` → `E-UNSUPPORTED`“基必须是可寻址地点”）；下标须 `usize`；非切片基（`bool`/整数）→ `E-TYPE-MISMATCH`（文案加 `String`）；读取借用 String 地点（活着时 `s = ...`/`string_push_str(s, "!")` 报 `E-BORROW-CONFLICT`）；
  - **实现（小）**：`check.rs` Slice 臂新增 `TyData::String` 分支；`lower.rs` `String => (SliceBase::Str, refs.len())`、元素 `u8`；复用 `String` 的 `{ptr@0,len@8,cap@16}` 与 `&str` 胖指针前两字段同布局，`@__man_str_slice_<u8>` 只读 ptr/len——无新 helper/MIR 指令；06/10/13/手册更新；
  - **借用洞 (a)**：`string_push_str(s, ..)` 的 `string: Place` 从未进借用检查（只读 `s` 操作数）→ `let t = s[1..4]; string_push_str(s, "!")`、`let r = &s; string_push_str(s, ..)` 漏报（切片视图可悬垂）；修：按 Vec 内建同规则 `check_write_place(string)` + `check_read_operand(s)` → `E-BORROW-CONFLICT`；
  - **借用洞 (b)**：`(&s) as &str`/`(&mut s) as &mut str` 的借用事实 holder 是编译器 `tmp`（语句结束即释放）→ `let t: &str = (&s) as &str; string_push_str(s, "!")`/`s = ...`、`(&mut s) as &mut str` 后改 `s` 漏报；修：`check_fn` 事实收集沿 `StrFromString` 与目标为 `Ref` 的 `Cast` 建传递边，把事实复制给下游持有者（`tmp` 链由具名局部保护；`Use(copy r)` 不走；可变只挂一个持有者、优先最靠后具名目标；`&node as *const Node` 不传播）；`&mut s as &mut str` 现按词法借用保护 `s`（232 测试加 `{ }`）；
  - 回归 `string_slicing_runs_and_borrows`（新）：运行 `t=ell tlen=3 n=11 acc=11 vlen=4`；UTF-8 续字节 exit 9；借用冲突 5 例；负例 3 例；更新 244/243/241 String 基负例为 `bool` 基、232 测试、修 `debug_info_emits_aggregate_pointer_types` 误报；
  - checks 350→**351**、全仓 1320→**1321**（test_cmd 18、dap 32、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1321** / 93 行 / **430.3s**（含 Linux musl 交叉 check）；conformance 13 / 57.46s；探针 8 / 2.60s；DAP 32 / 9.34s；test_cmd 18 / 4.78s；checks 351+1 ignored / 160.59s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`d53f8b8`）13 / 57.75s / 探针 2.59s / wall 62.77s；**收口重跑（`0ca6546`）13 / 57.99s / 探针 2.61s / wall 62.84s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50342648891` **success**（Windows 1321 + Ubuntu）；release run `50342648907` **success**（`dev-latest` Linux full **173,569,066 B**，digest `3855081d...`）。
- 证据：`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、21 §236；代码基线 `0ca6546`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **108/130**（剩 22 轮：251–272）；目标 8/30（剩 22 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`&mut [T]` 可变切片/写穿；`&mut str`/`String` 切片写穿；`String` 的 `reserve`/`try_reserve`/`clear`/`push_char`；`String` 排序、`&[T]`/结构体排序；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`char` `Hash`/`match`/移位右侧；借用：`Use(copy r)` 普通引用复制仍不传播事实、`Vec` 元素引用/切片写穿未做、v1 词法借用（无 NLL）；`vec_reserve` 仍 panic、真实 OOM 路径未强制触发；`drain`/`retain`/`vec_iter`/`try_with_capacity`；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；DAP 剩余（`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 251 轮起，继续优先待修清单）

1. CI run `50342648891`（`0ca6546`）已确认 **success**（Windows 1321 + Ubuntu）；release `50342648907` **success**；直接开始第 251 轮。
2. **待修主线（剩 22 轮：251–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片**：`&mut [T]` 可变切片/写穿、`drain`/`retain`/`vec_iter`/`try_with_capacity`、`String` reserve/try_reserve/clear/push_char、`try_reserve` 的 OOM 注入/allocator 注入、`vec_reserve` 仍 panic、`&mut Vec` 第一参、数组/切片基借用消息渲染、特殊元素析构语义；
   - **str**：`Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序；`&mut str` 写穿；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§236
- 门：`scripts\check.cmd`（基线 **1321 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**`String` 切片复用 `__man_str_slice`（`String` 的 ptr@0/len@8 与 `&str` 胖指针前两字段同布局；`&String`/`&mut String` 逐层 Deref 到 String 值）**；**借用事实传播：只沿 `StrFromString` 与目标为 `Ref` 的 `Cast`；`Use(copy r)` 不走；可变只挂一个持有者、优先最靠后具名目标；`&mut s as &mut str` 现在按词法借用保护 `s`**；**DAP `evaluate` 链式解引用：`expand_dap_derefs` 只替换“求值为标量”的解引用项，其余原样交回既有路径；`2 * 3` 的 `*` 前一字符是操作数 → 乘法；`(*pp)` 聚合/`*pp` 地址靠返回 None 保留旧行为；`walk_segs` 返回 `(String,String)` 不是 Option**；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**`&str` 排序用 `@__man_str_cmp`（-1/0/1）+ `icmp`+`zext`；不落通用 `icmp`**；**`char` 排序走既有无符号整数比较（`signedness(Char)=None`）**；**`@{}` 的 `&str` 走既有 `FormatPart::Str`（读 `{ptr,len}`）；只改 check 的 Format 臂**；**`lanc test --fail-fast`：`AtomicBool stop` + 结果 `None` 在 fail-fast 下算 skipped；`--jobs 1` 严格停**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`0ca6546` CI `50342648891` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`0ca6546` run `50342648907` **success**（dev-latest 173,569,066 B）；`53953b8` run `50336644310` success（173,563,021 B）；`34dec4a` run `50332531988` success（173,566,710 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/链式解引用表达式/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244）、**`String`/`&String`/`&mut String`（250）**；均只读）；`&str`/`&mut str` 内容 `==`/`!=`（239）、排序（246）、`assert_eq`/`assert_ne`（240）、`@{}` 插值（247）；`char` 排序（248）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`&mut [T]` 写穿、`str` `Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；**250 `String` 切片读借用 String 地点；`string_push_str` 写地点检查；`StrFromString`/引用 `Cast` 传播借用事实**；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–250 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 250 轮）

- 代码：`0ca6546`（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/l-mir/src/mir.rs`、`crates/l-borrow/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`）；规范：06/10/13 章、手册；证据 `docs/l6/string-direct-slicing-and-borrow-fixes-2026-12-18.md`、21 §236。
- 本地门：exit 0 / **1321** / 93 result 行 / 诊断码 99 / 全门 430.3s（含 Linux musl 交叉 check）；conformance 13 / 57.46s；探针 8 / 2.60s；DAP 32 / 9.34s；test_cmd 18 / 4.78s；checks 351 + 1 ignored / 160.59s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 57.75s / 探针 2.59s / wall 62.77s；收口重跑 13 / 57.99s / 探针 2.61s / wall 62.84s / commit `0ca6546`；groups 226/226 / ELF true / grammar 4。
- CI/release：`0ca6546` release `50342648907` **success**（dev-latest 173,569,066 B，digest `3855081d...`）；CI `50342648891` **success**（Windows 1321 + Ubuntu）；`d53f8b8` 文档 CI `50338784987` success；`18bea0d` CI `50337389089` success。
- 账本：项目 **108/130**；目标 **8/30**；自动轮次运行中（剩 22 轮：251–272）；下一轮第 251 轮 = 109/130、目标 9/30。
