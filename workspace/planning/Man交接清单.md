# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 208 轮已收口**（项目 **66/70**；目标第 **6/10** 轮；2026-12-17 续期 60→70；自动轮次已恢复）。
> 下一轮：**第 209 轮 = 67/70、目标 7/10**。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 208 轮**（项目 **66/70**；目标 **6/10**）：**`==`/`!=` 类型收紧**（修语义接受→codegen 非法 IR）。
  - 复现：`Point == Point` 通过 `--check`、`--run` 时 clang 报 `icmp requires integer operands`（String/枚举/数组同理）；此前 `binary()` 对 `Eq|Ne` 只判 `l == r`。
  - 修复：`check.rs` `Eq|Ne` 在两侧同型后要求 **整数/浮点/`bool`/`char`/裸指针/引用/函数指针/`!`**；结构体/枚举/数组/元组/切片/字符串/`Cap`/`Atomic`/trait object/闭包/`()`/`Format` → `E-TYPE-MISMATCH`（help 提示 `string_eq`/`string_eq_str`/`str_eq` 或逐字段比较；聚合相等未实现）。
  - 不放宽：不实现聚合/枚举/字符串 `==`；裸指针/引用相等仍 `icmp ptr` 可用。
  - 回归 `equality_rejects_aggregates_and_strings_before_codegen`：`Point`/`String`/`Msg`/`[i64; 2]` 四负例（`--check` exit 1 + `E-TYPE-MISMATCH` + “==/不支持”）；裸指针/引用相等正例 `--run` 返回 0；checks 320→**321**+1 ignored、全仓 1272→**1273**。
  - 规范：06 章 §4.2 运算矩阵/旧“潜在 P0”注记/G-06-15/OQ-22（按“禁止”关闭）；08 章 §4.2 二元行。
  - **本地门**：exit 0 / **1273** / 93 行 / **730.8s**（机器慢）；conformance 163.58s；探针 14.58s；DAP 21 测试 7.81s；test_cmd 11 测试 6.02s；checks 321+1 ignored 161.42s；**门后孤儿 0**。
  - **CI/release**：CI run `49971306282` **success**（Windows 1273 项全过 + Ubuntu 绿）；release run `49971306330` **success**（dev-latest Linux full **173,538,251 B**，digest `9ccb8921...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 95.43s / 探针 3.45s / wall 101.65s；**收口重跑 13 / 101.41s / 探针 3.63s / wall 107.49s / commit 43d39f2**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/equality-types-2026-12-17.md`、21 §194；代码基线 `43d39f2`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 66/70（剩 4 轮：209–212）；目标 6/10（剩 4 轮）；到 70 轮或真实阻塞再停。
- 仍没做（本轮不假装）：聚合/枚举/字符串 `==` 语义；函数实参隐式 `&String`→`&str`；`&mut str` 目标；DAP 剩余；`lanc test` 剩余；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 209 轮）

1. CI run `49971306282`（`43d39f2`）已确认 **success**（Windows 1273 + Ubuntu）；release `49971306330` **success**；直接开始第 209 轮。
2. **继续待修主线**（剩 4 轮：209–212）：
   - `lanc test` 剩余：失败消息（`assert_eq` 两侧值/消息）、参数化、shuffle、跨文件 fixture、自动 panic handler 注入；
   - DAP 剩余：嵌套 `Vec<Vec<T>>`、`evaluate` 数组元素结构体字段（`pts[0].x`）、payload 内嵌结构体/`Vec` 的逐层子 ref 与深路径、>32 数组第 32+ 字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台；
   - 编译器：聚合/枚举/字符串 `==` 语义（若要做需明确规则；当前明确报错）、函数实参隐式 `&String`→`&str`、`&mut str` 目标；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：剩 4 轮（209–212）；到 70 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`；历史：`21` 章 §162–§194
- 门：`scripts\check.cmd`（基线 **1273 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–208 轮全绿；Rust 固定 1.100.1；`43d39f2`（`49971306282`）**全绿**；`4716b05` CI `49949189467` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`43d39f2` run `49971306330` **success**（dev-latest 173,538,251 B）；`4e36074` run `49947386417` success（173,537,876 B）；`b8fe558` run `49943015998` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/失败消息、`assert_eq` 打印两侧值、字符串/聚合/枚举比较、shuffle、跨文件 fixture、自动 panic handler 注入。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（结构体/String 带子 ref，204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（`h.msg.0`/`v[0].0`，206 轮）、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：嵌套 `Vec<Vec<T>>`、`Vec` 展开仅前 8 项、payload 仅一层、`evaluate` 数组元素结构体字段（`pts[0].x`）、>32 数组第 32+ 字段、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）与 `&String`/`&mut String as &str`（207）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，聚合相等未实现）；函数实参隐式 `&String`→`&str`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍 `E-CAST-INVALID`/未做。
- 测试孤儿：第 189 轮根因已修；第 189–208 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 208 轮）

- 代码：`43d39f2`（`crates/l-hir/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/equality-types-2026-12-17.md`）；证据 `docs/l6/equality-types-2026-12-17.md`、21 §194。
- 本地门：exit 0 / **1273** / 93 result 行 / 诊断码 99 / 全门 730.8s；conformance 13 / 163.58s；探针 8 / 14.58s；DAP 21 / 7.81s；test_cmd 11 / 6.02s；checks 321 + 1 ignored / 161.42s；**门后孤儿 0**。
- 报告：首跑 13 / 95.43s / 探针 3.45s / wall 101.65s；收口重跑 13 / 101.41s / 探针 3.63s / wall 107.49s / commit `43d39f2`；groups 211/211 / ELF true / grammar 4。
- CI/release：`43d39f2` CI `49971306282` **success**（Windows 1273 + Ubuntu），release `49971306330` **success**（dev-latest 173,538,251 B）；`4716b05` CI `49949189467` success；`4e36074` CI `49947386661`/release `49947386417` success。
- 账本：项目已用 **66/70**（剩 4）；目标 6/10（剩 4）；下一轮第 209 轮 = 67/70、目标 7/10。
