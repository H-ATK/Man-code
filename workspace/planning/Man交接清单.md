# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R12/40（`const fn` 循环/赋值 + 循环 fuel）完成**：提交 **`4404dd4`**；官方门 **1406 / 614.7s / 门后孤儿 0**（278 已入 bin +1；279 门中仅 CI/文档；代码/测试树一致）；R1–R11、273–278 CI 均 success（279 in_progress）；**诊断码 100** 不变；下一轮 R13 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R12/40 完成**；自动下一轮 = **R13/40**。
  - **R12：`const fn` 循环/赋值扩展 + 循环 fuel**：`let mut` + **局部赋值**（`=`/`+=` 等；字段/下标/解引用赋值显式拒绝）、`while`、`for i in a..b`（整数范围；有符号/无符号+位宽；左闭右开）、`loop`、`break`/`continue`（循环内）、循环内 `assert`/嵌套循环/`const fn` 调用；典型 `sum_while(10)=45`、`fact(5)=120`、`sum_for(5)=10`、`find_first(17)=5`、`with_break(10)=12`、`sum_assert(4)=6`；可作 `const`/`static` 初值、`const _: () = assert(...)`、运行期普通调用。
  - **边界**：**循环迭代 fuel=4096**（`while`/`for`/`loop` 每轮扣 1；用尽 → `E-UNSUPPORTED`「…循环迭代预算 4096 次…」；测试 `while i<100000` 与 `loop{}`）；调用 fuel=1024/嵌套≤32/递归显式拒绝保持；`for-each`（切片/Vec）→「暂不支持 for-each」；字段·下标赋值 →「暂不支持给字段/下标/解引用赋值」；`break`/`continue` 顶层 →「只能出现在循环里」；`unsafe`/`unchecked` 仍拒；`const fn` 结果仍不能用于数组长度/重复次数；**无新诊断码（100 不变）/关键字/BI 编号/EBNF（65 条）/样本**。
  - 测试：`crates/lanc/tests/const_fn.rs` 3→**4 项**（新增 `const_fn_loops_assignments_and_fuel_run`；R11 的 `loop.man`/`assign.man` 负例迁正，新增 `loop_fuel`/`loop_forever`/`assign_index`/`foreach`/`break_outside`）；定向 `const_fn` **4/4**；`l-frontend` **66 passed**（`grammar_contract` 4/4、`contract` 6/6）；precheck `checks` 363+1 ignored + 12 个 const/layout 系 = **403 passed / 1 ignored**（+ l-frontend 66 → 469/1 ignored，21 行）；`clippy` **0**；全仓 **1406**（1404 + 278 `bin 61→62` +1 + R12 1）。
  - 证据：`docs/l9.5/gl-11a-const-fn-loops-2026-12-19.md`、21 §262、台账；`KNOWN_PITFALLS` P-28；设计文档 05/06/08/17/22、三环、手册 §2.7（+R11 证据加 R12 更新说明）。
  - 门/孤儿：**官方门 exit 0 / 1406 passed / 0 failed / 6 ignored / 106 result 行 / 614.7s / `QUALITY GATE PASSED`**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1）；**门后孤儿 0**；窗口：修复 AI 278 已入 `b6a384e`（`bin 62`、`dap 49`）；279 门中提交 `47c70f1`/`f947c0c`（仅 CI/文档，无代码/测试变化）→ R12 `4404dd4` 在其上、代码/测试树一致；1406 = 1404 + 278 bin +1 + R12 const_fn +1。
  - 提交：**`4404dd4`**（feature/docs；11 文件 +388/−79；状态提交紧随其后）；CI 推送后触发（pending；R13 回填）。**R1 CI** `50427510466` success；**R2 CI** `50429056611` success；**R3 CI** `50431475477` success；**R4 CI** `50433842462` success；**R5 CI** `50436053284` success；**R6 CI** `50438014326` success；**R7 CI** `50440025701` success；**R8 CI** `50441624129` success；**R9 CI** `50443119209` success；**R10 CI** `50444866797` success；**R11 CI** `50446948545` success；**273 CI** `50439617482` success；**274 CI** `50441258349` success；**275 CI** `50442736254` success；**276 CI** `50444146625` success；**277 CI** `50445599110` success；**278 CI** `50447105407` success；**279 CI** `50448592567`/`50448348753`（in_progress；R13 核对）。
- **修复支线（均已提交，main）**：
  - 266–272 全部提交；**用户续期 130→160**，续期窗口 273 `6b914b1`、**274 `0cdb580`**（`-g` 调试类型 fn 指针/数组引用·指针；`dap 42→44`、`bin 60→61`；+3）、**275 `060b2d6`**（闭包/`&dyn`/胖引用调试类型；`dap 44→45`；+1）、**276 `44480ab`**（仅测试：`&closure`/`&&dyn` 引用 + `next` 回归；`dap 45→47`；+2）、**277 `23d1f0f`**（仅测试；`dap 47→49`；+2；3 个核心缺口交主线）、**278 `b6a384e`**（`&dyn Trait` 显示具体 trait 名；`dap 49`、`bin 61→62`；+1）、**279 `47c70f1`/`f947c0c`**（CI 矩阵接入 Linux arm64 + 证据/待修；仅 CI/文档）已提交。
  - Lead 另有文档/工作区提交（UI 拆分、五仓库恢复清单等：`135624a`/`d70abe2` 等），不要覆盖。
- **待修清单**：主线继续项（`const fn` 长度位置/for-each/递归、位域/const 泛型 OQ、长度里的比较·逻辑·浮点求值、字符串/非零指针初值；277 交主线的 3 个核心缺口）留 evidence/OQ，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R12 已提交（`4404dd4` + 状态提交）；修复 AI 278/279 已提交；工作树干净；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分；诊断码 **100**。

## 二、下一步

- **主线 AI（自动下一轮）**：**R13/40**——GL-11a 收口审计/GAP-28 复核：①`const fn` 长度位置（resolve 接 const fn）/for-each；②修复 AI 277 交主线的 3 个核心缺口评估（`&dyn Trait` 字段/payload `E-TYPE-UNKNOWN`；`Vec<&dyn Trait>` `v[0].run` 误报 `E-DOUBLE-DROP`；`&dyn Fn` 字段/Vec 元素调用限制）；③OQ-U-05/06 位域/const 泛型设计稿；之后 P0 GAP-03/07/25 → GL-11b/c/d → GL-11f–k → GL-08/09/10/手册/契约；按台账推进。
- **修复 AI**：续期窗口 30 轮继续待修清单；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；发现修复 AI/Lead WIP 编译/测试不过时不要跑全量门；跑前看进程；改 `.ps1` 后保留 BOM（P-15）。

## 三、本轮（主线 R12）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（`ConstEvalCtx.loop_fuel`/`CONST_LOOP_BUDGET=4096`；`ConstFlow`；`eval_const_fn_body`/`eval_const_block`/`eval_const_stmt` 改 flow；`const_set_local`/`const_bind_loop_local`；`Assign`/`AssignOp`/`While`/`For`/`Loop`/`Break`/`Continue`；`ForEach`/`Unsafe`/`Unchecked` 显式错误；`eval_const_call` 文案更新）。
- 测试：`crates/lanc/tests/const_fn.rs`（3→4 项；R11 循环/赋值负例迁正 + 新边界）。
- 文档：`docs/l9.5/gl-11a-const-fn-loops-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`；`KNOWN_PITFALLS.md` P-28；`gl-11a-const-fn-2026-12-19.md` 加 R12 更新说明；设计文档 05/06/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
