# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 197 轮已收口**（项目 **55/60**；续期 50→60 剩 **5 轮**；目标第 **5/10** 轮已执行，下一目标轮 6/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 197 轮**（项目 **55/60**；目标第 **5/10** 轮）：回主线待修清单，做 **DAP 带载荷枚举 payload 显示/展开/求值**（GAP-24 / GL-11e）。
  - 编译器 `-g`：每个带载荷变体发 `Enum::Variant` 合成结构体（字段名 `"0"`…、绝对偏移 `enum_payload_field_offset`、字段类型走 `debug_type_id`；不可表示→跳过）；**`retainedTypes`** 保留（否则 LLVM 从 DWARF 丢弃——实测 IR 有、dwarfdump 没有）；`DICompileUnit` 改到变量收集完后发；枚举深度上限 4。
  - DAP：显示 `Msg::Move(9)` / `Shape::Line(3, 4)` / `Shape::Box(Point { x: 1, y: 2 })`；Locals 带 payload 枚举可展开位置字段；`evaluate` 支持 `m.0` / `m[0]`；单位变体行为不变。
  - 回归：`dap_shows_payload_enum_variant` 扩展 + 新 `dap_shows_payload_enum_fields_and_struct_payload`；dap 13→**14**、全仓 **1255→1256**；证据 `docs/l6/dap-enum-payload-2026-12-16.md`。
  - **CI**：run `49794483950`（`417f00f`）**completed / success**（Windows Tests 1256 项全过 + Ubuntu 绿；工具链 Rust 1.100.1 固定）。
  - **release**：crates 变更触发 release run `49794483833`（`417f00f`）**success**；`dev-latest` Linux full 更新为 **173,498,101 B**（digest `sha256:427b78ae...` 与 `SHA256SUMS-linux`（`427b78ae...`）一致）；严格 Sanity 通过。
- 本地门：exit 0 / **1256** / 93 result 行 / 诊断码 99 / 全门 **583.2s**；conformance 13 / 91.14s；探针 8 / 3.25s；DAP 14 / 7.71s；**门后孤儿 0**。
- 报告：13 / 87.27s / groups 211/211 / ELF true / 探针 8 / 3.15s / grammar 4 / wall 93.35s / `commit=417f00f`。
- 代码基线 `417f00f`（第 197 轮代码提交）；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**（本轮只补其中一项）。
- 账本：项目已用 55/60（剩 5 轮：198–202）；目标已用 5/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 198 轮（项目 56/60；目标第 6/10）**：
   - CI run `49794483950`（`417f00f`）已 **success**（Windows + Ubuntu 全绿）；直接回主线；
   - **回主线待修清单**：P0 GAP-03/07/25、GAP-25 收尾（真机/parser 完整等价性/独立评审/Linux 全量）、DAP 剩余（>32 数组第 32+ 字段、Vec/`&[T]` 聚合元素、结构体字段里的枚举/切片、CFI/多帧、pause、跨平台）、`lanc test` 并行/项目级发现、GL-11；
   - 可选：更新 Windows 资产（full zip/portable/deb 仍 2026-12-12 旧包）。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 5 轮（198–202）；目标剩 5 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP 证据：`docs/l6/dap-enum-payload-2026-12-16.md`；历史：`21` 章 §162–§183
- 门：`scripts\check.cmd`（基线 **1256 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵第 195 轮全绿；Rust 固定 1.100.1；`f4db805`（`49790009820`）全绿；`417f00f`（`49794483950`）**全绿**。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：严格 Sanity 绿（`49794483833`，`417f00f`）；Linux full 173,498,101 B，完整 LLVM 23.1.7；Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`）、**payload 值/展开（第 197 轮：`Msg::Move(9)`/`Shape::Line(3, 4)`/结构体 payload；`m.0`/`m[0]`）**、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体字段里的枚举/切片、payload 不可表示字段（仅变体名）、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- `assert(cond)`：只有条件断言；无 `assert_eq`/失败消息/断言宏；需要 `#[panic_handler]`。
- `lanc test`：MVP+；无并行/项目级发现/panic 捕获；测试源不能含 `fn main`。
- 测试孤儿：第 189 轮根因已修；第 189–197 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 197 轮）

- 代码：`417f00f`（`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/src/dap.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/dap-enum-payload-2026-12-16.md`）。
- 本地门：exit 0 / **1256** / 93 result 行 / 诊断码 99 / 全门 583.2s；conformance 13 / 91.14s；探针 8 / 3.25s；DAP 14 / 7.71s；**门后孤儿 0**。
- 报告：13 / 87.27s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.15s / grammar 4 / wall 93.35s / commit `417f00f`。
- CI：run `49794483950`（`417f00f`）**success**；release：run `49794483833` success；dev-latest Linux full 173,498,101 B（digest 427b78ae... 与 SHA256SUMS-linux 一致）。
- 账本：项目已用 **55/60**（剩 5）；目标已用 5/10；下一目标轮 6/10。
