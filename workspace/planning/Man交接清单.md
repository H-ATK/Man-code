# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 207 轮已收口**（项目 **65/70**；目标第 **5/10** 轮；2026-12-17 续期 60→70）。
> **⏸ 用户 2026-12-17 指示“本轮结束后先暂停” → 自动轮次暂停；继续后从第 208 轮 = 66/70、目标 6/10。**
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 207 轮**（项目 **65/70**；目标 **5/10**）：**显式 `&String`/`&mut String as &str` unsizing 强转**。
  - 语义：`let a: &str = &s as &str`（`s: String`）与 `&mut s as &str`；读 `s` 的 ptr/len 构造 `{ptr,len}`，**不分配、不复制字节**；显式 `as` 才做（函数实参隐式仍未做）；目标只支持不可变 `&str`；`&mut s as &mut str`、`&x as &str` 报 `E-CAST-INVALID`；
  - 实现：`hir.rs` `StrFromString`；`check.rs` Cast 切片强转后 `coerce_ref_string_to_str` + `infer` 自检；`mir.rs` `Rvalue::StrFromString`；`lower.rs` 读 `&String` 指针；`emit.rs` `load {i8*,i64,i64}` + `extractvalue` 0/1 + `insertvalue {i8*,i64}`；`verify`/`dce`/`print`/`l-borrow`/`move_check`/`audit` 同步；
  - 回归 `string_ref_cast_to_str_reads_ptr_and_len`：`&s as &str`（`"hello"`）`strlen`=5、`string_eq_str(string_from("hello"), a)`=true；`&mut m as &str`（`"hi"`）len=2；返回 7；`&mut s as &mut str`、`&x as &str` 报 `E-CAST-INVALID`；checks 320+1 ignored、全仓 1271→**1272**；
  - 首次运行 `E-MISSING-RETURN`（if/else 内 return 不算末尾返回）→ 改 `let mut r=99; if eq { r=n+k }; return r` 通过；
  - **本地门**：exit 0 / **1272** / 93 行 / **628.5s**；conformance 102.53s；探针 3.21s；DAP 21 测试 7.91s；test_cmd 11 测试 6.16s；checks 320+1 ignored 161.29s；**门后孤儿 0**；
  - **CI/release**：CI run `49947386661` **success**（Windows 1272 项全过 + Ubuntu 绿）；release run `49947386417` **success**（dev-latest Linux full **173,537,876 B**，digest `982beced...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑 13 / 87.42s / 探针 3.2s / wall 93.1s；**收口重跑 13 / 90.36s / 探针 3.14s / wall 96.16s / commit 4e36074**；groups 211/211 / ELF true / grammar 4。
- 证据：`docs/l6/string-ref-cast-2026-12-17.md`、21 §193；06 章 C6-4/转换表/§3.6.5、08 章 HIR 表/as 行已更新；代码基线 `4e36074`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。
- 账本：项目已用 65/70（剩 5 轮：208–212）；目标 5/10（剩 5 轮）；**已按用户指示暂停**；继续后从第 208 轮。
- 仍没做（本轮不假装）：函数实参隐式 `&String`→`&str`；`&mut str` 目标；其它胖引用转换；DAP 剩余；`lanc test` 剩余；P0；GL-11；Windows 资产/Linux 全量。

## 二、下一步做什么（恢复后第 208 轮）

1. CI run `49947386661`（`4e36074`）已确认 **success**（Windows 1272 + Ubuntu）；release `49947386417` **success**；恢复后直接开始第 208 轮。
2. **继续待修主线**：
   - `lanc test` 剩余：失败消息（`assert_eq` 两侧值/消息）、参数化、shuffle、跨文件 fixture、自动 panic handler 注入；
   - DAP 剩余：嵌套 `Vec<Vec<T>>`、`evaluate` 数组元素结构体字段（`pts[0].x`）、payload 内嵌结构体/`Vec` 的逐层子 ref 与深路径、>32 数组第 32+ 字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台；
   - 编译器：函数实参隐式 `&String`→`&str`；`==` 对聚合/字符串的类型层收紧或支持；`&mut str` 目标；
   - P0 GAP-03/07/25、GAP-25 收尾、GL-11、Linux 全量/真机/独立评审、Windows 资产（仍 2026-12-12 旧包）。
3. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log`/`git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
4. **额度**：剩 5 轮（208–212）；到 70 轮或真实阻塞再停。**当前暂停状态：等用户说“继续”后恢复自动轮次。**

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试/编译器证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/slice-cast-2026-12-17.md`、`docs/l6/string-ref-cast-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`；历史：`21` 章 §162–§193
- 门：`scripts\check.cmd`（基线 **1272 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–207 轮全绿；Rust 固定 1.100.1；`4e36074`（`49947386661`）**全绿**；`2581702` CI `49944925990` success。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`4e36074` run `49947386417` **success**（dev-latest 173,537,876 B）；`b8fe558` run `49943015998` success（173,528,274 B）；`739e876` run `49939552914` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`（BI-26）、`assert_eq(a,b)`（BI-27；同类型标量）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/失败消息、`assert_eq` 打印两侧值、字符串/聚合/枚举比较、shuffle、跨文件 fixture、自动 panic handler 注入。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、`Vec`/`&[T]` 引用展开列前 8 个元素子项 `[0]`…（结构体/String 带子 ref，204 轮）、结构体字段/`Vec<Enum>` 元素枚举 payload 子 ref（205 轮）、`evaluate` 枚举 payload 子路径（`h.msg.0`/`v[0].0`，206 轮）、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：嵌套 `Vec<Vec<T>>`、`Vec` 展开仅前 8 项、payload 仅一层、`evaluate` 数组元素结构体字段（`pts[0].x`）、>32 数组第 32+ 字段、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：显式 `&[T;N] as &[T]`/`&mut [T;N] as &mut [T]`（202）与 `&String`/`&mut String as &str`（207）已支持；显式 String→str 读 ptr/len、不分配；函数实参隐式 `&String`→`&str`、`&mut str` 目标、`&String as &dyn Trait`/`&[u8]` 等仍 `E-CAST-INVALID`/未做；`assert_eq` 同类型标量；`==` 对聚合/字符串的类型层仍未收紧。
- 测试孤儿：第 189 轮根因已修；第 189–207 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 207 轮）

- 代码：`4e36074`（HIR `StrFromString`/MIR `Rvalue::StrFromString`/codegen/verify/dce/print/borrow/audit + checks 测试 + 证据）；证据 `docs/l6/string-ref-cast-2026-12-17.md`、21 §193。
- 本地门：exit 0 / **1272** / 93 result 行 / 诊断码 99 / 全门 628.5s；conformance 13 / 102.53s；探针 8 / 3.21s；DAP 21 / 7.91s；test_cmd 11 / 6.16s；checks 320 + 1 ignored / 161.29s；**门后孤儿 0**。
- 报告：首跑 13 / 87.42s / 探针 3.2s / wall 93.1s；收口重跑 13 / 90.36s / 探针 3.14s / wall 96.16s / commit `4e36074`；groups 211/211 / ELF true / grammar 4。
- CI/release：`4e36074` CI `49947386661` **success**（Windows 1272 + Ubuntu），release `49947386417` **success**（dev-latest 173,537,876 B）；`2581702` CI `49944925990` success；`b8fe558` CI `49943015893`/release `49943015998` success。
- 账本：项目已用 **65/70**（剩 5）；目标 5/10（剩 5）；**已暂停**；继续后第 208 轮 = 66/70、目标 6/10。
