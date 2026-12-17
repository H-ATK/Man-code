# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 217 轮已收口**（项目 **75/80**；目标第 **5/10** 轮；2026-12-17 续期 70→80）。
> **⏸ 用户 2026-12-17 指示“本轮结束先暂停” → 自动轮次暂停；继续后从第 218 轮 = 76/80、目标 6/10。**
> 70 轮审计：`docs/l9.5/final-audit-2026-12-17-70.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 217 轮**（项目 **75/80**；目标 **5/10**）：**DAP `Vec<&str>`/`Vec<&[T]>` 元素与类型名**。
  - 问题：`Vec<&str>` 的 DAP 类型名是 `Vec<str *>`、元素按 8 字节指针读成 `0x…`——16 字节矮引用被误当指针（根因：`debug_type_name` 对所有引用统一写 `T *`，与 `&str`/`&[T]` 16 字节合成 DIE 不一致）；
  - `emit.rs` `debug_type_name`：`Ref{Str,mutable=false}`→`&str`、`Ref{Slice(elem)}`→`&[elem]`（其余引用/Ptr 仍 `T *`）；`dap.rs` `format_vec_elements`/`eval_path` 按合成结构体读内容（无需改读取逻辑）；
  - 回归 `dap_shows_vec_of_str_refs`：`Vec<&str> { ..., elems: ["hi", "yo"] }`、`evaluate v[0]`=`"hi"`；`Vec<&[i64]>` 元素 `&[i64] { ..., len: 3, elems: [1, 2, 3] }`、`evaluate vs[0]` 可用；Locals 两者都显示；continue → exitCode 124；dap 23→**24**、全仓 1281→**1282**；
  - 文件头注释更新；
  - **本地门**：exit 0 / **1282** / 93 行 / **567.7s**；conformance 89.35s；探针 3.14s；DAP 24 测试 10.50s；test_cmd 12 测试 1.97s；checks 326+1 ignored 162.59s；**门后孤儿 0**；
  - **CI/release**：CI run `50039261211` **success**（Windows 1282 项全过 + Ubuntu 绿）；release run `50039261206` **success**（dev-latest Linux full **173,540,379 B**，digest `68321a9e...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 88.53s / 探针 2.9s / wall 94.31s；**收口重跑 13 / 87.69s / 探针 2.85s / wall 93.09s / commit 3c4f38d**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/dap-vec-str-refs-2026-12-17.md`、21 §203；代码基线 `3c4f38d`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 75/80（剩 5 轮：218–222）；目标 5/10（剩 5 轮）；**已按用户指示暂停**；继续后从第 218 轮。
- 仍没做（本轮不假装）：`Vec<&String>`/`&[&String]` 元素；聚合 pointee 真实 DIE/`*pp`；`*p` 复合表达式；`lanc test` 断言失败消息；`Vec` 下标/`vec_get` 等；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（恢复后第 218 轮）

1. **等用户说“继续”**；然后从第 218 轮（76/80；目标 6/10）开始。
2. CI run `50039261211`（`3c4f38d`）已确认 **success**（Windows 1282 + Ubuntu）；release `50039261206` **success**；直接开始第 218 轮。
3. **继续待修主线**（剩 5 轮：218–222）：
   - DAP：`Vec<&String>`/`&[&String]` 元素（或聚合 pointee 指针真实 DIE + `*pp`，注意自引用/递归类型）；`*p` 复合表达式；`Vec` 各层前 8 项、>32 数组后段等；
   - `lanc test` 剩余：断言失败消息（`assert_eq` 两侧值）、参数化、shuffle、跨文件 fixture；
   - 编译器：`Vec` 下标 `v[i]`、`vec_get`/未来 `vec_insert` 等；聚合/枚举/字符串 `==` 语义；`&mut str` 目标；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
4. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 或其它文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
5. **额度**：续期 70→80；当前 75/80；剩 5 轮（218–222）；到 80 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`、`docs/l9.5/final-audit-2026-12-17-70.md`；历史：`21` 章 §162–§203
- 门：`scripts\check.cmd`（基线 **1282 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–217 轮全绿；Rust 固定 1.100.1；`3c4f38d`（`50039261211`）**全绿**；`6a10b92` CI `50036632741` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`3c4f38d` run `50039261206` **success**（dev-latest 173,540,379 B）；`1470d6e` run `50034233854` success（173,544,329 B）；`3f8c4fb` run `50029873150` success（173,544,411 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）；**未做**：参数化、断言失败消息（两侧值）、字符串/聚合/枚举比较、shuffle、跨文件 fixture、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（206 轮）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`（209 轮）、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`、**`evaluate *p` 标量指针解引用（216 轮）**、**`Vec<&str>`/`Vec<&[T]>` 元素与类型名（217 轮：`elems: ["hi", "yo"]`、`&[i64] { ..., elems: [1, 2, 3] }`）**；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：`Vec<&String>`/`&[&String]` 元素（类型仍 `String *`）、聚合 pointee 真实 DIE/`*pp`（当前 `void *` 明确报错）、`*p` 复合表达式、`Vec` 各层展开仅前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210，函数/关联函数/方法）、构造器字段隐式（212，结构体/枚举/prelude 变体）、内建 `&str` 形参隐式（213，`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215，`vec_push`/`vec_set`）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，聚合相等未实现）；`Vec` 下标、`vec_get`/未来 `vec_insert`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**（仅 tuple 类型/内部闭包 env）。
- 测试孤儿：第 189 轮根因已修；第 189–217 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 217 轮）

- 代码：`3c4f38d`（`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-vec-str-refs-2026-12-17.md`）；证据 `docs/l6/dap-vec-str-refs-2026-12-17.md`、21 §203。
- 本地门：exit 0 / **1282** / 93 result 行 / 诊断码 99 / 全门 567.7s；conformance 13 / 89.35s；探针 8 / 3.14s；DAP 24 / 10.50s；test_cmd 12 / 1.97s；checks 326 + 1 ignored / 162.59s；**门后孤儿 0**。
- 报告：首跑 13 / 88.53s / 探针 2.9s / wall 94.31s；收口重跑 13 / 87.69s / 探针 2.85s / wall 93.09s / commit `3c4f38d`；groups 211/211 / ELF true / grammar 4。
- CI/release：`3c4f38d` CI `50039261211` **success**（Windows 1282 + Ubuntu），release `50039261206` **success**（dev-latest 173,540,379 B）；`1470d6e` CI `50034233880`/release `50034233854` success。
- 账本：项目已用 **75/80**（剩 5）；目标 5/10（剩 5）；**已暂停**；继续后第 218 轮 = 76/80、目标 6/10。
