# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 249 轮已收口**（续期 **100→130**；项目 **107/130**；目标第 **7/30** 轮；自动轮次运行中；剩 23 轮：250–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 249 轮**（续期 **100→130**；项目 **107/130**；目标 **7/30**）：**DAP `evaluate` 链式解引用表达式**（235 轮遗留边界：`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`）。
  - 解引用项可出现在任意操作数位置，与标量运算/括号/优先级/一元负/比较自由组合：`(*p + 1)`=8、`(*p + 1) + 2`=10、`*p + 1 + *q`=12、`*p + 2 * 3`=13、`*p + (*pp).x`=10、`(*pp).x + *q`=7、`(*p + *q) * 2`=22、`*p - *q`=3、`(*p + *q) - 1`=10、`*p + 1 == 8`=`true`、`*p - 10`=-3；
  - `*` 在开头或前一非空格字符为运算符/`(` 才是解引用（`2 * 3` 仍乘法）；既有 `(*pp)` 聚合摘要、`p`/`*pp` 地址、`*h.p.x`、`(*pp).x` 不变；
  - 负例（不崩溃）：`*p + *x`（非指针）→“不是指针”；`(*pp) + 1`（聚合算术）→“不能参与标量表达式”；`*p +`、`(*p + 1` 残缺 → `success:false`；
  - 实现：`dap.rs` 新增 `#[cfg(windows)] fn expand_dap_derefs`（递归 `expand_inner` + `deref_target`）：操作数位置 `*<stars><目标路径>`、`(*<stars><目标路径>)[.成员/[下标]]` 组、括号内含运算递归展开 → 求成标量常量替换回原式，再交既有 `eval_expression`（括号/优先级/一元负/比较/逻辑）；只“至少替换一项且整式可求值为标量”返回 `Some`，否则 `None` 交回既有按形状处理；`evaluate` 的 `let (value, ty) = if let Some(dv) = deref …` 链插入 `else if let Some(x) = expanded`；235 轮测试中 `*p + 1 + *q` 改为期望 11；17 章 GAP-24 进度（补 216–249 轮与剩余）、14 章/手册 `lanc dap` 行更新；
  - 回归 `tests/dap.rs::dap_evaluates_chained_pointer_expressions`（新）：`x=7, y=4, pt=Point(3,4), pp=&pt, p=&x, q=&y, r=x+y`，停第 20 行；正例 9 条 + `*p + 1 == 8`、`*p - 10`=-3、`(*pp)` Point 摘要、`p`=`i64 *` 地址；负例 4 条；continue → exitCode 11；235/231 测试全过；
  - dap 31→**32**、全仓 1319→**1320**（checks 350、test_cmd 18、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1320** / 93 行 / **349.6s**（含 Linux musl 交叉 check）；conformance 13 / 56.65s；探针 8 / 2.55s；DAP 32 / 3.25s；test_cmd 18 / 5.34s；checks 350+1 ignored / 165.30s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`e6e73d0`）13 / 56.79s / 探针 2.81s / wall 61.86s；**收口重跑（`53953b8`）13 / 58.18s / 探针 2.54s / wall 62.91s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50336644400` **success**（Windows 1320 + Ubuntu）；release run `50336644310` **success**（`dev-latest` Linux full **173,563,021 B**，digest `bdc47a9f...`）。
- 证据：`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、21 §235；代码基线 `53953b8`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **107/130**（剩 23 轮：250–272）；目标 7/30（剩 23 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：DAP `*p.f()` 方法调用、`*p + 1.5`（浮点/char 表达式）、`Vec<*const *const T>` 元素、`Vec` 元素参与链式表达式（如 `*v[0] + 1`）、`Vec` 各层 >8、payload 多层、>32 数组后段、`(*pp).x` 更深路径/下标组合、函数调用/寄存器、词法块隐藏、CFI/多帧、pause、跨平台/裸机、`&mut str` 显示；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--retry`、`--fail-fast` 并行不取消在跑、用户自写 `loop {}` 仍等超时；`&mut [T]` 可变切片/写穿；`String` 直接切片；结构体/元组基切片；非 Copy 元素切片；`drain`/`retain`/`vec_iter`/`try_with_capacity`、`String` reserve/try_reserve；`vec_reserve` 仍 panic、真实 OOM 路径未强制触发；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序、`&[T]`/结构体排序；`char` `Hash`/`match`/移位右侧；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 250 轮起，继续优先待修清单）

1. CI run `50336644400`（`53953b8`）已确认 **success**（Windows 1320 + Ubuntu）；release `50336644310` **success**；直接开始第 250 轮。
2. **待修主线（剩 23 轮：250–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **DAP 剩余**：`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机、`&mut str` 显示；
   - **Vec/切片**：`&mut [T]` 可变切片/写穿、`drain`/`retain`/`vec_iter`/`try_with_capacity`、`String` reserve/try_reserve、`try_reserve` 的 OOM 注入/allocator 注入、`vec_reserve` 仍 panic、`&mut Vec` 第一参、数组/切片基借用消息渲染、特殊元素析构语义；
   - **str**：`Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 直接切片（先 `&str`）；`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、`docs/l6/char-ordering-and-test-fail-fast-2026-12-18.md`、`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§235
- 门：`scripts\check.cmd`（基线 **1320 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**DAP `evaluate` 链式解引用：`expand_dap_derefs` 只替换“求值为标量”的解引用项，其余原样交回既有路径；`2 * 3` 的 `*` 前一字符是操作数 → 乘法；`(*pp)` 聚合/`*pp` 地址靠返回 None 保留旧行为；`walk_segs` 返回 `(String,String)` 不是 Option**；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**`&str` 排序用 `@__man_str_cmp`（-1/0/1）+ `icmp`+`zext`；不落通用 `icmp`**；**`char` 排序走既有无符号整数比较（`signedness(Char)=None`）**；**`@{}` 的 `&str` 走既有 `FormatPart::Str`（读 `{ptr,len}`）；只改 check 的 Format 臂**；**`lanc test --fail-fast`：`AtomicBool stop` + 结果 `None` 在 fail-fast 下算 skipped；`--jobs 1` 严格停**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`53953b8` CI `50336644400` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`53953b8` run `50336644310` **success**（dev-latest 173,563,021 B）；`34dec4a` run `50332531988` success（173,566,710 B）；`5788ec3` run `50328330120` success（173,560,840 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`、`--fail-fast`（248）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--retry`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/**链式解引用表达式**/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`*p.f()`、`*p + 1.5`、`Vec<*const *const T>`、`Vec` 元素参与链式表达式、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244）；均只读）；`&str`/`&mut str` 内容 `==`/`!=`（239）、排序 `<`/`<=`/`>`/`>=`（246）、`assert_eq`/`assert_ne` `&str` 内容（240）、`@{}` 插值（247）；`char` 排序（248）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；排序只允许整数/浮点/`char`/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`&mut [T]` 切片/写穿、`String` 直接切片、`str` `Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246/248 排序只读；247 `@{}` 只读；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–249 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 249 轮）

- 代码：`53953b8`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-chained-pointer-expressions-2026-12-18.md`）；规范：17 章 GAP-24 进度、14 章/手册 `lanc dap` 行；证据 `docs/l6/dap-chained-pointer-expressions-2026-12-18.md`、21 §235。
- 本地门：exit 0 / **1320** / 93 result 行 / 诊断码 99 / 全门 349.6s（含 Linux musl 交叉 check）；conformance 13 / 56.65s；探针 8 / 2.55s；DAP 32 / 3.25s；test_cmd 18 / 5.34s；checks 350 + 1 ignored / 165.30s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 56.79s / 探针 2.81s / wall 61.86s；收口重跑 13 / 58.18s / 探针 2.54s / wall 62.91s / commit `53953b8`；groups 226/226 / ELF true / grammar 4。
- CI/release：`53953b8` release `50336644310` **success**（dev-latest 173,563,021 B，digest `bdc47a9f...`）；CI `50336644400` **success**（Windows 1320 + Ubuntu）；`e6e73d0` 文档 CI `50334688333` success；`26b8e3a` CI `50333268703` success。
- 账本：项目 **107/130**；目标 **7/30**；自动轮次运行中（剩 23 轮：250–272）；下一轮第 250 轮 = 108/130、目标 8/30。
