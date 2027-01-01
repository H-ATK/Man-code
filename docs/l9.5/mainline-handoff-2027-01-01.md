# Man 语言主线交接（2027-01-01 14:50；D522）

你现在接手 Man 语言主线（compiler core writer）。原 Lead 与 core-2 已按用户要求暂停；并行 AI 均已停/完成。以下是当前有效交接。

## 0. 当前落点（先核）
- 仓库：`C:\Users\20823\Desktop\Man语言开发`；branch `main`；HEAD `c50d4057c`（docs 交接）；最终代码提交 `552e4a6fa`；`origin/main` 同步 `c50d4057c`。
- B39 停于 R10/40；R11–R40/B40 不跑。**tests 2917 = B39-R10 基线**（D514+ 新增未重算；最终验证重算）；miscompile 991/991；探针 730 目录/6570；clean 0/10。
- 当前核心：**GL-04e 包可见性 S1–S2 已交**（`f11d5df8c`、`552e4a6fa`）；**S3/S4 未做**；core-2 已暂停，写域无 WIP、无 cargo/lanc 进程。其他 AI 全部 inactive（manual-writer/dap-debug/fixer/auditor/verify-runtime/std-host/b29）。
- 工作区存在历史遗留脏/未跟踪证据（如 `docs/l9.5/gl-05-qemu-verify-2026-12-22.json`、gl-05-fragments/verify 等）；不是本轮 WIP，不要 reset/clean/提交不明文件。
- 门况：**Gate-L NOT_PASSED；Gate-E BLOCKED_BY_GATE_L；Gate-S 未开始；1.0 未完成；IR-83 [P0] OPEN；无正式 Release；无远端 tag（本地 6 个历史 tag 保留）。不称 clean。**
- 外部试用：**D519 后置**——整个语言设计清单全部写完且用户确认后再启动；B7 trial kit/feedback form 仅草稿，不公开/不邀请/不计外部证据；COMMON-01-4 仍 ⬜。

## 1. 先读（省 token，不整读大文件）
1. `AGENTS.md`、`HANDOFF.md`、`status/manifest.json`（当前状态/规则）
2. `设计文档/19-当前有效决策速查.md`（D513–D522）；需要全文再 grep `设计文档/19`。
3. `docs/l9.5/gate-l-closure-mainline-plan-2027-01-01.md`（收口计划/顺序/边界）
4. `docs/l9.5/gl-04e-package-visibility-plan-2027-01-01.md`（**下一步 S3/S4**）
5. `docs/l9.5/open-issues-2027-01-01.md`（ISS 队列/状态）
6. 需要证据时再按需看：`docs/l9.5/independent-preaudit-2027-01-01.md`（R-01..R-12）、`docs/l9.5/iss-20270101-07-verification-2027-01-01.md`、`docs/l9.5/oq-u-05-bitfields-plan-2027-01-01.md`。不要整读 19/21/17/Gate/archive。

## 2. 刚完成/未收口（接手时不要重复或误称完成）
- **GL-04b 用户泛型 v1**：S1–S6（`af11c4165`、`910e46061`、`b746f7f52`、`db5f56283`、`6bc60d69d`、`1042ce592`）；已知缺口：隐式实参推断、方法级泛型、泛型 trait 声明、用户 trait bound/coherence、Vec/Map 级 dogfood、未实例化泛型体检查、LSP。**GL-04b/GAP-05 未收口**。
- **OQ-U-06 const 泛型 v1** `aaae9bd36`：仅 `usize`、显式实参、有限 const 表达式、无默认/推断。GL-11a 未收口。
- **OQ-U-05 位域 S1–S6**：`516ed13f8` / `d26385267` / `7919f8d69` / `b06e31aaa` / `2725a829d`；`bitfields` 14/14；已知限制：const/static/const fn 位域构造读取 v1 显式拒绝、volatile/MMIO 位域 RMW 不做、C 位域布局交叉验证/真实 MMIO/独立复核未做。**GAP-28/GL-11a 未收口**。
- **GL-04e 包可见性**：S1 `f11d5df8c`（最小包模型）+ S2 `552e4a6fa`（resolver 记录 internal；跨包引用/use/常量 → `E-ITEM-INTERNAL`；trait/impl/方法 `#[internal]` → `E-ATTR-UNSUPPORTED`；`package_visibility` 6/6、l-hir visibility 13、checks 406/1 ignored 等）。**S3/S4 未做**（S3: transitive 依赖、泛型 internal、`lanc build` 正负、无 manifest 回归、公开 API 运行期固化；S4: 07/22 文档回填）。
- **GL-11e/DAP**：panic 帧 `4110fd85e`、调用者帧 `97c272771`、词法块 `93f67a816`、全局 DWARF `6d2ac69a4`、DAP Globals `38b2b6c75`；DAP-only 已尽；ISS-05（CFI/跨平台/裸机/panic 载荷）、ISS-06（Box/HashMap 局部 DWARF、print 行、decl_line）仍待跨域。GL-11e/GAP-24 未关。
- **GL-05 文档**：B0–B9（教程 v0.3.6、104 码完整清单、参考手册、B8/B9 同步位域 S1–S6）；GL-05 未关闭；v0.3.6 未归档/未独立复核。
- **COMMON-01**：B6 证据 `51ae12fad`；B7 试用包仅草稿（D519 后置）；B9 同步；独立 AI 预审 `3defa8add`/`3aad59442`（无严重过度声明/新 P0；非外部人工审计）；运行态有界观察 `3692da63c`（Windows 12 命令 exit0、目标 socket 0；非抓包/断网；COMMON-01-2 仍部分；ISS-08 OPEN）；COMMON-01-4 未达成、未关闭。
- **ISS-07 P1**：`ty.rs` Volatile/Mmio 结构体字段错位，core-2 修 `b06e31aaa`，fixer 独立复核 `39efed859` → FIXED；3 个新测试；残余风险见复核报告。
- 独立预审 R-02..R-12 已列最终验证清单（CI 后置、tests 2917 基线、提交信息计数写反、文档漂移、本地历史 tag 措辞、双写者风险、脏证据、std 首次 exit1 未复现、D398 解读、切片≠收口、试用后置）。**最终验证阶段再收回，不现在做全量门/性能/优化。**

## 3. 你接下来的任务
**先接 GL-04e S3 → S4**（详见 `docs/l9.5/gl-04e-package-visibility-plan-2027-01-01.md`）：
- S3：transitive 依赖、泛型 internal、`lanc build` 正负、无 manifest 回归、公开 API 运行期固化；S4：07 §3.1.2/§3.2.1/§3.2.2/§3.4.4 + 22 GAP-07/GAP-05 现状回填；不写 GAP/Gate/IR 收口。
- 完成后按 Lead 排程/用户指示继续：**GL-04f → GL-08 核心接入**（std-host 已有独立 `std/` 55/55 运行时参考，待核心接 `std/`、PlatformSpec、`E-PLATFORM-*`、`try_*`/OOM；ISS-02）；D90 的 **OQ-U-08/09、GAP-03** 仍在 1.0 清单后序，不丢弃、不后置出 1.0；GL-04a/c/d、GL-11a–k 剩余依清单。
- 每切片轻量自检：编译 + fmt + 定向测试/相关回归 + diff 自审；无问题 → 提交+push → 继续，**不等 Lead 逐步确认**；发现当前项问题直接修；发现既有/超范围问题写 `docs/l9.5/open-issues-2027-01-01.md`，报告用户/由用户决定是否派 fixer。不要留半成品/不静默降级。

## 4. 必须遵守的规则
- **D514 清单优先**：中期不做全量 `scripts\check.cmd`、完整 conformance/QEMU、全量 `miscompile_probes` checkpoint、等待 CI、性能/优化/真机/独立审计；最终全清单写完后恢复 D91 全量门/完整 conformance/独立复核/verify/L2。期间不称 clean/不关 Gate/IR；P0 不 waiver。
- **D515**：能并行才并行；当前只有你接手，不要假设其他 AI 在跑；共享核心文件只由你写；少读（grep/定向）、短报告、无全量门/探针/性能。
- **D517 提交**：只 `git add -- <自己的文件...>` 后 `git commit --only -m '...' -- <自己的文件...>`（或 `git commit -m '...' -- <自己的文件...>`）；提交后 `git show --stat --oneline HEAD` 核对只含自己的文件；禁止 `git add -A`/整目录/`reset`/`clean`；只推 main，不改 remote；docs-only 可 `[skip ci]`，code/fix 不 skip。
- **D519 试用后置**：整个语言设计清单写完并用户确认前，不搞试用、不发帖/邀请、不发布二进制/tag/Release、不填外部用户结果；B7 仅草稿。
- 不写编辑器/三 UI/四驱动库/嵌入式内核/Pure/Man-App 实现；不新增 Gate/语法/第六模式/方言；不改 17/19 历史（只追加 D）；不发布/tag；无付费；不设 schedule/不新派 AI（除用户明确要求）。
- **D509 防膨胀**：入口（AGENTS/HANDOFF/manifest）有硬上限（AGENTS≤14336B、HANDOFF≤8192B、manifest≤30720B）；提交前 `python scripts/doc_budget.py` 必须通过；勿整读大文件；长内容进 `docs/l9.5`/19/archive。
- 当前口径：Gate-L NOT_PASSED、1.0 未完成、不称 clean；tests 2917 = B39-R10 基线（D514+ 未重算）；无正式 Release/无远端 tag（本地 6 个历史 tag 保留）；D398 为 D518 Lead 解读（lanc musl static-pie；完整工具链最低 glibc≥2.38；Rocky 9.9 不过；Rocky 10.3/Ubuntu 24.04/Fedora 43 通过；Debian 12 占位；旧 glibc 工具链不做；GL-01/GL-10 未过）。

## 5. 交接确认
- 先 `git log -1` / `git status` 核对 HEAD `c50d4057c` 与工作区；如有他人残留 WIP 不要动。
- 复跑 `cargo test -p lanc --test package_visibility` 与必要定向测试，确认起点；然后从 GL-04e S3 开始。
- 接手后按用户要求更新状态；本交接基于 2027-01-01 14:50 D522。
