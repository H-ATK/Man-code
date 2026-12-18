# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 229 轮已收口**（项目 **87/90**；目标第 **7/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90；自动轮次运行中）。
> 下一轮：**第 230 轮 = 88/90、目标 8/10**；剩 3 轮（230–232）。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 229 轮**（项目 **87/90**；目标 **7/10**）：**GAP-25 conformance 扩面到 226 例**（+8 正例、+7 负例；全仓测试数不变 1297）。
  - 正例 +8（`vec_*` → aggregate；每个 `-O0/-O1/-O2/-O3/-Os` 五档 stdout 一致、退出码 0）：`vec_index_rw`（37）、`vec_ref_index`（20）、`vec_insert_remove_copy`（213）、`vec_insert_remove_owned`（6）、`vec_insert_growth`（28）、`vec_clear_owned_free`（`0 1`）、`vec_set_owned`（26）、`vec_insert_str_coerce`（9）；
  - 负例 +7（`--check` 必失败且 stderr 含预期码）：`vec_get_owned`/`vec_index_owned`/`vec_index_bad_index`（`E-UNSUPPORTED`）、`vec_insert_immut`/`vec_remove_bad_index`（`E-TYPE-MISMATCH`）、`cs_vec_insert_effect`（`E-CS-EFFECT`）、`use_after_vec_insert`（`E-USE-AFTER-MOVE`）；
  - 规模：正例 108（核心 47=39+8、a 31、b 30）、负例 118（核心 41=34+7、extra 77）、合计 **226**；分组 `capability=10 concurrency=39 borrow=20 abi=4 pattern=6 control=23 aggregate=49 tooling=19 type=56`、`226/226 min_total_met=True`；
  - 文档：`conformance-groups.json` 说明 211→226；`gap-25-compiler-coverage-plan` 补“第 229 轮扩面”行与计数；`conformance.rs` 头注释计数更新；
  - **本地门**：exit 0 / **1297** / 93 行 / **353.6s**（含 Linux musl 交叉 check）；conformance 13 / 63.98s；探针 8 / 2.60s；DAP 28 / 6.23s；test_cmd 14 / 4.31s；checks 335+1 ignored / 159.01s；**门后孤儿 0**；
  - **CI/release**：CI run `50225372008` **success**（Windows 1297 项全过 + Ubuntu 绿）；release run `50225372188` **success**（dev-latest Linux full **173,537,328 B**，digest `0e69fd1b...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`efa199d`）13 / 62.4s / 探针 2.85s / wall 67.21s / positive=108 negative=118 / groups 226/226；**收口重跑（`223ca65`）13 / 63.09s / 探针 3.1s / wall 69.36s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/conformance-expansion-2026-12-18.md`、21 §215；代码基线 `223ca65`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭；**GAP-25 仍未关闭**（扩面≠收尾）。
- 账本：项目已用 87/90（剩 3 轮：230–232）；目标 7/10（剩 3 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：DAP 复合表达式/`Vec` 各层/CFI/多帧/pause；`lanc test` 参数化/跨文件 fixture；`&&Vec<T>` 下标；`Vec` 切片 `v[a..b]`/`vec_iter`/`vec_reserve`；`vec_get` owned；聚合 `==` 语义；`&mut str`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾（parser 完整等价性/Linux 全量/真机/独立评审/H2 扩量）。

## 二、下一步做什么（第 230 轮）

1. CI run `50225372008`（`223ca65`）已确认 **success**（Windows 1297 + Ubuntu）；release `50225372188` **success**；直接开始第 230 轮。
2. **继续待修主线**（剩 3 轮：230–232）：
   - `lanc test` 参数化/跨文件 fixture；`assert`/`assert_eq` 自定义消息；
   - DAP：`(*pp).x`/`*p + 1`/`*h.p.x` 复合表达式、`Vec` 各层前 8 项、payload 仅一层、>32 数组后段、CFI/多帧、pause、跨平台；
   - `Vec` 后续：`&&Vec<T>` 下标、`Vec` 切片 `v[a..b]`、`vec_iter`、`vec_get` owned 设计、`vec_reserve`/`shrink_to_fit`、`vec_clear`/`vec_free` 特殊元素析构语义审计；
   - 编译器：聚合/枚举/字符串 `==` 语义；`&mut str` 目标；其它胖引用转换；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 80→90；当前 87/90；剩 3 轮（230–232）；到 90 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§215
- 门：`scripts\check.cmd`（基线 **1297 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–228 轮全绿（220 首次红→修复后绿）；`223ca65` CI `50225372008` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`223ca65` run `50225372188` **success**（dev-latest 173,537,328 B）；`e0dbc85` run `50222768411` success（173,536,724 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起路径目标；228 轮起连续 `*` 前缀逐层 `**pp`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）、指针链真实 DIE（228：`i64 *`→`i64 **`）；非 ASCII 错误不崩溃。
- DAP 未做：`(*pp).x`/`*p + 1`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/len/push/pop/get/set/clear/free/insert/remove`）；下标（223 值、224 `&Vec`/`&mut Vec`；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225 `vec_get` 非 Copy 拒绝、`vec_set` 析构旧值、`vec_pop` move；226 `vec_clear`/`vec_free` 逐个析构；227 `vec_insert`/`vec_remove` memmove + move 安全）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`Vec` 切片/`vec_iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；**GAP-25 未关闭**（parser 完整等价性/Linux 全量/真机/独立评审/H2 扩量未做）。
- 测试孤儿：第 189 轮根因已修；第 189–229 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 229 轮）

- 代码：`223ca65`（`crates/lanc/tests/conformance.rs`、`docs/l9.5/conformance-groups.json`）；文档：`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l9.5/gap-25-compiler-correctness-plan.md`、21 §215。
- 本地门：exit 0 / **1297** / 93 result 行 / 诊断码 99 / 全门 353.6s（含 Linux musl 交叉 check）；conformance 13 / 63.98s（226 例×五档）；探针 8 / 2.60s；DAP 28 / 6.23s；test_cmd 14 / 4.31s；checks 335 + 1 ignored / 159.01s；**门后孤儿 0**。
- 报告：首跑 13 / 62.4s / 探针 2.85s / wall 67.21s；收口重跑 13 / 63.09s / 探针 3.1s / wall 69.36s / commit `223ca65` / positive=108 negative=118 / groups 226/226；ELF true / grammar 4。
- CI/release：`223ca65` CI `50225372008` **success**（Windows 1297 + Ubuntu），release `50225372188` **success**（dev-latest 173,537,328 B）。
- 账本：项目已用 **87/90**（剩 3）；目标 7/10（剩 3）；下一轮第 230 轮 = 88/90、目标 8/10。
