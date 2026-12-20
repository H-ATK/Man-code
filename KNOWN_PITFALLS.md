# KNOWN_PITFALLS（AI 开工先读）

> 目的：把 21 章里“已经踩过、还会再踩”的坑压缩成一页。  
> 21 章是历史证据（2017+ 行），不是每日必读；本文件是索引。  
> 规则：每条修复必须有 **失败用例先入库 → 修复 → 回归测试名 → 端到端验证**。只跑 `--check` 不算。

## P-01 parser 循环必须每轮前进

- **症状**：`=> { ... }` 块状分支体解析时 parser 不前进，内存一路涨到 51.5GB OOM。
- **根因**：循环体在“看到 `{` 但没消费”的路径上继续循环。
- **修法/防线**：所有 parser 循环每轮必须 `bump()` 或报错；加“本轮消费 token 数 > 0”断言/测试。
- **证据**：21 章 §69 附近；这是最危险的 AI 生成 bug 类型。
- **回归**：必须有最小输入 + 超时/OOM 防线；不能只跑正常语法。

## P-02 `repr(packed)` 不能只改 layout

- **症状**：`#[repr(packed)]` 只改了 `layout_of`，LLVM 类型/align 没变，读回 0。
- **根因**：布局层改了，代码生成层没同步；AI 只改一层就以为修完。
- **修法/防线**：layout → LLVM type/align → load/store 三层一起验；用 `--emit-ir` + 运行级读回。
- **证据**：21 章 §77。
- **回归**：packed struct 字段读写、取地址/对齐负例。

## P-03 DCE 不能删间接调用

- **症状**：`let f = double; f(21)` 被 DCE 删成未初始化/错值。
- **根因**：DCE 只认直接 `Callee::Direct`，漏了 `Callee::Indirect { ptr }`。
- **修法/防线**：新增 `Callee`/`ExprKind` 变体后，人工搜所有 `match`；间接调用、asm、经指针读写一律保留。
- **证据**：21 章 §74。
- **回归**：函数指针调用 + `--emit-ir`/运行退出码。

## P-04 `unchecked` 条件不能漏深度

- **症状**：`unchecked` 在 `-O2` 不生效，bytescan 仍 ~0.566。
- **根因**：入口条件写成 `self.overflow_checks && ...`，漏了 `unchecked_depth`。
- **修法/防线**：`unchecked` 是上下文状态，条件必须同时看 `overflow_checks` 与 `unchecked_depth`；加 IR 断言（`nsw/nuw` 是否出现）。
- **证据**：21 章 §34、§32。
- **回归**：`unchecked { a + b }` 在 `-O0/-O2` 的 IR 都要有 `nsw`；块外仍检查。

## P-05 bench 的 `main` 返回宽度会改变结论

- **症状**：bytescan/call_heavy 显示 Man 远慢于 C，实际是 C 的 `int main` 给 LLVM 截断根，Man 的 `i64 main` 不给。
- **根因**：bench 口径不对称，不是 codegen 缺陷。
- **修法/防线**：bench 的 `main` 返回类型必须与 C 对齐（当前 i32）；历史数据不可直接跨口径比较；发布说明写明。
- **证据**：21 章 §50；`docs/l7/bench-2026-12-12-r50.md`。

## P-06 `drop(v)` 还没实现（D68 延后）

- **症状**：AI 看到 21 章/讨论就以为 `drop` 可用，或提前写 `release`/`free` 关键字。
- **事实**：当前 MIR 没有 `Drop`/析构；`drop(v)` 是 1.x、内建函数、非关键字；前置是 `Drop` + `Vec`/`String` 析构 + move。
- **规则**：不要实现/宣称 `drop`；当前用作用域、`clear`、`shrink_to_fit`、`Option::take`、`unsafe free`。
- **证据**：09 §5.4、13、17 P-17、19 D68。

## P-07 文档状态不要从 21 章猜

- **事实**：21 章的 827/935/991/1029/1059 是不同轮次快照；当前值只认 `HANDOFF.md` + `status/manifest.json`。
- **规则**：改完代码/文档同步 status；17/README/18 只引用，不手写当前数字。
- **证据**：D69。

## P-08 行号换算不能每次从头数换行（O(n²)）

- **症状**：1 万函数/10 万行程序 `--emit-ir` 从几秒爆到 **5 分钟以上**（D66 H3 压测抓到）。
- **根因**：`SourceMap::line_of` 每次调用都扫 `src[..offset]` 数字节；构建 DWARF 行表时对**每条语句**调用 → 总代价 O(语句数 × 文件大小)。
- **修法/防线**：`SourceMap` 预计算 `line_starts`（每个文件行首偏移），`line_of` 用 `partition_point` 二分；`-g` 关闭时连 `stmt_lines` 都不构建。
- **证据**：第 126 轮 H3；10k 函数 69s/325s → **3.0s**（1000/2000/4000 函数均恢复近线性）。
- **回归**：`crates/lanc/tests/stress_h3.rs`（10k 函数 / 100k 行）。

## P-09 递归深度要“报错”而不是“栈溢出”

- **症状**：~90 层嵌套 `if` 让 `lanc --check` 以 `0xC00000FD` 崩掉（进程栈溢出），不是诊断。
- **根因**：Rust 主线程默认 8 MiB 栈 + 递归下降/递归遍历，深嵌套直接打穿 guard page；debug 构建单帧很大。
- **修法/防线**：`lanc` 把编译流水线放到 **64 MiB 栈线程**；parser 对块嵌套设上限 **128 层**，超限报 `E-NEST-DEPTH` 并跳到配对 `}`（不是静默吞）。
- **证据**：第 126 轮 H3；200/500 层 ≤0.5s 报错；90 层可正常编译。
- **回归**：`stress_h3.rs` 的 200 深嵌套用例（`#[ignore]` 夜间）；`E-NEST-DEPTH` 契约测试。

## P-10 F-4 已撤销：默认全检查，代码待 P0-26

- **规范（D70）**：所有优化级别 `+ - *` 溢出都 panic；`unchecked` = 性能承诺（溢出=UB），**不是 wrap**；`Wrapping<T>`/`wrapping_*` 才是有定义回绕；`--overflow-checks=off` 仅显式 C-like 逃逸。
- **当前代码**：**P0-26 已实现（第 127 轮）**：所有 `-O` 默认检查；显式 `--overflow-checks=off` 才回绕。旧测试名/旧 F-4 数据只作历史。
- **规则**：修 F-4 时先写 `-O0/-O2` 都 panic 的失败用例，再改 `main.rs`/`lower.rs`；旧 `overflow_wraps_in_release_builds` 改为显式 `--overflow-checks=off` 用例。
- **证据**：11 §0/F-4、D70、P0-26。

## P-11 Drop helper 引用了未定义的 `done` 标签（非法 IR，只在标量元素 Vec 上暴露）

- **症状**：带隐式 Drop 的 `Vec<i64>` 程序能过检查/lowering，但 `--emit-ir` 产物被 `llvm-as` 拒绝：`use of undefined value '%done'`；`for_each_vec` / `vec_get` 等运行级测试失败。
- **根因**：`emit_drop_helpers` 的 `Vec<T>` 分支里，元素**不需要析构**时仍发了 `br label %done`，但 `done:` 只在“元素需要析构”的分支里生成；标量元素路径因此引用无定义标签。
- **修法/防线**：元素不需要析构时直接落到 `free(ptr %pp); ret void`，不产分支；`Vec<String>` 路径保持不变。所有 drop helper 必须过 `llvm-as`。
- **证据**：第 130 轮门抓到（此前只测了 `Vec<String>` 的 helper，没测 `Vec<i64>` 的隐式 Drop）。
- **回归**：`crates/l-codegen-llvm/tests/drop.rs::vec_of_scalars_drop_frees_buffer_without_element_loop`（断言无 `label %done` + `llvm-as` 通过）。
## P-12 PS5.1 读无 BOM 的 UTF-8 `.ps1`：中文注释行会吞掉下一行（脚本"少执行一行"且不报错）

- **症状**：`scripts/linux-package-smoke.ps1` 里 `$o = Cmd "..."` 整行像被跳过：不报错、无 `###` 转录、`$o` 保留上一条命令的旧值，导致后续 `Check` 全 FAIL，但读脚本该行明明存在。
- **根因**：PowerShell 5.1 把**无 BOM** 的 UTF-8 当 ANSI/GBK 读；中文注释行尾的 UTF-8 字节与换行被误解析，吞掉下一行（整行变成注释）。AGENTS 早有"`scripts/*.ps1` 要保留 UTF-8 BOM"的规则，本轮又踩一次。
- **修法/防线**：脚本含中文一律 **UTF-8 with BOM**；用 `write`/`edit` 生成后执行 `[IO.File]::WriteAllText($p, $t, (New-Object Text.UTF8Encoding($true)))` 补 BOM。调试"某行像没执行"先查编码，必要时加 `Write-Output` 打点。
- **证据**：第 162 轮 `scripts/linux-package-smoke.ps1`（install 链路整行被吞；加 BOM 后 28/28 通过）。
- **另**：Windows 工作树里的 `.sh` 可能是 CRLF（git index 是 LF）；直接 tar 给 Linux 会在 `sh` 报 `set: illegal option -`。要按真实 clone 归一化 LF（`scripts/linux-package-smoke.ps1` 已处理）。
- **第 167 轮复踩**：用 `edit` 改 `scripts/conformance-report.ps1`（原 UTF-8 BOM）后 BOM 被移除；`powershell -File` 直接报语法错误/中文乱码（`FAILED: 娴嬭瘯...`），不是脚本逻辑错。改完任何含中文的 `.ps1` 都要检查首 3 字节 `EF BB BF`，并用 `[System.Management.Automation.Language.Parser]::ParseFile` 或直接 `powershell -File` 验证；本轮补 BOM 后报告正常。

## P-13 Windows `-g` 构建：lld-link 的 `/debug:none` 必须先于 `/debug:dwarf`

- **症状**：`lanc -g` 同一输入两次构建哈希不同；diff 集中在 PE `TimeDateStamp`、调试目录项时间戳、RSDS GUID、PDB 路径。
- **根因**：Clang `-g` 在 MSVC 目标默认走 CodeView/PDB；lld-link 为 PDB 生成随机 GUID/时间戳并嵌入 RSDS/绝对路径。`/Brepro` 只解决 PE 时间戳；`/pdb:none` 仍嵌 RSDS；`/debug:none` 单独会丢 `.debug_*`（DAP 断）。
- **修法/防线**：`crates/lanc/src/main.rs` 在 `debug_info && cfg!(windows)` 时，于 `-g` 后追加 `-Wl,/debug:none` **然后** `-Wl,/debug:dwarf`（顺序敏感）：CodeView 项 PDBSignature=0、无 RSDS，DWARF 段保留。不要单独用 `/debug:none`，也不要把 `/debug:dwarf` 放前面。
- **回归**：`conformance.rs::host_debug_executable_build_is_reproducible`（`-O0`/`-O2` 两次构建逐字节相同 + 含 `.debug_info`/`.debug_line`）；既有 `checks.rs::debug_info_emits_scalar_locals_and_skips_aggregates` 与 `dap_shows_scalar_locals_and_params_at_breakpoint` 仍绿。
- **证据**：第 165 轮；`docs/l9.5/gap-25-compiler-correctness-plan.md` §2.4；Linux 宿主 `-g` 未验。

## P-14 写 `.man` fixture 时误把 `#` 当行注释：Man 行注释是 `//`

- **症状**：`#[panic_handler]` 前面写 `# P0-23 ...` 作为说明，`--check` 报 `E-PARSE-TOKEN: 这里需要 [，却看到标识符 P0` + `E-PARSE-ITEM`；若说明是中文，还会混着 `E-LEX-CHAR`（`#` 后整段被当代码/token）。
- **根因**：Man 的 `#` **只用于属性**（`#[...]`）；行注释是 `//`，块注释是 `/* ... */`（04 章 §3.2、lexer `skip_trivia`）。`# P0-23` 被当作属性开头，所以要求下一个 token 是 `[`。
- **修法**：回归归档/测试源码的说明文字用 `//`；本仓 `crates/lanc/tests/regressions/` 的 10 个 fixture 已全部改 `//` 并用当前 `lanc` 逐例验证。写新 fixture 前先 `lanc --check` 一遍，不要只靠肉眼看。
- **证据**：第 168 轮失败最小化归档；改 `//` 后 10/10 通过（运行级 `-O0/-O2`、拒绝级诊断码）。

## P-15 DAP 是 Windows-only：cfg 外的 helper 不能用 `BTreeMap`；`check.ps1` 必须保留 BOM

- **症状**：本地 Windows 门全绿，CI Ubuntu job / release `Build lanc` 2–4 秒内 exit 101（`E0425: cannot find type BTreeMap in this scope`）；Windows job 全过。
- **根因**：`crates/lanc/src/dap.rs` 的 `use std::collections::BTreeMap;` 与整个 `impl Debugger` 都在 `#[cfg(windows)]` 下；`#![cfg_attr(not(windows), allow(dead_code))]` 只允许死代码，不补导入。新 helper 若放在 cfg 外且用 `BTreeMap`/调试专用类型，非 Windows 目标编译失败。
- **修法/防线**：新增 DAP helper 要么放进 `#[cfg(windows)]` 区（或自身加 `#[cfg(windows)]`），要么不用 Windows-only 导入；`scripts/check.ps1` 已加 `cargo check -p lanc --target x86_64-unknown-linux-musl` 步骤（目标未装则 SKIP）——本机 `x86_64-unknown-linux-musl` 已安装，能本地复现 Linux 编译错误。**不要只看 Windows 本地绿就推 CI 绿**。
- **另**：`scripts/check.ps1` 含中文注释，**必须带 UTF-8 BOM**（Windows PowerShell 5.1 按 ANSI 读无 BOM 文件会乱码解析失败）；编辑后若门 0.9s 内报 `Unexpected token`，先查 BOM（`[System.IO.File]::ReadAllBytes` 看 `EF BB BF`）。**R7 再证**：用通用 edit 工具改 `scripts/gen-diag-list.ps1` 会去掉 BOM → `MissingEndParenthesisInMethodCall`/乱码；写回要用 `[IO.File]::WriteAllText($f,$t,[Text.UTF8Encoding]::new($true))`。
- **证据**：第 220 轮；`docs/l6/dap-vec-aggregate-refs-2026-12-17.md` §6；CI run `50060424284`（Windows success / Ubuntu failure）→ 修复后新 run 全绿。

## P-16 Windows Defender 误报 Man 生成的测试 `a.out`（`Trojan:Win64/OfferLoader.DA!MTB`，os error 225）

- **症状**：`scripts\check.cmd` 里个别运行类测试失败，`lanc --run` 报 `错误：跑不了产物：…文件包含病毒或潜在的垃圾软件。 (os error 225)`；Windows 安全中心弹出 `Trojan:Win64/OfferLoader.DA!MTB`（ThreatID `2147980041`），被拦文件是 `%TEMP%\lanc-<pid>\a.out`（Man 编译产物）。2026-12-18 第 222 轮首次在 `checks::builtin_str_args_coerce_string_refs` 复现（该轮门 1 项失败）。
- **不是**外部/下载程序，也不是代码注入：`lanc --run` 把测试 Man 源码编译成临时 `a.out` 后立即运行；同签名 2026-12-10 也误报过 `target\bench\bytecopy.man.exe`；启发式对含字符串追加/字节比较循环的小型宿主 PE 误判。
- **处理**：不要关闭 Defender；由用户在 Defender 里**允许该检测/加排除**（AI 不改系统安全设置）。本机 2026-12-18 用户“允许在设备上”后，默认 `%TEMP%` 下的同类 `a.out` 已可运行（`string_push_str` 最小程序 exit 0；全门重跑见 21 §208）。
- **坑中坑**：曾尝试把门禁 `TEMP`/`TMP` 指到 `Desktop\Man本地文件\temp`（请用户加排除）；Defender 不再拦，但 **QEMU boot 测试在中文/含空格 TEMP 路径下读不到串口**（`boot.rs` 3 项 + `global_address` 失败，串口 `""`）→ 已回退默认 TEMP，并在 `scripts/check.ps1` 注释里写明**不要覆盖成非 ASCII 路径**。`check.ps1` 必须保留 UTF-8 BOM（见 P-15）。
- **复发时**：若 Defender 再拦新的 `a.out`，优先在通知里“允许在设备上”/给当前被拦的 `%TEMP%\lanc-*` 加排除，或把 `TEMP` 指向一个**纯 ASCII、无空格**且已排除的目录；不要用中文目录。

## P-17 改 EBNF 时 `workspace/` 设计文档镜像必须与 EBNF 同 commit（否则 CI `grammar_contract` 失败）

- **症状**：本地 `scripts\check.cmd` 全绿（因为已经跑过 `sync-workspace.ps1`，工作树里 `Man语言开发\设计文档/05-…md` 是新的、但没提交）；推送代码 commit 后 CI Windows job `Tests` 步骤失败：`grammar_doc_copy_is_in_sync_with_machine_readable_copy ... FAILED`（`crates/l-frontend/tests/grammar_contract.rs:364`），Ubuntu job 绿；release 仍成功（release 不跑该测试）。
- **根因**：`grammar_contract` 读的是**仓库内** `Man语言开发\设计文档/05-语法完整文法.md` 的 §4.1.1 块（不是 Desktop 原文件）；EBNF（`docs/spec/man-grammar.ebnf`）与它必须**逐字同步**。本地 `sync-workspace` 只改工作树未提交的文件；`cargo test` 在本地看到新镜像所以绿，CI 看到的是旧镜像 → 不一致。
- **修法/防线**：改 `docs/spec/man-grammar.ebnf` 的 commit **必须同时 `git add`** `Man语言开发\设计文档/05-语法完整文法.md`（以及 05 的 §4.1/§3.10/§4.7 等同 commit 更新）；跑 `sync-workspace.ps1` 后先 `git status` 确认 `Man语言开发\设计文档/05-…md` 已暂存；或推送前在**干净检出的 HEAD** 上验证 `cargo test -p l-frontend --test grammar_contract`（本地工作树绿不等于 HEAD/CI 绿）。规则名不增删时规则数保持 64。
- **证据**：第 256 轮（2026-12-18）；代码提交 `d487243` CI run `50374244323` Windows `Tests` 失败（annotation：`grammar_doc_copy_is_in_sync_with_machine_readable_copy ... FAILED`）；把 `workspace/` 镜像放进文档提交 `30beb68` 后 CI run `50375922990` 全绿；见 `docs/l6/match-literal-patterns-2026-12-18.md` §4、21 §242。

## P-18 CI 偶发：旧 `manc` crate 的 `audit.rs::deref_reads_the_value_behind_the_pointer`（stdout 非 `"42"`）

- **症状**：CI Windows `Tests` 偶发 `crates\manc\tests\audit.rs:552` 失败（`deref_reads_the_value_behind_the_pointer`：`assert_eq!(stdout.trim(), "42")`）；同一代码在前后 run 绿（第 263 轮：`844f3a3` CI 通过、`5448aed`（仅 AGENTS.md）CI `50417323006` 失败、`bdcf218`（仅 manifest）CI 通过）。
- **根因/判定**：`manc` 是仓库里既有旧 crate（非 `lanc`/Gate-L 测试面；本轮未改）；该测试起 `manc` 编译临时 exe 再运行，失败行是“运行产物 stdout 不是 42”——疑似 Windows Defender/进程启动瞬时失败（参见 P-16）或临时目录产物被占用；本地 `cargo test -p manc --test audit deref_reads_the_value_behind_the_pointer` 通过。
- **处理**：不改 `manc` 代码；以同代码的下一次 CI 为准（或重跑）；若连续失败再查 `manc` 运行产物/Defender 排除。**不要**据此宣称“CI 全绿”；汇报里如实写该 run 失败与后续 run 绿。
- **证据**：第 263 轮 `docs/l9.5/ci-runs-2026-12-16.md` §3.73、21 §249。
- **2026-12-19 第 264 轮已缓解（修复 AI，`cb0adee`）**：`crates/manc/tests/{audit,cli}.rs` 加 `run_built(&exe)`——产物运行后 stdout 与 stderr 都为空（疑似瞬时启动被拒/未写出）时重试 ≤5 次、间隔 200ms；5 次后仍静默也返回最后一次结果；**非零退出/崩溃/有输出仍照旧失败**。证据 `docs/l6/repair-264-manc-ci-flaky-and-list-cleanup-2026-12-19.md`；`cargo test -p manc` 58 项通过。**不掩盖真正错误**；CI 以实测为准。

## P-19 LLVM 文本 IR 的浮点十六进制常量：必须 64 位双精度位模式、不能带前导 `-`；`float` 也不接受 8 位模式（2026-12-19 主线 R2）

- **症状**：常量折叠得到 `-inf`/NaN 后，`store double -0x7FF0000000000000` 被 clang 拒：`expected value token`；`store float 0x7F800000` 被拒：`floating point constant invalid for type`。
- **根因**：`float_const` 旧实现对 `-inf` 发 `-0x7FF...`（前导负号非法），对 f32 的 NaN/inf 发 8 位十六进制（LLVM 文本 IR 的十六进制浮点常量只认 **64 位双精度位模式**；`float` 也接受 64 位模式并由 LLVM 转成 float）。此前常量里几乎不出现 NaN/±inf，未被触发；主线 R2（浮点常量运算/`as`）暴露。
- **处理**：`crates/l-codegen-llvm/src/emit.rs::float_const`：NaN → `0x7FF8000000000000`；+inf → `0x7FF0000000000000`；-inf → `0xFFF0000000000000`（f32 同用 64 位模式）；有限值仍 `{:e}` 带小数点。
- **回归**：`crates/lanc/tests/const_eval_float_cast.rs::float_const_ops_match_runtime`（`NEG_INF`/`INF`/`NAN`/`-0.0`、`static` 的 ±inf、f32 inf）与 `casts_const_match_runtime`（`1e40 as f32` → inf）。
- **证据**：`docs/l9.5/gl-11a-const-eval-float-cast-2026-12-19.md`、21 §252。

## P-20 数组长度在 resolve 阶段求值：const 收集必须先于 struct 布局；常量方言要与 l-mir 共用（2026-12-19 主线 R3/R4）

- **坑**：`lower_type` 在 `fill_struct_decl`/`recompute_nominal_layouts` 时就把 `[T; N]` 定成 `TyData::Array{elem,len}`；若等到 check/lower 才知道 `N` 的值，struct 字段 `[u8; LEN]` 会拿到错误的 len（布局已算完）。`const` 声明若写在 struct 后面，还必须支持前向引用。
- **处理**：`resolve.rs::run()` **最开头**收集顶层 const 到 `const_asts`；R3 在 `lower_type`/`Repeat` 处即时求值 const 名；R4 起长度/次数接受任意常量表达式：`infer_len_expr_ty` 先推断类型（**无后缀整数默认 i64**、二元从已知整数侧传播、混合整数类型报错、比较/逻辑→bool、浮点/非整数→`Other`），`resolve_const_len_expr` 再求值/判非负；`check_len_names` 预走表达式报未定义 const；整数运算复用 `l_types::const_eval`（与 l-mir 求值器同一实现，防语义漂移）；**比较/逻辑/浮点求值仍不支持**（`(1 < 2) as usize` → `E-UNSUPPORTED`）。
- **教训**：改常量语义（溢出/除零/移位等）必须同时改 `l_types::const_eval`，否则“常量读”与“数组长度”会不一致；无后缀整数在长度上下文默认 i64（普通表达式默认 i32），是刻意差异，改默认值要同步 docs/manual/测试；新增 const 初值语法要先确认 resolve 侧能否提前求值（不能则先放后续轮）。
- **回归**：`crates/lanc/tests/const_array_len.rs`（17 负例）、`crates/lanc/tests/const_len_expr.rs`（表达式正例 + 22 负例）、`l-types` 单测、`const_eval_ops.rs`/`const_eval_float_cast.rs`（共享语义）、`grammar_contract`（G-S-27..30）。
- **证据**：`docs/l9.5/gl-11a-const-array-len-2026-12-19.md`、`docs/l9.5/gl-11a-const-len-expr-2026-12-19.md`、21 §253/§254。

## P-75 GAP-03：`Box<T>` 非 Copy 字段部分移动——`*` 段键、`Free` 外壳、borrow/move 三处配套（新一批 R18/2026-12-20）

- **语义**：`b.s` 读/借用/移出（`let s = b.s`，键 `(b, ["*","s"])`）/覆盖（`b.s = new`；旧值未移走先析构）；部分移出后作用域末**只析构剩余字段 + 外壳 `Free`**；`*b = H(..)` 部分移出后**只析构剩余字段**再覆盖；`drop(b)`/`box_take(b)`/二次使用 → `E-USE-AFTER-MOVE`；整 `*b` 非 Copy 移出仍 `E-UNSUPPORTED`（lower L4900）。
- **lower**：`move_key` 跟踪当前类型，`Deref` 基类型 Box → `"*"` 段（`&`/`&mut`/裸指针 Deref 仍退化根）；`ty_at_field_path` 认 `*`→`Box(inner)`；`child_segments(Box)=["*"]`；`emit_field_drops` Box 分支：后缀全以 `*` 开头 → 剥 `*` 递归 `place + Deref{ty: inner}`（剩余字段）→ `Rvalue::Free{ptr: Operand::Copy(place), ret: unit_ty}` 释放外壳（`new_live_temp(self.unit_ty)`；`Free` 在 emit 里 `call void @free(ptr)`，DCE 视为副作用）；**不能整根 Drop**（会重复析构已移走字段）。`drop_old_for_assign`：目标子树部分移出（`f.starts_with(key)` 且更长）→ `emit_field_drops(target, place_ty(target), 相对后缀)`，之后正常覆盖 + `unmark_place`（修 `*b=H(..)`/`h.s=new` 的双 free）。`Rvalue::Use` 只接 Place（R17 教训）。
- **move_check**：`derefs_place` → `derefs_borrowed_place(p, f, types)`（Box 自有 Deref 不算借用；`&Outer` 里的 Box 字段仍算）；`place_key` 同步 `*` 段；`is_moved/mark/unmark/check_moved/check_operand/check_place/check_part` 增传 `f, types`（`Rvalue::Free` 在 move_check 里原走 `check_operand` → 部分移出后读根 `b` 会报 E-USE-AFTER-MOVE → **特殊处理**：操作数地点类型为 Box 时只查整根/整 `*` 已移走（`dp == k || k.starts_with(dp)`），否则正常读检查；`free(p)` 的裸指针不受影响）。
- **borrow check**：`map_read_place` 对首投影 Deref 走 `holder_fact`；Box 根 Deref 无持有者借用事实 → 返回 None（旧=跳过）。R18 新增 `box_deref_root`：**移动**（`Rvalue::Use` 分支 `kind==Mut`）与**写入**（`check_write_place`，增传 `types`）时回退 `make_probe(place)`/`check_move_place` 对照 `&b.s`/`&*b` 借用；**读（Shared）仍跳过**——否则 `box_heap` L147-151「`let wr=&mut *wb; *wr=12; if *wb != 12`」会被同块内仍活跃的借用事实误报（NLL 事实未在块内按末次使用释放）。因此 `&mut *b` 后直接读 `*b`/`b.k` 仍不报（边界，别当已修）；`&b.s` 借用期间**移出/写** `b.s`、`&*b` 期间移出 `b.s` 会报。
- **测试/坑**：新 `box_field_move.rs` 2 项（正例 9 组/13 返回码 + 负例 7 项）；**clippy `-D warnings`**：新写 `place_ty(target).unwrap_or_else(|| self.ret)` 触发 `clippy::unnecessary_lazy_evaluations`（R18 precheck 1 唯一失败项）→ `unwrap_or(self.ret)`；`box_heap.rs` 删两个 R26 旧负例（`box_field_noncopy_read`/`_write`，现合法）→ 5 项仍过；**Man 数组字面量不支持跨行**（`= [
 ...]` 解析失败 → 写一行）；`string_len` 返回 `usize`（与 `i64` 比较需 `as i64` 或 `usize` 字面量）；`#[no_alloc]` 里 Box 参数（含部分移出）仍按分配器/free 拒绝（na1/na2 探针）；`derefs_borrowed_place` 去掉不可达 `_` 臂（clippy `-D warnings`）；改 move_check 签名批量：`check_operand/check_place/check_write_place` 调用行统一追加 `, types`（注意 `&mut report` 与 `state)` 结尾）；改前先跑 `checks`/`box_heap`/`field_moves`/`replace_drop` 定向，再全量门+完整 conformance（borrow/move/codegen 轮）。
- **边界**：整 `*b` 非 Copy 移出仍拒；Box 根读的借用跳过（见上）；部分移出后 `&b` 整根借用保守 `E-USE-AFTER-MOVE`；析构顺序=剩余字段逆声明序 → 外壳 Free；`Box<dyn>`/`Box<&T>` 等元素限制不变。

## P-74 GAP-03：for 借用遍历——`<for-iter>` 非 `tmp` + 循环出口 StorageDead + Copy 兼容（新一批 R17/2026-12-20）

- **语义表**（check.rs `ForEach` ↔ lower.rs `for_each_mode` 必须同步）：`&Vec<T>`→x: `&T`；`&mut Vec<T>`→x: `&mut T`（含 Copy 元素也是引用——Vec 引用是新形态）；`&[T;N]`/`&[T]`：Copy→复制（x: T，**兼容**）、非 Copy→`&T`；`&mut [T;N]`/`&mut [T]`：Copy→复制（**兼容**既有 `for x in &mut a2 { if x == 2 {continue} }`）、非 Copy→`&mut T`；值遍历→仅 Copy（非 Copy 仍 `E-UNSUPPORTED`，文案保留「X 不是 Copy」「for-each 是元素复制」以免破坏 foreach_ownership 断言；help 提示 `for x in &v`/`&mut v`）。
- **迭代器临时不能叫 `tmp`**：借用检查对 `tmp` 持有者**按语句作用域释放**（l-borrow L575-583）→ `for x in &v` 的借用到循环体就没了，循环内 `vec_push(v,..)` 不被拒绝（悬垂）。借用模式（mode≠0）的 `<for-iter>` 用 `new_local(iter_ty, "<for-iter>", false)`；切片路径本来就非 tmp；索引路径（`&Vec`/`&arr`）旧代码用 `new_live_temp` → 必须改。循环出口 `after` 块 `StorageDead(<for-iter>)`（并 live=false）→ 循环后容器可再用；break/continue 不影响（it 在外层 scope）。
- **x 的绑定**：借用模式在 `enter_loop_body` 之后、`loop_local_marks.push` 之后每轮新建 `<for-elem-ref>`（`new_local`；`map_local`；`mark_live`），`x = Rvalue::Ref { place: elem_place, mutable: mode==2, ty: ref_ty }`；`end_scope`/`release_to_loop` 负责 break/continue/正常出口的 StorageDead(x) → 每轮借用释放。Copy 模式路径保持旧 `<for-elem>` 预建 + 复制（不要动）。
- **元素地点**：`&Vec`/`&mut Vec` = `it → Deref(Vec) → Field(ptr@0) → Deref → Index(i)`（len = `VecLen(copy *it)`）；数组引用 = `it → Deref(array) → Index`；切片引用沿用胖指针 `ptr→Deref→Index`。`Rvalue::Use` 只接 **Place**（不是 Operand）。
- **TypeTable 只读**：lower 期 `types: &TypeTable`，不能 `intern`/`reference`；checker 已登记 `&T`/`&mut T` → 用新只读 `TypeTable::existing_reference(mutable, inner) -> Option<TyId>`（l-types）；lower 取 `expect`。
- **借用检查实测**（R17）：`&v`+`vec_push(v)`→无法写入 v（&v）；`&mut v`+`vec_push`→无法写入 v（&mut v）；`&mut v`+`vec_len(v)`→**无法读取 v**（`&mut` 借用期间读容器也拒；Rust 同语义）；非 Copy `&arr`/`&mut arr` 内改 `arr[i]`→冲突；嵌套 `&mut v`+`&v`→「`&mut v` 与 `&v` 冲突」；循环后 `vec_push`/`vec_len` 正常。**边界**：Copy 元素 `&arr`/`&mut arr` 仍是复制（不能经 x 改数组）；值遍历非 Copy 仍不支持；非 Copy `x.field = ..` 未验证。
- **测试/坑**：`for_borrow.rs` 2 项（正例 10 组 + 负例 8 项）；**改既有诊断文案先 grep 测试断言**：`for` 非法迭代消息必须保留旧子串「只能遍历切片、数组或 `Vec<T>`」（`user_ptr::user_ptr_deref_index_and_type_rules` 断言它；R17 precheck 1 因此失败 1 项 → 改为「`for x in xs` 只能遍历切片、数组或 `Vec<T>`（以及它们的引用 …）」后过）；`foreach_ownership.rs` 里 `for s in xs`（`&[String]`）与 `&[String;2]` 两负例**转正**（R17 借用遍历）→ 从负例表删；值遍历 6 负例保留。**探针脚本 on_panic 是 `loop {}`：断言失败 = 无限挂起**（不是崩溃）→ 探针期望值要算对（嵌套 `t += *x + *y`：vi=[10,2] 时 48）；或用外层 timeout/Start-Process；不要留下 `a.out`（lanc-* 路径）孤儿。改 for-each 必须跑 `checks`（383）+ `conformance` 15 + 全量门。

## P-73 GAP-07：32 位切片胖指针修复——`Rvalue::Aggregate` 胖指针聚合按 LLVM 类型 16B 槽（新一批 R16/2026-12-20）

- **R15 缺陷根因**（已在 R16 修）：`Rvalue::Aggregate`（切片强制 `&mut kb`/`&sb`、`arr[..]` 式切片值等）旧按**布局** `alloca i8, i64 <layout>`（32 位 8B = ptr4+usize4）+ 布局字段偏移（ptr@0、i32 len@4）；但 LLVM 胖指针类型是 `{ i8*, i64 }`（12B，len@8），赋值/操作数按 `{ i8*, i64 }` **load 12B** → 越界读 alloca → LLVM `-O1`+ 判 UB（`l._start` 变空循环、QEMU 串口空；`-O0` 恰好正常）。
- **R16 修法**（emit.rs `Rvalue::Aggregate` 最前）：判定 `agg_ty ∈ {Slice, Str, UserSlice, Ref{Slice|Str}}` 且 `fields.len()==2` → `alloca { i8*, i64 }, align 8`；`ptr` store @0 align 8；`len`（操作数类型 `i32` 时先 `zext i32 → i64`）store @8 align 8；返回 `(slot,"ptr")`。**64 位路径等价**（layout=LLVM：ptr@0/i64@8），宿主不变。**不要在 Aggregate 里用布局 offset 写胖指针**；**不要**把 len 按 i32 写到偏移 4（load {i8*,i64} 读高 4 字节垃圾 + 越界）。
- **验证**：R15 的 `pin_32bit_slice_fat_pointer_mismatch_until_r16` 翻转成 `riscv32_slice_fat_pointer_uses_llvm_typed_slot`（断言 `alloca { i8*, i64 }, align 8`、`zext i32 8 to i64`、`store i64 %t…, ptr …, align 8`、`load { i8*, i64 }`、`alloca i8, i64 8` 计数==1（只剩数组字面量暂存））；riscv32 QEMU 源扩到栈切片 + `&mut [u8]` 缓冲 + `user_read/write_bytes_checked`（base>2^31 → -1 不 deref、len>缓冲 → -1、零长 0、空指针；切片 `0x7FFFFFF8` len8 在/len16 不在；cap 1..8 有效/1..16 panic）→ 五档 `-O0..-Os` 串口 `AP`（R16 前 `-O1`+ 空）。**32 位 QEMU 测试不要碰 in-range 低地址用户内存**（会 deref 未映射）；`user_copy_*` 的 `min` 夹取对 in-range 低地址也会 deref → 32 位 QEMU 只用严格拒绝路径（`*_checked` 字节级/`in_range`/`cap_derive`）。
- **仍未修的 32 位（R17+）**：`String`/`Vec`/`HashMap` LLVM 类型 `{i8*,i64,i64}`/`{ptr,i64,i64}`（20–24B）vs 32 位布局 12B（ptr4+len4+cap4）→ helper 返回值/本地 alloca 过分配且彼此一致，但**按布局偏移/memcpy 处**会错位；**结构体/数组含切片/UserSlice/String/Vec 字段**布局按 32 位尺寸而 LLVM 字段 16/24B → 字段偏移失配。32 位下这些**未验证/应视为不支持**；R16 只保证胖指针切片/`&str`/UserSlice 值。
- **测试**：`workdir(tag)` 分目录；QEMU 五档每档 `-O0..-Os`（约 5×2s）；缺 QEMU 跳过；宿主对照用 `--run` + `exit(9)`。**改 `Rvalue::Aggregate` 这类全局 codegen 必须跑全量门**（host 64 位回归 + conformance 15 + QEMU 五档 boot）。
- **R18 提交**：`dc16b1d`（13 文件 +802/−270）+ 状态提交；CI：R17 `6d39663` ci success + release success、`1a50403` ci success；修复 AI 423–462 已收尾（窗口 463+ 待启动）；R18 推送后 pending（R19 回填）；门后孤儿 0。
- **R17 提交**：`4daad20`（12 文件 +726/−80）+ 状态提交 `6d39663`；CI：R16 `ad47ba0` ci success + release success、`686b3b0` ci success；423–462 已收尾（修复 AI goal 40/40，无新代码）；R17 推送后 pending（R18 回填）；门后孤儿 0。
- **R16 提交**：`cfd97c6`（9 文件 +182/−43）+ 状态提交；CI：R15 `a2b9877` ci success + release success、`c97ef98` ci success；R16 推送后 pending（R17 回填）；门后孤儿 0。
- **D91**：本轮 codegen 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命；一轮一次稳定树门。

## P-72 GAP-07：32 位目标 QEMU 运行期验证 + cap 32 位链接 + 32 位切片胖指针缺陷（新一批 R15/2026-12-20）

- **32 位 freestanding 上 i64 除法会要 libgcc**：`@__man_cap_access` 旧 `%maxi = udiv i64 {limit}, %st`（运行期 64 位除）→ riscv32 链接失败 `ld.lld: error: undefined symbol: __udivdi3`（且 `-O2`/`-O0` 均可能；R13 的 IR 常量核验/宿主运行发现不了）。**修法**：把 `maxi = user_addr_limit(types)/stride` 在**编译期**算好传参（第 6 参），helper 内不除；`mul i64` 在 riscv32 LLVM 可内联（`t_mul` 实测链接 OK），`div` 不行（`t_div` → `__divdi3`）。R2 字节/元素 helper 的 `maxoff` 本就是 Rust 侧常量 ✓；R14 字节 helper 无除法 ✓；R29 内联 `maxn` 常量 ✓。
- **32 位切片胖指针缺陷（预存；R15 发现，R16 修）**：riscv32 上 `usize`=u32 → 切片/`&[T]`/`&mut [T]` 布局 8 字节（ptr4+len4）；但 emit 全用 `{ i8*, i64 }`（12 字节）做 `load/extractvalue`（115 处 `{ i8*, i64 }`）。`SliceFromArray`/`&mut kb` 等**切片临时** `alloca i8, i64 8` + `store i32 8`，随后 `load { i8*, i64 }` → **越界读 alloca** → LLVM `-O1`+ 判 UB → 整个 `l._start` 变空循环（QEMU 串口无输出；`-O0` 正常）。**症状**：含 `user_read_bytes_checked(..., &mut kb)` / `user_copy_*` / 切片参数的 riscv32 程序 `-O1`+ 串口空。R15 用**不含切片**的 `UserPtr`+`Cap` 路径验证 2^31；`pin_32bit_slice_fat_pointer_mismatch_until_r16` 断言当前 IR 形状，R16 改断言 `{ i8*, i32 }`。**不要**在 R16 前把切片/字节 API 的 32 位 QEMU 运行当已通过。
- **`UserSlice` 值在 32 位**：`user_slice_from`/`user_slice_in_range`/`user_slice_addr` 在 riscv32 `-O1` 实测可用（UserSlice 全链用 `{ i8*, i64 }` 本地 alloca 过分配但一致）；**但** `user_copy_*`/`user_read/write_bytes_checked` 需要 `&[T]`/`&mut [T]` 缓冲 → 被上述缺陷阻塞。
- **32 位 QEMU 运行期测试写法**（见 `user_addr_limit_32.rs`）：`lanc --target riscv32-unknown-none-elf --freestanding --kernel-only --image-base 0x80000000 <opt> -o elf src`；`qemu-system-riscv32 -machine virt -bios none -nographic -monitor none -serial file:... -kernel elf`；串口写 `let u: usize = 268435456usize; let p: *mut u32 = u as *mut u32; unsafe { *p = ch }`（0x10000000）；panic handler 写 `'P'` 后 `loop {}`；成功写 `'A'`/`'n'`。**不要**在源里写单引号字符字面量（Man 无字符字面量；用 `65u32` 等 ASCII 码）；`unsafe {}` 不能当表达式（`let c = unsafe {...}` 报 E-PARSE-EXPR，必须放 unsafe 块语句里）；`cap_derive` 越界是 **panic**（不是返回无效 cap）：`on_panic` 写 `'P'` 即可区分“被拒”；若越界被接受则继续走 `cap_valid` → 写 `'B'` 作反例。
- **Host 64 位对照**：`0x80000001` 在 2^47 下在范围；`LIMIT`/`LIMIT+1` 边界；`LIMIT-8+8` 在 / `+9` 不在；`cap_from_mmio(0x7FFFFFF8)` 的 `derive(0,16)` 有效；`LIMIT-8 + derive(0,9)` → `cap_panic` → `exit(9)`（`extern "C" fn exit(code: i32)` + panic handler `exit(9i32)`，cap_lifecycle 同款）。
- **测试目录**：`workdir(tag)` 必须按测试分目录（并行测试共用目录会互删 → 文件找不到）；QEMU 等待用「串口出现终态字符」而非固定 sleep；缺 QEMU 时如实跳过。
- **R15 提交**：`6edaebf`（9 文件 +462/−9）+ 状态提交；CI：R14 `784c3c9` ci success + release success、`092d323` ci success；R15 推送后 pending（R16 回填）；门后孤儿 0。
- **D91**：本轮 codegen 轮 → 全量门+完整 conformance；门中修复 AI 只读/待命；一轮一次稳定树门。

## P-71 GAP-07：字节级严格批量 checked 读写 `user_read_bytes_checked`/`user_write_bytes_checked`（新一批 R14/2026-12-20）

- **IR 标签/值同名陷阱（踩过）**：helper 里值 `%ok = and ...` 与块标签 `ok:` 在 LLVM IR 同函数同一命名空间 → `clang` 报 “instruction forward referenced with type 'label'”（`%ok` 被当标签引用），`--check` 仍过、`--run` 才失败。**helper 内不要用与块标签同名的 SSA 值**（`ok`/`fail`/`loop`/`body` 等）；R14 最终用 `%allok` + 标签 `ok:`。
- **字节 helper 结构**（`emit_user_bytes_helpers`，按需发；共用 `prelude` 闭包 + 读/写仅循环体方向不同，name 由 body 是否含 `%dp = getelementptr i8, ptr %addr` 判定）：`entry: off>ulen→fail` → `ovchk: e1=off+len; e1<off→fail` → `endchk: e1>ulen→fail` → `kchk: len>klen→fail` → `zerochk: len==0→ok` → `ptrchk: base==null→fail` → `calc: bi<=LIMIT; addr=base+off; ai; wrap=ai<bi; e2=ai+len; nowrap=e2>=ai; le=e2<=LIMIT; ok3=blim&&le&&nowrap&&!wrap; ovl=(ai<kend && ki<e2); allok=ok3&&!ovl; br allok→loop else fail` → `loop` 逐字节拷贝（`align 1`）→ `ok: ret 0` / `fail: ret -1`。**零长必须直通**（在 null 检查之前；`offset<=ulen` 仍查）。
- **严格语义**：`offset+len <= s.len` 且 `len <= 缓冲.len`（**不夹取**；与 R37 `user_copy_*_checked` 的 `min` 夹取互补、不替换）；`offset`/`len` 字节（非元素）；`s` 必须 `UserSlice<u8>`；`out: &mut [u8]`/`src: &[u8]`（`&mut [u8;N]`/`&[u8;N]` 走 `coerce_ref_array_to_slice`）。检查上限用 `user_addr_limit(types)`（32 位 2^31 / 64 位 2^47）；`base=LIMIT-4,len=8` → end>LIMIT → -1（不触碰）。
- **重叠**：用户区 `[addr, addr+len)` 与内核缓冲 `[buf, buf+len)` 相交 → -1；读/写都查（对称公式）；紧邻（`out=&mut arr[4..8]` vs 用户 `[0,4)`）不算重叠；`len=0` 直通。
- **全链**：`Callee::UserReadBytesChecked`/`UserWriteBytesChecked`；`Rvalue::UserReadBytesChecked`/`UserWriteBytesChecked { slice, offset, len, buf, ret }`；hir/resolve/check/lower/mir/print/verify(ret+操作数)/dce(读 4 操作数+非纯)/move_check(4 操作数)/borrow check(两处)/emit/audit（`user_copy_sites += 1`）。grep `UserReadChecked` 对照即可。
- **checker**：`check_user_bytes_checked`；`offset`/`len` 用 `infer` 后 `expect(usz)`（usize 打印为 `u64`）；`out`/`src` 用 `infer(Some(want))` + `coerce_ref_array_to_slice` + `expect`；`s` 用 `TyData::UserSlice(e)` 且 `e == u8`（`UserSlice<i64>` 也报“第一参数必须是 `UserSlice<u8>`”）。必须 unsafe、`#[no_alloc]` 下可用（无需特判；helper 无分配）。
- **审计**：`user_read_bytes_checked`/`user_write_bytes_checked` 计入 `user_copy_sites`；`lanc audit unsafe` 缺理由 → `E-UNSAFE-REASON`，`#[unsafe(reason=...)]` → `[OK]`（测试照 R2 `user_rw_checked.rs` 写法：bad/good 两函数 + `audit unsafe`）。
- **32 位测试**：IR 源码**不能含 `18446744073709551615usize` 等 u64 大常量**（riscv32 直接 `E-LIT-RANGE`）；用无大常量的读+写小源；riscv32 两 helper 各 `blim`/`le` → `2147483648` 计数 ≥4、不含 `140737488351232`；host/riscv64/aarch64 反向（≥4 个 `140737488351232`、不含 `2147483648`）；断言 `%ovchk`/`%zerochk`/`%ovl`/`%nover`/`%allok` 做 helper 结构核验。
- **测试写法**：`&mut arr[2..5]` 作为 out 与用户区 `arr[1..3)` 相交 → -1；`&arr[1..4]` 作为 src 与用户区 `arr[0..3)` 相交 → -1（`&arr[5..8]` 与 `[0,3)` 不相交！R14 曾写错）。断言运行期退出码（`--run` 才抓 helper IR 错）；负例断言用真实文案（`offset（字节偏移）需要 \`u64\``、`输出缓冲需要 \`&mut [u8]\``）。
- **R14 提交**：`4c80ce4`（21 文件 +1057/−6）+ 状态提交；CI：R13 `0ef5329` ci success + release success、`ec3fd96` ci success；R14 推送后 pending（R15 回填）；门后孤儿 0。
- **D91**：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命；一轮一次稳定树门。

## P-70 GAP-07：`user_slice_addr` / user_copy 重叠检测 / 目标位宽感知 USER 上限（新一批 R13/2026-12-20）

- **`user_slice_addr`**：`UserSlice<T>` 是 fat 指针 `{ i8*, i64 }`；基址 = `extractvalue ..., 0` → `ptrtoint → usize`（与 `user_ptr_addr` 同模式）；安全（不 deref、无需 unsafe）、`#[no_alloc]` 可用、dce 纯计算；`T` 任意；**不验证映射/范围**（先用 `user_slice_in_range`）。新增 Callee/Rvalue 要全链同步（hir/resolve/check/lower/mir/print/verify ret+used_locals/dce read+pure/move_check/borrow check 两处/emit；grep `UserPtrAddr` 对照即可）。
- **重叠检测在 `@__man_user_copy` helper**（覆盖 copy_in/out 含 checked）：check 块内（`n>0 && esz>0` 已验证）加 `di = ptrtoint dst; si = ptrtoint src; dend=di+bytes; send=si+bytes; ov1=di<send; ov2=si<dend; ovl=ov1&&ov2; nover=!ovl; ok3=ok&&nover; br ok3→loop else invalid(-1)`；**不要**把重叠检查放到 `empty` 分支前（len=0/esz=0 应直接成功，不触碰内存）；`user_copy_in/out`（非 checked）在 codegen 把 -1 映射回 0（fail-closed）——重叠时返回 0 且不触碰（不是 4）；紧邻不重叠（`arr[4..8]` vs `arr[0..4]`）不算重叠。单元素 `user_read_checked` 的 out 与用户元素同址为良性同址读后写，不判。
- **目标位宽上限**：`user_addr_limit(types)`（`pointer_bytes<=4` → `0x8000_0000`；否则 `USER_ADDR_LIMIT=0x7FFF_FFFF_F000`）。**不要**只改一个 helper：统一覆盖 `@__man_user_copy`、`@__man_user_read_chk_*`/`write_chk_*`（`maxoff=limit/esz`、`blim`/`le`）、`user_ptr_in_range`/`user_slice_in_range` 内联、`@__man_cap_new`（`store i64 limit` 到 `%ph`）与 cap 访问（`%maxi = udiv limit, %st`）。改 helper 发射时用 `body.replace("140737488351232", &limit.to_string())` 或 format `{limit}`；R2 helpers 的 `%blim`/`%le` 在 format 串里用 `{limit}`。**64 位语义不得变**（host/riscv64/aarch64 仍 2^47；host 运行期 2^31 在范围、2^47+4096 不在）。
- **32 位测试只能验 IR 常量**：`--target riscv32-unknown-none-elf --freestanding --emit-ir`；断言含 `2147483648`、不含 `140737488351232`、含 `store i64 2147483648, ptr %ph`、`2147483648` 计数 ≥7（ptr/slice 内联 + R2 读/写 + copy + cap new/access）；64 位三目标（host/riscv64/aarch64）反向断言。**不要**在 32 位 QEMU 上跑用户内存（未验证，见边界）。u8 的 TyId 是 1（helper 名 `@__man_user_read_chk_1`）——断言用前缀 `@__man_user_read_chk_` 不要写死 `_8`。
- **cap_from_mmio 32 位**：默认范围上界随 `user_addr_limit` 变 2^31（32 位地址空间语义）；`cap_mmio_read(cap, index)` 需要 2 个参数（R13 探针踩过 arity）；`unsafe { let c: Cap<Mmio<u32>> = cap_from_mmio(a); ... }` 需在 unsafe **块语句**里（`let c = unsafe { ... }` 解析报 E-PARSE-EXPR）。
- **旧证据**：`user_slice_addr` 旧 `--check` 报 `E-RESOLVE-UNDEFINED: 找不到函数`；旧 `@__man_user_copy` 无 overlap 判定（重叠按普通逐字节拷贝返回元素数）→ R13 起 -1/0；旧上限写死 2^47（32 位目标失真）→ R13 target 感知。
- **R13 提交**：`ebe71b7`（20 文件 +583/−30）+ 状态提交；CI：R12 `c3bc048` ci success + release success、`bf181cf` ci success；R13 推送后 pending（R14 回填）；门后孤儿 0。
- **D91**：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命；一轮一次稳定树门。

## P-69 数组元素级部分初始化/元素级 move-drop + `Projection::Index.const_index`（新一批 R12/2026-12-20）

- **`Projection::Index` 加字段**：`const_index: Option<u64>` 只给降级期初始化/移动跟踪用（codegen/verify/print 仍用 `index` 局部）；构造点只在 `lower.rs`（模式匹配多用 `..`，无破坏）。数组 `lower_expr`/`try_place` 两处按 `HirExprKind::Int { value, .. }` 填 `Some(*value)`；Vec/切片/循环临时一律 `None`。
- **`move_key`/`place_key` 加 `#i` 段**：常量数组下标 → `#i`；动态下标/`Deref` → 根（保守）。**不要**把 `move_key` 扩展成处理动态下标（无法确定路径；保守 root 才不会误判）。`ty_at_field_path` 按 `#i` → `Array{elem,len}`；`child_segments` 给 Struct 字段 / Array `#0..#len-1`；`upgrade_init` 用 `child_segments` 统一合并（全齐 → 父路径/整根）——数组与结构体嵌套自动递归（`arr[0][1]`、`h.arr[0]`）。
- **读守卫位置**：数组 `arr[i]` 的 `uninit_read_ok` 必须放在**加完 Index 投影之后**（`is_initialized` 才能看到 `#i`）；`lower_operand`/借用/Let/`return` 走各自既有守卫，`move_key` 扩展后自动按元素判断。漏移 → `let x = arr[0]` 在部分初始化后误报 `E-UNINIT-USE`（R12 踩过：`lower_expr` 路径守卫仍在 push 前）。
- **析构双路径**：`emit_init_drops_at`（根未整体初始化 → 键集合）与 `emit_field_drops`（根整体初始化但部分 moved → 后缀集合）**都要**支持 Array；元素 place 用 `array_elem_place` 新建 `usize` 常量下标临时（`new_live_temp` + Const + `Index{const_index}`）——release 循环里新建临时不会被 StorageDead，但 verify 只查 Drop 前 StorageLive（`new_live_temp` 即时发）故 OK；**不要**在 drop 发射里去 unmark/mark 根 moved。
- **`emit_init_field_drops` 根 moved 守卫**：根被整根 move/动态下标移出时 `moved` 含空路径 → 跳过全部 init 元素 drop（防双 free）；否则动态下标 `let s = arr[i]`（root moved）会再 drop 已移走元素。
- **`AssignOp` 必须查 `is_initialized`**：旧 `arr[0] += 1`/`h.k += 1` 未初始化静默读垃圾（exit 0）；R12 在 `place_ty` 后、读旧值前加守卫（`uninit_read_ok(&target)` 给「（元素 `arr[0]`/（字段 `k`）未初始化」）。R9 未覆盖复合赋值——补。
- **旧 P0 双 free 根因**：`let s = arr[0]` 旧把整根标 moved；`arr[1] = new` 的 `unmark_place` 以 root 键清掉整根 moved → 作用域整根 Drop 连已移走 `arr[0]` 一起 free（旧 `--run` 116）。修后 `let s=arr[0]; arr[1]=new`：`emit_field_drops` 跳过 `#0`、只 drop 新 `arr[1]`；`s` 单独 drop。**回归用例**：`array_init.rs` p13（旧 116）/p14/p15。
- **`if` 合并**：R9 通用集合交集已支持 `#i` 键（两分支同元素 → 保留；全齐 → 整根）；两分支不同元素 → 不相交（读拒）；不需要特判数组。
- **测试写法**：MIR drop 行分类——含 `[` 是元素级（`drop(_1[_7 x 24])`，路径 `_1.arr[...]`）：用 `elem_drops`/`whole_drops` 计数；整根 `drop(_1)`/`drop(_15)`；`s`/`t` 局部 drop 也归「非元素」。`--run` 才抓双 free（旧 m3 run 116）；`assert_eq` 避免 early-return 复制 drop 块。`drop(arr[0])` 仍是 `E-DROP-REF`（只接受直接局部）；`&[String;2]` 形参可用、`r[0]` 对 `&[T;N]` 下标不支持（用 helper 返回或解引用）。
- **R12 提交**：`ecb0805`（11 文件 +1125/−86）+ 状态提交；CI：R11 `6f29d15`/`73a93da` success（release success）、`0ebfbd7` success；R12 推送后 pending（R13 回填）；门后孤儿 0。
- **D91**：本轮 P0/借用/codegen → 全量门+完整 conformance；门中修复 AI 只读/待命（待修清单「主线门中」标记 + 锁 owner）；一轮只跑一次稳定树门；修复 AI 暂停后 R11 的 DAP/checks 并发 flake 应消失（本轮门 1 次过/或如实记）。

## P-68 QEMU 五档 / H2 随机种子 / `fuzz-long.ps1` 脚本损坏与 PowerShell BOM（新一批 R11/2026-12-20）

- **`scripts/fuzz-long.ps1` 曾损坏**：旧 H2 段 `$h2 = '30'` 被写成 `\ = '30'`、`if (\ -ne 0)`（f76408d 起）→ PowerShell 解析错误；**H2 夜间段从未真正执行**（H1 写死 `'2000'`）。修：参数 `-H1/-H2/-H2SeedBase`、正确 `$env:MAN_H2_CASES`/`MAN_H2_SEED_BASE`、`finally` 清理；**改 .ps1 后必须 `[System.Management.Automation.Language.Parser]::ParseFile` 验语法**（或直接小规模实跑）。
- **PowerShell 5 中文脚本需 UTF-8 BOM**：无 BOM 的 UTF-8 中文 `.ps1` 被按 ANSI 误读 → 中文注释/字符串可能吞掉后续 token（本轮 `fuzz-long.ps1` 重写时无 BOM → ParseFile 6 错；加 BOM 后 0 错，与 `conformance-report.ps1` 一致）。`write` 工具写 .ps1 默认无 BOM → 写完补 BOM（`UTF8Encoding($true)`）。`fuzz-long.ps1` 小而全重写后 BOM 化；不要对既有带 BOM 脚本做丢 BOM 的整文件重写。
- **QEMU 五档**：`conformance.rs` 目标机测试名/计数改 5 档后：`running` 时间 +~30–60s（15 次 QEMU 启动）；断言 `(cases.len()-skipped)*5`；缺 QEMU 时 `target_runs` 减少属于如实跳过；不要写死 15（按实际的 `runs` 与 `(cases-skips)*5`）。`tag` 用 `&opt[1..]`（`-Os`→`s`）不要改名成奇怪字符。
- **H2 随机常驻**：新测试 4 个非顺序种子 × 十路 = 40 次执行 → 单跑 ~60s（gate conformance 14→15 tests、~360s）；若 gate 超预算可减 seeds 或降到 `-O0/-O2`（但不要悄悄去掉随机常驻）；H2 生成器须保持掩码/无除零/移位合法（否则 `--check` 失败）；文件名用 `rnd_{seed:016x}` 避免与顺序种子冲突。
- **`MAN_H2_SEED_BASE`**：`fuzz_h2` 种子 `base..base+cases`；夜间脚本默认随机（Unix 秒 %1e6）并打印 base；复现必须记下 base（`-H2SeedBase N`）。H2 强制串行（`--test-threads=1`）。
- **报告脚本**：新 inventory `random_seed_diff` 要同步 `conformance-report.ps1` 的解析与 JSON 字段（`h2_random_seed_diff_cases`）；`target_machine_scope` 文案更新；`tests_passed` 由 suite 自动（15）。重生成后检查 `commit`/`target_machine_runs=15`/`random=4`。
- **R11 门尝试 5 通过**（2026-12-20 14:41:04–14:54:35，开跑 `c998360`（430 fix；含 423–430）+R11；窗内 431（`f009f28` DAP 测试硬化；dap 107 不变）+ 432 docs → 最终 `923f79f`）：exit 0 / 1631 passed / 0 failed / 6 ignored / 132 行 / 811.2s；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（360.02s）、replace_swap 2；P-51c `44b338f`：bin 68 + checks 383/1 ignored + cli 64 + dap 107 + test_cmd 26；最终 1631。
- **R18 门尝试 1 通过**（2026-12-20 18:25:35–18:39:18，≈823.5s；开跑 `1a50403`（R17 收口补丁；无新代码；树含 R18 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1644 passed / 0 failed / 6 ignored / 138 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、lsp 8、fmt 7、test_cmd 26、conformance 15（完整）、box_field_move 2、box_heap 5、for_borrow 2、foreach_ownership 3、user_ptr 3、array_init 3、init_flow 3、move_borrow 2、move_out_of_ref 2、field_moves 3、replace_drop 3、replace_swap 3、partial_init 2、closure_owned_capture 3、ref_container_borrow 2、enum_drop 2、user_overlap_addr 2、user_bytes_checked 2、user_addr_limit_32 3、hashmap 3、audit_cap 2、cap_lifecycle 3；precheck 2 306s/72 行/944 passed；**precheck 1 clippy=101（`clippy::unnecessary_lazy_evaluations`：`unwrap_or_else(|| self.ret)` → `unwrap_or(self.ret)`；测试 944/0/1 全过）→ 修后过**（新写 `unwrap_or_else(|| self.ret)` 会被 `-D warnings` 拒；`map_or`/`unwrap_or` 用 `unwrap_or`）；**门 1 次过、无并发 flake（D91）；最终 1644 = 门 1644 + 0（+2：box_field_move）**；CI：R17 `6d39663` ci success + release success、`1a50403` ci success；修复 AI 423–462 收尾（goal 40/40）；R18 推送后 pending。
- **R17 门尝试 1 通过**（2026-12-20 17:50:10–18:01:33，≈682.8s；开跑 `686b3b0`（修复 AI 458–462 观察 + 新窗口 423–462 收尾 + R16 收口核对；无新代码；树含 R17 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1642 passed / 0 failed / 6 ignored / 137 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、lsp 8、fmt 7、test_cmd 26、conformance 15（完整）、for_borrow 2、foreach_ownership 3、user_ptr 3、array_init 3、user_overlap_addr 2、user_bytes_checked 2、user_addr_limit_32 3；precheck 2 315s/71 行/942 passed；**precheck 1 失败 1 项：`user_ptr` 断言旧错误文案「只能遍历切片、数组或 `Vec<T>`」→ R17 消息改写保留旧子串后过**（改既有诊断文案先 grep 测试 needle）；**门 1 次过、无并发 flake（D91）；最终 1642 = 门 1642 + 0（+2：for_borrow）**；CI：R16 `ad47ba0` ci success + release success；`686b3b0` 写稿时 pending；修复 AI 窗口 423–462 收尾（goal 40/40）；R17 推送后 pending。
- **R16 门尝试 1 通过**（2026-12-20 17:02:12–17:15:16，≈784.1s；开跑 `c97ef98`（修复 AI 449–453 观察 + R15 收口核对；树含 R16 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1640 passed / 0 failed / 6 ignored / 136 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（完整）、array_init 2、user_overlap_addr 2、user_bytes_checked 2、user_addr_limit_32 3；precheck 1 298s/69 行/937 passed；**门 1 次过、无并发 flake（D91 生效）**；最终 1640 = 门 1640 + 0（测试数不变）；CI：R15 `a2b9877` ci success + release success、`c97ef98` ci success；R16 推送后 pending。
- **R15 门尝试 1 通过**（2026-12-20 16:40:10–16:51:42，≈692.5s；开跑 `092d323`（修复 AI 444–448 观察 + R14 收口核对；树含 R15 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1640 passed / 0 failed / 6 ignored / 136 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（完整）、array_init 2、user_overlap_addr 2、user_bytes_checked 2、user_addr_limit_32 3；precheck 1 282s/69 行/937 passed（`--bin lanc` 68、checks 383/1 ignored、cli 64、test_cmd 26、array_init 2、user_overlap_addr 2、user_bytes_checked 2、user_addr_limit_32 3、replace_swap 2、partial_init 2、init_flow 2、field_moves 3、const_static_repair 5）；**门 1 次过、无并发 flake（D91 生效）**；最终 1640 = 门 1640 + 0；CI：R14 `784c3c9` ci success + release success、`092d323` ci success；R15 推送后 pending。
- **R14 门尝试 1 通过**（2026-12-20 16:06:51–16:20:20，≈809.3s；开跑 `ec3fd96`（修复 AI 440–443 观察 + R13 收口核对；树含 R14 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1637 passed / 0 failed / 6 ignored / 135 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（完整）、array_init 2、user_overlap_addr 2、user_bytes_checked 2；precheck 1 377s/68 行/934 passed（`--bin lanc` 68、checks 383/1 ignored、cli 64、test_cmd 26、array_init 2、user_overlap_addr 2、user_bytes_checked 2、replace_swap 2、partial_init 2、init_flow 2、field_moves 3、const_static_repair 5）；**门 1 次过、无并发 flake（D91 生效）**；最终 1637 = 门 1637 + 0；CI：R13 `0ef5329` ci success + release success、`ec3fd96` ci success；R14 推送后 pending。
- **R13 门尝试 1 通过**（2026-12-20 15:41:33–15:53:27，≈714.4s；开跑 `bf181cf`（修复 AI 434–439 观察 + R12 收口核对；树含 R13 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1635 passed / 0 failed / 6 ignored / 134 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（完整）、array_init 2、user_overlap_addr 2；precheck 1 342s/67 行/932 passed（`--bin lanc` 68、checks 383/1 ignored、cli 64、test_cmd 26、array_init 2、user_overlap_addr 2、replace_swap 2、partial_init 2、init_flow 2、field_moves 3、const_static_repair 5）；**门 1 次过、无并发 flake（D91 生效）**；最终 1635 = 门 1635 + 0；CI：R12 `c3bc048` ci success + release success、`bf181cf` ci success；R13 推送后 pending。
- **R12 门尝试 1 通过**（2026-12-20 15:16:48–15:29:17，≈749.4s；开跑 `0ebfbd7`（D91 docs；含 433 收口；树含 R12 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交））：exit 0 / 1633 passed / 0 failed / 6 ignored / 133 行 / QUALITY GATE PASSED / 门后孤儿 0；checks 383/1 ignored、cli 64、bin 68、dap 107、test_cmd 26、conformance 15（完整）、array_init 2；precheck 1 359s/66 行/930 passed（`--bin lanc` 68、checks 383/1 ignored、cli 64、test_cmd 26、array_init 2）；**门 1 次过、无并发 flake（D91 生效）**；最终 1633 = 门 1633 + 0；修复 AI 434/435 草稿未提交（untracked）；R11 CI `6f29d15`/`73a93da` success。
- **R11 提交**：`7c4921b`（8 文件 +285/−36）+ 状态提交 `73a93da`；CI：R9 `a46faaa`/`eaf0087` success、R10 `9b99434` success；423–432 in_progress；R11 推送后 pending（R12 回填）。
- **R11 期间修复 AI 422 窗口收口**（383–422，40 轮；项目 280/280；`5b85d68`；docs）；**随后 423 起新窗口 423–462**（423 DAP output 事件：dap 103→105；`773de63`+`f89e8a9`+`5a30904` 证据）。P-51 仍按窗内规则。
- **门尝试 2 失败（修复 AI 424 新测试偶发）**：`dap_pause_during_step_in_into_long_call_then_continue` 在门负载下 `reason=pause`（期望 breakpoint），单跑通过（1.97s）→ 修复 AI 424 `stepIn`/`pause` 竞态在重负载仍偶发（或 425 跨命令 TEMP 清扫并发）；非 R11 改动；重跑门尝试 3。遇到「指向修复 AI 新测试」的门失败：先单跑确认、如实记录、重跑；连续再现则等修复 AI 修竞态，不要把其测试改为宽松。
- **门尝试 3 失败（checks `no_alloc_rejects_indirect_calls` 偶发怪诊断）**：门负载下 `no_alloc_violations` 报出「函数 `f`」（实为测试源码里 fn 指针局部名；正常 MIR 无 `#[no_alloc] fn f`），单跑 2/2 与 `checks` 全套（383/0/1 ignored）均通过 → 门负载/并发下偶发（修复 AI 并发 `cargo`/测试共用 `target/`+`%TEMP%\lanc-checks` 竞争疑）；非 R11 改动；重跑门尝试 4。遇到「怪诊断但单跑过」：先单跑/整套单跑留证，再重跑门；同时尽快收口减少并发窗口。
- **门尝试 4 再失败（修复 AI 424 DAP 测试，门满载偶发）**：`dap_pause_during_step_in_into_long_call_then_continue` 停在调用行 13（期望 slow 5/6/7/8 或 while）→ 属修复 AI 424 竞态未收口；主线不碰其测试/源码，已写入 `规划清单\Man语言-待修清单.md` §3.2 需修复项（mainline 写锁→加项），等修复 AI 认领修复后再跑门。**教训**：门反复被同一修复 AI 新测试卡住时，优先写待修项+等对方修，不要改对方测试或反复盲跑；同时把证据/尝试号记全。
- **改完测试文件先 `cargo fmt` 再 precheck**：R11 precheck 1 因改 `fuzz_h2.rs` 后未 fmt → `fmt=1`（其余全 0，65 行/920 passed）；`cargo fmt` 后 `fmt --check` 0、precheck 2 过。precheck 脚本末尾的 `fmt --check` 会把这种低级失败留到最后才报——开 precheck 前先 `cargo fmt --check` 更快。

## P-67 `mem_replace`/`mem_swap` 新增 MIR Rvalue 的全链同步与借用/移动语义（新一批 R10/2026-12-20）

- **Rvalue 全链**：新 MIR Rvalue 必须同步 `mir.rs`、`print.rs`、`verify.rs`（`used_locals` 收集 place 根 + value/a/b；`rvalue_ret_ty`：`MemReplace→ty`、`MemSwap→ret`）、`dce.rs`（读/写标记：place 写 + value 读；a/b 写；`operand_is_pure=false`）、`emit.rs`（Rvalue 发射 + helper 收集表）、`l-borrow/src/move_check.rs`（`check_rvalue`）、`l-borrow/src/check.rs`（数据引用事实、`check_reads_in_rvalue`、`collect_operand_refs`/操作数收集）；漏一处要么编译 error，要么静默丢 drop/借用检查。
- **lower 的 `place`**：`MemReplace` 的 `place = lowered[0] 的解引用`（`&mut h.s` → temp ref → `temp.*`；`r` 局部 → `r.*`；`&mut *r` → temp → `temp.*`）。**不要**对 `place` 调 `mark_place_moved`（否则 h.s 被记「已移走」→ 作用域末跳过新值 → 泄漏）；也**不要** `unmark_place(place)`（`move_key` 对 `*r` 退化到根 `r`，会把 `r` 的 moved 清掉）；新值来源要 `mark_operand_moved(&v_op)`（否则源局部被自动 Drop → 双 free）；结果临时 `ret` 由 `Use(ret)` 交给调用方（`let old = ...` 时由 Let 标 moved；正常作用域末 Drop 一次）。
- **move_check**：`MemReplace`/`MemSwap` 的 `&mut` 操作数根按 move 消费（`&mut T` 非 Copy → `mark_place_moved(&Place::local(place.local))`；`&mut` 局部复用 `let q=r` 现有语义为不报——`place_value_ty(r).is_copy()` 若真则不标）；新值按 owned 移动（`owned_operand_place` + `derefs_place` → R4 `E-MOVE-OUT-OF-REF`；已 moved → `E-USE-AFTER-MOVE`；否则标 moved）。
- **borrow check**：`MemReplace` 要 `check_write_place(place)`（经引用写；排除自身 borrow，`*r = new` 同路）+ `check_move_or_read_operand(value)`（R30 移动即写冲突：`let r=&s; mem_replace(&mut h.s, s)` 等）；`MemSwap` 两处 `check_write_place`；`check_reads_in_rvalue` 的这两个新臂要 `return out`（别落到 Vec 臂）；`used_locals` 覆盖后 NLL 自动把 place 根/new 值/两参计入使用。
- **自别名 guard**：owned 才拦 `mem_replace(&mut x, x)`/`mem_replace(&mut h.s, h.s)`（旧值/新值共享堆缓冲 → 悬垂）；Copy 允许；`mem_swap(&mut x, &mut x)`/`mem_swap(&mut h.s, &mut h.s)` 一律拦（同址两 `&mut` + no-op）。静态只判 `&mut local/field` 与同路径 Local/Field 链；`&mut *r`/下标等保守不判（边界，写 evidence）。
- **既有借用边界（不要当 R10 回归）**：`take2(&mut s, &mut s)`、`take2(&mut s, s)`、`&mut s` 于 `let s`（非 `let mut`）、`let q = r`（`&mut` 复用）现有均不报；`mem_swap(&mut s,&mut s)`/`mem_replace(&mut s,s)` 由新原语显式拦；其余沿用既有语义并在 evidence 写明。
- **测试写法**：正例用 `assert`/`assert_eq` 而非 `if ... { return }`——early-return 会复制整个 drop 块到多个返回路径，MIR/IR drop 计数会成倍（R9 教训）；`assert_eq` 两侧同类型（`string_len` 是 `usize`）；`o.i.s` 之类嵌套字段名要与结构体定义一致；`--emit-mir` 的 `mem_replace(_t.*, copy _v)` 里 `_t` 是 `&mut` 操作数（可能是临时 ref 或 ref 局部），不要对临时编号写死断言。
- **并发**：R10 期间修复 AI 416（BOM 偏移；l-frontend lexer 21→22、cli 58→59）/417（doc 解析错 exit 1；cli 59→60）落盘；precheck/gate 快照按其 HEAD 记账；修复 AI 清 `%TEMP%\lanc-*` 仍可能让 `--run` 测试偶发 `lld-link` 临时目录错（R9 教训）。
- **R10 实测**：precheck 1（2026-12-20 13:30:18–13:34:57，≈279s；开跑 `fb0e2e3`（417 证据；含修复 AI 416/417），结束 `0158b1f`（418 索引；含 418）**：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **65 行 / 916 passed / 0 failed / 1 ignored**（`checks` 381/1 ignored、`cli` 60、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；418 于 checks 跑完后落盘，门里为 382）。
- **门**：官方门尝试 1（2026-12-20 13:34:57–13:44:48，开跑 HEAD `0158b1f`（418 索引；含修复 AI 416–418；树含 R10 未提交改动 + 修复 AI WIP）；默认 target、串行；窗内 419–420 及 421 docs 落盘 → 门末/最终 `f81e46c`（420 证据；421 仅 docs））**：**exit 0 / 1615 passed / 0 failed / 6 ignored / 132 result 行 / 591.3s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；`checks` 382/1 ignored、`cli` 60、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_swap` 2、`partial_init` 2、`init_flow` 2、`field_moves` 3、`const_static_repair` 5；conformance 14/14（实测 1615；含 416–418 与 R10 2）。**P-51**：窗内 419（`eec0085`：`build --freestanding` 产物 `.elf`；`cli` 60→61、`bin` 63→64）、420（`ea52847`：`test --filter/--exact` 匹配多文件标签；`test_cmd` 25→26）落盘 → P-51c 时点 HEAD `f81e46c`（420 证据；421 为 docs）：先 `cargo build -p lanc` 再 touch `tests/cli.rs`/`tests/checks.rs`/`tests/test_cmd.rs` 跑 `--bin lanc` **64/64** + `--test checks` **382/1 ignored** + `--test cli` **61/61** + `--test test_cmd` **26/26**（exit 0）；**最终 1618 = 门 1615 + 419 `bin` 1 + 419 `cli` 1 + 420 `test_cmd` 1**；421 仅清单/发布核对 docs（无测试变化）。
- **提交**：**`f43fc14`**（22 文件 +1270/−9）+ 状态提交；**门后孤儿 0**；CI：R9 `a46faaa`/`eaf0087` ci success；R10 推送后 pending（R11 回填）。

## P-66 字段级部分初始化 + 条件 return / match arm 作用域（新一批 R9/2026-12-20）

- **字段级部分初始化**：`initialized`（整根）+ `init_fields: Vec<HashSet<Vec<String>>>`（根未整体初始化时已初始化字段路径的**规范化极大集合**）。字段赋值 → `mark_place_initialized`（祖先键已覆盖则保持；否则删子孙键、插路径）→ `upgrade_init` 自底向上合并（`ty_at_field_path`+`struct_def`；全字段齐 → 整根 + 清空）。`is_initialized(p)` = 整根或（仅 Field 投影）祖先键覆盖；**Field 读的守卫必须放在加完字段投影之后**（`let g = h.s` 走 Field 读；放 base 上会误拒已初始化字段）；`&h.s` Ref 守卫天然用最终 place。析构：`emit_remaining_drops` 根未整体初始化 → `emit_init_field_drops`（`emit_init_drops_at` 逆声明序、跳过 moved、`["i"]`→drop 整 `o.i`）；`drop_old_for_assign` 根未整体初始化 → 只 drop 已初始化旧字段；字段目标 `is_initialized` 为真才 drop。`reset_init(snap, snap_fields)` 两向量同步补齐；`if` 合并整根交集 + 字段交集（整根分支覆盖一切；候选=各分支键前缀，覆盖所有分支者取极大）。
- **非字段投影保守**：`h.arr[i] = v`/Box 字段/`*r` 在根未整体初始化时**不要**把根升级为整根（`move_key` 对非 Field 投影返回空路径 → `mark_place_initialized` 必须判 `projections.is_empty()` 才整根）；数组/元组/枚举载荷字段级不跟踪。
- **循环**：根在循环外未整体初始化、循环内首次赋 owned 字段 → 仍 `E-UNSUPPORTED`（循环携带 drop 标志未做）；循环前已初始化某字段后可循环内重赋值（每轮 drop 旧字段）；循环后恢复进入前（含字段；`break` 路径不计）。
- **条件 `return`（GL-04a 漏析构）**：旧 lowering `release_all_locals` 在 `return` 处把 `live`/`moved` 全局改掉 → 落空路径漏 Drop（`if c { return }` 后赋值/末 drop 缺失）；R7 的 drop 计数把 return 块 drop 当成末 drop（a1=3 实为「return 块 1 + 重赋值 2」，落空末缺）。修：`HirStmt::Return` 入口快照 `live`/`moved`，`emit_return` 后恢复（`live` 补长到 `locals.len()`，返回表达式新建临时补 false；`moved` 恢复不被返回值 move 污染）。`terminate` 置 `current=None`，`lower_if` 落空判定/`lower_body` 隐式返回不受影响。**改 `emit_return`/`release_all_locals` 语义前先想条件分支**；R7 计数随修改变（见 R9 证据）。
- **match arm 作用域（R1 遗留 UB）**：R1 把 bindings/`unbound`/`unbound_enum` 留到函数末 Drop——未执行 arm 的隐藏局部在函数末仍 live=true → 被当活跃 Drop（未初始化 garbage/双 free）；R7 的 return 状态 bug 恰好跳过函数末 drop 掩盖（代价泄漏）。R9 修 `return` 后 `enum_drop` 正例立即 `--run` 116。修：`lower_match` 的 `arm_mark = begin_scope()` 提到 arm bindings/隐藏局部创建**之前**；arm 结束 `end_scope` 即 Drop+StorageDead；直接 `=> binding` 仍 `mark_local_moved` 进 result。**别把 arm 局部留到函数末**。
- **R7 测试更新**：`replace_drop.rs` 计数按修后更新（a1 3→6、a2 2→3、a3 2→3、a4 main 1→2、a5 3→5、a6 3→4、a7 2→3、a8 2→4、a9 2→4、a10 1→2、a11 2→4→5、a12 1→2）；`borrow_partial_struct` 负例 `&h.s` 在 R9 合法 → 改 `&h.k` 未初始化字段负例（新诊断带「（字段 `k` 未初始化）」后缀）。R1 `enum_drop` 的 MIR payload 断言不变。
- **测试**：`crates/lanc/tests/partial_init.rs` 2 项（15 正例 + 10 负例 + 3 正例）；`replace_drop` 2/2、`init_flow` 2/2、`enum_drop` 3/3、`field_moves` 3/3；定向 13.12s / 4.64s。precheck1 284.3s（63 行/893 passed/0 failed/1 ignored；clippy 1 处 type_complexity → 加 `InitFieldSet`/`InitFieldsSnap`/`InitBranchSnap` 别名）；**precheck（2026-12-20 12:15–12:20，263.9s；开跑 `09adf88`（402 证据；含修复 AI 396–402：`checks` 375、`cli` 53；`lsp`/`dap` 不在 precheck）+R9）**：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **63 行 / 895 passed / 0 failed / 1 ignored**（`checks` 375/1 ignored、`cli` 53、`test_cmd` 25、`init_flow` 2、`partial_init` 2、`field_moves` 3）。 - **门尝试 1 失败**（12:20–12:29，开跑 `09adf88`（402 证据；含 396–402）+R9）：`const_static_repair` 的 `if { print(...); return }` → `E-MIR-DEAD-NOT-LIVE`（`_67` 未 StorageLive 就 StorageDead）：`Return` 恢复 `live` 把分支内 format 临时也恢复为活跃 → 落空 return 块 StorageDead 未 live 临时。修：`branch_bases` 栈（if/循环入口 `locals.len()`；`Return` 只恢复 `< 栈顶` 的分支外局部）；**precheck 3 环境性失败**（12:33–12:37，开跑 `8d8daf9`（405）+R9）：`mut_str_target_unsizing` `lld-link: cannot open ...\lanc-29476\a.out`——修复 AI 406（`f15c2d4` 新增 `lanc-<pid>` 清扫 + 其验证清 `%TEMP%\lanc-*`）并发清掉临时目录；单跑 exit 0；非 R9 问题。**门尝试 2 失败**（12:43–12:52，开跑 `7ba0cad`（407 证据）+R9）：`dap_enum_payload_types` 在消费式 match 之后读 `wv.0[0]` → 垃圾（R9 arm 结束即 Drop `Vec` 载荷；旧测试靠 R1 留到函数末才通过）→ 断点移到第一个 match 之前；- **门尝试 3 通过**：2026-12-20 12:56:43–13:09:22，开跑 `e40ee0c`（409 验收行补回；含修复 AI 396–409）+R9：**exit 0 / 1603 passed / 0 failed / 6 ignored / 131 行 / 758.6s / QUALITY GATE PASSED / 门后孤儿 0**（`checks` 378/1 ignored、`cli` 56、`dap` 103、`lsp` 8、`test_cmd` 25、`partial_init` 2、`init_flow` 2、`const_static_repair` 5；1603 = 门快照基线 1601 + R9 2）。**P-51**：窗内 410（`d81735e` checks 378→379）、411（`70895eb` cli 56→57）、412（`7e0a9c9` checks 379→380）、413（`b613728` checks 380→381）、414（`5437f95` cli 57→58）→ P-51c 时点 `0e94809` 先 build 再跑 `--bin lanc` 63/63 + `--test checks` 381/1 ignored + `--test cli` 58/58 + `--test test_cmd` 25/25；**最终 1608 = 门 1603 + 410 checks 1 + 411 cli 1 + 412 checks 1 + 413 checks 1 + 414 cli 1**。**P-51b 插曲**：413 新测试 `target_add_file_tar_rejects_duplicate_entries` 曾失败（并发修复编辑期间构建混合/旧 bin 疑）→ 单跑过、P-51c 全过。**precheck 5（终）**：（2026-12-20 12:52–12:56，≈232s；开跑 `e40ee0c`（409 验收行补回；含 407/409）+R9）：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **64 行 / 905 passed / 0 failed / 1 ignored**（`checks` 378/1 ignored、`cli` 56、`test_cmd` 25、`init_flow` 2、`partial_init` 2、`field_moves` 3、`const_static_repair` 5）。
- **提交**：**`eaf0087`**（12 文件 +1187/−87）+ 状态提交；**门后孤儿 0**；CI：R8 `7b6a86e`/`c491cc5` ci success；R9 推送后 pending（R10 回填）。
- **边界**：循环携带初始化 `E-UNSUPPORTED`；数组/元组/枚举载荷/Box 字段级不跟踪；`match` arm 无赋值；raw 指针 GAP-04；部分 move 后 `&h` 由 move/borrow 检查报 `E-USE-AFTER-MOVE`；`*r` replace/swap、FnMut/FnOnce、下标移出/Box 字段部分移动/`for` 借用/线程等仍缺（D90：全部 1.0 必做）。

## P-65 初始化分析第二刀（新一批 R8/2026-12-20）：跨分支/循环 may-init 保守化 + 未初始化读取/方法接收者拒绝

- **旧漏洞（R7）**：`initialized` 线性更新——`if c { s = .. }` 之后 s 被当成已初始化：`let r = &mut s; *r = new` 旧 `--run` **116**（析构未初始化旧值）；`return string_len(s)` 旧 run 116；`h.k`/`x+1`/`useit(x)` 旧 run 248/249；`p.get()` 旧 run 1；`drop(s)`/`s=s`/`return s`/`let g=s`/`for x in v`/`if c`/`match e` 旧 check 0（garbage/崩溃）。**R7 的 R7 测试只覆盖显式 `&x`/`*p`，没覆盖分支后**。
- **may-init**：`if` 两分支从 before 开始，按**落空分支**（末块 `term.is_none()`）取交集；`return`/`break`/`continue` 分支不参与；无 else → before 约束；`else { ... }` 被 parser 包成 `If{cond:true,then,otherwise:None}`，必须**按块线性**降级（否则 `if c { s=a } else { s=b }` 被误判未初始化）；循环（`while`/`for`/`for-each` 切片+索引式/`loop`）体从 before 开始、**循环后 `reset_init(before)`**（可 0 次；`break` 路径赋值不计入）。`reset_init` 必须 `resize(self.locals.len(), false)`，分支合并结果长度 = `max(各分支 end 长度, locals.len())`——否则 `initialized` 与 `locals` 下标错位（开发中 `index out of bounds: len 4 index 7`）。
- **循环内首次初始化 owned 局部**（根局部在循环外声明、循环内首次赋值、`place_needs_drop`）：第 1 轮未初始化、后续轮有旧值可析构，静态无法同时不 drop 垃圾与不泄漏（运行时 drop 标志未做）→ `E-UNSUPPORTED`「不能在循环内首次初始化 owned 局部 `x`」。**已初始化后**循环内重赋值仍每轮 drop 旧值；循环体内 `let` 新局部/`Copy` 不受限；循环后读要求循环前已初始化（保守）。
- **读取守卫**：`lower_operand`（try_place 读）；`lower_expr` Local（`let g = s`/闭包捕获）；Field 读（`h.k`/`.len`）；Index 读（`v[i]`/`a[i]` base）；切片基址 `lower_slice_rvalue`；match 被匹配值；for-each 被遍历 Vec；`drop` 的 `is_initialized`（参数先经 lower_operand 报读取）；**方法接收者** `try_place(recv)`（Dyn + Static Ref/RefMut）→「不能调用未初始化的局部 `p` 的方法」。
- **别把 `lower_place` 全局加读检查**：它是赋值目标/借用目标/索引地点的通用降级；`vec_push(v, ..)` 等 builtin 的 `lower_place(&args[0])` 之前 args 已由 `lowered`（`lower_operand`）守卫。读取检查放 **read 路径**（operand/Local/Field/Index/Slice/scratch），写目标只查 R7 的 init（drop 旧值）/循环首初始化规则。
- **边界**：字段级部分初始化跟踪未做（`let mut h: H; h.s = a;` 仅写允许；读 `h.s`/`&h.s` 保守 `E-UNINIT-USE`；作用域末不自动 drop → 保守泄漏）；`match` arm 无赋值语句；raw 指针 `*p`（unsafe）仍 GAP-04；`for` 变量借用/`*r` replace/swap/按 arm Drop/下标移出/Box 字段部分移动/FnMut·FnOnce 仍缺（D90：全部 1.0 必做）。
- **测试**：`crates/lanc/tests/init_flow.rs` 2 项（`branch_and_loop_init_flow_is_conservative` 10 负 + 8 正；`uninit_reads_and_method_receivers_are_rejected` 15 负 + 2 正）；R8 无新诊断码（仍 102）；precheck 197.4s（62 行 / 881 passed / 0 failed / 1 ignored；`checks` 372/1 ignored、`cli` 44、`test_cmd` 25、`init_flow` 2、`field_moves` 3；musl 0/clippy 0/fmt 0）。**官方门通过**：2026-12-20 11:39:56–11:49:18，开跑 `d98ecce`（391 证据；含修复 AI 387–391）+R8：**exit 0 / 1585 passed / 0 failed / 6 ignored / 130 行 / 561.6s / QUALITY GATE PASSED / 门后孤儿 0**（1585 = 门快照基线 1583 + R8 2；`checks` 372/1 ignored、`cli` 45、`dap` 103、`lsp` 8、`test_cmd` 25、`init_flow` 2、`field_moves` 3）。**P-51**：窗内 392（`268f833` cli 45→46）、393（`c1758f6` cli 46→47）、394（`0362c45` cli 47→48）→ 最终 HEAD `89d5505` 先 build 再跑 `--bin lanc` 63/63 + `--test cli` 48/48 + `--test test_cmd` 25/25；**最终 1589 = 门 1585 + 392 cli 1 + 393 cli 1 + 394 cli 1 + 395 cli 1**（P-51 追加：395 `125ec66` `run --freestanding` 构建前拒绝；`cli` 48→49；最终 HEAD `c491cc5` 先 build 再跑 bin 63/63 + cli 49/49 + test_cmd 25/25）。**提交**：**`bd72ae6`**（9 文件 +941/−11）+ `c491cc5`（状态）+ 追加提交；**门后孤儿 0**；CI：R7 `0cbbe15` ci success；R8 推送后 pending（R9 回填）。
- **回归**：R8 改动后既有测试全过（precheck1 879 passed：`checks` 372/1、`cli` 44、`test_cmd` 25、`field_moves` 3；含 R8 `if/else` 块线性化与循环后恢复——`else { }` 被改为无 switch 的块降级；`if true { }` 用户写法仍走 switch+交集保守路径）。

## P-64 赋值/替换旧值析构（新一批 R7/2026-12-20）：RHS 先落临时 → drop 旧值 → 存新值；`*b = new` 非 Copy 写回放开；`let mut x: T` 首次不 drop；`move_check` 整根 move 后可重新初始化；新码 `E-UNINIT-USE`=102 拒绝未初始化借用/解引用

- **旧代码实测（不要声称旧 FAILED）**：`s = new`/`h = H(..)`/`h.s = new`/`*r = new` 旧 `--check` 0、`--run` 0，旧 MIR 无旧值 drop（`_1 = string_from(..); _1 = string_from(..)` / `_1.s = string_from(..)` / `_3.* = string_from(..)`）→ **旧堆泄漏**（不是崩溃）；`*b = new`（Box 非 Copy）旧 `E-ASSIGN-IMMUTABLE`「写回暂不支持」；`let mut s: String; let r = &mut s; *r = new` 旧 check 0/run 0；未初始化读旧 run 1；`let mut b: Box<String>; *b = new` 旧 check 0、**run 5**（写穿未初始化 Box 指针）；`let b: Box<i64>; return *b` / `let r: &i64; return *r` 旧 check 0。
- **核心做法（`l-mir/src/lower.rs` `HirStmt::Assign`）**：owned 目标（`place_needs_drop` 且非自赋值）→ ① RHS 先 `lower_expr` 落临时 `new_live_temp`（RHS 可借用旧值 `*r = string_from(&*r)` 或移走旧值 `s = idstr(s)`/`h = H(h.s, 2)`——别先 drop，否则 UAF/双析构）；② `drop_old_for_assign(target)`；③ 临时 `mark_place_moved` → `Assign { target, Use(tmp) }` → `unmark_place` + 重新初始化；④ 作用域末只 drop 新值。`x = x`/`h.s = h.s` 同地点自赋值保持 no-op（**不能** drop 旧再自赋 → 双析构）。
- **`drop_old_for_assign` 分支**：整根 → 复用 `emit_remaining_drops`（整根 moved → 跳过；部分 move → 只 drop 剩余 owned 字段，`h = H(h.s, 2)` 不双析构 h.s；`let mut x: T` 未初始化 → 跳过）；字段/下标/解引用 → `place_path_moved`（目标/祖先 moved 则跳过）后 `Drop { place: target }`（`*r`/`*b` 经 `place_addr` 加载地址调 glue；`r.s = new` 是 `_0.*.s`）。**别对整根 moved+部分 move 的混合用 `Drop { root }`**（move_check 会报部分 move 后整体 drop；glue 也会双析构已移走字段）——emit_remaining_drops 已处理。
- **初始化跟踪 `initialized: Vec<bool>`**：`new_local` 默认 **true**（参数/捕获/for·match 绑定/临时/构造器赋值）；**只有 `Let` 无初值置 false**（`let mut x: T`）；整体赋值后置 true；字段赋值**不**把未初始化根置 true（部分初始化保守）。`emit_remaining_drops` 对未初始化局部直接 return（避免 garbage drop；已初始化字段保守泄漏）。**别把默认设 false**——for/match 绑定/临时会被误判未初始化（`&for_var`/`&match_bind` 假阳性）。
- **`move_check.rs`**：`reinit = !ancestor_moved && overlap`（去掉 `!tpath.is_empty()`）→ 整根 move/drop 后重新初始化合法（`drop(s); s = new`、`let g = s; s = new`、`s = idstr(s)`）；祖先 moved 时写字段（`let g = h; h.s = new`）仍 `E-USE-AFTER-MOVE`。R7 之前整根重赋值会被 `check_place` 报 E-USE-AFTER-MOVE（`s = f(s)` 旧报 E-USE-AFTER-MOVE；R7 后合法）。
- **`*b = new`（Box 非 Copy）**：`l-hir/src/check.rs` 去掉 `needs_drop` 拒绝（仍须 `let mut b`；`*b` 值读非 Copy 仍 `E-UNSUPPORTED`，用 `&*b`/`box_take`）；lowering 先 `Drop { place: *b }` 析构旧元素、再存新值（**复用盒分配，不 free 盒**）；`box_take` 后 b 已 moved → 不再 drop b。`box_heap` 的 `box_write_owned` 负例已更新为「不可变 Box 写回」负例。
- **`E-UNINIT-USE`（102）**：`l-frontend/src/diag.rs` 新码（`E-*` 99 + `W-*` 3 = 102）；`docs/l2/diagnostics.md` 加行；18 §3.0 重生成（E-UNINIT-USE 第 94 行）+ 18 计数 102。触发（lowering）：`&x`/`&mut x` 根局部未初始化 →「不能借用未初始化的局部 `x`」；`*p`（值读/写目标/`&*b`/`&mut *b`）根局部未初始化 →「不能解引用未初始化的局部 `x`」；`*((p as usize) as *mut T)` 等临时/已初始化指针不受限。**`&mut` 未初始化本地若放行，`*r = new` 会析构未初始化旧值**——所以守卫与 replace 必须一起。
- **边界（别夸大）**：`Vec<String>` 下标写 `v[i] = owned` 仍 `E-UNSUPPORTED`（`vec_set` 已析构旧元素；`vec_clear/vec_free/vec_pop/vec_remove/vec_swap_remove/vec_retain` owned 语义已有）；部分初始化聚合 `let mut h: H; h.s = ..` 不自动 drop 剩余（保守泄漏）且 `&h.s` 保守 `E-UNINIT-USE`；未初始化读取（`string_len(s)` 直接读）/方法接收者自动借用/`for` 变量借用（`&i` 旧保守 E-BORROW-CONFLICT，未改）/raw 指针 `*p` 未初始化仍 GAP-04 边界；`*r` replace/swap 原语、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、FnMut/FnOnce、线程/锁/SMP/litmus、OQ-U-07/08/09 仍缺（D90：全部 1.0 必做）。
- **测试**：新文件 `crates/lanc/tests/replace_drop.rs` **2 项**：① `reassign_and_replace_drops_old_value`（13 组正向 `--run` 0 + MIR/IR：局部两次重赋值 drop×3、struct 2、字段 `drop(_1.s)` 先于 store、`&mut` 字段 `drop(_0.*.s)`、`*r = new` + RHS 自借用、`*b = new`+`box_take`、`Box<H>` 写、`let mut s: T` 首次不 drop、循环重赋值、部分 move 重赋值、自赋值 no-op、`s = idstr(s)`、`Vec<String>` vec_set/vec_clear helper）；② `uninit_use_rejected_and_borrow_after_init_allowed`（9 负例 = E-UNINIT-USE ×8 + E-ASSIGN-IMMUTABLE ×1；3 正例）。定向 **2/2**（5.69s）；`l-frontend`/`l-borrow`/`l-mir` 单测全过；`box_heap` 按 R7 更新。
- **precheck**：2026-12-20 10:58–11:02，**207.2s**；树 `72bc00f`（含修复 AI 379–381：`checks` 372、`test_cmd` 25；380 lsp 7；382 收口在 precheck 后、门前）+ R7：musl 0、crates 0、`--bin lanc` 63、lanc 0、clippy 0、fmt 0 → **60 行 / 868 passed / 0 failed / 1 ignored**（`checks` 372/1 ignored、`cli` 36、`test_cmd` 25、`replace_drop` 2）。**门尝试 1 失败**（11:02–11:10，开跑 `e484e23`（382 收口）+R7）：`field_moves::independent_field_moves_reinit_and_copy_field_calls_run` 的 MIR 断言写死局部编号 `drop(_15.x)`/`drop(_19)`；R7 `q.s = new` 经临时局部使 r/m 编号后移 → 更新为 `_16.x`/`_20` + `!drop(_16)` 后 `field_moves` 3/3；其余套件门内已过；`06d0536`（修复 AI 383 待修清单瘦身，docs only）门期间落盘。**门尝试 2 通过**：2026-12-20 11:11:16–11:20:25，开跑 `582dd30`（383 证据；含修复 AI 379–381）+R7：**exit 0 / 1572 passed / 0 failed / 6 ignored / 129 行 / 549.2s / QUALITY GATE PASSED / 门后孤儿 0**（checks 372/1 ignored、cli 36、dap 102、lsp 7、fmt 7、test_cmd 25；1572 = 门快照基线 1570 + R7 2）。**P-51**：窗内 384（`d9bcd27` cli 36→38）、385（`ecadc15` cli 38→40）、386（`97f0853` cli 40→41）含产品代码 → 最终 HEAD `97f0853` 先 `cargo build -p lanc` 再跑 `--bin lanc` 63/63 + `--test cli` 41/41 + `--test test_cmd` 25/25；**最终 1577 = 门 1572 + 384 cli 2 + 385 cli 2 + 386 cli 1**。**提交**：**`f7d416c`**（16 文件 +860/−41）+ 状态提交；**门后孤儿 0**；CI：R6 `618f8ce`/`68b5866` ci success；R7 推送后 pending（R8 回填）。

## P-63 引用装进聚合/容器后的借用跟踪（新一批 R6/2026-12-20）：R5 胖指针 → 所有引用；`drop(x)` **不计 use**；提前返回路径 pending 持有者释放；`ty_contains_ref` 递归补齐 → 返回含引用聚合 `E-BORROW-ESCAPE`

- **旧代码实测（8 组探针全部 `--check` 0）**：t1 `struct R{r:&String}` + `drop(s)` + `*w.r`（run 0 悬垂读）；**t2 `&str` 字段 + `drop(s)` + `str_eq`（run 1 静默错值）**；t3 `Option<&String>`；t4 `Vec<&String>`；**t5 `fn mk() R { let s=..; return R(&s) }` 返回含引用 struct（悬垂逃逸）**；**t6 `&mut` 字段 + `s = new`（run 1 静默错值）**；t7 结构体拷贝后 drop；t8 `enum E{A(&String)}` 后 drop。根因：data/指针是聚合字段里的裸指针副本，借用事实持有者只是临时引用（语句末释放）；`ty_contains_ref` 只查 Ref/Slice/Array/Tuple/Volatile/Mmio/Shared（漏 Struct/Enum/Vec/Box/Closure env/HashMap）。
- **borrow/check.rs**：`ty_contains_fat_dyn` → `ty_contains_ref(types, ty, depth)`（Ref/Slice → true；Array/Vec/Box 元素；Tuple 任一项；Struct 任一字段；Enum 任一变体字段；Closure env；HashMap key/value；深度 32）。`is_fat_dyn` 保留（只用于 `Use` 规则）。pass_edges 规则：① `Aggregate` 目标含引用 → 每个「操作数类型也含引用」的局部 → 目标局部（`R(&s)`/`H2(&s as &str,..)`/`E::A(&s)`/`Option::Some(&s)`/`[&s,..]`/`(&s,..)`/`Holder(&c as &dyn Op)` 都走这条，R5 的胖指针特例可删）；② `VecPush/Set/Insert`：value 含引用 且 **`vec` 操作数**类型含引用 → value → vec 根；③ `BoxNew` → 目标；④ `Use(p)`：源/目标都含引用且（**源或目标有投影**（`let x = w.r`）/目标非直接 `Ref`（`let w2 = w`）/胖指针）→ p → 目标根；**普通瘦引用局部拷贝 `let q = r`（无投影、两侧直接 Ref、非胖）保持旧语义不走**；⑤ `EnumPayload`（`E::A(r)`/`Option::Some(r)`）→ 枚举根 → 绑定局部。事实 holder = 创建点后沿 pass_edges 可达的全部下游局部（`let w: R = R(&s); let w2: R = w; let x: &String = w.r` → `_tmp`/`w`/`w2`/`x`）。
- **NLL 坑 1：`Statement::Drop` 不计 use！** `stmt_use_def` 原把 `Drop{place}` 的 local 计为 uses；但 Man drop glue 只释放自有堆/字段，**不读引用**。若计 use：`let mut w: Vec<&str> = vec_new(); let s = string_from(..); vec_push(w, &s); return 0` 中 w 持有 `&s`、w 先声明 → w 的 drop 在 s 之后 → 借用活到 drop(w) → 误报「无法析构 s」；`let w: Vec<&str> = ...; let s; vec_push; w[0].len` 同理。改为 Drop 不计 use（持有者借用活到最后一次**真实使用**）；显式 `drop(s)`/写/move 冲突仍由 `check_drop` 探针与 NLL 判。**既有 3 个 `Vec` 下标/`vec_set` 测试（`vec_element_args_coerce_string_refs`/`vec_index_read_write_copy_elements_runs`/`vec_index_through_refs_and_rules`）由此恢复——不要改测试或加特判。**
- **NLL 坑 2：pending 持有者要按可达定义释放！** pass_edges 预登记的下游持有者（w2/x）事实在创建点就入 state，其定义语句前是 pending（`!defined` → 不按活跃性释放）。若路径**永远不会定义**它（`if .. { return 1 }` 提前返回），pending 一路留到 `return` 路径的 `drop(s)` → 误报「无法析构 s」（q1p/q1s 之类；`if` 在 w2/x 定义之前才触发）。修：`may_def_after[bi]`（本块或可达后继定义过的局部，后向不动点）→ 块入口/语句后/终结符后 retain 加 `defined.contains(h) || may_def_after[bi].contains(h)`；不在 `may_def_after` 的 pending 持有者释放。**`defined_in` 是 may-defined（并集）**，别改成 must-defined（会让跨路径传递链失效）。
- **l-hir/check.rs**：`ty_contains_ref` 递归补 `Vec/Box/Struct/Enum/Closure{env}/HashMap`（深度 32）→ `fn mk() R { let s=..; return R(&s) }`、`fn wrap(s:&String) R { return R(s) }`、`E::A(&s)`、`Option::Some(&s)`、`Vec<&String>` 全部 `E-BORROW-ESCAPE`（保守；含参数派生，同返回 `&T` 规则）；文案改「函数不能返回引用（含结构体/枚举/容器/闭包里的引用）：v1 没有生命周期……」。
- **边界**：普通瘦引用局部拷贝 `let q = r` 仍放行（`let r=&s; let q=r; drop(s); *q` 0/0）；未使用的 `let r=&s; drop(s)` 放行（NLL 借用立即结束）；`&mut` 事实仍只挂最后非 tmp 持有者；`for x in &v`/`for x in v` 借用跟踪未做；`Vec<&str>` 中 holder 先于源声明、源在 holder 最后真实使用后 drop 允许（drop(w) 不读引用）；显式 `drop(s)` 且 holder 之后仍用 → E-BORROW-CONFLICT。
- **测试**：新文件 `crates/lanc/tests/ref_container_borrow.rs` **2 项**：`refs_in_aggregates_keep_source_borrowed`（17 负例：E-BORROW-CONFLICT 无法析构/移动/写入 `s` + E-BORROW-ESCAPE 返回 struct 局部/参数·enum·Option·Vec）；`refs_used_before_source_drop_are_allowed`（正向 `--run` 0：struct/拷贝/字段取出/`&str`/Option/enum/Vec/闭包先使用后 drop；`&mut` 字段在 `if` 块内、块末结束借用后重赋值）。定向 **2/2**（2.05s）；回归 `checks` 365 passed/1 ignored（159.60s）+ `dyn_storage`/`foreach_ownership`/`closure_owned_capture`/`move_out_of_ref` 全过（376/0/1）。**旧代码这些是放行（`--check` 0），不是旧 FAILED 测试。** 计数：基线 **1557**（R5 最终 1554 + 修复 AI 367 `dap` 1 + 369 `cli` 1 + 370 `checks` 1）→ 预期 **1559**（+2；cargo workspace 1557 + 2 显式 ignored）；诊断码 101（无新码）；**R6 起 precheck 加 `cargo check -p lanc --target x86_64-unknown-linux-musl`**；R6 实测 precheck **241.8s**：59 行 / 857 passed / 0 failed / 1 ignored（`cli` 34、`checks` 366/1 ignored、`ref_container_borrow` 2）；clippy 0、fmt 0、musl 0。**P-51 坑**：定向复跑前先 `cargo build -p lanc`——R6 P-51 首轮 `lanc_help_documents_single_file_flags` 假失败：门构建的 `target\debug\lanc.exe` 早于 375 落盘，`cargo test --bin` 没刷新独立 bin；build 后 36/36 通过。最终 1566（门 1559 + 窗内 372–377 修复：checks 4 + cli 2 + lsp 1）；`17ed65a`→`a62abef` 的 377 新测试在最终 HEAD 单跑通过。提交 **`27ffe06`**（9 文件 +624/−66）+ 状态提交；CI：R6 推送后 pending（R7 回填）；R5 `5347fba` ci success。
- **修复 AI 360+ 产品改动注意**：370 `target add --file`/371 `target remove` triple 路径穿越修复（`targets.rs`）+ 371 回归（checks 366→367）已含在 R6 基线；359 的 musl 事故见 P-62；门开跑前先跑 musl check。**D90（`e878a7d`，2026-12-20）：1.0/Gate-L 全部功能必须实现、不后置/不省略（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01；完成度约 60–65%）**；R6「仍缺」均为 1.0 必做项。

## P-62 闭包捕获 owned（新一批 R5/2026-12-20）：Copy=快照 / owned=move 进 env + 体 `&T`；env 析构走 Closure drop glue；非 Copy 闭包地点调用**借用** code/env（Fn 可重复）；非地点临时名不能叫 `tmp`；`return` 必须显式；`E-CAP-COPY` 文案更新

- **两类捕获（别混）**：Copy 项 → 创建时快照拷贝（旧语义；`n=100` 后闭包看旧值）；owned 可移动项（String/Vec/Box/HashMap/由 Copy 或可移动值组成的 Array/Tuple/Struct/Enum；`CriticalSection` 名除外）→ **move 进 env**：源变量移走（`drop(s)` → `E-DOUBLE-DROP`；再用 → `E-USE-AFTER-MOVE`）。env 字段类型始终 `T`；闭包体捕获局部类型：Copy=`T`、owned=**`&T`**（只读 Fn：`string_len(*s)`/`vec_len(*v)`/`h.k` 可；`let t = *s` → R4 `E-MOVE-OUT-OF-REF`；`return s` → `E-TYPE-MISMATCH`（`&String`）；`string_push_str(*s)` → 需可变地点 `E-TYPE-MISMATCH`）。
- **check.rs**：`capture_move_ok(types, ty, depth)`（自由函数，String/Vec/Box/HashMap=true；Array/Tuple/Struct(≠CS)/Enum=每字段 Copy 或递归；其余 false）；闭包捕获改 `env_tys`（env 字段）+ `cap_tys`（体局部）；`pending_closures` 传 **cap_tys**（体见 `&T`）；`E-CAP-COPY` 文案改「必须可复制，或可移动的 owned 值（`Cap<T>`/`Shared`/`CriticalSection` 等独占句柄不能捕获）」；`Shared`/`CriticalSection`/非 Copy 闭包捕获仍 `E-CAP-COPY`（conformance/探针 Cap 负例不变）。
- **l-types**：`needs_drop(Closure{env}) = env.needs_drop`（从“不析构”列表移除）；`is_copy(Closure)=env.is_copy`（已如此 → owned env 自动非 Copy）；`is_send/is_sync` 仍 false（保守，未放开）。
- **lower.rs prologue**：owned 捕获 `cap_mir = Ref { place: env.cap_i, mutable:false, ty: cap.ty }`（env 字段类型 `field_ty != cap.ty` 且 `cap.ty == &field_ty` 时；Copy 仍 `Use(env.cap)`）；`new_local(cap.ty, "cap")` 类型是 `&T`；`Projection::Field { ty: field_ty }` 要用 env 字段类型（不是 cap.ty！否则 place_ty 错）。`src` 是 `env.*.cap_i`（env 是参数指针 → Deref 再 Field）。
- **lower.rs 调用**：非 Copy 闭包（`!is_copy(callee_ty)`）且 `try_place(callee)` 得到地点且 `place_ty == callee_ty` → 直接 `code_place = base.code`、`env_place = base.env`、`env_ref = Ref(env_place)`、`Call Closure{code: Copy(code_place)}`；**不移动闭包**（可重复调用；作用域末 Drop env；`let g = f` 后 `f()` → E-USE-AFTER-MOVE；`drop(f); f()` → E-USE-AFTER-MOVE）。非地点临时：`let l = self.new_local(callee_ty, "closure_tmp", false); self.mark_live(l);`——**不能叫 `tmp`**（`should_auto_drop` 排除 `tmp`/`<...`/`_ret` → 会泄漏 env）；Copy 闭包保持旧 `new_live_temp`（既有 MIR 断言）。
- **l-codegen-llvm**：`collect_drop_types` 加 `TyData::Closure{env} => stack.push(*env)`；`emit_drop_helpers` 加 Closure 臂：`env.needs_drop` 时 `gep %p, field_offset(closure,1)` 调 `@__man_drop_<env>`，**只析构 env**（code 是函数指针）；env tuple 逆序 → String/Vec/Box 递归；实测 IR `__man_drop_10`(closure)→`__man_drop_9`(env)→`__man_drop_2`(String)→`free`，一处 free。
- **语法/测试坑**：闭包体必须是块且**显式 `return`**（`|| -> usize { string_len(*s) }` → `E-MISSING-RETURN`；写成 `{ return string_len(*s) }`）；Man 无分号；`&dyn Fn() -> usize` 类型、`&f as &dyn Fn() -> usize` 转换；`&f as` 要求 env 对齐 ≤ 指针宽（String/Vec env align 8 ✓）。嵌套：内层闭包捕获外层 `&T` 捕获（引用 Copy）→ 拷引用；外层调用期间有效（`outer()` 重复调用实测 0）。
- **第二半（`&dyn Fn`/`&dyn Trait` 胖指针 data 借用跟踪，`l-borrow/src/check.rs` pass_edges）**：此前 `let d = &x as &dyn Trait; drop(x); d.m()`、`let f = ...; let d = &f as &dyn Fn; let g = f; d()` 放行（`d` 的 data 是临时引用 `_tmp = ref x` 的裸指针副本；事实持有者只 `_tmp` → 语句末释放 → 悬垂 data；owned env 闭包 = 堆 UAF）。R5 加：`operand_place`/`place_ty_of`/`is_fat_dyn`/`ty_contains_fat_dyn`（递归 struct/enum/数组/元组/Vec/Box）；传播边：① `Aggregate` 目标含胖指针（创建 `&x as &dyn` / `Holder{..}` / `Option::Some(d)` / `E::A(d)` / 元组 / 数组）→ 各操作数局部 → 目标局部；② `VecPush`/`VecSet`/`VecInsert`：容器是 **`vec` 操作数**（赋值目标是返回的 usize/()！别用 `place` 类型判→会漏）→ 边 value → `vec` 根；③ `BoxNew` → 目标局部；④ `Use(p)`：源/目标类型都含胖指针（`let d2 = d`、`h.op = d`）→ 边 p → 目标根（普通瘦引用 `let q = r` 不走，保持旧语义）；⑤ `EnumPayload`：`match E::A(op) => ...` → 边枚举根 → 绑定局部（`op.run` 时事实仍活）。事实持有者 = 传播链下游全部局部（NLL：活到各自最后一次使用）；`drop(x)`（`check_drop` Mut 探针）/`let g = x`（`Rvalue::Use` owned → Mut）/调用实参/聚合/`box_new` 等移动点与活跃 `&x` 事实冲突 → `E-BORROW-CONFLICT`「无法析构/移动 `x`：它正被 `&x` 借用」。**允许**：胖指针最后一次使用之后 drop/move 来源（NLL）、临时参数 `measure(&c as &dyn Op)`、Holder/Vec 先使用后 drop。**边界**：瘦引用（`&T`/`&str`）存聚合后的 drop 跟踪未做；`&mut dyn` Mut 事实只挂最后非 tmp 持有者（未单测）；胖指针经**返回 struct** 逃逸未覆盖；`Vec<&dyn Fn>` 元素 `v[0]()` 不可直接调用（R13 只支持 `&dyn Trait` 方法）；闭包 `&dyn Fn` 仍要求 env 对齐 ≤ 指针宽。
- **别夸大**：FnMut/FnOnce 未做（体只读）；闭包非 Send/Sync；Box 字段部分移动/按 arm Drop/下标移出/`*r` replace 仍缺；闭包类型不可命名（不能作返回/字段）；`&dyn Fn` 借用逃逸仍保守；瘦引用存聚合后 drop 跟踪未做；`arr[i]` 泄漏边界不变；旧代码对 owned 捕获报 `E-CAP-COPY`（**新功能，不是旧 bug**；不声称旧 FAILED）；旧代码 dyn 悬垂 `--check` 0（R5 后 E-BORROW-CONFLICT）。
- **坑（R5 门尝试 1 失败：修复 AI 359 破坏 Linux musl check；非主线改动）**：门开跑 HEAD `d211c84`（362），`cargo check (linux musl target)` FAILED：`dap.rs` 4 处 `PathBuf` 未找到——修复 AI 359（`ba8314e`）新增的 DWARF 主源辅助函数（`load_compiled_source`/`parse_compiled_source`）漏 `#[cfg(windows)]`（`use std::path::PathBuf` 是 `#[cfg(windows)]`），导致 Linux 构建失败、`release` 作业 failure（`50567788129`/`50568026741`）；修复 AI 于 364 P0（`6ad8b2c`）补 `#[cfg(windows)]` 后 musl exit 0。主线中止该门（kill 后台作业并确认无残留 cargo/qemu）后重跑。**R6 起 precheck 加 `cargo check -p lanc --target x86_64-unknown-linux-musl`（<5s）**，并注意修复 AI 改 Linux 相关产品代码时门可能被其 WIP/回归撞坏（如实记账，不把失败算到 R5 改动头上；也不越权改对方文件——本次对方自行修复）。
- **测试**：新文件 `crates/lanc/tests/closure_owned_capture.rs` **3 项**：① 正向 6 组（String 两次调用/struct `h.k`/Vec `vec_len(*v)`/`&dyn Fn`/嵌套/循环重复调用；IR `@__man_drop_`+`free`；MIR `.env`+`= ref `+`call closure(`+`drop(`）；② 规则 9 负例 + Copy 快照/`*r` 正向；③ `dyn_fat_pointer_keeps_source_borrowed`：7 负例（`&dyn Fn` drop/move、`&dyn Trait` drop/move、Holder/E::A/Vec）→ E-BORROW-CONFLICT + 文案 `无法析构/移动 \`x\`：它正被 \`&x\` 借用`，正向 NLL/临时/Holder/Vec 先使用后 drop `--run` 0。测试 doc `//!` 列表续行要空行（clippy）。计数：基线 1545（R4 最终 1542 + 修复 AI 358 cli 1 + 359 dap 1 + 360 cli 1）→ 预期 1548（+3；cargo workspace 1545 + 2 显式 ignored）；诊断码仍 101；**precheck 自 R5 起加 `-p l-frontend`**（R5 实测 58 summaries / 850 passed / 0 failed / 1 ignored；clippy 0；fmt 0）。

## P-61 禁止从引用/解引用后移出 owned 值（新一批 R4/2026-12-20，`E-MOVE-OUT-OF-REF`）：`Deref` 投影后 owned move 全拦；拒绝时**不标移走**；别误伤引用只读/owned 局部字段 move；下标移出仍只泄漏；新码 101 要同步 18（§3.0 重生成 + 口径）与"E-MOVE-* 不存在"表述

- **问题本质（旧代码实测）**：`let t: String = *r`、`let t: String = h.s`（`h: &H`/`&mut H`）、`match *e` 绑定 owned、`return h.s`、`consume(h.s)`、`W(r.s)`、`vec_push(v, r.s)`、`string_free(r.s)`、`vec_free(r.v)` 旧代码 `--check` 0；host 探针：`m4_uaf`（steal 后 `drop(t)` + 同尺寸重分配 + `string_eq_str`）**`--run` exit 116**、`m15b`（`unsafe { string_free(r.s) }`）**116**、`m17`（`vec_push(v, r.s)`）**116**；`m1` 单次双 free 在 Windows 堆上可能 `--run` 0（**别用 run=0 当安全证据**；看 MIR/IR：`main` 里 `drop(h)`→`__man_drop_0`→`free(h.s)`，返回值 `t` 也 `__man_drop_1`→`free`）。
- **判定**：`derefs_place(p) = p.projections 含 Projection::Deref`（`*r`、`h.s` 经 `&`/`&mut` 自动解引用、`*p` 裸指针、`Box` 解引用都带 Deref；`Box` 非 Copy 搬出 HIR 已 `E-UNSUPPORTED`）。**只拦 owned（`needs_drop`）且非 Copy 的 move**；Copy 经引用读（`*rx`、`r.k`、`b.k`）照常。
- **必须逐个 move 点加守卫（漏一个就是一条双 free 路径）**：`Assign { value: Use(p) }`（let/赋值/return 临时）、用户调用实参（`Fn`/`Indirect`/`Closure`；dyn 第 0 参除外）、`Aggregate` 字段、`BoxNew`、`BoxTake`、`VecPush`/`VecSet`/`VecInsert` 的 value、`EnumPayload`（owned 且 place 有 Deref）、`StringFree`/`VecFree`、`CapRevoke`。R4 落 10 处；`move_out_of_ref` 文案含根名（`local_name` 对 temp 是 `#N`）。
- **拒绝时不要 `mark_place_moved`**：否则后续会连锁误报 `E-USE-AFTER-MOVE`/`E-DOUBLE-DROP`（同一违规两三个码）；不标 → 每条违规 move 各报一次 `E-MOVE-OUT-OF-REF`（`let t = h.s; let u = h.s` 报 2 次，可接受）。
- **别误伤（R4 实测允许）**：① 引用只读：`r.k`、`*rx`、`b.k`、`match *re { E::Text(_) => 1, E::Num(k) => k }`（不绑定 owned 字段）；② owned 只读内置：`string_len(r.s)`/`string_len(*p)`——MIR 直接 `string_len(copy _4.*.s)` 无临时、无 drop，**安全**；③ **owned 局部**字段 move：`let t: String = h.s`（`h: H`）、`consume(h.s)`——`--run` 0、IR 仅一处 free；保守整根 move（`h` 不再自动 Drop；剩余 Copy 字段可读；其余 owned 字段若存在会泄漏）；④ `box_take(b)`（`b: Box<T>` 局部）；⑤ `&r.s` 借用、`&mut H` 改 Copy 字段等非搬出操作。
- **别夸大**：`arr[0]`/下标移出 owned **仍允许**（`place_key` 对 Index 退化根 → 整根 move；`arr` 不 drop → 未移走元素泄漏；不 double free；`--run` 0）；`Box` 非 Copy `*b`/`b.s` 仍 `E-UNSUPPORTED`；闭包捕获 owned 仍 `E-CAP-COPY`（R5 候选）；owned 局部部分 move 的剩余 owned 字段泄漏仍存；`&mut T` 替换/`swap`/`replace` 未做；线程/锁/SMP 仍缺。
- **新码 101（`E-MOVE-OUT-OF-REF`）同步清单**：`l-frontend/src/diag.rs` 常量 + `codes::ALL`（`DOUBLE_DROP` 后）；`scripts/gen-diag-list.ps1` 重生成 18 §3.0（**脚本写入的 section 用 `AppendLine`→CRLF；提交前把 18 整文件 CRLF→LF 再 `git add`**，否则 git 警告/混合换行）；18 顶部「100 条 / 97 + 3」「§3 源码 100 条」「§4 口径 100/97」→ 101/98；08 §E-MOVE-* 行、10 §E-MOVE-* 行、09 D68-R6、18 §"E-MOVE-* 家族不存在"/"文档提到但不存在的码" 改为「只存在 `E-MOVE-OUT-OF-REF`（新批 R4）；其余 E-MOVE-* 计划码不存在；move 违规用 E-USE-AFTER-MOVE/E-DOUBLE-DROP/E-MOVE-OUT-OF-REF」；HANDOFF/交接/manifest/台账/22/17/三环/21 §294 的当前诊断码 100→101（历史 21 条目不动）。
- **测试**：新文件 `crates/lanc/tests/move_out_of_ref.rs` 2 项：16 负例（`*r` &/&mut、`h.s` &/&mut、call arg、return、aggregate、vec_push/set/insert、match *e owned、string_free/vec_free、box_take、box_new、裸指针 `*p`——裸指针要先 `&a as *const String` 转，`&a` 直接赋 `*const` 是 E-TYPE-MISMATCH）+ 正向（引用只读 5 组 + owned 局部 move + `box_take`，`--run` 0；MIR 证据 `string_len(copy `、`drop(`）。旧探针 `m4/m15b/m17` 旧 run=116 → 新 `--check` 1。
- **计数**：基线 1538（R3 最终 1533 + 修复 AI 351/352/353 `cli` 3 + 354 `dap` 1 + 355 `lsp` 1）→ 预期 1540（+2；cargo workspace 1538 + 2 显式 ignored）；precheck 实际 49 行 / 778 passed / 0 failed / 1 ignored（`cli` 27 + `move_out_of_ref` 2；208.3s）；诊断码 101。
- **坑（新码必须同步 `docs/l2/diagnostics.md`；precheck 必须含 `-p l-frontend`）**：`crates/l-frontend/tests/contract.rs` 强制 `codes::ALL` ↔ `docs/l1|l2|l6/diagnostics.md` 表格**双向一致**；R4 首次门（09:24:29，19.6s）就因 `E-MOVE-OUT-OF-REF` 只写了 18 章、没写 `docs/l2/diagnostics.md` 而 `every_implemented_code_is_documented` 失败（precheck 只跑 `l-types/l-hir/l-mir/l-borrow/l-codegen-llvm/lanc`，**没跑 `-p l-frontend`** → 漏检）。修：`docs/l2/diagnostics.md` 加行 + `cargo test -p l-frontend`（31 passed）→ 门重跑。**R5 起 precheck 清单加 `-p l-frontend`**；新增/删除诊断码时：diag.rs + `docs/l2/diagnostics.md`（或 l1/l6 对应阶段表）+ `scripts/gen-diag-list.ps1` 重生成 18。
- **坑（test 模块 doc 的 clippy）**：`cargo clippy --all-targets -D warnings` 会查测试文件 `//!` 文档列表；列表项之后的续行段落前要有 `//!` 空行，否则 `clippy::doc_lazy_continuation`「doc list item without indentation」（R4 首轮 clippy 101 → 加空行后 0）。
- **坑（PowerShell 探测）**：`$errs` 被管道变成数组时 `.Trim()` 报错（`[System.Object[]]` 不含 Trim）；写 `($errs -join ' ')` 或 `Select-Object -First 1` 取字符串再 Trim（不影响测试/门结果，只是探测输出）。

## P-60 H2 差分扩 `-O1/-O3` 十路（新一批 R3/2026-12-20，GAP-25）：三套差分各两处 `for opt` + 两处 `match opt` 标签 + 文案「十路」；`diff_opt_levels=5` 只印一次；别全局替换 `["-O0","-O2"]`（QEMU/跨目标测试仍故意两档）；报告脚本动态读库存（只需重生成 + 头注）；`.ps1` 保留 BOM；conformance 耗时随路数上升（门也变长）

- **坑 1（改哪些地方）**：`crates/lanc/tests/conformance.rs` 三套差分（退出码 12 例 `man_vs_c_differential_smoke` / stdout 8 例 `man_vs_c_stdout_differential_smoke` / 生成式 6 seeds `man_vs_c_generated_differential_small_seeds`）每套：Man 循环 `for opt in [...]`、clang 循环 `for opt in [...]`、`match opt { "-O0" => "man -O0", ... }`、clang 标签；opts 从 `["-O0","-O2","-Os"]` → **`["-O0","-O1","-O2","-O3","-Os"]`**；标签增 `"-O1"`/`"-O3"` 臂；错误文案「六路」→「十路」；模块/测试注释同步；退出码差分末尾 `CONFORMANCE_INVENTORY diff_opt_levels=5`（**只印一次**：报告 `Get-InventorySum` 求和；印 3 处会得 15）。
- **坑 2（别全局替换 `["-O0", "-O2"]`）**：文件里还有 QEMU 目标机运行 / 跨目标 smoke 等 `for opt in ["-O0", "-O2"]`（**故意保持两档**，`target_machine_scope` 写死 `-O0/-O2`）；只替换 `["-O0", "-O2", "-Os"]`（6 处）与标签块（man 3 处 / clang 3 处）。改完自查 `六路`、`diff_opt_levels=3`、`"-O0", "-O2", "-Os"` 无残留；**不要断言 `["-O0", "-O2"]` 不存在**（QEMU 测试还在用）。
- **坑 3（报告脚本与 BOM）**：`scripts/conformance-report.ps1` 的 `h2_diff_opt_levels` 是 `Get-InventorySum 'diff_opt_levels'` 动态读 → **无需改逻辑**；只更新头注（R3 十路/opt_levels=5）并**重生成**报告。`.ps1` 含中文且被 `powershell -File` 读 → 必须 UTF-8 **BOM**；Python `io.open(..., 'utf-8')` 读写会保留 `\ufeff`（改完可验 `t[:1] == '\ufeff'`）。
- **坑 4（耗时与门）**：conformance 从 6 路→10 路（三套差分各多 4 档 × 2 侧）：`report` 与官方门都变长（R3 实测见证据；官方门 conformance 段 ~2min+、总门 ~9–10min）；重生成报告 ~2–3min。precheck 不跑 conformance（报告脚本全跑，含 10 路校验）；先 `cargo test --test conformance --no-run` 快速编译检查再跑报告。
- **坑 5（编辑器/脚本小坑）**：用临时 Python 脚本做多处替换时，**别把会失败的 assert 放在写入之前**（本例 `assert '"-O0", "-O2"' not in t` 因 QEMU 两档而失败 → 文件未写入，白改）；先 grep 确认残留集合再 assert。PowerShell 里用 `python -c` 改带引号/中文的字符串易被 PS 解析吃掉引号 → 写成独立 `.py` 再跑。
- **坑 6（别夸大）**：R3 后 H2 差分 = 三套均 `-O0/-O1/-O2/-O3/-Os` 十路（Man/clang 各 5 档）；**QEMU 目标机仍 `-O0/-O2`**；`fuzz_h2.rs` 夜间 30 例仍 `-O0/-O2`；H2 全量随机仍非常驻；生成式常驻 6 seeds；报告 `commit`=生成时 HEAD；独立评审/真机/Linux 宿主原生全量/parser 完整等价性/真实负载基准仍缺；CI 工件步骤不变（R3 推送后需核验新工件，R4 回填）。
- **测试/证据**：无新测试函数（conformance 14 项不变）；测试总数不变（R2 最终 1530 + 修复 AI 窗内 Cargo 测试若有）；`docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`、21 §293、22 GAP-25、17、三环、报告 JSON（`h2_diff_opt_levels=5`）。

## P-59 checked 单元素用户内存读/写（新一批 R2/2026-12-20，`user_read_checked`/`user_write_checked`）：范围校验必须含 `base ≤ LIMIT` 与 `addr ≥ base`（`base+off` 回绕）；`out` 是 `&mut T` 操作数（load 出 ptr）；元素大小 0 拒绝；`unsafe` 块尾表达式不报 `E-UNUSED-RESULT`；诊断里 `usize` 显示 `u64`；审计计入 `user_copy_sites`

- **坑 1（范围校验别漏 `base ≤ LIMIT` / `addr ≥ base`）**：只查 `end = addr + esz` 不回绕且 `end ≤ LIMIT` 不够：`base` 接近 2^64 时 `base + idx*esz`（`getelementptr`）回绕到小地址，`addr` 变 0/小值、`end` 也可能 ≤ LIMIT → 误判合法并 load 地址 0（host 上会崩）。R2 helper 全量校验：`base != null`；`idx < ulen`；`idx ≤ USER_ADDR_LIMIT/esz`（乘不溢出）；`basei ≤ LIMIT`；`ai ≥ basei`（`base+off` 未回绕）；`end ≥ ai`（`+esz` 未回绕）；`end ≤ LIMIT`。全部在读写**之前**，失败 `ret i64 -1` 且不触碰内存。**host 负例只测算术非法**（空指针、`idx ≥ len`、`end>LIMIT`、`addr>LIMIT`），别用“算术合法但未映射”的地址（会崩）；`user_slice_from(140737488351232, 2)`（end>LIMIT）与 `user_slice_from(18446744073709551610, 1)`（>LIMIT）安全。
- **坑 2（`out` 是 `&mut T` 操作数；load 出来就是 ptr）**：`user_read_checked(s, idx, out)` 的第三个参数类型 `&mut T`；lower 后 `out: Operand`：若传 `&mut out` 是 `Rvalue::Ref` 临时（操作数 `Copy(tmp)`，`emit_operand` load 出 `ptr`）；若参数本身是 `out: &mut T` 局部也 `emit_operand` load 出 `ptr`；helper 签名第四参 `ptr %out`；`store {T} %v, ptr %out, align {自然对齐}`。用户内存侧 `load/store ... align 1`（未对齐安全）。写 helper 第三参是 `{T} %val`（`emit_operand(value)` 得值；调用点用 `llvm_ty(types, *elem)` 作为类型串）。
- **坑 3（元素大小 0 / `()` 字面量）**：`user_copy_elem_ok` 可能允许 `()`；`user_read_checked` helper 会除以 0 大小 → checker 必须拒 `layout_of(T).size == 0`（`E-UNSUPPORTED`「元素大小必须大于 0」）。Man 里 `()` 不能作表达式（`let mut out: () = ()` 会 `E-PARSE-EXPR`）→ 负例用 `UserSlice<()>` + `&mut i64`：元素检查先于输出类型检查，报零大小。
- **坑 4（`unsafe` 块尾调用不报 `E-UNUSED-RESULT`）**：`unsafe { user_read_checked(s, 0, &mut out) }` 是 unsafe 块尾表达式 → 不报（同 `HirStmt::Semi` 只拦非尾 call）；测试丢弃要在 unsafe 块内再加一条语句（`let x = 1i64`），才触发 `E-UNUSED-RESULT`。
- **坑 5（`&out` 与 `&mut out` 借用冲突自然生效）**：`let r = &out; unsafe { st = user_read_checked(s, 0, &mut out) }` → `E-BORROW-CONFLICT`「`&out` 与 `&mut out` 冲突」（由 `Rvalue::Ref` 借用检查给出，无需新代码）。诊断里 `usize` 渲染为 `u64`（`索引需要 u64`）；`&mut i64` 正常显示。
- **坑 6（MIR/IR 与 helper 发射）**：2 个 `Rvalue::UserReadChecked{slice,index,out,elem,ret}` / `UserWriteChecked{slice,index,value,elem,ret}`；按元素 helper 名 `@__man_user_read_chk_<TyId>`/`@__man_user_write_chk_<TyId>`（`emit_user_rw_helpers` 扫 MIR 收集 elem TyId；**只需调用一次**，内部无用到就不发）；helper 排在用户函数之后（freestanding `_start` 入口偏移约束同 vec/user_copy helper）。`verify/dce/borrow/move_check` 都按“读三操作数”处理（写 `out` 的副作用经 `Rvalue::Ref` 的 `&mut` 借用表达；`&mut out` 的写仍由借用检查约束）；`dce` 纯性 false（可能触发用户内存故障）。
- **坑 7（审计与计数）**：`user_read_checked`/`user_write_checked` 计入 `user_copy_sites`（`audit.rs` 的 `Callee` 臂）；a fn with read+write → 用户拷贝 2；`audit` 输出列「用户拷贝」。测试文件 `crates/lanc/tests/user_rw_checked.rs` 2 项（正向 12 场景 + IR/MIR 证据 + 14 负例 + 审计 bad/good/both）；测试总数 1525→1527（+2）；precheck 清单加 `user_rw_checked`。
- **坑 8（别夸大）**：`-1` 只代表算术非法/空指针/`index >= s.len`；**无页表/映射/权限/硬件 EFAULT/validate**（算术合法坏地址仍 UB）；`UserSlice.len` 是调用方声称长度；`index` 是元素索引；仅单元素/纯数据/非零大小；用户内存 `align 1` 只在 x86_64 宿主验过；TOCTOU/`user_slice_addr`/32 位/`cap_revoke_all`/跨包域仍缺。

## P-58 GAP-03 owned enum `match`（新一批 R1/2026-12-20）：`EnumPayload` 读 owned 字段必须在 move_check 标 scrutinee 移走（否则 `drop(m)`/复用静默通过 → 运行期 exit 116 双 free）；同一 scrutinee 多次拆取要放行；lowering 用隐藏 `unbound`/`unbound_enum` 局部承载未绑定 owned 载荷（名字不能是 `tmp`/`<`）；`Rvalue::Use` 接收 `Place` 不是 `Operand`；`--emit-mir` 不打印局部名

- **坑 1（double-free 根因：lowering 的 moved 集合 ≠ 静态 move_check）**：R31 在 `lower_match` 里 `mark_place_moved(&scrutinee_place)` 只影响 lowering 自己的自动 Drop 抑制；`move_check` 对 `Rvalue::EnumPayload` 只做 `check_place`（读检查），不标移走 → `match m { Msg::Text(s) => ... }; drop(m)` 旧代码 `--check` **0**、`--run` **116**（双 free / abort）；再 `match m`、`take(m)` 同样。修：`move_check` 的 `EnumPayload` 若字段 `ty` `needs_drop` → `mark_place_moved(place)`；结果 `drop(m)` = `E-DOUBLE-DROP`、复用/再匹配/传参 = `E-USE-AFTER-MOVE`（`h.p` 字段 scrutinee 后 `drop(h)` 也是 `E-USE-AFTER-MOVE`）。
- **坑 2（同一 arm 里多次拆取要放行）**：一个 arm 可能先拆绑定 owned 字段、再拆未绑定隐藏字段（`Pair::Both(a, _)` → `payload(f0)` 再 `payload(f1)`）；第一次 `EnumPayload` 已把地点标移走，第二次若仍 `check_place` 就误报 `E-USE-AFTER-MOVE`。修：若 `dropped.contains(&place_key(place))`（**精确同路径**已移走）→ 直接放行该次 `EnumPayload`（不 check、不再标）；其它读（`EnumTag`/普通使用/`drop`/再 match/传参）仍走检查。Copy 载荷（如 `Msg::Num(k)` 的 i64）不标移走（`Text(_)`/Copy 绑定 → 非消费，仍可复用/显式 drop）。**注意**：若先拆 Copy 再拆 owned（`Two(_, k)` 隐藏字段 f0 在绑定之后）无碍；但若 `Both(a, _)` 顺序是绑定 a（owned）再隐藏 f1 → 需此放行；Copy 字段在 owned 之后（`Two(a, k)`：a owned、k Copy）同样需放行。
- **坑 3（lowering 的消费判定与隐藏局部）**：`consuming = enum.needs_drop && (arms_bind_owned || scrutinee_is_temp)`；`arms_bind_owned` = 任一 Variant arm 的绑定字段 needs_drop；`scrutinee_is_temp` = root 局部名为 `tmp`（`should_auto_drop` 对 `tmp` 为 false → 必须按消费处理，否则 temp wildcard/Copy-arm 泄漏）。消费时**循环前** `mark_place_moved` 一次；Variant arm 未绑定 owned 字段 → 隐藏局部名 `unbound`（`EnumPayload` 拆出）；Wild 兜底 arm → 隐藏局部名 `unbound_enum`（`Rvalue::Use(scrutinee_place.clone())` 整 enum 移入）；名字**不能**是 `tmp`/以 `<` 开头/`_ret`（否则 `should_auto_drop` 跳过）。隐藏局部在 `begin_scope(arm_mark)` **之前**创建 → 归外层作用域，函数末/return/break 由 `release_all_locals`/`release_scope` 自动 Drop；创建顺序在绑定之后 → 函数末逆序先 Drop 隐藏、再 Drop 绑定（无重叠）。非消费（用户局部 + 无 owned 绑定）**不要**加隐藏/不要标根移走（保持 `Text(_)`/Copy 绑定后复用、显式 drop 的现有语义与测试）。
- **坑 4（`Rvalue::Use` 参数是 `Place`）**：`Rvalue::Use(Place)`（不是 `Operand`）→ 写 `Rvalue::Use(scrutinee_place.clone())`；`Operand::Copy` 只出现在 `Assign`/`Call` 等操作数位置。猜错编译错误 `expected Place, found Operand`。
- **坑 5（`--emit-mir` 不显示局部名）**：MIR 打印是 `let _N: Type;`（不打印 `unbound`/`binding` 名）→ 测试不能断言 `unbound` 字样；断言 `payload(` 拆取、`v1, f1` + `-> String`、`_N = _M` 整 enum 移动、`drop(_` 计数；IR 断言 `define void @__man_drop_`/`call void @__man_drop_`/`call void @free`（drop glue 名是 `@__man_drop_0`/`_1`，不是类型名）。
- **坑 6（探针脚本/语法坑）**：PowerShell 函数名 `R` 是别名 `Invoke-History`（`r`）→ 定义函数别叫 `R`（用 `RunProbe`）；Man 的 match arm body 只接受**单表达式**：`=> { ... }`、`=> if ...`、`=> return ...`、`=> break` 都会 `E-PARSE-EXPR`（`这里需要表达式，却看到 ...`）——提前退出/break 场景改用 helper 函数（如 `Pair::Both(a, _) => early_arm(a)`）；arm 内 `return`/`break` 不可达，隐藏局部随函数返回/外层作用域 Drop。
- **测试/证据**：`crates/lanc/tests/enum_drop.rs` 第 3 项 `owned_match_moves_scrutinee_and_drops_unbound_payloads`（2→3 项；正例 9 场景 run 0 + MIR/IR 证据 + 5 负例：E-DOUBLE-DROP×2/E-USE-AFTER-MOVE×3）；旧代码探针 p1/p2 `--run` 116；`docs/l9.5/gap-03-enum-match-move-2026-12-20.md`、21 §291、22 GAP-03、17、三环。总数 1521→1522（cargo 1519→1520 + 2 显式 ignored）。

## P-57 `-Os` 六路差分 + 证据进 CI（R39/GAP-25）：`CONFORMANCE_INVENTORY` 会被 `Get-InventorySum` **求和**（`diff_opt_levels` 只能印一次）；差分标签从 `if/else` 改 `match`（`&str` 标签）；`.ps1` 改后保留 UTF-8 BOM（Python `utf-8` 读写会保留 `\ufeff`，别用 `utf-8-sig` 或去 BOM）；CI 工件步骤不能本地验证 → 如实写 pending（2026-12-20 主线 R39）

- **坑 1（库存行是求和不是取最大）**：`scripts/conformance-report.ps1` 的 `Get-InventorySum` 对 `CONFORMANCE_INVENTORY <kind>=N` 全部匹配**累加**。`positive`（5 组各印 108）→ 540?? 不——positive 只在 `conformance_semantics_matrix` 与 `extra_positive_conformance_*` 印？实际汇总为 108：这些测试把 108 分到 `positive` 等；新增的 `diff_opt_levels=3` 若在 3 个差分测试里都印 → 汇总 9。**只在 exit-diff 测试印一次**（`man_vs_c_differential_smoke` 末尾紧邻 `diff_exit`）。已有 `diff_exit=12`/`stdout_diff=8`/`generated_diff=6` 各只印一次同理。R39 实测 `h2_diff_opt_levels=3`。
- **坑 2（标签类型 `&str`）**：差分测试的 `Vec<(&str, Option<i32>)>` 标签原为 `if opt == "-O0" { "man -O0" } else { "man -O2" }`；加 `-Os` 后改为 `match opt { "-O0" => "man -O0", "-O2" => "man -O2", _ => "man -Os" }`（clang 同）；错误文案「四路」→「六路」；三处循环（exit/stdout/generated）的 Man 与 clang 各 1 个 `for opt in [...]` + 标签。`cargo fmt` 后逐项检查。
- **坑 3（`.ps1` 的 BOM）**：`scripts/conformance-report.ps1` 含中文且被 `powershell -File`（Windows PowerShell 5.1）读取 → 必须 UTF-8 **BOM**（P-12）。用 Python `io.open(..., encoding='utf-8')` read 会把 BOM 读成 `\ufeff` 并原样写回 → 保留；**不要**用 `utf-8-sig` 读（会把 BOM 吃掉、写回无 BOM）。改完先查首字节 `EF BB BF`，再运行脚本。
- **坑 4（CI 工件步骤 = 写后只能等 CI 验）**：R39 在 `.github/workflows/ci.yml` Windows oracle job 的 Tests 之后加了两步——`powershell -File scripts\conformance-report.ps1` + `actions/upload-artifact@v4`（`name: conformance-report-windows`、`path: docs/l9.5/conformance-report.json`、`if-no-files-found: error`）。本地只验证：YAML 可解析（`yaml.safe_load`）、同一脚本本地跑通、报告 JSON 字段正确；**CI 实跑未验证前只能写 pending**（R40 回填）。注意 CI 的 Tests 步已跑过 conformance，报告步会再跑一次（约 +2.5–3min）；CI 若因 conformance 抖动失败，看 `::error::` 注解/日志。
- **坑 5（别夸大）**：R39 后差分 = `-O0/-O2/-Os` 六路（Man/clang 各 3 档）；`-O1/-O3` 仍不在 H2 差分里（正例矩阵 108 例覆盖 5 档含 `-O1/-O3`）；`fuzz_h2.rs` 夜间 30 例仍 `-O0/-O2`；QEMU 目标机运行仍 `-O0/-O2`；H2 全量随机仍非常驻；独立评审/真机/Linux 宿主原生全量仍未做；报告 `target_machine_scope` 仍写 `-O0/-O2`。tests 数不变（1496，无新测试函数）；conformance 14/14 但耗时上升（`-Os` 多两路）。
- **测试/证据**：`crates/lanc/tests/conformance.rs`（3 个差分测试 `-O0/-O2/-Os`）；`scripts/conformance-report.ps1`（`h2_diff_opt_levels`）；`.github/workflows/ci.yml`（工件步骤）；`docs/l9.5/gap-25-os-ci-2026-12-19.md`、22 GAP-25、17、三环、21 §289、报告 JSON。

## P-56 HashMap 第二刀（R38/GL-11c）：`with_capacity`/`reserve` 的扩容判据与 2^60 溢出守卫；`snapshot` 循环 phi 的支配陷阱（`%j` 必须在 `next` 里 phi，不能只用 store 里的值）；`&HashMap` 参数上内建要 `*m`；`E-UNUSED-RESULT` 只拦非尾调用（尾表达式/`string_new()` 同）；keys/values 绑定 `let` 才自动 Drop（2026-12-19 主线 R38）

- **坑 1（容量判据：`cap*3 >= 需求*4`，cap 为 2 的幂、≥8）**：`hashmap_with_capacity(n)`——`n=0` → `{null,0,0}` 不分配；否则从 `cap=8` 倍增直到 `cap*3 >= n*4`；`n > 2^60` 或 `cap > 2^60` → panic（`shl n,2` 在 n≤2^60 下不溢出）。`hashmap_reserve(m, additional)`——循环 `grow` 直到 `cap*3 >= (len+additional)*4`；先守卫 `additional > 2^60` 与 `len+additional > 2^60` → panic（否则 `t4 = shl target,2` 可能溢出；`c3 = mul cap,3` 在 cap≤2^60 下安全）。`insert` 的既有判据 `(len+1)*4 > cap*3` 与之一致。
- **坑 2（snapshot 循环的 SSA phi 支配）**：`@__man_hashmap_snapshot` 扫描 cap 项、只拷 state==1；`j` 计数。最初写 `%j = phi [0, %scan], [%j1, %next]` 且 `%j1` 只在 `store` 里算 → `next` 还有 `body` 前驱（未用项）时 `%j1` 不支配 `next` → 非法 SSA（`llvm-as`/优化会报/崩）。修法：`next` 里 `%j1 = phi [ %j, %body ], [ %jnext, %store ]`，`store` 算 `%jnext = add %j, 1`；`%i1 = add %i, 1` 也在 `next`。写完用最小正例跑（keys/values 各 len 项 + sort 后逐项校验）。
- **坑 3（`&HashMap` 形参上调用内建要 `*m`）**：HashMap 内建一律接收 **place**（同 Vec）；`fn f(m: &HashMap<i64,i64>) { hashmap_capacity(*m) }` 要解引用；写操作（`reserve`/`insert`/`remove`/`clear`）在 `&HashMap` 上会报「第一参必须是可变地点」——要 `&mut HashMap` 再 `*m`（`place_mutability`：`&mut` 解引用 = Yes）。`#[no_alloc]` 里 `hashmap_capacity(*m)` 允许；`keys`/`values`/`reserve`/`with_capacity` 在 no_alloc 里 → `E-UNSUPPORTED`（`alloc_usage` 已把 4 者计入；CS 效果同样 4 条）。`insert` 早已计入。
- **坑 4（快照结果/丢弃/顺序/空表）**：`keys`/`values` 返回 owned `Vec<i64>`：绑定 `let ks` → 自动 Drop free 缓冲；**非尾**丢弃调用 → 既有 `E-UNUSED-RESULT`；**尾表达式**（`fn f() { ...; hashmap_keys(m) }`）**不报**（`HirStmt::Semi` 规则；`string_new()` 也一样）——别在测试里用尾位置断言 `E-UNUSED-RESULT`，要在后面再接一条语句。空表/`clear` 后 → `{null,0,0}`（不分配）；`clear` 保留 cap；顺序 = 表探查序（未定义，别断言顺序；测试用 `vec_sort` 后逐项校验，`vec_sort(ks)` 要 `let mut ks`）。
- **坑 5（`Vec<i64>` 快照与 `vec_sort`/`vec_get`）**：`vec_sort` 需可变地点（`let mut`）；`vec_get`/`vec_len` 只读；`vec_get` 对 `i64` Copy 元素返回 i64。`vec_len(vs) != 1usize` 之类比较用 usize 字面量。
- **坑 6（别写大边界）**：没有 `try_reserve`（需非 panic malloc 失败路径）、`Entry`、`for` 迭代/`iter`/`retain`/`drain`、`shrink_to_fit`、String 键/owned 值；`capacity` 只保证 `≥` 需求不承诺精确值；快照 O(len) 分配 + O(cap) 扫描；中间临时值 Drop 沿用既有 String/Vec 规则（推荐 `let` 绑定）；`Vec<HashMap<..>>` 的 `vec_get` 仍拒。`tests/hashmap.rs` 3→4 项；总数 1495→1496；证据 `docs/l9.5/gap-30-hashmap-cap-2026-12-19.md`、21 §288。

## P-55 用户拷贝 EFAULT 可区分（R37/GAP-07）：`@__man_user_copy` 失败约定从 0 改为 -1、旧 API 在 codegen 侧 `-1→0` 保契约；`-1` 只代表算术非法（非硬件 EFAULT）；host 探针别碰“算术合法但未映射”的地址；`usize` 诊断显示 `u64`（2026-12-19 主线 R37）

- **坑 1（helper 失败约定改变：旧 API 契约不能破）**：`@__man_user_copy` 原先算术非法 `ret i64 0`；R37 改成 `invalid: ret i64 -1`，让 `*_checked`（i64：`-1`=EFAULT、`>=0`=元素数、`0`=空成功）与旧 `user_copy_in/out`（fail-closed 0）共存。**旧 API 必须在 codegen 侧把 `-1` 映射回 0**：`icmp slt i64 %r, 0` + `select i1 %neg, i64 0, i64 %r`；否则 `user_copy_in` 会在 EFAULT 时返回 -1 → 旧测试/契约破。IR 证据断言 `ret i64 -1` + `icmp slt i64` + `select i1` + `call i64 @__man_user_copy`。
- **坑 2（`-1` 的诚实边界）**：`*_checked` 的 `-1` 只表示**算术**范围非法/空指针（addr=0、`n*esz` 溢出、`addr+bytes` 回绕、`end>USER_ADDR_LIMIT`）→ **不触碰内存**；**不是**硬件 EFAULT/缺页/权限故障/页表校验（仍 UB：算术合法范围内的坏地址）。unsafe 诊断/文档/证据都要写清；别写成“EFAULT 已实现”。
- **坑 3（host 测试别用“算术合法但未映射”的地址）**：例如 `addr = LIMIT-8, len=2` 算术通过但宿主上不可访问 → 运行期 segfault。host 正例只用本地数组地址；负例只用算术非法：`user_slice_from(0usize, 4usize)`（空指针）、`user_slice_from(140737488351232usize, 1usize)`（end>LIMIT）、`user_slice_from(18446744073709551610usize, 1usize)`（>LIMIT）。`user_slice_from` 本身不校验（纯构造），校验在 helper 里。
- **坑 4（`unsafe` 是语句不是表达式；`usize` 诊断显示 `u64`）**：`let n: usize = unsafe { user_copy_in_checked(...) }` 解析失败；写 `let mut n: usize = 0usize; unsafe { n = user_copy_in_checked(...) }`（或 `let mut st: i64 = 0i64`）。结果类型错时诊断文案是「`user_copy_in_checked` 的结果需要 `u64`，却得到 `i64`」（usize 渲染为 u64）→ 测试用 `"`user_copy_in_checked` 的结果需要"` 作 needle，别断言 `usize`。
- **坑 5（审计账本要加 checked）**：`audit.rs` 的 `user_copy_sites` 必须同时计入 `Callee::UserCopyInChecked | UserCopyOutChecked`（与 `UserCopyIn/Out` 同级），否则 checked 拷贝缺理由不报 `E-UNSAFE-REASON`；`FunctionAudit::ok` 已含 `user_copy_sites`，无需改。验证：无理由 → exit 1 + `用户拷贝  1` + `[缺理由]`；有理由 → `[OK]`。
- **坑 6（MIR 变体加字段而非新变体）**：`Rvalue::UserCopyIn/Out` 加 `checked: bool`；已有 `{ dst, src, .. }` 模式不用改；要改的只有：两处构造（lower：旧臂 `checked: false`、新臂 `checked: true`）、`print.rs`（显示 `user_copy_in_checked(..) : i64`）、`emit.rs`（两臂按 `*checked` 分支）。`verify`/`dce`/`borrow` 用 `..` 自动通过；`rvalue_ty` 用 `{ ret, .. }`。checker 新臂调 `check_user_copy_checked(span, args, expected, is_out)`——**传 `expr.span` 而非 `expr`**（`expr.kind` 正被 `&mut` 借，传 `&HirExpr` 会 E0502）。
- **测试/证据**：`crates/lanc/tests/user_copy.rs` 第 3 项 `user_copy_checked_distinguishes_efault_from_empty`（正向 15 断言 + IR/MIR 证据 + 7 负例 + 审计 bad/good）；`docs/l9.5/gap-07-efault-2026-12-19.md`、21 §287、22 GAP-07、17、三环、03 BI-09、10 §3.6.3、手册。user_copy 2→3、总数 1493→1494（+311 cli 1 = 1495）。

## P-54 HashMap 第一刀（R36/GL-11c）：`{ptr,len,cap}` 偏移必须对齐（`grow` 曾把 cap 写到 len 偏移 → 崩溃/错值）；开放寻址的墓碑/首个墓碑/扩容清零；`get` 缺键 panic 的探针要用 exit(9) handler（`loop {}` 会挂）；`remove` 返回 bool 触发 `E-UNUSED-RESULT`；加 `TyData` 变体要同步 `matrix.rs`/`layout.rs`/两处类型渲染/`is_aggregate`/`drop_glue_allocs`（2026-12-19 主线 R36）

- **坑 1（布局偏移：`HashMap` = `{ptr, len, cap}` → ptr@0、len@8、cap@16）**：`@__man_hashmap_grow` 第一次实现把 `capp = getelementptr i8, ptr %map, i64 8` 当成 cap（实际是 len！），`finish` 又把新 cap 写到 offset 8 → len 被写成 8、cap 仍 0 → `insert` 算出 `mask = cap-1 = -1`，GEP 到野地址 → 仅 insert 的探针 exit 5 / `get` 错值。**修**：grow 的 cap 用 offset **16**、`insert` 的 `lenp` 用 **8**、`capp` 用 **16**。**教训**：写 helper IR 前先把布局表写清（`{ptr,len,cap}`：`0/8/16`），改完先跑最小探针（`insert(m,1,10); return hashmap_get(m,1)` 应得 10）。
- **坑 2（`--run` 崩溃/失败码 ≠ 程序返回）**：HashMap 初版崩溃时 `--run` 静默 exit **5**（不是 panic、也无 stderr）；后来 `HashMap` 正常程序里返回 5 才是程序自身。判读：先 `--check`、再 `-o exe` 直接跑（崩=0xC0000005）、再 `--run`；别把 exit 5 当业务返回值。
- **坑 3（缺键 get = panic：探针/测试的 panic handler 要用 `exit(9)`）**：`#[panic_handler] fn on_panic() ! { loop { } }` 下跑缺键 `get` 会**死循环**（我的一次探针因此卡 120s 被移入后台，需 kill）。测试里对 panic 路径用 `exit(9i32)`（+`extern "C" fn exit`）断言 exit 9；正向程序才用 `loop {}`。
- **坑 4（`E-UNUSED-RESULT`）**：`hashmap_remove` 返回 `bool`、`hashmap_get/len/contains` 有返回值——写成裸语句会报 `E-UNUSED-RESULT`（本语言对丢弃调用结果统一报错）。测试/示例写 `if hashmap_remove(m, k) { } else { ... }` 或 `let r = ...`；`insert`/`clear` 返回 unit 可裸调用。
- **坑 5（`TyData` 加变体要同步 6 处，漏了编译会报）**：① `l-types`：`TyData`/`TyKind`/`ALL`/`kind()`/`layout`/`needs_drop`/`is_copy`/`send_sync`/`contains_*` 递归/构造器；② `l-types/tests/matrix.rs`（EXPECTED 行 + `sample` 臂；长度必须=ALL）；③ `l-types/tests/layout.rs`（`every_tydata_variant_is_constructed_somewhere`：必须真实构造一次 + 名字表）；④ `display_type`（l-hir）与 `ty_name`（l-mir print）两个穷尽渲染；⑤ `emit.rs::is_aggregate`（`{ptr,i64,i64}` 按聚合 ABI 传）；⑥ `drop_glue_allocs`（`l-mir/verify.rs`）与 `alloc_usage`（`HashMapInsert` 视为分配）；CS 效果 `verify` 也要加「`hashmap_insert` 可能分配」。另：`HashMap` 第一刀仅 `HashMap<i64,i64>`（非 i64 → `E-UNSUPPORTED`），但**类型仍带 `key/value` TyId**（为后续键值泛化留位；`Send/Sync`/递归也按二者判）。
- **坑 6（边界别写大）**：`Vec<HashMap<..>>` 的 `vec_push` 能移入，但 `vec_get` 仍按「非 Copy 元素复制」拒绝（既有规则）；无迭代/Entry/`with_capacity`/字符串键/owned 值；哈希是固定 i64 混合（非加密、无随机种子）；`clear` 保留表缓冲；缺键 `get` 走通用 `@l.panic`（无专属 `E-*` 码）；`HashMap` 表项 24B：key@0/value@8/state@16（0 空/1 用/2 墓碑）；负载 ≤3/4 倍增、`grow` 清零 state 并重插 used；`insert` 记录**首个墓碑**（phi）避免重复键。
- **测试/证据**：`crates/lanc/tests/hashmap.rs` 3 项（正向+IR/MIR+Drop+Holder+返回/传参；缺键/空表 panic exit 9 + no_alloc×2；16 静态负例 + 只读正例）；`docs/l9.5/gap-30-hashmap-2026-12-19.md`、21 §286、22 GAP-30、17 GL-11c、03 BI-30、手册。

## P-53 GAP-25 差分扩量（R35）：退出码差分 6→12 + 生成式差分常驻 6 seeds；生成式只验"四路一致"（不手算期望）；报告加 `h2_diff_exit_cases`/`h2_generated_diff_cases`；别把 6 例小生成器写成"H2 随机差分已常驻"（2026-12-19 主线 R35）

- **坑 1（退出码差分模板与边界）**：退出码差分测试模板是"Man 主体 + C 主体都算 `v0`，模板 `return v0 & 255`"（`--run` 退出码就是 `v0 & 255`；非零是正常，**不能**要求 `status.success()`；要排除 `error[` 与 `panicked`）。R35 新 6 例：`gcd_mix`（嵌套 while 欧几里得）、`array_checksum`（`[i64; 8]` + `i as usize` 下标）、`nested_loops`、`bit_rotate`、`division_chain`、`even_odd_branch`。两边必须同语义：只用非负、每步 `& 1023` 防溢出、`m≥2` 无除零、移位量 <64、C 用 `long long`；Man `while` ↔ C `while`；数组 C 写 `long long a[8] = {...}`、Man 写 `let mut a: [i64; 8] = [...]` + `a[i as usize]`。
- **坑 2（生成式差分 ≠ 手算期望）**：`man_vs_c_generated_differential_small_seeds` 的 6 个 seed 由 LCG 生成参数，**期望值不是手算**——断言是 **Man `-O0/-O2` + clang `-O0/-O2` 四路退出码一致**（差分本质）；生成参数范围要保证两边无 UB/无溢出：`init<1024, n∈[8,19], mult∈[3,9], add<97, k<1024, m∈[2,6], q<53, sh1∈[1,4], sh2∈[1,3]`；LCG 常数固定（`6364136223846793005`/`1442695040888963407`，`>>33`）→ 可复算。
- **坑 3（别把 6 例小生成器写成"H2 随机差分常驻"）**：`fuzz_h2.rs` 的 30 例生成式随机差分仍是 `#[ignore]` 夜间跑、不进 gate；R35 常驻的 6 seeds 是"小规模确定性种子"（独立小模板），边界已写入证据/22/17：**不宣称随机覆盖达标**。
- **坑 4（报告脚本两个新字段 + 重跑）**：`conformance-report.ps1` 加 `$diffExit = Get-InventorySum $conformance.Text 'diff_exit'`、`$genDiff = ... 'generated_diff'`、`conformance.h2_diff_exit_cases`/`h2_generated_diff_cases`、打印 `diff_exit={8} generated_diff={9}`；测试侧在 exit-diff 测试末 `println!("CONFORMANCE_INVENTORY diff_exit={}", cases.len())`、生成式测试末 `generated_diff={}`。改完**重跑脚本**生成 JSON（conformance 现在含 12 退出码 + 8 stdout + 6 生成式，单套件约 2.5–3 分钟；报告总墙约 3–4 分钟）。
- **坑 5（计数）**：新增 1 个测试函数 → `conformance` 13→**14**、总测试 1485→**1486**；退出码差分 1 项/12 例（65.97s，`CONFORMANCE_INVENTORY diff_exit=12`）；生成式 1 项/6 例（42.39s，`generated_diff=6`）；`positive=108/negative=118`、`groups 226/226` 等不变。
- **测试/证据**：`crates/lanc/tests/conformance.rs`（6 例 + 生成式测试 + inventory）、`scripts/conformance-report.ps1`、`docs/l9.5/conformance-report.json`（重生成）、`docs/l9.5/gap-25-diff2-2026-12-19.md`、21 §285。

## P-52 Cap 生命周期（R34/OQ-U-10）：Cap 运行时值从裸地址改为 i64 句柄；`cap_revoke` 要在 **lower 标移走**（否则作用域末自动 Drop 再 revoke → E-DOUBLE-DROP）；`unsafe fn` 体仍不是 checker 的 unsafe 上下文；QEMU 串口有引导前缀 `BL`（2026-12-19 主线 R34）

- **坑 1（Cap 值表示变了）**：R34 起 `Cap<Mmio<T>>` 运行时值是 **i64 句柄** `(epoch<<16)|slot`（`ty.rs::llvm_ty(Cap)="i64"`），不是裸地址；布局仍 8 字节（`layout_of(Cap)` 不变）。铸能力=分配状态槽（`@__man_cap_new`）；访问=`@__man_cap_access(handle,index,stride,size,need,→ptr)` 校验后才 `inttoptr`，volatile load/store 仍在调用方 IR（`cap_mmio_access_runs` 仍查 `inttoptr`/`volatile`——helper 里有 `inttoptr`，IR 仍有 `volatile`）。`l-codegen-llvm/tests/ty.rs::pointers_are_opaque` 必须更新：ptr/ref→"ptr"、**Cap→"i64"**。
- **坑 2（`cap_revoke` 消费句柄：borrow/move/lower 三处都要配对）**：① `borrow/check.rs`：`CapRevoke` 走 `check_move_or_read_operand`（`&cap` 活跃 → `E-BORROW-CONFLICT`「无法移动 `cap`」）；② `move_check.rs`：`CapRevoke` 标 moved（`cap_revoke(c); cap_mmio_read(c,0)`/二次 `cap_revoke` → `E-USE-AFTER-MOVE`）；③ **`lower.rs` 在 Revoke 臂 `mark_operand_moved(&cap_op)`**——漏了会报 `E-DOUBLE-DROP`（`cap_revoke(c1)` 后作用域末自动 Drop 又 revoke 一次）。`cap_derive(&parent,…)` 借用父（不移动）；`cap_valid(&cap)` 只读。
- **坑 3（`unsafe fn` 体不是 checker 的 unsafe 上下文）**：checker 的 `unsafe_depth` 只在 `unsafe { }` 块里加；`unsafe fn` 只放开 `asm!`（`asm_allowed_without_unsafe`）；R157 audit 文档说“unsafe fn 函数体即 unsafe 上下文”是指审计/理由，不是 checker 的 cap/volatile 检查。所以 `unsafe fn helper(…) { cap_derive(...) }` 仍报 `E-UNSAFE-REQUIRED`——测试/示例里要么写 `unsafe { … }` 块，要么把 `unsafe { }` 作为函数体第一条语句（`fn helper() { unsafe { ... return ... } }`）。**别把 `unsafe { }` 当表达式**（`let c = unsafe { … }` 解析失败；`unsafe` 是语句）。这是既有语义，R34 未改（避免误伤既有测试）；如需改要单独评审。
- **坑 4（QEMU 串口前缀）**：freestanding `--freestanding` 镜像启动先打印引导 `BL`，内核输出在其后；所以内核 `putc('B'); putc('V')` 的串口是 `BLBV`（不是 `BV`）。`shared.rs` 期望 `BLV`（内核只打 `V`）。写 QEMU 断言先看 `shared.rs`/`isr_shared.rs` 的前缀；QEMU 测试要 `static QEMU_LOCK` 串行 + 固定秒数 + `kill/wait`。
- **坑 5（状态表/语义边界，别写过）**：表 256 槽（`.bss`，`next` 只增不减；耗尽 → 有定义失败）；根范围 `[addr, USER_ADDR_LIMIT)`；`cap_derive` 的 off/len 是**相对父 base** 的偏移/长度（子窗口 `[parent.base+off, +len)`，须 ⊆ 父 `[lo,hi]`）；访问 `index` 按元素 stride，校验 `addr≥lo && addr+size≤hi`；`cap_revoke` 对无效句柄 **no-op**（Drop 幂等；访问才 panic）；`cap_valid` 只查生命周期、不证明映射；`E-CAP-REVOKED` 是**运行期**码（`@__man_cap_panic` → `call @l.panic`），**不是**编译诊断（`codes::ALL` 仍 100）；`cap_derive`/`cap_revoke` 必须 `unsafe`（audit 计入 `cap_sites` 要理由），`cap_valid` 安全不计数；无任务/域原语 → 作用域退出 Drop glue 是“任务退出自动撤销”的当前载体（`cap_revoke_all(domain)` 后置）。
- **测试/证据**：`cap_lifecycle.rs` 3 项（正向运行 + IR/MIR + `no_alloc`；7 个运行期 panic→exit 9；9 静态负例 + audit）；`cap_qemu.rs` 1 项（x86_64 freestanding QEMU `BLBV`）；`checks` Cap 相关 12 项 + `conformance` 13 项回归；证据 `docs/l9.5/gap-07-cap-lifecycle-2026-12-19.md`、21 §284；19 §4.12 状态“已实现 R34”；18 §4.4 登记 E-CAP-REVOKED 运行期码。

## P-51 修复 AI 快速连续提交时的主线门窗口策略（R33 实测：一个门内连落 300/302/303/304/305）：门跑在开跑时 HEAD 快照；对门中落盘的 Cargo 提交做**定向复跑**并如实记账；不要无限追 HEAD，也不要谎称"门=最终 HEAD"（2026-12-19 主线 R33）

- **现象**：R33 期间修复 AI 窗口 300–339 连续快速提交（每 ~3–4 分钟一个 Cargo 提交 + 收尾 docs）：`a39c73c`(300, cli+4)、`606a862`(302, dap+2)、`27dd2f1`(303, dap+1)、`f91a1f2`(304, dap+1 + lsp/cli)、`c5684d4`(305, dap+2)。主线一个全量门约 7–9 分钟 → **每次门跑到一半就有新 Cargo 提交落盘**：R33 第 1 门（`01c7182` 启动）落 300 → 1468 不含 300；第 2 门（`f7f5034` 启动）落 302/303 → 1472 不含 302/303；第 3 门（`c0ab0e6` 启动）落 304/305 → 1475 不含 304/305。三次都 `QUALITY GATE PASSED`，但都"不是最终 HEAD 的完整门"。
- **策略（R33 采用，后续沿用）**：
  1. 门**照常在开跑时 HEAD 快照上跑完**（不要中途取消；它验证的是该快照 + 本轮改动的完整链路，仍有价值）；
  2. 门末核对 `git log <快照>..HEAD`：列出落盘的 Cargo 提交；**`touch` 其改过的文件（P-48 防假 fresh）后，对受影响测试套件做定向复跑**（R33：`cargo test -p lanc --bin lanc --test dap --test cli` → bin 63/63、cli 15/15、dap 71/71；304 的 `lsp.rs` 属 bin，bin 63 覆盖；305 dap 71 覆盖）；
  3. 证据/21/HANDOFF/台账**如实写**：门 = `快照` 上的数字（含/不含哪些修复 AI 测试），窗口 Cargo 提交清单，定向复跑结果，最终 HEAD 与最终测试数（R33：门 `c0ab0e6` 1475；+304 dap 1 +305 dap 2 = 最终 **1478**；R33 自身 delta（conformance 测试/脚本/报告）在门内已覆盖，304/305 未触碰 conformance）；
  4. **不宣称"门 = 最终 HEAD"**；若下一轮开跑时 HEAD 已稳定（如修复 AI 暂停/收尾落盘），下一轮门自然覆盖并回填。批次收口时（R40 或修复 AI 停手时）应有一次"稳定树全量门"。
- **不要**：为追 HEAD 反复重跑门超过 2 次（R33 跑了 3 次已够；每次 ~7 分钟）；用 `git reset`/stash 冻结对方提交（红线）；把"门中落盘的测试"算进本轮门数字（R33 门 1475 不含 304/305；最终 1478 由定向复跑补证）。
- **记录**：R33 证据 §3、21 §283、HANDOFF R33、台账 R33；修复 AI 提交节奏见 `规划清单/Man语言-待修清单.md`（窗口 300–339）。

## P-50 GAP-25 H2 stdout 差分扩量（R33）：差分用例四路语义要一致（非负/无溢出/无除零/移位合法）；期望值手算复核；报告字段/数字以重跑为准（2026-12-19 主线 R33）

- **坑 1（差分程序两边必须同语义）**：Man `i64` ↔ C `long long`；只用**非负**操作数（避免 `%`/`/` 负数语义差异）、不溢出（掩码 `& 1023/65535` 或明确界）、除/模非零、移位量 <64；C 用 `long long` 不要 `int`（32 位溢出截断会假差异）；Man 的 `for i in a..b` 是左闭右开，C 写 `i < b`；Man `print("...@{expr}...")` 插值语法是 `@{...}`（不是 `@x`）；C `printf` 末尾可无 `\n`（测试 `trim()` 后比较）；多变量输出用空格分隔、期望串逐字符核对。
- **坑 2（期望值自己算两遍）**：R33 的 6 个新例期望（Python 复算）：`branches a=20 b=12 c=252`、`array sum=90`、`bit x=233`、`nested s=684`、`gcd_sum=241`、`division q=837 r=269`；手算/脚本算一次、跑完用实际输出核对，别凭印象写期望（写错了会"测试通过但语义是错的"或反向假失败）。
- **坑 3（文档里的旧计数已漂移，以报告/测试输出为准）**：旧笔记/行文写 conformance 100 正/111 负、9 组/211 例、文法 64 规则/26 样本；R33 重跑报告实际为 **108 正/118 负、9 组/226 例、文法 65 规则/38 样本、回归归档 10、QEMU 6**——R33 证据已按实测更新；改报告后同步 22/17/21/证据，别抄旧数字。
- **坑 4（报告脚本要一起改、重跑）**：`scripts/conformance-report.ps1` 加 `$stdoutDiff = Get-InventorySum $conformance.Text 'stdout_diff'`、`conformance.h2_stdout_diff_cases = $stdoutDiff`、汇总打印 `stdout_diff={7}`；测试侧在 `man_vs_c_stdout_differential_smoke` 末尾 `println!("CONFORMANCE_INVENTORY stdout_diff={}", cases.len())`。改完**必须重跑脚本**生成 JSON（本次 92.17s；`conformance` 86.06s 含 QEMU；`miscompile_probes` 3.47s；`grammar_contract` 0.03s）；报告 `commit` 是脚本运行时的 HEAD（`18a75ca`）+ 工作树改动（`source_sha256` 记录 conformance.rs/脚本哈希）。
- **坑 5（扩用例不增测试函数）**：R33 在既有 `man_vs_c_stdout_differential_smoke` 里加 6 例 → conformance 仍 13 项、总测试数 1467 不变（+修复 AI 299 `dap` 1 = 1468 门总数）；`--nocapture` 单跑该测试约 31.59s（8 次 Man 编译运行 + 8 次 clang 编译运行）。H2 全量随机差分仍 `#[ignore]` 夜间（30 例），**不要**把"stdout 差分 8 例"写成"H2 随机差分已常驻"。
- **测试/证据**：`crates/lanc/tests/conformance.rs`（`man_vs_c_stdout_differential_smoke` 2→8 例 + 文档注释 + inventory）、`scripts/conformance-report.ps1`、`docs/l9.5/conformance-report.json`（重生成）、`docs/l9.5/gap-25-differential-2026-12-19.md`、21 §283。

## P-49 GAP-07 审计账本（R32）：`lanc audit unsafe` 扩列用户地址/用户拷贝边界；`user_copy_*` 与 unsafe/Cap 构造同级要理由；安全构造（`user_ptr_from`/`user_slice_from`）只记入不强制；OQ-U-10 先设计后实现（2026-12-19 主线 R32）

- **坑 1（账本范围要跟新边界走）**：R27–R29 新增 `user_ptr_from`/`user_slice_from`（安全构造，外部地址进入类型系统）与 `user_copy_in/out`（必须 `unsafe`）；R32 前 `lanc audit unsafe` 只数 unsafe 块/`unsafe fn`/`cap_from_mmio`，看不到任何用户地址边界。R32 在 `audit.rs` 加 `user_sites`（`Callee::UserPtrFrom|UserSliceFrom`）与 `user_copy_sites`（`Callee::UserCopyIn|UserCopyOut`），`audit_program` 也纳入只含用户地址的函数；输出多两列「用户地址 / 用户拷贝」；空账本提示改为「没有函数使用 unsafe / 构造能力 / 用户地址边界」。
- **坑 2（理由规则要区分安全/不安全边界）**：`ok()` = `justified` 或 `unsafe_blocks==0 && !unsafe_fn && cap_sites==0 && user_copy_sites==0`。`user_copy_*` 与 unsafe 块/`unsafe fn`/Cap 构造**同级**：缺 `#[unsafe(reason)]` → 审计失败 `E-UNSAFE-REASON`（错误消息含「用户拷贝边界」；`checks.rs::audit_rejects_unsafe_without_reason` 只查 E-UNSAFE-REASON 仍过）；`user_ptr_from`/`user_slice_from` 是**安全**构造（范围校验在 `user_ptr_in_range`/`user_slice_in_range` 与 copy fail-closed），只记入账本、**不强制理由**（`fn mk_ptr(addr) -> UserPtr<u8>` 无 unsafe → exit 0、`用户地址 1 [OK]`）。`user_copy_*` 在 `unsafe` 块内仍由 checker 强制（`E-UNSAFE-REQUIRED`）——audit 只做理由审计，不重复搬 checker 检查。
- **坑 3（不只加行，还要同步文档/测试）**：`docs/l3/kernel-unsafe-policy.md` §4 输出样例/范围/限制、14 章 CLI 表 `lanc audit unsafe` 行 & `E-UNSAFE-REASON` 行、22 GAP-07 行、17 GL-04d 三处、10 章状态、三环 GL-04d、19 §4.12 OQ-U-10 全部回填；测试新 `tests/audit_cap.rs` 2 项（正向 5 函数逐行计数；缺理由/安全构造/空程序三路）+ `audit.rs` 单测 3（含 `counts_user_address_and_copy_boundaries`）。
- **坑 4（OQ-U-10 先设计、别假装撤销）**：Cap 撤销/派生/epoch 需运行时 epoch + 派生链 + 访问前检查 + 与页表/在途 DMA/任务重启耦合；R32 只登记 19 §4.12 设计稿（派生 `cap_derive(&parent, rights)`、`cap_revoke`、epoch、`E-CAP-REVOKED` 待登记、验收/不做边界），**不实现、不写成已完成**。现有 move 语义只保证"消费后同一句柄不可复用"，不是跨别名撤销。GAP-07 仍 🟡。
- **坑 5（审计仍是"有没有理由"）**：不查理由质量、不检查是否真的调用了 `user_ptr_in_range`/`user_slice_in_range`、不做范围/映射校验；`lanc audit` 仍只支持 `unsafe`。写清在 policy §4.2 限制里，避免被当成"用户地址安全已证明"。
- **测试/计数**：`audit_cap` 2 项（3.38s）；`--bin lanc` 63（含新单测）；R32 总测试 1461 → **1464**（+audit_cap 2、+audit 单测 1）；再叠加修复 AI 297 `test_cmd` +1 → 门 **1465**。证据 `docs/l9.5/gap-07-audit-boundary-2026-12-19.md`、21 §282。

## P-48 双 AI 并发编辑导致**测试二进制过期**（cargo 按 mtime 判 fresh）：precheck 里 checks 旧断言莫名失败 → `touch` 对方改过的文件 / `cargo clean -p` 后复跑（2026-12-19 主线 R31 实测）

- **现象**：R31 precheck 连续两次 `checks` 失败于 `assert_eq_assert_ne_support_str_refs`「String 值 assert_eq 仍应被拒」（旧断言），但 `crates/lanc/tests/checks.rs` 已是修复 AI 296b `44925c3` 的新内容（旧字符串根本不在了）；单跑 `cargo test --test checks` 仍 0.14s「Finished」不重编译，跑的是**旧 exe**。
- **根因**：双 AI 并发——precheck 编译 `checks` 期间（20:34:40 左右读源）修复 AI 正在写 `checks.rs`（mtime 20:34:47），`rustc` 链接旧源成 exe（mtime 20:34:52）；之后 cargo 看 `source mtime (20:34:47) < exe mtime (20:34:52)` → 判 fresh，永远不重编。**mtime 不是内容哈希**：别人在你编译窗口里改了文件就可能留下「exe 比源新、内容却旧」的假 fresh。
- **处理**：发现 precheck/测试失败与当前源码不符（报错文案/行号/断言在源里搜不到）时，先核对 `git status/log` 与文件 mtime；**把对方/最近改过的源文件 `(Get-Item f).LastWriteTime = Get-Date` 或 `cargo clean -p <crate>` 后复跑**。R31 实测：`touch checks.rs/test_cmd.rs/l-hir/check.rs/dap.rs/tests/dap.rs` 后单测 `assert_eq_assert_ne_support_str_refs` 4.09s 通过；precheck3 全绿。
- **规矩**：precheck 开跑前看 `git log`（有无修复 AI 刚落盘的 Cargo 提交）；跑中若对方提交了 Cargo 改动，precheck 结果作废（至少在 `touch`/clean 后复跑，官方门在稳定树上跑）；`scripts\check.cmd` 前同样 `git log` 核对 HEAD 与文件 mtime；不要用「测试失败」去质疑对方已修好的项，先排除 stale exe。
- **记录**：R31 证据 `docs/l9.5/gap-03-enum-drop-2026-12-19.md` §3/precheck 说明；HANDOFF R31 注记。

## P-47 含堆载荷 enum 的 needs_drop/drop/match（GAP-03 R31）：`needs_drop(Enum)` 递归、按 tag switch 只析构当前变体、`match` 绑定 owned 载荷要标 scrutinee moved（否则双 free）（2026-12-19 主线 R31）

- **坑 1（`needs_drop(Enum)` 改递归后纯数据 enum 不能误伤）**：`l-types::needs_drop` 原把 `TyData::Enum(_)` 放 false 列表；R31 改为 `variants.iter().any(|v| v.fields.iter().any(|t| needs_drop))`。纯数据 enum（`Msg::Move(i64)`/`Flag`）仍 false → R17/R18/R22/R25 的纯数据枚举复制、`Box<Msg>` 复制、`for` 元素 Copy 语义不变；一旦任一变体含 String/Vec/Box/含堆聚合/令牌/嵌套 owned enum → 整个 enum 类型 owned（`let m2=m1` 是 move、`drop(m)` 允许、`&m` 期间移动/析构/传参冲突——R30 移动即写自动生效）。`Box` 恒 needs_drop 使 `enum E { Rec(Box<E>) }` 在递归处短路（Box 臂先 true，不深入元素）。
- **坑 2（drop glue 必须按 tag switch，只析构当前变体）**：`emit_drop_helpers` 的 `TyData::Enum(eid)`：`%tag = load i32, ptr %p, align 4` → `switch i32 %tag, label %done [ i32 {vi}, label %v{vi} … ]`（只列**有 owned 字段**的变体；无 → 直接 `ret void`）→ 每个 `v{vi}:` 逆声明序对 owned 字段 `getelementptr` 到 `enum_payload_field_offset(ty, vi, fi)` 调 `drop_symbol(field_ty)` → `br label %done`；`done: ret void`。**别对所有变体 payload 都析构**（非当前变体的 payload 是垃圾/可能是旧值）；`collect_drop_types` 的 Enum 臂要把所有变体字段压栈（按 TyId 去重，struct/Vec/Box/嵌套 enum 自动递归）。
- **坑 3（`match` 绑定 owned 载荷 = 双 free 风险）**：`lower_match` 把 `EnumPayload`（按值 load）拷进 binding local；若同时给 scrutinee 加 drop → payload 双 free。R31 在绑定字段 `needs_drop` 时 `mark_place_moved(&scrutinee_place)`：binding/结果接管 payload，scrutinee 不 drop；`_` 不绑定 → 不移动（scrutinee 照常 drop）；arm body 直接是 binding → 既有 `mark_local_moved(binding)` 把 binding move 进结果；binding 在 arm body 使用（`Msg::Text(x) => string_len(x)`）→ binding 在函数末 drop 一次。`match h.m { … }` 的 `mark_place_moved` 走字段路径（`h.m` 移出，其余字段照常 drop）；`match`  scrutinee 是 rvalue/temp 时标 temp moved（不影响）。
- **坑 4（保守移动会泄漏，不会双 free）**：多 owned 字段变体只绑定部分（`E::Pair(a, _)`）或「绑定 owned 的 arm 未命中但另一变体也有 owned 字段」时，整个 scrutinee 被标 moved → 未绑定的 owned 字段/未命中变体的 payload 泄漏；测试/文档如实写（不假装完整）；后续可做按 arm/按字段 move。`match` 按引用绑定（`match &m`）不支持（既有）。
- **坑 5（`#[no_alloc]`/ISR 记账）**：`drop_glue_allocs` 的 `_ => needs_drop` 已覆盖 enum（保守按可能分配）→ owned enum 参数/局部 `#[no_alloc]` 报 `E-UNSUPPORTED`「不能用分配器」；纯数据 enum 参数 needs_drop=false → 允许。`Vec`/`Box` helper 对 owned enum 走 `drop_symbol(elem)`（`collect_drop_types` 已递归）→ 顺序正确（元素/enum payload 先、外壳后）。
- **测试**：`crates/lanc/tests/enum_drop.rs` 2 项（正向 12 组 `--check`+`--run` 0：match 绑定/`_`/Num 变体/struct 字段/Vec<Msg>/Box<Msg>/显式 drop/嵌套 enum/绑定后使用/take/字段拆分/纯数据 enum no_alloc；负例 9 例：use-after-move、double-drop、借用期间移动·析构·传参、no_alloc owned enum/struct、整结构体与字段移动冲突）；`enum_drop` 2/2（5.58s）；回归 17 套 + `l-types`/`l-codegen-llvm` 全过；tests 1458→**1460**。
- **证据**：`docs/l9.5/gap-03-enum-drop-2026-12-19.md`、21 §281、10/17/22、三环 GL-09、手册。

## P-46 移动即写：borrow 侧按**类型**（`needs_drop`）判 move，不靠 `Operand` 变体；移动点清单（Call/Aggregate/BoxNew/VecPush·VecSet·VecInsert/Return）；`make_probe(Mut)` 与既有写检查同规则（2026-12-19 主线 R30 / GAP-02 补漏）

- **坑 1（MIR 里 move 多数写 `Operand::Copy`）**：lower 对 move 与 copy 常都产 `Operand::Copy(place)`（move 由 move_check/lower 另记）；borrow 的 `check_read_operand` 按 `Operand::Copy→Shared` / `Move→Mut` 判读——**不能靠变体判是否移动**。R30 新增 `operand_moves(op, f, types)`：`Copy/Move(place)` 且 `f.locals[root].ty` 的 `needs_drop(types)` 为真才算移动（String/Vec/Box/Shared/Cap/含堆聚合/CriticalSection）；纯数据（`needs_drop=false`：标量/`Pair`/纯数据 enum/`[i64; N]`/UserPtr/引用/裸指针）仍按复制读（R25/R26 纯数据复制语义不变；`Vec<i64>` push 不误报）。
- **坑 2（移动点清单要成对改：borrow 与 move_check）**：R30 前 `Rvalue::Use`（`let t=s`/`x=s`）和 `drop`/`box_take`/`vec_free` 已按移动/写检查；漏的是 `Rvalue::Call` 实参、`Rvalue::Aggregate` 字段（结构体/数组/枚举载荷）、`Rvalue::BoxNew` 的 value、`Rvalue::VecPush`/`VecSet`/`VecInsert` 的 value、`Terminator::Return` 的返回值。在 `check_reads_in_rvalue` 里加 `Call`/`Aggregate`/`BoxNew` 臂并用 `check_move_or_read_operand`；`VecPush`/`VecSet`/`VecInsert` 的 value 与 `Return` 改走它。**别只加新臂漏改已有 `VecPush` 的 `check_read_operand(value)`**；`Call` 的 `Callee::Indirect { ptr }` 仍按读。
- **坑 3（冲突规则直接复用 `make_probe(place, Mut)`）**：`check_move_place` = `make_probe(place, BorrowKind::Mut)` + `conflict_with_excluding(..., None)` → 与活跃共享/可变借用都冲突；字段移动（`h.b`）与他字段借用（`&h.a`）路径不相交 → 放行；整结构体借用（`&h`）时移动字段 → 冲突（实测「无法移动 `h.b`：它正被 `&h` 借用」）。诊断固定「无法移动 `{}`：它正被 `{}` 借用」（`E-BORROW-CONFLICT`），help 提 NLL 最后使用后可移动。
- **坑 4（NLL 会自然放行，别过报）**：事实在持有者最后一次使用后释放（R23/R24）→ `let r=&s; let x=r as &str; use x; take(s)` 合法；`let r=&s; take(s)`（r 未用）合法；`if true { let r=&s; ...; } take(s)`（借用随 r 死）合法；`h2.b` 移动而 `&h2.a` 仍用合法。实测量测：移动点负例 8 个全冲突，正向 9 组全过；既有 14 套测试（checks 364/nll/nll_driver/borrow_soundness/box_heap/user_*/shared*/field_moves/foreach/enum/dyn）无回归。
- **坑 5（范围如实）**：含堆载荷的 enum（`Msg::Text(String)`）`needs_drop(Enum)` 目前为 false（`l-types` 既有边界）→ 本轮不当移动；`*r` 通过引用移动、闭包捕获 owned、`Vec<Box<T>>` 等容器细节未覆盖。GAP-02 虽已关闭（R138 42 例），R30 是**移动点补漏**，证据/台账按「GAP-02 补漏 + GL-09 借用健全性」记，不写成 GAP-03（GAP-03 是内存模型/原子/ISR）。
- **测试**：`crates/lanc/tests/move_borrow.rs` 2 项（正向 9 组 `--check`+`--run` 0；负例 8 例 `E-BORROW-CONFLICT`+needle）；`move_borrow` 2/2（2.16s）；tests 1455→**1457**（+修复 AI 295 dap 1 = 1458 门总数）。
- **证据**：`docs/l9.5/gap-02-move-borrow-2026-12-19.md`、21 §280、10/17/22、三环 GL-09、手册。

## P-45 用户地址范围校验/fail-closed（GAP-07 R29）：`USER_ADDR_LIMIT` 边界语义、helper 先判空再乘、`udiv -1/esz` 溢出上限、`end==ptr` 的空拷贝短路、`bool` 结果 `zext i1→i8`（2026-12-19 主线 R29）

- **坑 1（边界语义先定死）**：`USER_ADDR_LIMIT = 0x0000_7FFF_FFFF_F000 = 140737488351232`（x86_64 4K 页用户半区最高页基址，`end ≤ LIMIT` 保守上界）。`user_ptr_in_range(p)` = `p != 0 && p <= LIMIT`（恰等于 LIMIT 的起点算“边界内”，任何 ≥1 字节访问会因 `end > LIMIT` 被切片校验/copy 拒）；`user_slice_in_range(s)`：`len==0` 或 `size==0` **恒真**（无内存访问，空指针+0 长也 true）；否则 `len*size` 不溢出、`ptr != 0`、`end = ptr+len*size` 不回绕（`end > ptr`）、`end ≤ LIMIT`。测试边界：`LIMIT-8` len1（end=LIMIT）true、len2 false；`LIMIT` ptr true、`LIMIT+1` false；`usize::MAX`（`len*8` 溢出）false；`usize::MAX-8`+len2（end 回绕）false。
- **坑 2（copy helper 的顺序：先判空，再乘/检查，再循环）**：`@__man_user_copy` 必须先算 `n=min(ulen,klen)`，再 `empty = (n==0 || esz==0)` → `finish`（返回 n）；否则 `check` 里 `maxn = udiv i64 -1, %esz`（`esz>0` 保证不会除 0！）、`mulovf = n > maxn`、`bytes = n*esz`、`end = ui + bytes`、`nowrap = end > ui`、`le = end <= LIMIT`、`nz = ui != 0`、`ok = nz & nowrap & le & !mulovf` → `loop` 或 `invalid: ret i64 0`。**别先 `mul` 再判空**：溢出时 `bytes` 可能回绕成 0 → 误走 empty 返回大 n（R29 设计时踩过的顺序坑）。循环 phi 的入边只来自 `check`（empty 直接跳 finish）。
- **坑 3（用户侧是哪个指针）**：helper 加 `i1 %user_dst`：`user_copy_in` 用户是 `src`（传 `i1 false`），`user_copy_out` 用户是 `dst`（传 `i1 true`）；`%usrc = select i1 %user_dst, ptr %dst, ptr %src`；范围检查只打在用户指针上（内核侧切片由类型/借用保证）。两处 call 都要加新实参，否则参数错位。
- **坑 4（`UserSliceInRange` 用无分支算术，别造 CFG）**：rvalue codegen 是直线 IR——用 `udiv -1/size` 的编译期常量 `maxn`、`mul`、`add`、`icmp`、`and`/`or`/`xor` 组合；`size==0` 直接发常量真（`icmp eq i64 0, 0` + `zext`）；`sl==0` 用 `or` 短路（此时 `end==ptr`、`nowrap=false` 但 `slz` 为真）。`bool` 结果返回 `(r, "i8")`（先 `zext i1 ... to i8`，与既有 compare 一致），别返回 i1。
- **坑 5（纯算术不需要 unsafe）**：`user_ptr_in_range`/`user_slice_in_range` 不访问内存 → 不要求 `unsafe`、`#[no_alloc]`/ISR 可用、`dce` `is_pure=true`（`operand_is_pure`）；参数类型错 `E-TYPE-MISMATCH`、arity `E-CALL-ARITY`、结果按 `bool` 检查（`i64`/`usize` 报「结果需要 `i64`，却得到 `bool`」）。`user_copy_in/out` 的 `unsafe` 要求不变（R28）。
- **坑 6（fail-closed 语义如实）**：非法范围 → copy 返回 0 且不触碰内存；空拷贝也返回 0（**无法区分**）；范围内未映射仍 UB；`validate`/EFAULT/页表 = 后续轮。测试用「缓冲保持 7」验证未写，别只断言返回值。
- **测试**：`crates/lanc/tests/user_range.rs` 2 项（正向 18 组含边界/fail-closed/合法 copy/`#[no_alloc]`；负例 8 例类型/arity/结果）；`user_copy` 2/2、`user_ptr` 3/3、`box_heap` 5/5 回归；tests 1453→**1455**。
- **证据**：`docs/l9.5/gap-07-user-range-2026-12-19.md`、21 §279、03 BI-09、10/17/22、三环 GL-04d、手册。

## P-44 `user_copy_in`/`user_copy_out`（GAP-07 R28）：`unsafe` 块是**语句**不能当表达式、切片操作数是 `{i8*,i64}` 聚合值（`extractvalue`）、`&mut [T; N]`→`&mut [T]` 要 `coerce_ref_array_to_slice`、helper 按需发（2026-12-19 主线 R28）

- **坑 1（`unsafe { … }` 是语句不是表达式）**：Man 的 `unsafe` 块只能作语句：`let n = unsafe { user_copy_in(...) }` 解析报「这里需要表达式，却看到 `unsafe`」；测试/用法必须写 `let mut n: usize = 0usize; unsafe { n = user_copy_in(&mut buf, s) }`（`n` 要 `let mut`）。`#[no_alloc]` 函数内同样可用（纯拷贝不计分配）。
- **坑 2（内核缓冲用切片参数，自动切片用既有 coerce）**：签名是 `user_copy_in(buf: &mut [T], s: UserSlice<T>)` / `user_copy_out(s: UserSlice<T>, src: &[T])`；调用写 `user_copy_in(&mut buf, s)`（`buf: [T; N]`）与 `user_copy_out(s, &src)`——checker 先推断 `UserSlice<T>` 得 `T`，再 `infer(args[0], Some(&mut [T]))` + 失败时 `coerce_ref_array_to_slice(&mut args[0], want)`（只加 `SliceFromArray` 不算完，须走这个既有函数；否则 `&mut [T; N]` 与 `&mut [T]` 比较失败）。`user_copy_out` 源用 `&[T]`（want mutable=false，`&mut [T; N]` 也可当源）。结果类型 `usize`（诊断显示 `u64`）。
- **坑 3（codegen 两端都是聚合切片值）**：`&mut buf` 经 `SliceFromArray` 降成 `{i8*, i64}` 聚合 temp，`emit_operand` 返回**聚合值**（不是地址）；所以 `emit_rvalue` 要 `extractvalue { i8*, i64 } {v}, 0/1` 取 ptr/len（照 `Rvalue::FormatInto` 的写法）。`user_copy_in`: `call @__man_user_copy(ptr dst_kernel, ptr src_user, i64 user_len, i64 kernel_len, i64 esz)`；`user_copy_out`: 参数顺序 `ptr dst_user, ptr src_kernel, i64 user_len, i64 kernel_len, i64 esz`。helper 返回 `i64`（元素数）→ `(r, "i64")`。**不要**把切片当 ptr 直接传。
- **坑 4（helper 按需发）**：`@__man_user_copy` 只在出现 `UserCopyIn/Out` 时发（`uses_user_copy` 扫 MIR，加在 `helper_tail` 的 drop helpers 之后），否则 freestanding 程序会多一个未用定义；helper 内标签（entry/loop/body/finish）是函数局部的不冲突，逐字节 `load/store i8 align 1`（stride 用 `layout_of(elem).size`）——元素对齐/纯数据 padding 都安全。
- **坑 5（`unsafe` 检查放 checker 而不是 lower）**：`E-UNSAFE-REQUIRED` 在 Callee 臂里 `self.unsafe_depth == 0` 判定（与 `cap_mmio_*` 同模式），推诊断后**继续**做类型/元素检查（避免只报 unsafe 漏类型错；`--check` 能看到全部）。元素判据 `user_copy_elem_ok` 与新函数放 `box_elem_ok` 附近；**拒** `String`/`Vec`/`Box`/`UserPtr`/`UserSlice`/引用/指针/函数指针/切片/令牌/原子/共享单元（`String`/`UserPtr` 负例实测命中）。
- **坑 6（borrow/move）**：两操作数按读（`collect_operands` 推两个、`move_check` 只 `check_operand`）；不产生借用（`collect_refs` 空）；`dce` `is_pure=false`（写内存/可能故障），`mark_rvalue` 读两操作数；`verify` `rvalue_ty=ret`、`used_locals` 两操作数。写内核缓冲靠 `&mut buf` 普通借用（`let r=&buf; user_copy_in(&mut buf, s)` 由既有 `&mut` 冲突规则管）。
- **测试**：`crates/lanc/tests/user_copy.rs` 2 项（正向 8 组：i64 往返、用户短夹取、内核短夹取、`Pair` stride 16 往返、u8 缓冲夹取、`#[no_alloc]` 允许；负例 13 例：无 unsafe×2、缓冲传值/不可变、src UserPtr、元素不一致、out 首参 UserPtr、out 源传值、元素 UserPtr/String、arity×2、结果 i64）；`user_copy` 2/2（5.58s）；`user_ptr` 3/3、`box_heap` 5/5 回归；tests 1449→**1451**。
- **证据**：`docs/l9.5/gap-07-user-copy-2026-12-19.md`、21 §278、03 BI-09、10/17/22、三环 GL-04d、手册。

## P-43 `UserPtr<T>`/`UserSlice<T>` 类型层（GAP-07 R27）：新类型变体清单、泛型构造靠期望类型推断、`inttoptr` 时地址是整数不是 ptr、`{ i8*, i64 }` 与切片同形（2026-12-19 主线 R27）

- **坑 1（新增两个 `TyData` 变体要同步的清单）**：`TyData::UserPtr`/`UserSlice` 加进 `l-types` 后：`TyKind`（+2、`ALL`、`kind()`）、`needs_drop` 的穷尽列表（false）、`is_copy`（true）、`send_sync`（false——同裸指针）、`layout`（`{ptr}` / `2*ptr`）、`field_offset`（UserSlice 同 Slices：`.len` = 第二个指针宽）、`TypeTable::{user_ptr_ty,user_slice_ty}`；`l-hir/check.rs display_type`、`l-mir/print.rs ty_name`、`l-codegen-llvm/ty.rs`（`ptr` / `{ i8*, i64 }`）与 `emit.rs` 的 `is_aggregate`（UserPtr false、UserSlice true）都穷尽 match；**`l-types` 的 `matrix.rs`（EXPECTED 行 + sample）与 `layout.rs`（kind_name/expect/seen）** 必须同步（`TyKind::ALL` 27→29）。
- **坑 2（`user_ptr_from`/`user_slice_from` 的 `T` 从哪来）**：内建函数没有泛型参数，`T` 只能从**期望类型**取：`expected` 是 `UserPtr<T>`/`UserSlice<T>` 才返回它，否则 `E-INFER-AMBIGUOUS`（测试写 `let p: UserPtr<u8> = user_ptr_from(a)`）；`user_ptr_addr` 返回 `usize`、参数必须 `UserPtr<T>`（`UserSlice` 不是 `UserPtr`）。`usize` 在诊断里显示成 `u64`，needle 别写 `usize`。
- **坑 3（codegen：`addr` 是整数，`insertvalue` 要 ptr）**：`user_ptr_from(addr)` → `inttoptr {usize_ty} {addr} to ptr`（用 `emit_operand` 返回的类型，别硬写 i64）；`user_slice_from(addr,len)` 先 `inttoptr` 再 `insertvalue { i8*, i64 } zeroinitializer, ptr {ap}, 0` + `insertvalue ..., i64 {len}, 1`——直接把整数 addr 塞进 `ptr` 槽会 clang 报「defined with type 'i64' but expected 'ptr'」（R27 实测踩到）。`user_ptr_addr` → `ptrtoint ptr {p} to {usize_ty}`。`UserSlice` 按聚合 `{ i8*, i64 }` 存/传，`.len` 用 `getelementptr i8, ptr %a, i64 8` 读（与切片同路径）。64 位目标假设（riscv32 后续）。
- **坑 4（Copy / Send-Sync / Box）**：`UserPtr`/`UserSlice` 是 Copy 地址句柄（`let q=p; user_ptr_addr(p)` 仍可用；结构体字段/传参按 Copy）但**非 Send/非 Sync**（同裸指针）；`box_elem_ok` 默认拒绝它们（`Box<UserPtr<u8>>` → `E-UNSUPPORTED`），别因为 is_copy 就把它们加进 `box_elem_ok`/`element_copyable` 特殊允许（element_copyable 对 Copy 返回 true 没关系——Box 走 box_elem_ok）。
- **坑 5（拒绝语义放在哪）**：`*p` 的拒绝在 checker 的 Unary Deref（`UserPtr|UserSlice` 臂，`E-UNSUPPORTED`）——写 `*p = v` 会先触发它再 `E-NOT-A-PLACE`；索引/遍历沿用既有 `E-TYPE-MISMATCH`/`E-UNSUPPORTED`（不改文案）；`p.foo` 在 Field 的 UserPtr 臂；`s.bar` 走 `is_slice` 分支（把 UserSlice 加进 `is_slice` 与 lower 的 `slice_ty` 两处，`.len` 才可用）；`s.len = 8` 由 lower `try_place` 不认 UserSlice 字段 → `E-NOT-A-PLACE`。`as` 转型不用改：`UserPtr` 不在可 cast 类型里，自然 `E-CAST-INVALID`。
- **坑 6（测试临时目录）**：`crates/lanc/tests/user_ptr.rs` 的 `dir(tag)` **不要**每次清目录——先 `prepare(tag)` 清一次，再循环 `source(tag, name, ...)` 写多个文件；否则后面用例全报「读不到文件」。与 `box_heap.rs` 的 `dir()`（纯创建）模式不同。
- **测试**：`crates/lanc/tests/user_ptr.rs` 3 项（正向 9 组含 `#[no_alloc]`；负例 16 例；隔离 5 例）；`l-types` matrix 29 行；`box_heap` 5/5；tests 1444→**1447**。
- **证据**：`docs/l9.5/gap-07-userptr-2026-12-19.md`、21 §277、03 BI-09、06/10/17/22、三环 GL-04d、手册。

## P-42 `Box<T>` 收尾（R26）：非 Copy 元素 move 进堆、`*b`/`*b=` 限制、`box_take` 按写检查、字段自动解引用仅 Copy 字段、元素 drop glue（2026-12-19 主线 R26）

- **坑 1（元素判据）**：`box_elem_ok` 现在放行 owned 类型（标量/Unit/String/`Vec<owned>`/`Box<owned>`/struct·enum·数组·元组递归）；仍拒引用/裸指针/函数指针/切片/`str`/`Format`/闭包/`dyn`/`Cap`/`Shared`/`Atomic`/`Volatile`/`Mmio` 与 `CriticalSection`（按 struct 名 `CRITICAL_SECTION_TYPE`）。`Box<Vec<&i64>>` 递归拒。显示名 `CriticalSection` 带 `$`（`$CriticalSection`），测试 needle 用 `CriticalSection` 即可。
- **坑 2（copy vs move）**：`box_new(x)` 对 `needs_drop=false`（Copy/纯数据）仍**复制**（源可用，R25 语义）；对 `needs_drop=true`（String/Vec/Box/含堆聚合）是 **move**：lower 里 `mark_operand_moved(&value)`、move_check 里 `mark_place_moved`——否则作用域末源析构 + Box 元素析构 → 双 free。**只在 needs_drop 时 move**，别把纯数据 enum/struct 改成 move（R25 正例 `let pv = *p` 依赖复制）。
- **坑 3（`*b`/`*b=`）**：非 Copy 有析构元素的 `*b` 在**值上下文**由 lower 的 Unary Deref 直接报 `E-UNSUPPORTED`（不是 checker；因为 `&*b` 走 lower_place 要放行）；`*b = …` 由 `place_mutability` 的 Box 臂报 `E-ASSIGN-IMMUTABLE`「Box 元素是非 Copy 有析构值」。两者都别在 checker 的 Unary Deref 里一律拒（会误伤 `&*b`/`&mut *b`）。
- **坑 4（`box_take` 必须按写 b 检查）**：`Rvalue::BoxTake` 在 borrow `check_reads_in_rvalue` 里**提前 return** 做 `check_write_place(b)`——否则 `let r=&*b; box_take(b); *r` 悬垂（移动 String 时 `let r=&s; let t=s` 本身是 pre-existing 漏报，别依赖默认读检查）。move_check 里 `BoxTake` 是**消费**：已 moved → `E-USE-AFTER-MOVE`（不是 DOUBLE_DROP）；lower 要 `mark_operand_moved`（避免隐式 Drop 双 free）。`alloc_usage` 加 `BoxTake`（free 计分配）——否则 `#[no_alloc]` 漏报。
- **坑 5（元素 drop glue）**：`collect_drop_types` 的 `TyData::Box(elem)` 要 **push elem（若 needs_drop）**；`emit_drop_helpers` Box 臂：`load ptr` →（元素 needs_drop 时 `call @__man_drop_<elem>(ptr %d)`）→ `free %d`。漏了就是 `Box<Box<T>>`/`Box<Vec<T>>`/`Box<Holder{String}>` 泄漏元素。drop 顺序：元素先、外壳后。
- **坑 6（`b.field` 自动解引用）**：checker Field 与 lower 的**两处** Field（`lower_place` + `try_place`——写路径走 `try_place`！只改 lower_place 会 `E-NOT-A-PLACE`）都要加 `TyData::Box(inner)` 臂（push `Deref{ty:inner}`）。字段仅允许 `element_copyable`（Copy/纯数据）：非 Copy 字段读→会 move 整个 b/泄漏，写→覆盖旧值泄漏，所以 checker 统一 `E-UNSUPPORTED`「`Box` 字段访问只支持可复制纯数据字段」；非 Copy 字段用 `box_take(b)` 取整体或 `&*b` 借用。写 `b.a = …` 需 `let mut b`（经 `place_mutability` 裸局部规则，自动满足）。
- **坑 7（`Box::new`）**：内建类型没有 impl/关联函数表；在 resolve 的 `Expr::Variant` 路径里加 `Box::new` → `Callee::BoxNew`（与 `box_new` 等价），别走 `AssocName`。
- **测试**：`box_heap` 5 项（正向 12 组 + owned 9 组；元素限制 8 例；move/借用/写/arity/类型/no_alloc 11 例；owned 规则 14 例）；`l-types` 不动；tests 1438→**1440**。
- **证据**：`docs/l9.5/gl-11c-box-owned-2026-12-19.md`、21 §276、03/18 BI-29、13/17/22、三环 GL-11c、手册。

## P-41 `Box<T>` 第一刀：元素判据（可复制纯数据，禁引用/指针/析构）、`*b` 复用 Place Deref、`#[no_alloc]`/Drop 计分配（2026-12-19 主线 R25）

- **坑 1（元素判据不能只靠 `is_copy`/`element_copyable`）**：`element_copyable` 允许 `&T`/`*const T`/`fn`（它们是 Copy）→ `Box<&i64>` 会把借用的生命周期藏进堆里（`let b = box_new(&x); drop(x); *b` 悬垂），借用检查看不到 holder；`Box<String>`/`Box<Vec>`/`Box<Box>` 需要元素 drop glue + 所有权（第一刀没有）。所以新 `box_elem_ok` 只放行标量/纯数据 struct/enum/数组/元组（递归），对堆资源报「有析构/堆资源」、对引用/指针/fn/切片/令牌/闭包报「含引用/裸指针/函数指针/切片/令牌」；另拒 `align > 16`（malloc 只保证 16）。`box_new` 操作数按 **Copy** 语义（纯数据无资源，复制安全；源仍可用），move_check 只 `check_operand`、不标 move；`collect_refs` 不产生借用。
- **坑 2（`*b` 不要新造 Rvalue）**：`Box<T>` 布局 = `{ptr}` 且 LLVM 类型 = `ptr`，`*b` 直接复用既有 `Projection::Deref` place：`lower_place(b)` + `Deref{ty}`；`place_addr` 的 Deref 分支「从槽里 load ptr 再寻址」正好把 Box 槽里的堆指针取出来 → `*b` 读/写/`&*b`/`&mut *b`/`drop(b)` 全部零新 MIR/codegen 路径（只加 `Rvalue::BoxNew`）。写 `*b = …` 的权限用 `place_mutability` 的 `Unary Deref` 新臂：`inner` 是 `Local(b)` 时看 `muts[b]`（`let mut`）→ 否则 `E-ASSIGN-IMMUTABLE`「Box 绑定没有用 `let mut` 声明」；`b.field` 自动解引用第一刀不做（`E-TYPE-MISMATCH`「这个类型没有字段」）。
- **坑 3（Drop/分配记账）**：`Box` 必须 `needs_drop=true`（move 追踪 + 作用域末释放），drop glue 是「`load ptr` → `free`」；`struct`/数组含 Box 由既有聚合 drop glue 递归。`alloc_usage` 要加 `Rvalue::BoxNew`（否则 `#[no_alloc]` 里 `box_new` 漏报），`drop_glue_allocs` 要加 `TyData::Box`（否则 `#[no_alloc]` 里 Box 的隐式 Drop 漏报）；两处都在 `l-mir/src/verify.rs`。注意 `Box` 的 drop glue 第一刀不递归元素（元素无析构）；`collect_drop_types` 里 `TyData::Box(_) => {}`。
- **坑 4（矩阵/覆盖测试会红）**：新增 `TyKind::Box` 后 `l-types/tests/matrix.rs` 的 EXPECTED 表（顺序对齐 `TyKind::ALL`）、`sample` 的穷尽 match、`layout.rs` 的 `kind_name` 穷尽 match + `expect` 集合 + `seen` 构造清单 4 处都要补，否则 `l-types` 测试失败；`TyKind::ALL` 26→27。
- **坑 5（`Box` 的 ABI/代码生成）**：`llvm_ty(Box)=ptr`、`is_aggregate(Box)=false`（标量 ABI；若误当聚合会走 load/store 聚合路径出错）；`BoxNew` 发射 `call ptr @malloc(size)` + `store <vty> v, ptr p, align`，返回 `(p, "ptr")`；`emit_operand(value)` 对聚合元素会 `load <aggregate> → store`，可正常拷进堆；`Box` 作为字段/数组元素/参数/返回值均走现有 move/ABI。
- **测试**：`crates/lanc/tests/box_heap.rs` 3 项（正向 12 组 `--check`+`--run` 0；元素限制 6 例 `E-UNSUPPORTED`；move/借用/写/arity/类型/no_alloc 11 例）；`l-types` 全过；tests 1435→1438。
- **证据**：`docs/l9.5/gl-11c-box-2026-12-19.md`、21 §275、03/18 BI-29、13/17/22、三环 GL-11c、手册。

## P-40 赋值目标的写权限：裸局部按 `let mut` 判，投影/解引用按引用可变性判；两阶段借用已够用（2026-12-19 主线 R24）

- **坑 1（`&T` 绑定重赋值误报）**：`place_mutability` 对 `Local(r)` 先看局部类型 `Ref{mutable:false}` → 「不能通过 `&T` 写」；这适合 `r.a = …`（经 `&T` 自动解引用写字段）/`s[0] = …`（写穿 `&[T]`），但**裸局部** `r = &y` 写的是绑定本身，应按 `let mut r` 判。R24 加 `assign_target_mutability` 只给 `Assign`/`AssignOp` 左边用：裸局部 → `muts.get(id)`；其他情况 → 仍 `place_mutability`（`*r = …`、`r.a = …`、`r[0] = …`、`p.x = …` 不变）。**不要把 `place_mutability` 全局改掉**——内建要求可变地点（`vec_push(v, …)` 的 `v: &mut Vec<T>`）、方法接收者（`&mut self`）、`&mut` 参数都依赖「`&mut T` 局部可写」。
- **坑 2（错误文案/测试）**：改后 `let r: &i64 = &x; r = &y` → `E-ASSIGN-IMMUTABLE`「这个变量没有用 `let mut` 声明」（不再是「不能通过 `&T` 写」）；`let m: &mut i64 = &mut x; m = &mut y` 同（即使类型 `&mut`，没 `let mut` 也不能重绑）；`checks.rs` 的 `vec_slice_write` 等**投影写**用例仍断言「不能通过 `&T` 写」——不要误改它们。
- **坑 3（两阶段借用）**：`p.bump(p.b)`（`&mut self` + 自身字段实参）、`c.add(c.n)`、`vec_push(v, vec_len(v))` 实测**已可用**（MIR 求值顺序：实参/值先算；`vec_push` 的 `value` 是独立操作数）；**不需要**做 Rust 式 reservation/activation 两阶段借用；不要为此改 MIR/借用检查。真实剩余是返回借用传播/Index·Deref 精确路径，不是两阶段。
- **坑 4（驱动回归的运行期期望）**：`driver_pos` 里 (a) `q.bump(3); q.bump(q.b)` 后 `q.a=3`（`q.b=0` 不叠加）；(b) `data[0]` 先前被改成 113，`first_pos(&data[0..4])` 返回 113 而非 10——写测试时按数据流算期望，别照抄直觉值。
- **测试**：`crates/lanc/tests/nll_driver.rs` 3 项（正向 8 组 `--check`+`--run` 0；负向 8 例 `E-BORROW-CONFLICT`+needle；`assign_target_mutability` 5 例 `E-ASSIGN-IMMUTABLE`+needle）；`nll` 2/2、`borrow_soundness` 42/42、`checks` 364；tests 1431→**1434**；precheck 需含 `nll_driver`+`nll`+`borrow_soundness`+`dap`（R23 起 `borrow_soundness` 曾漏出 precheck 而被门抓到——precheck 清单已补）。
- **证据**：`docs/l9.5/gl-11b-nll-driver-2026-12-19.md`、21 §274、10 章、17/22 GAP-29、三环 GL-11b、手册借用段。

## P-39 NLL（借用按持有者最后一次使用结束）：downstream holder 必须等定义后才按活跃性释放；重赋值释放只在新事实替换时做（2026-12-19 主线 R23）

- **坑 1（downstream holder pending）**：`&T`→`&str`/`&mut str` 传递链在源头语句（如 `_3 = ref _0`）就给下游持有者（`t`/`_2`）登记事实，但 `t` 的赋值语句（`_2 = cast(copy _4)`）还没执行——此时活跃性**不含 `_2`**（它被定义前不 live）。若一创建就按 `live_after` 释放，`t` 事实立刻消失，`let t=(&s) as &str; let b=str_contains(t,..); string_push_str(s,"!")` 漏报冲突（R23 调试实测）。解法：**may-defined**（`defined_in` 后继并集，简单局部赋值/`StorageLive` 记入；`holder_live_or_pending`：`live` 或 `!defined` 都保留）；块入口/语句后/终结符后都用它。
- **坑 2（重赋值释放）**：简单局部 `def` 时不能无条件 `state.retain(holder != def)`：`t = cast(copy _4)` 这类 **pass-through** 不产生新事实，会把刚保留的 pending 事实删掉；只有本语句为 `def` **新建了事实**（`stmt_new` 里有 holder==def：`r = &x`/`r = &mut x`/转引用目标即 r）才释放旧事实。`r = other_ref`（普通引用赋值无新事实）保守保留旧事实到 r 最后使用（少释放，不漏报）。
- **坑 3（use 覆盖）**：NLL 活跃性直接复用 `l-mir::verify::used_locals`/`used_locals_operand`（已改 `pub`；覆盖全部 Rvalue 变体）；`assign` 只把简单局部当 def，带投影/`asm` 输出/`Drop` 都不当 def（保守）。Projection::Index 下标局部不计入 use（下标是整数，不可能是引用持有者）。
- **坑 4（`tmp`）**：`tmp` 持有者仍按语句作用域释放（D65：`f(&mut a); a[0]` 不误报）；`holder_live_or_pending` 对 `tmp` 恒真，实际释放仍由原 tmp 循环做。
- **坑 5（测试语义变化）**：NLL 下「最后使用后立刻写」的旧冲突用例变为合法（12 个：vec_slice/ref_slice/arr_slice/reassign/mut_slice/mutref_slice/vec_ref/vec_mutref/refref/try_reserve/str_view/str_trim/str_rfind/str_slice/unsafe 等）——要测冲突必须在写**之后再用一次**借用（`let y=s[0]`/`print("@{t}")`/`let i=str_rfind(m,..)`/unsafe 里 `let y=*r`）；`refref_index_push` 需写后用 `r`（事实在 r 上，rr 的 root 是 r）。`&T` 绑定重赋值仍 `E-ASSIGN-IMMUTABLE`（不能通过 `&T` 写；NLL 不改）。
- **坑 6（诊断）**：help 改 NLL 口径但**仍含 `NLL` 关键词**（`the_diagnostic_explains_no_nll` 断言 help 含 `NLL`）；`E-BORROW-CONFLICT` 文案顺序由“现有事实在前”决定（`&x` 与 `&mut x` / `&mut x` 与 `&x`），负例 needle 要匹配实际顺序。
- **测试**：`crates/lanc/tests/nll.rs`（正向 10 例 `--check`+`--run` 0；负向 9 例 `E-BORROW-CONFLICT` + needle）；`checks.rs` 12+ 处借用用例改为写后仍用（`str_trim_view_then_push` 写后用 `v`——`str_trim(v)` 返回的 `t` 不登记借用，返回借用不传播是 pre-existing 边界）；`l-borrow` 单测全过；tests 1428→1430。
- **证据**：`docs/l9.5/gl-11b-nll-2026-12-19.md`、21 §273、10 章 BR-3/§3.1/§3.4/诊断、02/16/17、22 GAP-29、三环 GL-11b、手册借用段。

## P-38 `match` 常量求值：绑定追加到当前帧（不新建帧，否则 arm 读不到外层局部）；枚举 tag 在 `Aggregate[0]`、`Zero` 是 tag 0；`[v; N]` 只在 const 初值可用（2026-12-19 主线 R22）

- **坑 1（帧）**：`eval_const_expr(Local)` 只在 `ctx.frames.last()` 里找；若 match arm 绑定 push 新帧，arm 体里的 `base` 等**外层局部/参数**就查不到（`with_base` 会报「常量求值里没有这个局部变量」）。**绑定必须追加到当前帧**（保存长度 → extend → 求值 → truncate 恢复）；顶层 `const X = match …` 没有帧时临时建一个再 pop。
- **坑 2（表示）**：枚举值在常量求值里 = `Aggregate([Int(tag), payload…])`；`Zero`（如 `const IDLES: [Msg; 3] = [Msg::Idle; 3]` 被压成零初始化）要按 **tag 0 + 各载荷字段 `const_zero_value`** 处理；`PreludeVariant`（`Option`/`Result`）同规则。字面量模式 `value` 是 checker 写好的**同宽位模式**（整数按位宽掩码比较；bool 取 `&1`；char 取 `as u32`）；checker 要求整数/bool/char 都带 `_` 兜底（`E-MATCH-NON-EXHAUSTIVE`）。
- **坑 3（`[v; N]`）**：`[Msg::Idle; 3]` 写在 `const fn` 局部会报「`[v; N]` 的 v1 只支持常量初值」（`Repeat` 只支持 const/static 初值）；要测全零枚举用 **`const IDLES: [Msg; 3] = [Msg::Idle; 3]`** 再 `match IDLES[1]`。
- **未做**：枚举 `==`/`!=`（checker 拒绝：只支持标量/指针/引用/函数指针）；match arm 里的块语句/`return`（arm 体是表达式；多语句用 helper `const fn`）；`match` 后仍无 `match` 守卫；位域/const 泛型 OQ；字符串/非零指针初值；长度位置。
- **测试**：新正例 `const_fn_match_expressions_run`（`MATCH_SRC`：Color/Msg/Option/Result/int/bool/char/`_`；`cls`/`msg_n`/`with_base`/`zero_enum`（`IDLES`）/`second`（`Pair(_, b)`）/`next` 返回枚举 + `NCN`；13 assert；`--check`+`--run`）；`const_fn` 7→8 测试。
- **证据**：`docs/l9.5/gl-11a-const-fn-match-2026-12-19.md`、21 §272、05 const fn 行、17/22/三环 R22 注、手册 const fn 限制。

## P-37 `const fn` 的字段读：`Aggregate` 按声明序取字段、`Zero` 结构体字段还原零值；引用基不是常量值（2026-12-19 主线 R21）

- **坑**：`HirExprKind::Field` 在常量求值器里也落到 `_ => "必须是常量"`（`P.a`、`L.p.b`、`PS[1].a`、参数结构体 `p.a` 全失败）；结构体构造在求值器里是 `Aggregate`（**声明序**，不是字段名表），全零结构体是 `Zero`。取字段必须：`Struct` → `struct_def(id).fields` 找 `idx`（按名字）→ `Aggregate.items[idx]`；`Zero` → 按**字段类型**用 `const_zero_value` 还原零值（否则 `ZP.a + 1` 报「操作数不是整数常量」）；字段返回 `Aggregate`/`Zero` 后可继续 R20 的 `Index`（`W.k[1]`）。
- **引用基**：`p.a` 在运行期有自动解引用（`p: &Pair`），但常量求值里没有引用值表示（`&Pair` 参数/`&P` 都进不来）→ 显式 `E-UNSUPPORTED`「const fn 的字段读取不支持引用/指针基（常量求值无引用值；用值传参）」，不猜。
- **未做**：`match`/枚举载荷解构自 R22 起支持（P-38）；切片 `.len` 字段读、元组字段、字段/下标/解引用**赋值**（R12 边界）、`unsafe`、`const fn` 长度位置、字符串/非零指针初值仍拒。
- **测试**：新正例 `const_fn_struct_field_reads_run`（`FIELD_SRC`：`P.a`/`L.p.b`/`W.k[1]`/`PS[1].a`/`ZP.a+1`/`sum(p: Pair)`/`sum_line`/`mk().a`/局部 `let p = Pair(..)`+`let l = Line(p,..)`；`--check`+`--run`）；`const_fn` 6→7 测试。
- **证据**：`docs/l9.5/gl-11a-const-fn-fields-2026-12-19.md`、21 §271、05 const fn 行、17/22/三环 R21 注、手册 const fn 限制。

## P-36 `const fn` 的数组下标/for-each：`GlobalInit::Zero` 取元素要按类型还原零值；`Index`/`ForEach` 是求值器缺的臂（2026-12-19 主线 R20）

- **坑 1**：`[0i64; 5]`、`[false; N]`、`[0.0; N]` 在常量求值里被压成 `GlobalInit::Zero`（`zeroinitializer`）；一旦 `z[3] + z[4]`、`for x in [0; N] { s += x }` 取出元素参与算术/比较，`Zero` 不是 `Int(0)` → 报「常量算术/位运算的操作数不是整数常量」。**取元素时必须按元素类型还原零值**（`const_zero_value`：Int→`Int(0)`、Bool→`Bool(false)`、Char→`Char('\0')`、Float→`Float(0.0)`；聚合/指针/枚举/结构体仍 `Zero`）。
- **坑 2**：`eval_const_expr` 的 `_ => "必须是常量"` 吞掉了 `HirExprKind::Index`（`a[i]`）；`eval_const_block` 里 `ForEach` 被显式拒绝。R20 新增 `eval_const_index`（基类型必须 `TyData::Array`；下标整数常量；有符号负值/越界 → `E-UNSUPPORTED`「const fn 的下标越界（下标 X，长度 N）」；常量字面量越界在 checker 已报 `E-INDEX-OOB`）与 `ForEach` 数组迭代（局部/`const`/字面量/全零/嵌套数组；每轮扣 `loop_fuel`；`break`/`continue`/`return` 同整数 for）；切片/Vec 在常量求值里没有值表示 → 显式拒绝。
- **边界**：下标/字段**赋值**仍拒（R12 边界不变）；结构体字段**读**（`s.f`）自 R21 起支持（P-37）；`const fn` 长度位置（resolve 未接）、字符串/非零指针初值、位域 OQ-U-05、const 泛型 OQ-U-06 仍缺。
- **测试联动**：旧负例 `foreach.man` 移除（数组 for-each 已支持）；新增 `index_oob.man`（`a[n]`，n=2、长度 2 →「const fn 的下标越界」）；新正例 `const_fn_local_arrays_index_and_foreach_run`（`ARRAY_SRC`：const 数组/局部数组/嵌套/break-continue/`pick(i)`/`[0;N]`；`--check`+`--run`）；`const_fn` 5→6 测试。
- **证据**：`docs/l9.5/gl-11a-const-fn-arrays-2026-12-19.md`、21 §270、05 const fn 行、17/22/三环 R20 注、手册 const fn 限制。

## P-35 `const fn` 递归不是「没有递归」，而是「深度 32 + 调用预算 1024 双封顶」；死递归报「嵌套过深」不是栈溢出（2026-12-19 主线 R19）

- **坑**：R11/R12 把递归用 `fn_stack.contains` 一刀切拒绝；但 `eval_const_call` 本来就有 `CONST_FN_MAX_DEPTH=32` 深度上限与 `CONST_FN_BUDGET=1024` 调用预算（递归调用同样递减 fuel、压 `fn_stack`/`frames`），所以自递归/互递归只需**删掉 contains 拒绝**，由双封顶保证终止；不需要新机制。**别把递归当新特性重写求值器**。
- **语义**：`fact(10)`（11 层/11 次）、`fib(10)`（~177 次/11 层）、`is_even`/`is_odd` 互递归可求值；`down(40)`（41 层）与无基例 `rec` → `E-UNSUPPORTED`「const fn 调用嵌套过深（上限 32 层）」；循环内反复调用 1025+ 次 → fuel 用尽（文案已改「递归也计入该预算」）。**递归不改变运行期语义**：`const fn` 运行期仍普通函数。
- **测试联动**：R12 负例 `recursion.man` 由「递归调用暂不支持」改「嵌套过深」；新增 `recursion_depth.man`；新正例 `const_fn_recursion_is_bounded_and_runs`（`RECURSION_SRC`，`--check`+`--run`）；`const_fn.rs` 测试 4→5。
- **未做（R20 后更新）**：`const fn` 结果进数组长度（resolve 层未接）、`unsafe`、切片/Vec for-each、字段/下标赋值、结构体字段读仍明确拒绝；**R20 起局部/`const` 数组下标读与数组 for-each 已支持**（P-36）；深度上限 32 是既有值，若需更深递归须同时评估/放开深度与 fuel（不在 R19）。
- **证据**：`docs/l9.5/gl-11a-const-fn-recursion-2026-12-19.md`、21 §269、05 const fn 行、17/22/三环 R19 注、手册 const fn 限制。

## P-34 GAP-03 剩余三块不可凭实现猜：`Shared<&T>`/线程锁/Vec owned move+流敏感 → OQ-U-07/08/09（2026-12-19 主线 R18）

- **坑**：GAP-03 剩余项直接写会变成「实现反推规范」：(1) `Shared<&T>` 需要生命周期（v1 无生命周期，NLL/GL-11b 未做）；(2) 线程/`SpinLock`/`Mutex`/`Once`/SMP/litmus/HB 借用/优先级/锁序需要**用户泛型 GL-04b**（`SpinLock<T>`/`Mutex<T>`/`Once<T>` 是泛型类型）与调度器/host std/SMP AP 启动，且 23 §4.6 SYN-4..7 只有目标语义、无 API 形状；(3) `Vec` owned 元素 move（`v[i]`/消费式 for-each）与条件分支流敏感 move 需要 **tombstone/drop flags + 路径敏感 move 分析**（当前 flow-insensitive，条件分支部分 move 会泄漏该字段——R14 已知边界）。
- **R18 处理**：登记 **OQ-U-07/08/09**（19 §4.11）+ 设计评审 `docs/l9.5/gap-03-remaining-oq-2026-12-19.md`；给出选项/推荐/前置/验收与「暂不实现」边界；R18 实际代码只做 `vec_retain` 纯数据元素放行（安全、无设计争议，见 P-33/R18 证据）。**不把 OQ 当已实现**：GAP-03 仍 🟡。
- **注意**：`Shared<&T>` 暂用 `Shared<*mut T>` + 显式同步；线程/锁在 GL-04b 落地前不写半成品 API；owned `Vec` 元素用 `vec_pop`/`vec_remove`/`vec_swap_remove` 显式移出；条件分支 move 泄漏用「避免在分支内移动后依赖外层自动 Drop」/显式 `drop` 规避，等 drop flags 方案。
- **证据**：`docs/l9.5/gap-03-remaining-oq-2026-12-19.md`、19 §4.11、21 §268、22 GAP-03。

## P-33 元素复制判据是「无所有权纯数据」不是 `is_copy`：for-each / `Vec` 下标 / 切片 / `vec_get` / `vec_retain` 共用 `element_copyable`（2026-12-19 主线 R17/R18）

- **坑**：R15 起 for-each/`v[i]`/`v[a..b]`/`vec_get` 用 `is_copy(元素)` 判「复制是否安全」；纯数据枚举/含枚举结构体 `is_copy=false`（枚举恒 false）→ 无堆所有权的值被误拒（`Vec<Color>` 下标、`for c in v`、`v[0..1]`、`vec_get` 全 `E-UNSUPPORTED`），而数组下标/`vec_set`/`vec_pop` 本来就可——不一致。**别用 `is_copy` 当安全判据**：枚举非 Copy 只为防复制丢变体，不等于有所有权。
- **修**：`l-hir/src/check.rs` 新 `element_copyable(types, ty, depth)` = `is_copy`（含引用/裸指针/fn/闭包 env Copy/dyn）**或**纯数据聚合（`Struct`/`Enum`/`Array`/`Tuple` 逐字段递归；`CriticalSection` 特判拒绝；`String`/`Vec`/`Shared`/`Cap`/`Atomic`/`Volatile`/`Mmio` 落 `_ => false`；深度 ≤16）；用于 5 处（R17）：for-each、`Vec` 下标（`Vec`/`&Vec` 两处）、`v[a..b]`、`vec_get`；**R18 扩到第 6 处 `vec_retain`**（谓词 `fn(T)->bool`；`Vec<Color>`/`Vec<Wrap>`/`Vec<Msg>` 运行通过；`Vec<String>`/`Vec<Bad>` 仍拒）。**未扩展**：`vec_sort`/`vec_contains`/`vec_position` 白名单（无枚举比较/排序语义）、`is_copy(Enum)` 仍 false；`Vec<String>` 等含所有权元素仍拒（下标/for-each/切片/vec_get）；文案保留「不是 Copy」关键词以免破既有断言。
- **语义**：放行路径都是**按值复制**（`VecGet`/`Index`/`for-elem` 拷贝）；纯数据聚合无堆资源、`drop` 被 `E-DROP-COPY` 拒绝，复制/整值写不产生第二所有者；for-each 绑定只读拷贝（`let d = c` 可读，改写 `E-ASSIGN-IMMUTABLE`，`drop(c)` `E-DROP-COPY`）；`v[0] = Color::Green` 写枚举可经下标（可变性/借用照常检查）。
- **测试联动**：R15 `foreach_ownership.rs` 删 `Vec<Color>` 负例（R17 起允许）；R16 `shared_enum.rs` 的 `[Color;2]` for-each 由「应拒」改「应通过」；新 `crates/lanc/tests/enum_elements.rs` 3 项（正例运行含 `v[0]` 读写/切片/`vec_get`/`Wrap`；7 个含所有权负例；`vec_sort`/`vec_retain`/改写边界）。
- **证据**：`docs/l9.5/gap-03-pure-data-elements-2026-12-19.md`、21 §267。

## P-32 `Shared<T>` 纯数据枚举：放行看「有没有堆所有权」，不是 `is_copy`；QEMU 才验 CS 令牌路径（2026-12-19 主线 R16）

- **坑**：`is_copy(Enum)=false`（避免复制丢变体信息），但纯数据枚举没有堆所有权；`Shared<T>` 判据是**递归纯数据**（`shared_value_ok`），不是「Copy」标签。若直接用 `is_copy` 判定会把 `Color`/`Msg(i64)`/`Option<i64>`/`Result` 全部误拒；若只看顶层枚举不递归载荷，会放行 `Bad { B(String) }` → 双 free。
- **修**：`crates/l-hir/src/check.rs::shared_value_ok` 加 `TyData::Enum(id)` 臂：所有变体载荷字段递归 `shared_value_ok`（unit 变体自然通过）；`String/Vec/Ref/Atomic/CriticalSection` 经递归或 `_ => false` 仍拒。lower 用通用 `VolatileRead/Write`，codegen 按 `llvm_ty` 发 `load volatile %enum.N` / `store volatile %enum.N`——**无需改 MIR/codegen**；消息/help 更新为「纯数据 T（…/枚举；递归不含引用/String/Vec/Atomic/令牌）」。
- **注意**：① 枚举值在 `Shared` 外**仍非 Copy**（R15 for-each 仍拒 `[Color;2]`；`let b = a` 在 move 层因 `needs_drop(Enum)=false` 仍是位拷贝——v1 既有语义，与 Shared 无关）；② `Option::Some(7i64)` 无上下文报 `E-INFER-AMBIGUOUS`，用返回 `Option<i64>` 的 helper 或 `shared_write(o,&cs,Option::None)`（写值有期望类型）；③ `Shared` 内枚举读回是整值，`match`/字段/下标正常；④ 运行时只能在 QEMU（`critical_section_enter` 在宿主 user-mode 会执行 `cli` → 非零退出；`--check`/`--emit-ir` 可在宿主）。
- **回归**：新 `crates/lanc/tests/shared_enum.rs` 3 项（编译+IR `load/store volatile %enum.`+令牌门控/错写/错读/for-each 非 Copy；8 个非纯数据负例；QEMU `BLE` 读写一致）；证据 `docs/l9.5/gap-03-shared-enum-2026-12-19.md`、21 §266。

## P-31 for-each 只对 Copy 元素成立：非 Copy 要在 checker 拒绝，别让 lower/move_check 出假阳性（2026-12-19 主线 R15）

- **坑**：D63 `for x in xs` 是**元素复制、容器不消费**；对 `Copy` 元素正确，对非 Copy 元素复制所有权不安全。R15 前 lower 的数组/切片 for-each 会 `Assign <for-elem> = Use(index/tmp)`，move_check 按 owned move 把根（`tmp`/`<for-iter>`/数组参数）标 moved → 只读遍历也报 `E-USE-AFTER-MOVE: tmp`/`<for-iter>`，参数数组还报 `E-DOUBLE-DROP: a`；Vec<String> 只读偶然可跑但 `let t = s`/`drop(s)` 报 `<for-elem>` 已 move（误导）。**别只改 move_check**：非 Copy 的「只读别名拷贝」没有可表达的 MIR 所有权标记，允许它就会 `let t = s` 双 free。
- **修**：`l-hir/src/check.rs` 的 `HirStmt::ForEach` 在算出元素类型后判 `is_copy`：非 Copy → `E-UNSUPPORTED`（「元素类型 `X` 不是 Copy；v1 的 for-each 是元素复制…」+ 替代方案 help）；仍绑定循环变量避免连带 unknown-local。lower/move_check 未改（Copy 路径 MIR 不变；非 Copy 在 checker 止步）。
- **注意**：v1 **枚举恒非 Copy**（`is_copy(Enum)=false`）；R15 时 `Vec<Color>`/`Vec<Option<i64>>` for-each 会被拒，**R17 起纯数据枚举/结构体按无所有权放行**（见 P-33；含 `String`/`Vec` 的仍拒）；`&T`/`&str`/`&dyn Trait`/`&fn` 是 Copy（`Vec<&str>`/`Vec<&dyn Trait>` 可遍历）；`&mut T` 也 Copy（但循环变量不可变绑定，改写仍被拒）。owned 元素用 `for i in 0..len` + `vec_pop`/`vec_remove`；`v[i]` 非 Copy 本来就被拒（「下标暂只支持 Copy 元素」）。
- **回归**：新 `crates/lanc/tests/foreach_ownership.rs` 3 项（Copy 全形态运行；9 个非 Copy 形态 E-UNSUPPORTED 且无 E-USE-AFTER-MOVE/E-DOUBLE-DROP；owned 替代路径）；全仓/证据见 R15。
- **证据**：`docs/l9.5/gap-03-foreach-ownership-2026-12-19.md`、21 §265。

## P-30 字段级 move：lower 与 move_check 两处 moved 集合都要改路径键 + 剩余字段 Drop；同根不同字段赋值要按路径比较（2026-12-19 主线 R14）

- **坑**：`moved`/`dropped` 原先都是 `HashSet<u32>`（局部根）。只改 move_check 不改 lower → `let a = p.s` 后 lower 仍把整根 `p` 标 moved → 作用域末跳过 `drop(p)` → **剩余字段泄漏**（MIR 只有 `drop(_4)`，没有 `drop(_1.x)`）；只改 lower 不改 move_check → 第二个字段被误报 `E-USE-AFTER-MOVE`。两处必须同改。
- **修**：`MoveKey = (u32, Vec<String>)`（根 + 字段路径；空=整根；非 Field 投影退化根）。lower：`mark_place_moved`/`unmark_place`/`emit_remaining_drops`/`emit_field_drops`（结构体递归逆声明序；只对 needs_drop 字段发 Drop；用 `struct_def`+`field_offset`）；release 两处改调 `emit_remaining_drops`。move_check：`place_key`/`paths_overlap`/`is_moved`/`mark_place_moved`/`unmark_place`；Drop 祖先→`E-DOUBLE-DROP`、仅子孙→`E-USE-AFTER-MOVE`；Assign 字段重初始化允许并清子树；Call/Aggregate/VecPush/VecSet/VecInsert 按**地点值类型**判 owned（否则 `takei(p.n)` 的 i64 字段因根含 String 被当 owned 搬根）。
- **细节**：`let a = p.s; let b = p.x` 合法；`p.s = q.t`（同根不同字段）要按 `move_key` 比较而非 `p.local != target.local`（否则 `q.t` 不标 moved → 作用域末又 Drop 一次/泄漏）；`StorageDead` 清根子树；`transfer` 并集 `extend(out.iter().cloned())`（MoveKey 非 Copy）。
- **保留边界**：显式 `drop(p.s)` 仍 `E-DROP-REF`（checker 只允许直接局部变量）；条件分支里的部分 move 与根级 move 一样流不敏感（假分支会泄漏该字段——既有同类限制）；`Index`/`Deref` 退化根；`Vec` 元素级 move/泛型 move 未做。
- **回归**：`crates/lanc/tests/field_moves.rs` 3 项（部分 move MIR 剩余 Drop + 嵌套；独立字段/重初始化/Copy 字段调用；7 个边界负例）；`l-borrow` 6/6；全仓/证据见 R14。
- **证据**：`docs/l9.5/gap-03-field-moves-2026-12-19.md`、21 §264。

## P-29 `&dyn Trait` 进字段/payload 要 trait 表先就绪；`Callee::Dyn` 的 arg0 是 data 指针不是 owned move（2026-12-19 主线 R13）

- **坑①**：`run()` 里 `resolve_traits` 原先在**填字段/枚举 payload 之后**才调；`lower_type` 的 `Dyn` 分支要查 `trait_ids` → `struct H { op: &dyn Op }`/`enum E { A(&dyn Op) }`/`Option<&dyn Op>` payload 报 `E-TYPE-UNKNOWN：找不到 trait`，而形参/局部正常（它们在函数体阶段才 lower）。**修**：`resolve_traits` 前移到 predeclare 之后、填字段之前（只依赖已 predeclare 的类型名 + const_asts；trait 声明可后置）。**不要**把 trait 名登记和签名解析拆太散；若以后 trait 签名支持前向/自引用 `&dyn`，再在 `resolve_traits` 内做“先登记名字、后解签名”的两遍。
- **坑②**：`v[0].run(1)`（`Vec<&dyn Trait>`）误报 `E-DOUBLE-DROP` 的根因不在 borrow 借用检查，而在 **move_check**：动态分派 lowering 生成 `call vtable[slot](copy _v.ptr.*[i x 16].vtable)(copy _v.ptr.*[i x 16].data, …)`，`Callee::Dyn` 的**第 0 个实参是接收者 data 指针**（借用语义）；旧 `user_call` 把 `Callee::Dyn` 的实参都按“用户函数按值传参 owned move”处理 → 根 `_v`（`Vec<&dyn Trait>`，needs_drop）被标 moved → 函数末 `drop(_v)` 假阳性。**修**：`Callee::Dyn` 不进 `user_call`；arg0 只 `check_operand`（不标 move），其余实参仍按 owned move（方法自己的按值参数语义不变）；真 `drop(s); drop(s)` 仍报 `E-DOUBLE-DROP`。**调试法**：临时给 `main.rs` 的 `check_moves` 加 `MAN_SKIP_MOVE_CHECK` 旁路跑 `--emit-mir` 看 MIR（记得改回；别提交旁路）。
- **边界**：`&dyn Fn` 字段/索引调用 `hh.cb(2)`/`vh[0](2)` 仍报 `E-RESOLVE-NOT-CALLABLE`——调用语法只支持函数名/局部闭包/`&dyn Fn` 变量名（先 `let cb = hh.cb`）；这是语法边界，不是类型系统缺口。
- **回归**：新 `crates/lanc/tests/dyn_storage.rs` 3 项（字段/枚举 payload/`Option<&dyn Op>` payload/前向 trait；`Vec<&dyn Trait>` 元素方法调用；真 double drop 仍拒）；`l-borrow` 6/6；全仓/证据见 R13。
- **证据**：`docs/l9.5/gl-11a-dyn-storage-2026-12-19.md`、21 §263。

## P-28 `const fn` 循环/赋值：控制流要抽 `ConstFlow`、循环迭代要独立 fuel、for 变量不要每轮 push（2026-12-19 主线 R12）

- **坑**：R11 的 `eval_const_block` 返回 `Option<GlobalInit>`（只表达 return），加 `while`/`loop` 后必须区分 `break`/`continue`/`return`/normal → 抽 `ConstFlow { Normal, Return, Break, Continue }`；`+=` 不能只写 `+=` 逻辑→`eval_const_binary(*op, place, value, place, …)`（`place.ty` 必须 Some，`Local` 求值读当前帧）；`for` 循环变量若每轮 push 帧会无限增长 → `const_bind_loop_local` 首次 push/之后覆盖；循环不调用 `const fn` 时不消耗调用 fuel → 需要独立**循环迭代 fuel**（4096），否则 `while i<100000` 会跑很久；`for-each` 不是整数范围（`ForEach`），`for` 非整数会被 checker 先拦。
- **处理**：`ConstFlow` + `eval_const_fn_body/block/stmt` 改返回 flow；`while`/`for`/`loop` 每轮扣 `loop_fuel`；`Assign/AssignOp` 仅 `HirExprKind::Local`（字段/下标/解引用显式报错）；`break`/`continue` 在 fn 顶层报错「只能出现在循环里」；`for-each`/`unsafe`/`unchecked` 显式 `E-UNSUPPORTED`；递归仍显式拒绝；调用 fuel=1024 与循环 fuel=4096 分开、每次 const/static 初值求值独立重置。
- **回归**：`crates/lanc/tests/const_fn.rs` 4 项——新增 `const_fn_loops_assignments_and_fuel_run`（`sum_while`/`fact`/`sum_for`/`find_first`/`with_break`/`sum_assert`）；R11 的 `loop.man`/`assign.man` 负例已改为支持（删除），新增 `loop_fuel`（`while i<100000`）、`loop_forever`（`loop{}`）、`assign_index`、`foreach`、`break_outside` 边界；递归/fuel 1024/嵌套过深/非 const 调用仍测。
- **证据**：`docs/l9.5/gl-11a-const-fn-loops-2026-12-19.md`、21 §262。

## P-27 `const fn`：`const` 关键字 lookahead、`else` 在 HIR 是 `if true`、旧诊断子串要保留（2026-12-19 主线 R11）

- **坑**：① `const fn` 与 `const NAME: T = ...` 共用 `const` 前缀：parser 的 `Const` 分支必须先看 `peek_at(1) == Fn`；`starts_fn()` 也要认 `Const+Fn`。② `else { ... }` 在 AST 里被解析成 `Stmt::If { cond: Bool(true), then: block, otherwise: None }`，常量求值 `if/else` 要按“`if true` 块”处理。③ checker 的 `E-MISSING-RETURN` 对 `if … { return a } else { return b }` 仍报“没有 return”（既有行为，与本轮无关）→ `const fn` 测试用早返回 `if flag { return a }; return b`。④ 常量求值器原来只带 `types/consts/stack`；`const fn` 需要 `fns`、局部帧、递归栈、fuel → 引入 `ConstEvalCtx`（`visiting`/`fn_stack`/`frames`/`fuel`）；`lower_const`（函数体里读 `const`）也要能展开 → `FnBuilder` 加 `fns`。⑤ 旧负例/测试断言“函数调用不是常量”子串 → 非 `const fn` 的错误保留该子串（`函数调用不是常量（\`x\` 不是 \`const fn\`）`）。
- **处理**：parser 在 `Const` 声明分支前加 `const`+`fn` lookahead；`FnDecl/HirFn` 加 `is_const`；`eval_const_call` 仅展开 `Callee::Fn` 且 `is_const`，递归/深度（≤32）/fuel（1024 次调用）显式报错；`eval_const_block/stmt` 支持 `let`/`return`/`if`/`else`/`Semi(assert)`，循环/赋值/unsafe/break/continue 显式 `E-UNSUPPORTED`；运行期/代码生成不变（`const fn` 是普通函数）；`ConstEvalCtx::new()` 要设 `fuel=1024`（`default()` 为 0 会立刻“超出 fuel”）。
- **边界**：`const fn` 结果**暂不能用于数组长度/重复次数**（resolve 长度求值无函数调用，仍 `E-UNSUPPORTED`）；`const fn` 声明本身不强制“体内只调 const fn”（只在常量求值/运行期用时判）；`const unsafe fn`/`impl` 内 const 方法未支持。
- **回归**：`crates/lanc/tests/const_fn.rs` 3 项（含动态生成 40 层深度链、2047 次调用 fuel 树）；`const_assert`/`const_eval_ops` 等旧套件回归；`grammar-samples.json` G-S-36..38；05 §4.1.1 同步。
- **证据**：`docs/l9.5/gl-11a-const-fn-2026-12-19.md`、21 §261。

## P-26 长度上下文的内建泛型（Option/Result）实例：不在 type_names，但有缓存布局，必须一起 refresh（2026-12-19 主线 R10）

- **坑**：`Option<T>`/`Result<T,E>` 是内建泛型**枚举实例**（`TyData::Enum`），不在 `type_names`（用户名义类型表）；其布局在实例化时按当时字段缓存。R9 的 `ensure_nominal_ready` 见 `nominal_name(t) == None` 就 `return false` → `size_of::<Option<i64>>()` 在数组长度里报「无法确定」；更隐蔽的是 `Option<After>`（前向）会读到 After 未填/未刷新时的旧布局（0/错值）。
- **处理**：`ensure_nominal_ready` 里 `nominal_name(t)` 为 `None` 不再直接失败，而是视为内建泛型实例：记入 `refresh_ids`，仍按值遍历其字段（类型实参），DFS 后与用户 `type_names` 一起反复 `refresh_nominal` 到稳定（上限 `ids.len()+refresh_ids.len()+1`）；`Struct` 分支同样处理（对称，防未来内建泛型结构体）。自引用/环仍由 `filling_types` 拦截 →「无法确定」。
- **教训**：判断“名义类型是否已就绪”不能只看用户符号表；泛型实例的布局是缓存值，必须纳入 refresh 集合；`None` 不等于 illegal，要区分“内建实例”与“未知/循环”。
- **回归**：`crates/lanc/tests/layout_generic_len.rs`（3 项：Option/Result/Vec/嵌套/前向/枚举载荷/重复/const 前向 + 5 负例）；`layout_in_len.rs`/`layout_builtins.rs` 各 3 项回归。
- **证据**：`docs/l9.5/gl-11a-layout-generic-2026-12-19.md`、21 §260；设计缺口见 19 §4.10（OQ-U-05 位域 / OQ-U-06 const 泛型）。

## P-25 布局内建进数组长度：resolve 期长度求值要按需填目标/刷新布局；自引用/循环必须报错（2026-12-19 主线 R9）

- **坑**：R3/R4 的数组长度在 resolve 阶段求值（早于 `recompute_nominal_layouts`）；R8 因此把长度里的 `size_of`/`align_of`/`offset_of` 直接拒绝。若在长度里直接 `layout_of` 未填/未刷新的结构体 → 静默 0 布局/错长度（违反“禁止静默错值”）。
- **处理**：`Resolver` 保存 struct/enum 声明 AST + `filling_types` 标记；长度求值遇到布局内建 → `ensure_nominal_ready`：按值 DFS 目标（Array/Tuple/Volatile/Mmio/Shared/Closure env/Struct/Enum），未填的用保存的 AST 调 `fill_struct_decl`/`fill_enum_decl` 按需填；**正在填 → false**（报错）；再对已填且非正在填的名义类型反复 `refresh_nominal` 到稳定；最后 `layout_of`/`field_by_name`。自引用/互相依赖 → `E-UNSUPPORTED`「无法确定」；**前向引用可用**（`struct Fwd { d: [u8; size_of::<After>()] }` 写在 `After` 前）。
- **边界**：`offset_of` 非结构体/未知字段在长度上下文由长度求值器统一映射 `E-UNSUPPORTED`（非长度表达式路径仍 `E-TYPE-MISMATCH`/`E-FIELD-UNKNOWN`）；`fill_*` 正常路径也要维护 `filling_types`；按需填会改变“先填哪个”的顺序，但布局只由字段最终类型决定（前向/全量填完后一致，`recompute_nominal_layouts`/`detect_value_cycles` 保留）。
- **回归**：`crates/lanc/tests/layout_in_len.rs` 3 项（`Fwd` 先于 `After`、`SelfRef`/互依赖、寄存器布局 26 断言）；`layout_builtins.rs` 2 个旧负例迁正；`grammar-samples.json` G-S-35。
- **证据**：`docs/l9.5/gl-11a-layout-in-length-2026-12-19.md`、21 §259。

## P-24 布局内建（size_of/align_of/offset_of）：上下文内建词 + 唯一布局来源；数组长度上下文要等 resolve 布局稳定（2026-12-19 主线 R8）

- **设计/坑**：`size_of::<T>()` 的 `::<` 不是普通路径（parser 的 Ident 分支见到 `::` 会走 `Variant`）；`offset_of(T, field)` 第一个参数是类型不是值；`Format` 在 `layout_of` 会 panic 且不可命名；R3/R4 的数组长度在 resolve 提前求值，但布局要等 struct 字段填充/前向引用重算后才稳定 → 直接把 `size_of` 放长度上下文会得到错长度。
- **处理**：parser 在 Ident 后仅对 `size_of`/`align_of` + `::<` 走 turbofish，对 `offset_of` + `(` 按 `(Type, Ident)` 解析（新 EBNF `LayoutExpr` 第 65 条；三者进 `grammar_contract` 的 `CONTEXT_WORDS`，不是关键字）；AST `Expr::Layout` → HIR `HirExprKind::Layout`（resolve 定型）→ checker 恒 `usize` + 校验字段/结构体 → lower `const_layout_value` 只调 `layout_of`/`field_by_name`（`Format` 显式拒绝）；长度上下文（`infer_len_expr_ty`/`eval_len_value`）显式 `E-UNSUPPORTED`（R9 再做顺序/延迟求值）。
- **教训**：新语法若复用 `Ident` 开头，先看 parser 的 `::`/`(` 分支会不会抢走；`layout_of` 对 `Format` panic，任何用户可达的类型入口都要先守卫；长度位置的常量求值在 resolve，涉及布局必须证明布局已稳定（前向引用会错值）。
- **回归**：`crates/lanc/tests/layout_builtins.rs`（3 项，含 packed/align/Option/数组/指针/unit 与 11 负例）；`grammar_contract`（4 项；05 §4.1.1 逐字同步）；`l-frontend` contract（码表 100/关键字 27）。
- **证据**：`docs/l9.5/gl-11a-layout-builtins-2026-12-19.md`、21 §258。

## P-23 编译期断言 `const _: () = assert(cond)`：`const _` 匿名常量要跳过名字表；断言失败用专用码（2026-12-19 主线 R7）

- **设计/坑**：06 §方法 C 目标形态是 `const _: () = assert(...)`，但 `const _` 会被 resolve 当普通常量名（重复定义 `E-RESOLVE-DUPLICATE`），`assert` 在常量求值里会走到「函数调用不是常量」；`assert` 是**既有运行期内建（BI-26）**，不是新语法/新关键字/新内建。
- **处理**：resolve 对 `const _` 跳过 `consts`/`const_asts` 登记与重复检查（`HirConst` 仍保留供 lower 校验；允许重复；`_` 不可读）；lower `eval_const_expr` 增 `HirCallee::Assert` 分支（`eval_const_assert`：仅 1 个 bool 条件；真 → 占位 `Zero`；假 → 以「编译期断言失败」为前缀的错误）；`const`/`static` 校验点用 `const_err_is_assert_failure` 映射为 `E-ASSERT-FAILED`（诊断码 100），其余仍 `E-UNSUPPORTED`。parser/`()` 类型/`_` 名字都无需改（`()`→`Type::Tuple([])`；`_` 已是 Ident）→ **无 EBNF 改动**。
- **边界**：条件方言 = 现有常量表达式（整数/浮点/char/bool 运算与比较、`const` 引用、`as`）；`size_of`/`align_of`/`offset_of` 未实现（设计目标 `assert(size_of::<S>() == 24)` 还不能写；布局断言仍靠测试）；编译期 assert 不支持消息参数；运行期 `assert`（函数内）不变。
- **回归**：`crates/lanc/tests/const_assert.rs`（3 项）、`docs/l2/diagnostics.md` 码表、`l-frontend` contract（码表 ↔ docs 双向）、18 章 §3.0（`scripts/gen-diag-list.ps1` 重生成；**ps1 要保留 BOM**）。
- **证据**：`docs/l9.5/gl-11a-const-assert-2026-12-19.md`、21 §257。

## P-22 枚举 LLVM 类型必须与 `layout_of` 严格一致；枚举全局初值 = tag + payload 字节 + 对齐标记（2026-12-19 主线 R6）

- **坑**：`%enum.N = type { i32, [round_up(size-4, align) x i8] }` 对 `Option<i64>` 是 20 字节/align 4，而 `layout_of` 是 16/align 8 → 含枚举的数组/结构体 LLVM 步长/字段偏移与手算布局不一致（`static mut S_OPTS: [Option<i64>; 3]` 的 `S_OPTS[2]` 读到错值）；全局初值若少写对齐标记字段，clang 报 `initializer with struct type has wrong # elements`。
- **处理**：`ty.rs` 发 `{ i32, [size-4 x i8], [0 x i64/i128] }`（align 4/8/16；payload 区固定字节 `4..size`）；`emit.rs` 枚举初值 `{ i32 tag, [P x i8] 字节/zeroinitializer, [0 x i64/i128] zeroinitializer }`；`init_const_bytes` 按布局写 tag/载荷（小端；数组步长、结构体字段偏移、`enum_payload_field_offset`、嵌套枚举递归）；`layout_of` 不变。初值统一 `GlobalInit::Aggregate([Int(tag), payload…])`（`eval_const_enum_variant`）。
- **教训**：给新类型加全局初值/LLVM 类型前先对照 `layout_of`；LLVM 结构体大小/对齐由字段类型决定，`[N x i8]` 对齐只有 1，必须用零长高对齐数组补；含新类型的数组/结构体不能只看单值测试。
- **回归**：`crates/lanc/tests/const_enum.rs`（含 `S_OPTS[2]`）、`checks::repr_align_on_enum_reaches_codegen`、全部 const 系、`l-types`/`l-codegen-llvm`。
- **证据**：`docs/l9.5/gl-11a-const-enum-2026-12-19.md`、21 §256。

## P-21 嵌套聚合 `const` 读：`ConstValue` 只有标量，内层聚合必须物化到临时局部（2026-12-19 主线 R5）

- **坑**：`Operand::Constant(ConstValue)` 只能表达标量；嵌套 `GlobalInit::Aggregate` 不能直接当字段常量塞进去。`const_value_rvalue` 之前是 `&self` + 单层，无法 emit 内层聚合。
- **处理**：`const_value_rvalue(&mut self)` 递归；字段/元素用 `const_field_operand`：标量 → `Operand::Constant`；**嵌套聚合** → 递归 `const_value_rvalue` + `new_live_temp` + `Assign` + `Operand::Copy`（与嵌套字面量 `lower_operand` 同模式）；外层 `aggregate()`；`Zero` 递归展开。`TyData` 先 clone 再 match，避免持有 `self.types` 借用时调用 `&mut self`。
- **边界**：指针/枚举/元组等 `const` 读仍 `E-UNSUPPORTED`（不静默）；`--check` 含 MIR 降级，读取边界在 `--check` 可见。
- **回归**：`crates/lanc/tests/const_nested_read.rs`（3 项）、`const_static.rs`（嵌套负例→指针读负例）。
- **证据**：`docs/l9.5/gl-11a-const-nested-read-2026-12-19.md`、21 §255。

## 使用方式

1. 开工先读本文件 + `HANDOFF.md` + `status/manifest.json`；
2. 修 P0/P1 时先写失败用例；
3. 修完把回归测试名补到对应条目；
4. 端到端证据写进 21 章（带日期/commit）或 `docs/l7/`；
5. 不把“本地绿”当“CI 绿”。
