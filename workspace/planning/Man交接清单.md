# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 247 轮已收口**（续期 **100→130**；项目 **105/130**；目标第 **5/30** 轮；自动轮次运行中；剩 25 轮：248–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 247 轮**（续期 **100→130**；项目 **105/130**；目标 **5/30**）：**`@{}` 插值接受 `&str`/`&mut str`**（按待修清单 / 100 轮审计 §6“`&str` 变量 `@{}` 插值”）。
  - `@{expr}` 现支持：整数 / 浮点 / `bool` / `str`（字面量既有）/ **`&str` / `&mut str`**（变量、切片结果、任意表达式）；`@name` 简写（`"s=@s"`，`s: &str` 局部）同样可用（实测 `print("s=@s")` → `s=hello`）；
  - 例：`let s = "hello"; print("s=@{s}")` → `s=hello`；`let t = s[1..4]; print("t=@{t}")` → `t=ell`；表达式 `@{s[2..5]}` → `llo`；`&mut str` 变量；`format("@{t}")` 得正确 `String`；`format_into(&mut buf, "@{t}!")` 写入 `ell!` 字节；
  - 仍拒绝（`E-FORMAT-TYPE`）：`String` 值（先转 `&str`）、`&String`/`&mut String`、`&[T]`、`&&str`、`char`、结构体/数组等；文案更新为“`@{...}` 里只能是整数 / 浮点 / `str` / `&str` / `bool`”，help 提示 “`String` 先转 `&str`”；
  - 实现：仅 `check.rs` `HirExprKind::Format` 类型检查——`is_integer || is_float || Bool | Str` 外新增 `Ref{inner: Str,..}` 放行 + 文案/help；**lower/emit 无需改**（`lower_format_parts` 对非整/浮/bool 本就生成 `FormatPart::Str(Operand)`；`emit_format_buffer` 与 `kprint` 从操作数 `extractvalue { i8*, i64 }` 取 ptr/len 再 `__man_string_push_str`/`__man_kprint_bytes`，此前用于 240 轮 `assert_eq`/`assert_ne` 失败消息）；13 章 §13.3.7 验收表新增行 + 247 段、03 章 BI-21 行、手册 §格式化/`str` 现状更新；
  - 回归 `checks.rs::at_brace_accepts_str_values`（新）：`s="hello"`、`t=s[1..4]`、`m=string_from("world")`；`rr: &mut str`；`format("t=@{t}")`=`t=ell`；`format_into(&mut buf,"@{t}!")` → buf `e l l !`；`st="budget"` → `format("@{st}!")`=`budget!`；`print("r=@{rr} s=@{s} t=@{t} slice=@{s[2..5]} ok=@{ok} fi=@{fi} budget=@{budget}")` → **`r=world s=hello t=ell slice=llo ok=1 fi=1 budget=1`**（exit 0）；负例（`E-FORMAT-TYPE`+新文案）：`String` 值、`&String`、`&[i64]`、`&&str`、`char`；
  - checks 348→**349**、全仓 1316→**1317**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1317** / 93 行 / **416.5s**（含 Linux musl 交叉 check）；conformance 13 / 56.91s；探针 8 / 2.52s；DAP 31 / 5.81s；test_cmd 17 / 4.51s；checks 349+1 ignored / 159.07s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`ba05c3b`）13 / 57.36s / 探针 2.54s / wall 62.84s；**收口重跑（`5788ec3`）13 / 55.44s / 探针 2.55s / wall 60.90s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50328330211` **success**（Windows 1317 + Ubuntu）；release run `50328330120` **success**（`dev-latest` Linux full **173,560,840 B**，digest `f8d3eff2...`）。
- 证据：`docs/l6/at-str-interpolation-2026-12-18.md`、21 §233；代码基线 `5788ec3`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **105/130**（剩 25 轮：248–272）；目标 5/30（剩 25 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`@{}` 的 `String` 值（先转 `&str`）、`&String`/`&mut String`、`&&str`、`&[T]`、`char`；格式说明符（宽度/精度/对齐/十六进制，GAP-19）；`String` 统一格式化（GL-11c/GL-04）；`str` 的 `Hash`/`match`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 排序（先转 `&str`）、`&[T]`/`char`/结构体排序；`&str` 与 `&mut str` 混合排序；`&mut [T]` 可变切片/写穿；`String` 直接切片；结构体/元组基切片；非 Copy 元素切片（`Vec<&T>`/`&[&T]` 可用）；`drain`/`retain`/`vec_iter`/`try_with_capacity`、`String` reserve/try_reserve；`vec_reserve` 仍 panic、真实 OOM 路径未强制触发；`&mut Vec` 作为第一参不收；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 248 轮起，继续优先待修清单）

1. CI run `50328330211`（`5788ec3`）已确认 **success**（Windows 1317 + Ubuntu）；release `50328330120` **success**；直接开始第 248 轮。
2. **待修主线（剩 25 轮：248–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片**：`&mut [T]` 可变切片/写穿、`drain`/`retain`/`vec_iter`/`try_with_capacity`、`String` reserve/try_reserve、`try_reserve` 的 OOM 注入/allocator 注入、`vec_reserve` 仍 panic、`&mut Vec` 第一参、数组/切片基借用消息渲染、特殊元素析构语义；
   - **str**：`Hash`/`match` on `&str`、按字符迭代/`find`/`split`/`trim`、`sort`/`min`/`max`；`String` 直接切片（先 `&str`）；`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`；
   - **DAP 剩余**：`Vec<*const *const T>`、`(*p + 1)`、`*p + 1 + *q`、`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机、`&mut str` 显示；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/at-str-interpolation-2026-12-18.md`、`docs/l6/str-ordering-2026-12-18.md`、`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§233
- 门：`scripts\check.cmd`（基线 **1317 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**`&str` 排序用 `@__man_str_cmp`（-1/0/1）+ `icmp`+`zext`；不落通用 `icmp`**；**`@{}` 的 `&str` 走既有 `FormatPart::Str`（读 `{ptr,len}`）；只改 check 的 Format 臂**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`5788ec3` CI `50328330211` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`5788ec3` run `50328330120` **success**（dev-latest 173,560,840 B）；`f32d771` run `50324512146` success（173,561,051 B）；`897a2d4` run `50320493698` success（173,559,965 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244）；均只读）；`&str`/`&mut str` 内容 `==`/`!=`（239）、排序 `<`/`<=`/`>`/`>=`（246）、`assert_eq`/`assert_ne` `&str` 内容（240）、`@{}` 插值（247）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；排序只允许整数/浮点/`&str`/`&mut str`；`String`/聚合 `==` 禁止（OQ-22）；`&mut [T]` 切片/写穿、`String` 直接切片、`str` `Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；246 排序只读两侧；247 `@{}` 只读两侧；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–247 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 247 轮）

- 代码：`5788ec3`（`crates/l-hir/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/at-str-interpolation-2026-12-18.md`）；规范：13 章 §13.3.7、03 章 BI-21、手册；证据 `docs/l6/at-str-interpolation-2026-12-18.md`、21 §233。
- 本地门：exit 0 / **1317** / 93 result 行 / 诊断码 99 / 全门 416.5s（含 Linux musl 交叉 check）；conformance 13 / 56.91s；探针 8 / 2.52s；DAP 31 / 5.81s；test_cmd 17 / 4.51s；checks 349 + 1 ignored / 159.07s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 57.36s / 探针 2.54s / wall 62.84s；收口重跑 13 / 55.44s / 探针 2.55s / wall 60.90s / commit `5788ec3`；groups 226/226 / ELF true / grammar 4。
- CI/release：`5788ec3` release `50328330120` **success**（dev-latest 173,560,840 B，digest `f8d3eff2...`）；CI `50328330211` **success**（Windows 1317 + Ubuntu）；`ba05c3b` 文档 CI `50326408028` success；`9bd9807` CI `50325241027` success。
- 账本：项目 **105/130**；目标 **5/30**；自动轮次运行中（剩 25 轮：248–272）；下一轮第 248 轮 = 106/130、目标 6/30。
