# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 213 轮已收口**（项目 **71/80**；目标第 **1/10** 轮；2026-12-17 续期 70→80）。
> **⏸ 用户 2026-12-17 指示“本轮结束后先暂停” → 自动轮次暂停；继续后从第 214 轮 = 72/80、目标 2/10。**
> 70 轮审计：`docs/l9.5/final-audit-2026-12-17-70.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 213 轮**（项目 **71/80**；目标 **1/10**；续期 70→80 首轮）：**内建 `&str` 形参隐式 `&String`/`&mut String` → `&str`**。
  - 实测 `string_eq_str(t, &s)` 报 `E-TYPE-MISMATCH: string_eq_str 的第二参需要 &str，却得到 &String`；
  - `check.rs` 内建分支：`StringBuiltin::From`/`PushStr`/`EqStr`/`StrEq` 的 `&str` 实参 `infer` 后先 `coerce_ref_string_to_str` 再 `expect`（`str_eq` 两参循环）；复用 `StrFromString`（读 ptr/len、不分配）；无新 MIR/后端代码；
  - 回归 `builtin_str_args_coerce_string_refs`：`string_from(&s)`、`string_push_str(m, &mut s)`、`string_eq_str(t, &s)`、`str_eq(&s, &s)` → 返回 **7**；checks 323→**324**+1 ignored、全仓 1277→**1278**；
  - 06 章 C6-4/`str` 行、08 章 `as` 行补“内建 `&str` 形参”；
  - **本地门**：exit 0 / **1278** / 93 行 / **696.9s**（机器慢）；conformance 147.31s；探针 21.43s；DAP 22 测试 10.75s；test_cmd 12 测试 6.31s；checks 324+1 ignored 160.34s；**门后孤儿 0**；
  - **CI/release**：CI run `49988611160` **success**（Windows 1278 项全过 + Ubuntu 绿）；release run `49988611162` **success**（dev-latest Linux full **173,537,740 B**，digest `5c20f0fe...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 111.11s / 探针 6.5s / wall 120.81s；**收口重跑 13 / 97.61s / 探针 3.4s / wall 103.78s / commit f4b90d1**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/builtin-str-coercion-2026-12-17.md`、21 §199；代码基线 `f4b90d1`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 71/80（剩 9 轮：214–222）；目标 1/10（剩 9 轮）；**已按用户指示暂停**；继续后从第 214 轮。
- 仍没做（本轮不假装）：数组/元组字面量/其它内建实参强转；断言失败消息（两侧值）；参数化/shuffle/跨文件 fixture；DAP 剩余；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（恢复后第 214 轮）

1. **等用户说“继续”**；然后从第 214 轮（72/80；目标 2/10）开始。
2. CI run `49988611160`（`f4b90d1`）已确认 **success**（Windows 1278 + Ubuntu）；release `49988611162` **success**；无需再确认。
3. **继续待修主线**：
   - 编译器：数组/元组字面量元素、`vec_push` 等其它内建实参 `&String`→`&str`；聚合/枚举/字符串 `==` 语义；`&mut str` 目标；
   - `lanc test` 剩余：断言失败消息（`assert_eq` 两侧值）、参数化、shuffle、跨文件 fixture；
   - DAP 剩余：`Vec` 各层仅前 8 项、payload 仅一层、>32 数组后段、指针解引用、CFI/多帧、pause、跨平台；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
4. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 或其它文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
5. **额度**：续期 70→80；当前 71/80；剩 9 轮（214–222）；到 80 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`、`docs/l9.5/final-audit-2026-12-17-70.md`；历史：`21` 章 §162–§199
- 门：`scripts\check.cmd`（基线 **1278 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–213 轮全绿；Rust 固定 1.100.1；`f4b90d1`（`49988611160`）**全绿**；`55f5dce`（并行 AI docs(pure)）CI `49987987812` 收口时在跑（未复核）。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`f4b90d1` run `49988611162` **success**（dev-latest 173,537,740 B）；`676a448` run `49984136031` success（173,537,331 B）；`56331fc` run `49980646444` success（173,534,597 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）；**未做**：参数化、断言失败消息（两侧值）、字符串/聚合/枚举比较、shuffle、跨文件 fixture、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（206 轮）、**嵌套 `Vec<Vec<T>>`/`Vec<Struct>`（209 轮：元素类型递归发 DIE + retainedTypes 保留全部结构类型；`outer[0][1]`/`outer[1].len`/`pts[0].x`）**、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：`Vec` 各层展开仅前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 元素类型 `&str`/切片/闭包未验证、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210，函数/关联函数/方法）、构造器字段隐式（212，结构体/枚举/prelude 变体）、内建 `&str` 形参隐式（213，`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，聚合相等未实现）；数组/元组字面量/其它内建实参强转、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`。
- 测试孤儿：第 189 轮根因已修；第 189–213 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 213 轮）

- 代码：`f4b90d1`（`crates/l-hir/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/builtin-str-coercion-2026-12-17.md`）；证据 `docs/l6/builtin-str-coercion-2026-12-17.md`、21 §199。
- 本地门：exit 0 / **1278** / 93 result 行 / 诊断码 99 / 全门 696.9s；conformance 13 / 147.31s；探针 8 / 21.43s；DAP 22 / 10.75s；test_cmd 12 / 6.31s；checks 324 + 1 ignored / 160.34s；**门后孤儿 0**。
- 报告：首跑 13 / 111.11s / 探针 6.5s / wall 120.81s；收口重跑 13 / 97.61s / 探针 3.4s / wall 103.78s / commit `f4b90d1`；groups 211/211 / ELF true / grammar 4。
- CI/release：`f4b90d1` CI `49988611160` **success**（Windows 1278 + Ubuntu），release `49988611162` **success**（dev-latest 173,537,740 B）；`676a448` CI `49984135691`/release `49984136031` success。
- 账本：项目已用 **71/80**（剩 9）；目标 1/10（剩 9）；**已暂停**；继续后第 214 轮 = 72/80、目标 2/10。
