# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 225 轮已收口**（项目 **83/90**；目标第 **3/10** 轮；2026-12-18 用户“继续并每轮结束后自动下一轮”续期 80→90）。
> **用户 2026-12-18 指示“本轮结束后先暂停” → 自动轮次暂停；恢复后从第 226 轮 = 84/90、目标 4/10 开始**；剩 7 轮（226–232）。
> 80 轮审计：`docs/l9.5/final-audit-2026-12-18-80.md`。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 225 轮**（项目 **83/90**；目标 **3/10**）：**`Vec` 非 Copy 元素所有权安全修复**。
  - 发现的真实缺陷：`vec_get(v,i)` 按值复制 owned 元素（`Vec<String>` 实测**双 free 退出码 116**）；`vec_set` 覆盖旧元素不析构（泄漏）；`vec_clear` 只置 len 0（泄漏）；`vec_free` 只 free 缓冲（元素泄漏）；
  - `check.rs`：`vec_get` 非 Copy → `E-UNSUPPORTED`（“会复制 owned 元素（双 free）”；help：`vec_pop`/`Vec<&T>`/Copy 元素）；`vec_clear` 非 Copy → `E-UNSUPPORTED`（“需要析构，暂不支持”）；`vec_free`（仍须 unsafe）非 Copy → `E-UNSUPPORTED`（“只释放缓冲区、不会析构元素”）；`vec_set` owned 允许（新值 move 进）；`vec_pop` move 出；Copy 元素全部照旧；
  - `emit.rs`：`collect_drop_types` 扫描 `Rvalue::VecSet` 收集元素 drop helper；`__man_vec_set_<id>` 在 store 前调用 `@__man_drop_<elem>(ptr %addr)` 析构旧值；
  - 回归 `vec_owned_element_ops_are_sound`（新）：`Vec<String>` push "hello"/"yo" → `vec_pop` 两次（2、5、len 0）→ "aaa"/"bb" → `vec_set(w,0,"longer")` → `vec_pop` 两次（2、6）→ exitCode **51**；`vec_get`/`vec_clear`/`vec_free` 非 Copy 静态拒绝；`Vec<i64>` 四内建仍通过；手工探针旧崩溃程序现报 `E-UNSUPPORTED`；`Vec<Vec<i64>>` `vec_set` → exitCode **3**；
  - checks 330→**331**、全仓 1291→**1292**；13 章 §13.4、手册 `Vec` 速查更新；
  - **本地门**：首轮门 clippy `collapsible_if`（`collect_drop_types` 嵌套 `if let`）→ 合并模式后重跑；最终 exit 0 / **1292** / 93 行 / **534.3s**（含 Linux musl 交叉 check）；conformance 88.25s；探针 2.44s；DAP 27 测试 10.04s；test_cmd 14 测试 3.93s；checks 331+1 ignored 161.37s；**门后孤儿 0**；
  - **CI/release**：release run `50197536081` **success**（dev-latest Linux full **173,535,072 B**，digest `66b8a7b6...` 与 SHA256SUMS-linux 一致）；CI run `50197536211` **success**（Windows 1292 项全过 + Ubuntu 绿）。
- **暂停**：用户 2026-12-18 指示“本轮结束后先暂停” → 本轮收口后自动轮次暂停；恢复后从第 226 轮（项目 84/90；目标 4/10）开始。
- 报告：首跑（`39640e5`）13 / 88.36s / 探针 2.86s / wall 93.4s；**收口重跑（`8163996`）13 / 91.17s / 探针 3.25s / wall 97.48s**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/vec-owned-elements-2026-12-18.md`、21 §211；代码基线 `8163996`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 83/90（剩 7 轮：226–232）；目标 3/10；**暂停**（用户指示）；恢复后第 226 轮。
- 仍没做（本轮不假装）：`vec_clear`/`vec_free` owned 未实现（明确拒绝）、`vec_get` owned 未实现；`vec_insert`/`remove`/`iter`；`Vec` 切片 `v[a..b]`；`&&Vec<T>` 下标；`vec_set` 对 `Shared`/`CriticalSection` 等特殊元素析构语义未专门验证；`vec_pop` 返回值直接丢弃是否析构未审；`**pp`/复合表达式；`lanc test` 参数化/跨文件 fixture；聚合 `==` 语义；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（恢复后，第 226 轮起）

1. **本轮后已暂停**：需用户说“继续/恢复”后从第 226 轮开始（目标 4/10；项目 84/90）。恢复后先确认 CI run `50197536211` 的 Windows job 结果（`8163996`；release 已 success）。
2. **继续待修主线**（剩 7 轮：226–232）：
   - `Vec` 后续：`vec_clear`/`vec_free` 支持 owned 元素（需 MIR `VecClear`/`VecFree` 带元素类型 + 析构循环）、`vec_insert`/`remove`/`iter`、`Vec` 切片 `v[a..b]`、`&&Vec<T>` 下标、`vec_get` owned 设计；
   - `lanc test` 参数化/跨文件 fixture；`assert`/`assert_eq` 自定义消息；
   - DAP：`**pp`/复合表达式、`Vec` 各层前 8 项、payload 仅一层、>32 数组后段、CFI/多帧、pause、跨平台；
   - 编译器：聚合/枚举/字符串 `==` 语义；`&mut str` 目标；其它胖引用转换；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 必须保 UTF-8 BOM）；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`、必要时 `KNOWN_PITFALLS.md`。
   - 注意**并行 AI**：可能同时改文档并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚；桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：续期 80→90；当前 83/90；剩 7 轮（226–232）；**当前暂停**；到 90 轮或真实阻塞前由用户决定恢复/停止。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`、`docs/l6/equality-types-2026-12-17.md`、`docs/l6/dap-nested-vec-2026-12-17.md`、`docs/l6/string-arg-coercion-2026-12-17.md`、`docs/l6/lanc-test-auto-panic-2026-12-17.md`、`docs/l6/ctor-string-coercion-2026-12-17.md`、`docs/l6/builtin-str-coercion-2026-12-17.md`、`docs/l6/array-str-coercion-2026-12-17.md`、`docs/l6/vec-str-coercion-2026-12-17.md`、`docs/l6/dap-pointer-deref-2026-12-17.md`、`docs/l6/dap-vec-str-refs-2026-12-17.md`、`docs/l6/lanc-test-shuffle-2026-12-17.md`、`docs/l6/lanc-test-assert-eq-message-2026-12-17.md`、`docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、`docs/l6/dap-aggregate-pointer-die-2026-12-17.md`、`docs/l6/dap-self-ref-pointer-path-deref-2026-12-18.md`；历史：`21` 章 §162–§211
- 门：`scripts\check.cmd`（基线 **1292 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–224 轮全绿（220 首次红→修复后绿）；`8163996` CI `50197536211` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`8163996` run `50197536081` **success**（dev-latest 173,535,072 B）；`b337dfd` run `50192801113` success（173,533,804 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量；**219 轮起失败先打印两侧值**）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211 轮）、`--shuffle[=<种子>]`（218 轮）；**未做**：参数化、字符串/聚合/枚举比较、跨文件 fixture、`assert(cond)`/`assert_eq` 自定义消息、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（**221 轮起标量+聚合/枚举/String/Vec；222 轮起支持路径目标 `*h.p`/`*node.next`**）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222：`Node.next`=`Node *`）；非 ASCII 错误不崩溃。
- DAP 未做：`**pp`（指针的指针）仍 `void *`、`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式、`Vec<*const T>` 元素自动解引用、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、payload 不可表示字段（结构体 partial 已做）、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec<T>` 下标（223 值 `v[i]`/`v[i]=x`；224 `&Vec`/`&mut Vec` 下标；仅 Copy 元素、`usize` 下标、越界 trap、读不搬走 Vec）；`Vec` owned 元素（225：`vec_push` move 进、`vec_pop` move 出、`vec_set` 析构旧值+存新值、作用域 `drop(v)` 逐个析构；`vec_get`/`vec_clear`/`vec_free` 非 Copy → `E-UNSUPPORTED`）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）已支持；`==`/`!=` 只允许标量/裸指针/引用/函数指针（208）；`vec_get`/`vec_set` 存在；`Vec` 切片/`vec_insert`/`remove`/`iter`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 测试孤儿：第 189 轮根因已修；第 189–225 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 225 轮）

- 代码：`8163996`（`crates/l-hir/src/check.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/manual/00-零基础教程.md`）；证据 `docs/l6/vec-owned-elements-2026-12-18.md`、21 §211。
- 本地门：exit 0 / **1292** / 93 result 行 / 诊断码 99 / 全门 534.3s（含 Linux musl 交叉 check）；conformance 13 / 88.25s；探针 8 / 2.44s；DAP 27 / 10.04s；test_cmd 14 / 3.93s；checks 331 + 1 ignored / 161.37s；**门后孤儿 0**。
- 报告：首跑 13 / 88.36s / 探针 2.86s / wall 93.4s；收口重跑 13 / 91.17s / 探针 3.25s / wall 97.48s / commit `8163996`；groups 211/211 / ELF true / grammar 4。
- CI/release：`8163996` CI `50197536211` **success**（Windows 1292 + Ubuntu），release `50197536081` **success**（dev-latest 173,535,072 B）。
- 账本：项目已用 **83/90**（剩 7）；目标 3/10；**暂停**（用户 2026-12-18 指示“本轮结束后先暂停”）；恢复后从第 226 轮 = 84/90、目标 4/10。
