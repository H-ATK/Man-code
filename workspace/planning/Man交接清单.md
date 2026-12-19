# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R10/40（布局内建泛型收口 + GAP-28 审计）完成**：提交 **`30fc699`**；官方门 **1399 / 649.1s / 门后孤儿 0**（含修复 AI 276 仅测试 dap +2；门树=最终树）；R1–R8、273、274、275 CI 均 success（R9 核对/回填）；**诊断码 100** 不变；下一轮 R11 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R10/40 完成**；自动下一轮 = **R11/40**。
  - **R10：布局内建泛型收口 + GAP-28 审计**：修 R9 缺口——`Option<T>`/`Result<T,E>` 是内建泛型枚举实例（不在 `type_names`、布局实例化时缓存），`ensure_nominal_ready` 把访问到的内建泛型实例记 `refresh_ids` 与用户名义类型一起 refresh 到稳定；可用：`size_of::<Option<i64>>()`=16、`Result<i64,u8>`=16、`Option<After>`/`Result<After,u8>`=16（前向）、`Option<[After;2]>`=24、`Option<Vec<u8>>`=32、`Option<Option<i64>>`=24、`Option<Regs>`/`Result<Regs,u8>`=24；枚举载荷 `enum E { A([u8; size_of::<After>()]), B(u64) }`（前向）=16/8；重复次数 `[0u8; size_of::<Regs>()]`/`[1u8; align_of]`/`[7u8; offset_of]`；`const N = size_of::<Option<After>>()` 作字段长度（前向）；`FwdOpt`/`FwdResult`/`FwdArrOpt`、`Buf`=64、`ConstOptBuf`=24；边界：`Option<SelfRef>`/`Result<SelfRef,u8>`/枚举自引用 → `E-UNSUPPORTED`「无法确定」、`Option<Missing>` → `E-TYPE-UNKNOWN`、`offset_of(Option<i64>,…)` → `E-UNSUPPORTED`。
  - **GAP-28 逐项审计**（`docs/l9.5/gl-11a-layout-generic-2026-12-19.md` §2）：const 读取/运算/静态聚合/枚举/数组长度/断言/布局内建/寄存器布局 ✅；剩余：**位域**（设计缺口 → 19 §4.10 **OQ-U-05**）、**const 泛型**（设计/前置缺口 → **OQ-U-06**，依赖用户泛型 GL-04b）、**`const fn`/fuel**（R11）、字符串/非零指针静态初值、长度位置比较/逻辑/浮点求值；**GAP-28 仍 🟡 未关闭**；Gate-L 未过、无发布。
  - 测试：新 `crates/lanc/tests/layout_generic_len.rs` **3 项**（内建泛型/前向/枚举载荷/重复/const 前向；5 边界负例）；`layout_in_len` 3/3、`layout_builtins` 3/3 回归；定向 **3/3+3/3+3/3**；`l-frontend` **66 passed**（`grammar_contract` 4/4、`contract` 6/6）；precheck `checks` 363+1 ignored + 11 个 const/layout 系 = **399 passed / 1 ignored**（+ l-frontend 66 → 465/1 ignored，20 行）；`clippy` **0**；全仓 **1399**（1394 + R10 3 + 修复 AI 276 2）。
  - 证据：`docs/l9.5/gl-11a-layout-generic-2026-12-19.md`、21 §260、台账；`KNOWN_PITFALLS` P-26；设计文档 19 §4.10 OQ-U-05/06、05/06/08/17/22、三环、手册 §2.7。
  - 门/孤儿：**官方门 exit 0 / 1399 passed / 0 failed / 6 ignored / 105 result 行 / 649.1s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；并发：修复 AI 276 于 12:36 提交 `44480ab`（仅测试 `tests/dap.rs` +365 行、无生产代码；`dap 45→47`、`bin` 仍 61）；门内晚编译 dap 47 编入其 +2 → **门树 = `44480ab` + R10 `30fc699` = 最终树**；1399 = 1394 + R10 3 + 276 2。
  - 提交：**`30fc699`**（feature/docs；状态提交紧随其后）；CI 推送后触发（pending；R11 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**R8 CI** `50441624129` success；**R9 CI** `50443119209`（核对/回填）；**273 CI** `50439617482` success；**274 CI** `50441258349` success；**275 CI** `50442736254` success；**276 CI** 推送后触发（待核对）。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`、**274 `0cdb580`**（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`；+3）、**275 `060b2d6`**（闭包/`&dyn`/胖引用调试类型；`dap 44→45`；+1）、**276 `44480ab`**（仅测试：`&closure`/`&&dyn` 引用 + `next` 回归；`dap 45→47`；+2）已提交；续期窗口 30 轮继续待修清单。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（位域/const 泛型设计 OQ、`const fn`/fuel、长度里的比较·逻辑·浮点求值、字符串/非零指针初值等）留 evidence/OQ，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R10 已提交（`30fc699` + 状态提交）；修复 AI 276 已提交（`44480ab`）；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R11/40**——`const fn`/fuel 最小形态（05 L229/08 §5.7：受限无 I/O/分配/副作用；建议先做无循环无递归的 `const fn`：语法/检查/常量求值器调用展开/参数绑定/返回/调用深度与步数 fuel；非 const 上下文普通调用仍可用）；或按 **OQ-U-05（位域）/OQ-U-06（const 泛型）** 先写设计稿再定实现顺序；之后 R12 GL-11a 收口审计（GAP-28 复核）……；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R10）新增/改动文件

- 代码：`crates/l-hir/src/resolve.rs`（`ensure_nominal_ready`：`refresh_ids` + 内建泛型实例分支）。
- 测试：`crates/lanc/tests/layout_generic_len.rs`（新，3 项）；旧布局套件回归。
- 文档：`docs/l9.5/gl-11a-layout-generic-2026-12-19.md`（新，含 GAP-28 审计；不新增 EBNF/样本/诊断码）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-26；设计文档 19 §4.10（OQ-U-05/06）、05/06/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
