# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 199 轮已收口**（项目 **57/60**；续期 50→60 剩 **3 轮**；目标第 **7/10** 轮已执行，下一目标轮 8/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 199 轮**（项目 **57/60**；目标第 **7/10** 轮）：**DAP 结构体字段枚举/`Vec<Enum>` 元素** + 按并行 AI 抽查修 **2 个 P1**。
  - DAP：`debug_type_name` 支持枚举（`Vec<Msg>` 不再退化 `Vec<T>`）；枚举 DIE `size` 改为整枚举布局大小（单位 4B/带载荷 `Msg` 16B；tag 仍偏移 0）；结构体/数组字段里的枚举显示值（`Holder { color: Color::Green, msg: Msg::Move(7) }`）；`Vec<Msg>`/`&[Msg]` 前 8 个元素 `elems: [Msg::Move(9), Msg::Quit]`；`evaluate v[0]`/`v[1]`；Locals 展开；回归 `dap_shows_enum_fields_and_vec_elements`（dap 14→15）。
  - **P1 修复 1**：DAP `evaluate` 非 ASCII（中文/emoji）原 `&expr[i..i+2]` panic → 操作符改字节比较、非 ASCII 返回明确错误且会话存活；单测 + 端到端 `dap_evaluate_non_ascii_returns_error_and_stays_alive`（dap 15→16）。
  - **P1 修复 2**：`lanc test` 测试返回 256 在 Unix 低 8 位变 0 → 假通过；生成 main 把 `<0|>255` 归一为 1、`1..=255` 保留；回归 `lanc_test_normalizes_out_of_range_return_codes`（test_cmd 8→9）。
  - 全仓 **1259→1261**；并行 AI `140f520`/`1fc5c47` 清理待修清单并核验，本窗口已合并/同步（未回滚）；另 1 项 P2（测试 panic handler 需退出型/无超时）继续登记。
  - **本地门**：首跑因并行进程占用 `target\debug\lanc.exe` 在 QEMU smoke 失败（环境；非代码），确认无残留后重跑 **exit 0 / 1261 / 383.3s / 门后孤儿 0**。
  - **CI/release**：`5f1b243` release run `49807215827` **success**（dev-latest Linux full **173,524,607 B**，digest `8b7c98cc...` 与 SHA256SUMS-linux 一致）；CI run `49807215631` **success**（Windows 1261 项全过 + Ubuntu 绿）；`f4effd5`（199 特性）CI `49803696564` / release `49803696561` 均 success；并行 AI `140f520` CI `49803937677` success。
- 报告：13 / 70.53s / groups 211/211 / ELF true / 探针 8 / 4.2s / grammar 4 / wall 77.32s / `commit=5f1b243`。
- 证据：`docs/l6/dap-enum-fields-2026-12-16.md`、`docs/l6/lanc-test-2026-12-16.md`、21 §185。
- 代码基线 `5f1b243`；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 57/60（剩 3 轮：200–202）；目标已用 7/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 200 轮（项目 58/60；目标第 8/10）**：
   - CI run `49807215631` 与 release `49807215827` 均已 **success**；直接回主线；
   - **P2**：`lanc test` 测试 panic handler 约定（退出型/无超时）——至少文档/help 已写明；可加超时/注入约定；
   - **P0 GAP-03/07/25**、GAP-25 收尾（真机/parser 完整等价性/独立评审/Linux 全量）；
   - DAP 剩余：>32 数组第 32+ 字段、Vec 聚合元素（结构体/String/Vec）、结构体字段切片、结构体内枚举 payload 子 ref、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、跨平台；
   - `lanc test` 剩余：参数化、断言宏/`assert_eq`、shuffle、超时、跨文件 fixture；
   - 可选：更新 Windows 资产（full zip/portable/deb 仍 2026-12-12 旧包）。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - 注意**并行 AI**：它可能同时改 `workspace/planning/Man语言-待修清单.md` 并提交；同步前先核对（`git log` / `git status`），不要覆盖/回滚它的提交；待修清单改动后确保桌面与镜像一致。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 3 轮（200–202）；目标剩 3 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；测试/DAP 证据：`docs/l6/lanc-test-2026-12-16.md`、`docs/l6/dap-enum-payload-2026-12-16.md`、`docs/l6/dap-enum-fields-2026-12-16.md`；历史：`21` 章 §162–§185
- 门：`scripts\check.cmd`（基线 **1261 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–199 轮全绿；Rust 固定 1.100.1；`5f1b243`（`49807215631`）**全绿**；并行 AI 的 `140f520`、`1fc5c47` 也绿。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`f4effd5` run `49803696561` success；`5f1b243` run `49807215827` **success**（dev-latest Linux full 173,524,607 B，digest `8b7c98cc...`）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一；**未做**：参数化、断言宏/`assert_eq`、shuffle、超时/看门狗、跨文件导入/fixture、实时流式输出；**测试文件须提供退出型 `#[panic_handler]`（默认 `loop {}` 会挂住；无超时）**。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/**枚举**元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：>32 数组第 32+ 字段、`Vec<T>` 结构体/String/Vec 聚合元素、结构体字段里的切片、结构体内枚举 payload 子 ref、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–199 轮门后均 0（199 首跑因并行进程锁失败，非孤儿）。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 199 轮）

- 代码：`f4effd5`（DAP 枚举字段/Vec 元素/枚举 DIE size）、`5f1b243`（2 个 P1 修复）；证据文档 `docs/l6/dap-enum-fields-2026-12-16.md`、`docs/l6/lanc-test-2026-12-16.md`。
- 本地门（重跑）：exit 0 / **1261** / 93 result 行 / 诊断码 99 / 全门 383.3s；conformance 13 / 71.48s；探针 8 / 3.75s；DAP 16 / 9.71s；**门后孤儿 0**。首跑失败 = 并行进程锁 `lanc.exe`（os error 5，环境）。
- 报告：13 / 70.53s / groups 211/211 / ELF equal+smoke true / 探针 8 / 4.2s / grammar 4 / wall 77.32s / commit `5f1b243`。
- CI/release：`f4effd5` CI `49803696564`/release `49803696561` success；`5f1b243` CI `49807215631` **success**（Windows 1261 + Ubuntu），release `49807215827` success（dev-latest 173,524,607 B）。
- 账本：项目已用 **57/60**（剩 3）；目标已用 7/10；下一目标轮 8/10。
