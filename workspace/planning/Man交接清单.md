# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 222 轮已收口**（项目 **80/80 额度用尽**；goal 第 **9/10** 轮；**自动轮次停止**）。
> **恢复需用户续期/新决定；之后从第 223 轮开始。**
> **80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`**（前一快照：`final-audit-2026-12-17-70.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 222 轮**（项目 **80/80**；额度用尽；自动轮次停止）：**自引用结构体指针真实 DIE + DAP `*<路径>` 解引用**。
  - `emit.rs`：结构体分支先预留并登记 `cid`（`struct_ids.insert(name, cid)`）；字段里的自引用/互递归指针立即指向它（LLVM metadata 前向引用，`llvm-as` 验证）；成员 DIE 收集后一并推入；字段不可表示时保留已成功字段发 partial 结构体（不假装缺失字段）；`Node.next`=`Node *`（不再 `void *`）；
  - `dap.rs`：`evaluate *<目标>` 支持局部名或成员/下标路径——`*h.p`、`*node.next` 先 `eval_path` 求指针值/类型再 `typed_value_at`；非指针（`*pt`）/`void *` 明确报错；`type EvalVal=(String,String)` 修 clippy `type_complexity`；`path` 不再对带 `*` 整串求值；
  - 回归 `dap_derefs_aggregate_pointers`（221 测试更新：`node.next`=`Node *`、`*node.next`→`Node { val: 1, next: 0x… }`）、`dap_derefs_pointer_paths`（新：`h.p`=`Point *`、`*h.p`=`Point { x: 5, y: 6 }`、`*pt` 报“不是指针”）、`debug_info_emits_aggregate_pointer_types`（更新：Node.next 断言 `Node *`）；
  - dap 26→**27**、checks 327、全仓 1287→**1288**；诊断码 99 不变；
  - **本地门（最终）**：exit 0 / **1288** / 93 行 / **405.6s**（含 Linux musl 交叉 check）；conformance 79.84s；探针 6.26s；DAP 27 测试 3.22s；test_cmd 14 测试 10.70s；checks 327+1 ignored 159.24s；**门后孤儿 0**；
  - **CI/release**：CI run `50185171224` **success**（Windows 1288 项全过 + Ubuntu 绿）；release run `50185171245` **success**（dev-latest Linux full **173,536,889 B**，digest `a179ab8d...` 与 SHA256SUMS-linux 一致）。
- **Defender 误报（本轮门失败两次）**：本机 Defender 把 `lanc --run` 生成的部分 `%TEMP%\lanc-<pid>\a.out` 判为 `Trojan:Win64/OfferLoader.DA!MTB`（ThreatID 2147980041，`os error 225`）；用户确认后在 Defender 允许，恢复；期间 `TEMP` 指中文目录导致 QEMU boot 串口为空 → 回退默认 TEMP；记录 `KNOWN_PITFALLS.md` P-16 与 `check.ps1` 注释。
- 报告：首跑（`7adedbb`）13 / 57.6s / 探针 3.96s / wall 65.02s；**收口重跑（`81d2163`）13 / 57.39s / 探针 2.67s / wall 63.04s**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`、21 §208；80 轮审计 `docs/l9.5/final-audit-2026-12-18-80.md`；代码基线 `81d2163`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目 **80/80**（额度用尽）；goal 9/10；**自动轮次停止**；恢复需用户续期/新决定（第 223 轮起）。
- 仍没做（本轮不假装）：`**pp`/`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式；`Vec<*const T>` 元素自动解引用；`lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标/`vec_get` 等；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（恢复后，第 223 轮起）

1. CI run `50185171224`（`81d2163`）已确认 **success**（Windows 1288 + Ubuntu）；release `50185171245` **success**；恢复后直接开始第 223 轮。
2. **额度状态**：项目 80/80 用尽 → **自动轮次已停止**；需用户明确“续期/继续”并给出新额度后，从第 223 轮开始（若延续项目编号；在清单/manifest 更新）；80 轮审计见 `docs/l9.5/final-audit-2026-12-18-80.md`。
3. **优先主线**：
   - P0 GAP-03/07/25；GAP-25 收尾（parser 完整等价性/Linux 全量/真机/独立验证/CI 证据）；GAP-24 剩余（`**pp`/复合表达式、`Vec` 各层前 8 项、payload、CFI/多帧、pause、跨平台）；
   - `lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标/`vec_get`；聚合 `==` 语义；`&mut str`；GL-11（a..k）；Windows 资产/Linux full。
4. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/`final_audit`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§208
- 门：`scripts\check.cmd`（基线 **1288 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–222 轮全绿（220 首次红→修复后绿）；`81d2163` CI `50185171224` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`81d2163` run `50185171245` **success**（dev-latest 173,536,889 B）；`9490467` run `50069926979` success（173,548,580 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起支持路径目标 `*h.p`/`*node.next`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）；非 ASCII 错误不崩溃。
- DAP 未做：`**pp`（指针的指针）仍 `void *`、`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`）；`Vec` 下标、`vec_get`/未来 `vec_insert`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 测试孤儿：第 189 轮根因已修；第 189–222 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 222 轮）

- 代码：`81d2163`（`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`、`scripts/check.ps1`、`KNOWN_PITFALLS.md`）；证据 `docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`、21 §208、80 轮审计 `docs/l9.5/final-audit-2026-12-18-80.md`。
- 本地门：exit 0 / **1288** / 93 result 行 / 诊断码 99 / 全门 405.6s（含 Linux musl 交叉 check）；conformance 13 / 79.84s；探针 8 / 6.26s；DAP 27 / 3.22s；test_cmd 14 / 10.70s；checks 327 + 1 ignored / 159.24s；**门后孤儿 0**。
- 报告：首跑 13 / 57.6s / 探针 3.96s / wall 65.02s；收口重跑 13 / 57.39s / 探针 2.67s / wall 63.04s / commit `81d2163`；groups 211/211 / ELF true / grammar 4。
- CI/release：`81d2163` CI `50185171224` **success**（Windows 1288 + Ubuntu），release `50185171245` **success**（dev-latest 173,536,889 B）。
- 账本：项目 **80/80**（额度用尽）；goal 9/10；**自动轮次停止**；恢复需用户续期/新决定（第 223 轮起）。
