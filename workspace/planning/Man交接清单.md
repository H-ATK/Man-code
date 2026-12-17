# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 216 轮已收口**（项目 **74/80**；目标第 **4/10** 轮；2026-12-17 续期 70→80；自动轮次运行中）。
> 下一轮：**第 217 轮 = 75/80、目标 5/10**；剩 6 轮（217–222）。
> 70 轮审计：`docs/l9.5/final-audit-2026-12-17-70.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 216 轮**（项目 **74/80**；目标 **4/10**）：**DAP `evaluate *p` 标量指针解引用**。
  - 第 177 轮起指针只显示 `T *` + 地址、`evaluate *p` 报“表达式语法错误”；本轮 `dap.rs` 新增 `pointee_type_of`（`T *`/`*T` → `T`；`void *` → `None`）；
  - `evaluate` 在字面量/局部/路径/表达式之前识别单层 `*局部名`：非指针 → 明确报“不是指针”；`void *`（聚合 pointee 仍 `void *`）→ 报“没有具体被指类型”；标量 pointee → 解析 `0x…` 地址并 `typed_value_at` 读值；
  - 回归 `dap_evaluates_pointer_deref`：`*p`（`*const i64`）→ **7**/`i64`；`*pp`（`*const Point` → `void *`）→ 明确报错；`*x` → 报“不是指针”；`p` 仍 `0x…`；continue → exitCode 8；`dap.rs` 单元测试补 `pointee_type_of`；dap 22→**23**、全仓 1280→**1281**；
  - 文件头“支持/没做”更新；更正：**元组字面量语法不存在**（仅 tuple 类型/内部闭包 env；`(1,2)` 是 `E-PARSE-TOKEN`），不是强转缺口；
  - **本地门**：exit 0 / **1281** / 93 行 / **490s**；conformance 91.96s；探针 3.26s；DAP 23 测试 8.78s；test_cmd 12 测试 1.98s；checks 326+1 ignored 160.95s；**门后孤儿 0**；
  - **CI/release**：CI run `50034233880` **success**（Windows 1281 项全过 + Ubuntu 绿）；release run `50034233854` **success**（dev-latest Linux full **173,544,329 B**，digest `a9022def...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 99.76s / 探针 3.71s / wall 106.57s；**收口重跑 13 / 97.07s / 探针 3.51s / wall 103.58s / commit 1470d6e**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/dap-pointer-deref-2026-12-17.md`、21 §202；代码基线 `1470d6e`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 74/80（剩 6 轮：217–222）；目标 4/10（剩 6 轮）；到 80 轮或真实阻塞再停。
- 仍没做（本轮不假装）：聚合 pointee 指针真实 DIE/`*pp`；`*p` 复合表达式；`lanc test` 断言失败消息；`Vec` 下标/`vec_get` 等；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 217 轮）

1. CI run `50034233880`（`1470d6e`）已确认 **success**（Windows 1281 + Ubuntu）；release `50034233854` **success**；直接开始第 217 轮。
2. **继续待修主线**（剩 6 轮：217–222）：
   - DAP：聚合 pointee 指针真实 DIE（`Point *` + baseType，注意自引用/递归类型）→ `*pp`；`*p` 复合表达式；`Vec` 各层前 8 项、>32 数组后段、`Vec` 元素类型 `&str`/切片/闭包、指针 Locals 直接显示解引用值（可选）；
   - `lanc test` 剩余：断言失败消息（`assert_eq` 两侧值）、参数化、shuffle、跨文件 fixture；
   - 编译器：`Vec` 下标 `v[i]`、`vec_get`/未来 `vec_insert` 等；聚合/枚举/字符串 `==` 语义；`&mut str` 目标；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 或其它文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 70→80；当前 74/80；剩 6 轮（217–222）；到 80 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`、`docs/l9.5/final-audit-2026-12-17-70.md`；历史：`21` 章 §162–§202
- 门：`scripts\check.cmd`（基线 **1281 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–216 轮全绿；Rust 固定 1.100.1；`1470d6e`（`50034233880`）**全绿**；`3afd59c` CI `50031674303` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`1470d6e` run `50034233854` **success**（dev-latest 173,544,329 B）；`3f8c4fb` run `50029873150` success（173,544,411 B）；`558b2db` run `50024952597` success（173,530,017 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）；**未做**：参数化、断言失败消息（两侧值）、字符串/聚合/枚举比较、shuffle、跨文件 fixture、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（206 轮）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`（209 轮）、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`、**`evaluate *p` 标量指针解引用（216 轮：`*const i64` → `7`；非指针/聚合 `void *` 明确报错）**；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：聚合 pointee 指针真实 DIE/`*pp`（当前 `void *` 明确报错）、`*p` 复合表达式（`*p+1`/`*p.x`/`**pp`）、`Vec` 各层展开仅前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 元素类型 `&str`/切片/闭包未验证、payload 不可表示字段、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210，函数/关联函数/方法）、构造器字段隐式（212，结构体/枚举/prelude 变体）、内建 `&str` 形参隐式（213，`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215，`vec_push`/`vec_set`）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，聚合相等未实现）；`Vec` 下标、`vec_get`/未来 `vec_insert`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**（仅 tuple 类型/内部闭包 env）。
- 测试孤儿：第 189 轮根因已修；第 189–216 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 216 轮）

- 代码：`1470d6e`（`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-pointer-deref-2026-12-17.md`）；证据 `docs/l6/dap-pointer-deref-2026-12-17.md`、21 §202。
- 本地门：exit 0 / **1281** / 93 result 行 / 诊断码 99 / 全门 490s；conformance 13 / 91.96s；探针 8 / 3.26s；DAP 23 / 8.78s；test_cmd 12 / 1.98s；checks 326 + 1 ignored / 160.95s；**门后孤儿 0**。
- 报告：首跑 13 / 99.76s / 探针 3.71s / wall 106.57s；收口重跑 13 / 97.07s / 探针 3.51s / wall 103.58s / commit `1470d6e`；groups 211/211 / ELF true / grammar 4。
- CI/release：`1470d6e` CI `50034233880` **success**（Windows 1281 + Ubuntu），release `50034233854` **success**（dev-latest 173,544,329 B）；`3f8c4fb` CI `50029873035`/release `50029873150` success。
- 账本：项目已用 **74/80**（剩 6）；目标 4/10（剩 6）；下一轮第 217 轮 = 75/80、目标 5/10。
