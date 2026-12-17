# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 215 轮已收口**（项目 **73/80**；目标第 **3/10** 轮；2026-12-17 续期 70→80；自动轮次运行中）。
> 下一轮：**第 216 轮 = 74/80、目标 4/10**；剩 7 轮（216–222）。
> 70 轮审计：`docs/l9.5/final-audit-2026-12-17-70.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 215 轮**（项目 **73/80**；目标 **3/10**）：**`Vec<&str>` 元素实参隐式 `&String`/`&mut String` → `&str`**。
  - 实测 `vec_push(v, &s)`（`v: Vec<&str>`）报 `E-TYPE-MISMATCH`（显式 `&s as &str` 可用、`vec_len`=1）；
  - `check.rs` `VecBuiltin::Push` 对元素 `args[1]`、`Set` 对值 `args[2]`：`infer(Some(elem))` 后 `coerce_ref_array_to_slice` + `coerce_ref_string_to_str`，再对强转后 `arg.ty` 做 `expect`（“vec_push 的元素”/“vec_set 的值”）；复用 `StrFromString`；
  - 回归 `vec_element_args_coerce_string_refs`：`vec_push(v, &s)`、`vec_push(v, &t)`、`vec_set(v, 0usize, &mut u)`；`n=2`；`for x in v { total = total + x.len as i64 }` → 3+2=5；返回 `2*10+5`=**25**；负例 `vec_push(v, &x)`（i64）→ `E-TYPE-MISMATCH`；
  - checks 325→**326**+1 ignored、全仓 1279→**1280**；06 章 C6-4/`str` 行、08 章 `as` 行更新；
  - **本地门**：exit 0 / **1280** / 93 行 / **627.5s**（机器慢）；conformance 89.21s；探针 2.71s；DAP 22 测试 8.57s；test_cmd 12 测试 1.80s；checks 326+1 ignored 161.37s；**门后孤儿 0**；
  - **CI/release**：CI run `50029873035` **success**（Windows 1280 项全过 + Ubuntu 绿）；release run `50029873150` **success**（dev-latest Linux full **173,544,411 B**，digest `4700eb3e...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 87.22s / 探针 2.86s / wall 92.43s；**收口重跑 13 / 95.81s / 探针 2.85s / wall 101.42s / commit 3f8c4fb**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/vec-str-coercion-2026-12-17.md`、21 §201；代码基线 `3f8c4fb`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 73/80（剩 7 轮：216–222）；目标 3/10（剩 7 轮）；到 80 轮或真实阻塞再停。
- 仍没做（本轮不假装）：元组字面量/其它内建实参强转；断言失败消息（两侧值）；参数化/shuffle/跨文件 fixture；DAP 剩余；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（第 216 轮）

1. CI run `50029873035`（`3f8c4fb`）已确认 **success**（Windows 1280 + Ubuntu）；release `50029873150` **success**；直接开始第 216 轮。
2. **继续待修主线**（剩 7 轮：216–222）：
   - 编译器：元组字面量按期望类型强转；`vec_get`/未来 `vec_insert` 等内建实参；聚合/枚举/字符串 `==` 语义；`&mut str` 目标；
   - `lanc test` 剩余：断言失败消息（`assert_eq` 两侧值）、参数化、shuffle、跨文件 fixture；
   - DAP 剩余：`Vec` 各层仅前 8 项、payload 仅一层、>32 数组后段、指针解引用、CFI/多帧、pause、跨平台；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 或其它文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 70→80；当前 73/80；剩 7 轮（216–222）；到 80 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`、`docs/l9.5/final-audit-2026-12-17-70.md`；历史：`21` 章 §162–§201
- 门：`scripts\check.cmd`（基线 **1280 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–215 轮全绿；Rust 固定 1.100.1；`3f8c4fb`（`50029873035`）**全绿**；`89e7fae` CI `50027287777` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`3f8c4fb` run `50029873150` **success**（dev-latest 173,544,411 B）；`558b2db` run `50024952597` success（173,530,017 B）；`f4b90d1` run `49988611162` success（173,537,740 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）；**未做**：参数化、断言失败消息（两侧值）、字符串/聚合/枚举比较、shuffle、跨文件 fixture、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（206 轮）、**嵌套 `Vec<Vec<T>>`/`Vec<Struct>`（209 轮：元素类型递归发 DIE + retainedTypes 保留全部结构类型；`outer[0][1]`/`outer[1].len`/`pts[0].x`）**、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：`Vec` 各层展开仅前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 元素类型 `&str`/切片/闭包未验证、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210，函数/关联函数/方法）、构造器字段隐式（212，结构体/枚举/prelude 变体）、内建 `&str` 形参隐式（213，`string_from`/`string_push_str`/`string_eq_str`/`str_eq`）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215，`vec_push`/`vec_set`）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208；聚合/字符串/枚举/切片 `E-TYPE-MISMATCH`，聚合相等未实现）；元组字面量/`vec_get`/未来 `vec_insert`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`。
- 测试孤儿：第 189 轮根因已修；第 189–215 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 215 轮）

- 代码：`3f8c4fb`（`crates/l-hir/src/check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-str-coercion-2026-12-17.md`）；证据 `docs/l6/vec-str-coercion-2026-12-17.md`、21 §201。
- 本地门：exit 0 / **1280** / 93 result 行 / 诊断码 99 / 全门 627.5s；conformance 13 / 89.21s；探针 8 / 2.71s；DAP 22 / 8.57s；test_cmd 12 / 1.80s；checks 326 + 1 ignored / 161.37s；**门后孤儿 0**。
- 报告：首跑 13 / 87.22s / 探针 2.86s / wall 92.43s；收口重跑 13 / 95.81s / 探针 2.85s / wall 101.42s / commit `3f8c4fb`；groups 211/211 / ELF true / grammar 4。
- CI/release：`3f8c4fb` CI `50029873035` **success**（Windows 1280 + Ubuntu），release `50029873150` **success**（dev-latest 173,544,411 B）；`558b2db` CI `50024952640`/release `50024952597` success。
- 账本：项目已用 **73/80**（剩 7）；目标 3/10（剩 7）；下一轮第 216 轮 = 74/80、目标 4/10。
