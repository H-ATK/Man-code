# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 242 轮已收口 = 项目 100/100 额度用尽**（目标第 **10/10** 轮；**自动轮次停止；需用户再次续期（如 →110）后从第 243 轮继续**）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）、`34b715a` 产品顺序（编辑器优先/Pure 内办公优先）——**均保留、非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 242 轮**（项目 **100/100**；目标 **10/10**；**额度用尽 → 自动轮次停止**）：**100 轮收口审计轮**（纯审计/文档，无代码改动）。
  - 写 `docs/l9.5/final-audit-2026-12-18-100.md`：审计时点状态、**91–100 轮交付清点（233–242）**、质量门/CI/release 证据、Gate-L/GAP 诚实评估、100 轮累计视角、仍缺清单、账本与停止说明；
  - 更新 `HANDOFF.md`、`Man语言-待修清单.md`、`status/manifest.json`（`auto_round_status` = 100/100 用尽/自动轮次停止/需用户续期；`final_audit` 指向 100 轮审计）、`AGENTS.md`、21 章 §228、`ci-runs-2026-12-16.md` §4、本文件；
  - **代码基线维持第 241 轮 `6006a7c`**（第 242 轮无代码改动）：`&Vec`/`&mut Vec`/`&&Vec` 引用链切片与 `&&Vec` 下标；**1312 绿 / 707.6s / 门后孤儿 0 / clippy 0**；CI `50302320600` success；release `50302320690` success（`dev-latest` Linux full 173,552,901 B，digest `0a602823...` 与 `SHA256SUMS-linux` 一致）；
  - 91–100 轮净变化：测试 **1301→1312**（checks 337→344、test_cmd 15→17、dap 29→31；conformance 226 例/13 测试不变）；诊断码 **99** 不变；9 个代码轮（233–241）+ 审计轮（242）；逐轮代码 CI/release 全绿；3 次首次门失败均修复重跑（235 clippy / 237 grammar 05 / 238 musl cfg）；门后孤儿均 0。
- 91–100 轮交付摘要：
  - 233 `5185a4b` `assert_ne`（BI-28）；234 `e4d43b5` `vec_capacity`/`vec_reserve`/`vec_shrink_to_fit`；235 `d7a379f` DAP 复合指针算术；236 `2e21e32` `vec_with_capacity`；
  - 237 `858220c` `v[a..b]` Vec 切片 + 借用补强（Vec 内建 place 读写检查、`for` 迭代器 `<for-iter>`、`let s=&v; vec_push(v,2)` 等 `E-BORROW-CONFLICT`）；238 `00a6bfd` DAP 标量指针 Vec 元素自动解引用；
  - 239 `bc6ae4d` `&str`/`&mut str` 内容 `==`/`!=` + 其它胖引用 `==` 拒绝（修非法 `icmp` 泄漏）；240 `d76a69a` `assert_eq`/`assert_ne` 支持 `&str` 内容断言（失败消息带引号）；241 `6006a7c` `&Vec`/`&mut Vec`/`&&Vec` 引用链切片与 `&&Vec` 下标。
- 证据：`docs/l9.5/final-audit-2026-12-18-100.md`、21 §228；`docs/l6/` 下 233–241 各证据（`lanc-test-assert-ne-2026-12-18.md`、`vec-capacity-reserve-shrink-2026-12-18.md`、`dap-pointer-arithmetic-2026-12-18.md`、`vec-with-capacity-2026-12-18.md`、`vec-slice-2026-12-18.md`、`dap-scalar-pointer-vec-elements-2026-12-18.md`、`str-ref-equality-2026-12-18.md`、`lanc-test-assert-str-2026-12-18.md`、`vec-ref-chain-slice-index-2026-12-18.md`）。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭；GL-11 未过；Windows 资产仍是 2026-12-12 旧包。
- 账本：项目 **100/100**；目标 **10/10**；**额度用尽 → 自动轮次停止**；**需用户再次续期（如 →110）后从第 243 轮继续**。

## 二、下一步做什么（续期后，第 243 轮起）

1. **续期**：用户明确续期（如 →110）并说“继续”后，从第 243 轮开始；不要自行开始第 243 轮（自动轮次已停止）。
2. 恢复第一读：`HANDOFF.md` → `status/manifest.json` → `Man语言-待修清单.md` → `KNOWN_PITFALLS.md` → `docs/l9.5/final-audit-2026-12-18-100.md` → 21 §228；三环 Gate 以 `Man三环Gate清单.md` 为准。
3. **仍缺清单（按优先级，详见 100 轮审计 §6）**：
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GAP-24**：CFI/多帧、pause、跨平台/裸机 DAP、词法块隐藏、`Vec` 各层 >8、payload 多层、>32 数组后段、`*p.f()`/`(*p + 1)`/`*p + 1 + *q`、`Vec<*const *const T>`、浮点/char/寄存器；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；用 `assert(cond)` 组合/逐字段）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；
   - **Vec/切片**：数组 `[T;N]` 切片、`&[T]`/`&mut [T]` 再切片、`&mut [T]` 可变切片/写穿、`vec_iter`、`try_reserve`/`drain`/`retain`、`vec_get` owned 设计、`&mut Vec` 切片冲突消息渲染、`vec_clear`/`vec_free` 特殊元素析构语义专门验证；
   - **str/比较**：`String == String`/`String == &str`（OQ-22 禁止）、`&String == &String` 地址比较、`&[T]`/`&dyn` 内容比较（239 已明确报错）、`str` 排序比较/切片、`Hash`/`match` on `&str`、`&mut str` 写入/切片、`&mut [T]` 类似 unsizing、其它胖引用转换；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、系统服务 std/`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量测试（OQ-U-01）、真实硬件、独立评审、parser 完整等价性。
4. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
5. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`（当前）、`final-audit-2026-12-18-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/`（233–241 见上；更早见 21 §162–§227）
- 门：`scripts\check.cmd`（基线 **1312 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15；新增 DAP 辅助函数也要加，否则 Linux musl 交叉 check 失败）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）；**`==` 允许范围要分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 也不能落到 `Binary`**（用 `StrEq`）；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 轮全绿（220 首次红→修复后绿）；代码基线 `6006a7c` CI `50302320600` **success**；第 242 轮文档提交也触发 CI（运行号/结论见 manifest 与 GitHub；收口时不预写未确认结论）；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`6006a7c` run `50302320690` **success**（dev-latest 173,552,901 B）；233–240 逐轮 release 见 100 轮审计 §3；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；240 起含 `&str`/`&mut str` 内容与 `&String` 隐式）、`assert_ne(a, b[, msg])`（BI-28；233/240）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8；238 起标量指针元素自动解引用）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221/222/228/231/235 复合/括号/路径自动解/标量组合）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；241 起 `&Vec`/`&mut Vec`/`&&Vec` 引用链基也可切；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap；数组/`&[T]` 再切片未做）；下标（223 值、224 `&Vec`/`&mut Vec`、241 引用链；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、`&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210/212/213/214/215/232）；**`&str`/`&mut str` 内容 `==`/`!=`（239）；`&[T]`/`&dyn` 胖引用 `==` 拒绝（239）；`assert_eq`/`assert_ne` `&str` 内容断言（240）**；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`&mut [T]` 切片/写穿、数组/`&[T]` 切片、`vec_iter`/`try_reserve`、`String`/聚合 `==`、`str` 排序/切片、`&String`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；241 引用链切片借用落在引用局部（root=r；r 的借用保护 v）；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64 / decisions 12 / samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–241 轮门后均 0；第 242 轮审计复核 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 242 轮 = 100/100）

- 第 242 轮：审计/文档（`docs/l9.5/final-audit-2026-12-18-100.md`、`HANDOFF.md`、`Man语言-待修清单.md`、`status/manifest.json`、`AGENTS.md`、21 §228、ci-runs §4、本文件）；**无代码改动**。
- 代码基线：`6006a7c`（第 241 轮；`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`）；本地门 exit 0 / **1312** / 93 行 / 诊断码 99 / **707.6s** / 门后孤儿 0 / clippy 0；CI `50302320600` success（Windows 1312 + Ubuntu）；release `50302320690` success（dev-latest 173,552,901 B，digest `0a602823...`）。
- 91–100 轮：测试 1301→**1312**；诊断码 99；逐轮 CI/release 全绿（见 100 轮审计 §3）。
- 账本：项目 **100/100**；目标 **10/10**；**额度用尽 → 自动轮次停止；需用户续期后从第 243 轮继续**。
