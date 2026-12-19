# Man 语言开发 · 交接文档（新窗口第一读）

> 更新：**2026-12-19**（双 AI；同仓库同路径、不拆 worktree）  
> 本文件只写**当前**；旧版本（387 行，含多段旧“当前”与历史状态）已由主线归档到 `C:\Users\20823\Desktop\Man本地文件\HANDOFF-archive-20261219.md`。历史实测见 `workspace/design/language/21-实测记录（第5轮）.md` 与 Git 历史，不再把旧“当前”段落留在这里。  
> 数字/门禁的最终真源：`status/manifest.json`；本文件与其冲突时，先核对 CI/实测再改。

## 0. 一句话

**语言 Gate-L 未过、无发布；GL-11a 刚完成首刀；目前两个 AI 并行（主线推 Gate-L，修复 AI 清待修清单）。**  
剩余 P0 仍是 **GAP-03 / GAP-07 / GAP-25**；GL-11a 仅 🟡 部分；**不写编辑器/Pure 代码（D72）**。

## 1. 当前基线（2026-12-19）

- **仓库**：`C:\Users\20823\Desktop\Man语言开发`（`main`，已 push；无 worktree、无 `feature/gate-l` 分支）。**当前工作树仅修复 AI 的 WIP（未提交，主线未触碰）**：`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、新 `crates/lanc/tests/const_static_repair.rs`、新 `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`（修复 AI 正在修 §3.2「GL-11a 首刀遗留」3 项）；其余干净。
- **HEAD**：`0fbf140`（审计修死链/状态；纯文档）。
- **代码基线**：主线 `0695dfe`（GL-11a 首刀）+ 修复 `cb0adee`（264）+ `9f90d78`（265）。
- **文档合并/状态**：`091962b`（GL-11a 回填）、`d1c2f3d`（收口）、`0fbf140`（审计清理）。
- **桌面滚动交接**：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`）。
- **桌面工作文件**：`Man交接清单.md`、`Man三环Gate清单.md`、`Man语言ui库-开发规划清单.md`、`Man语言暴力测试规划.md`、`Man语言-待修清单.md`、`Man语言-零基础教程.html`、`猫猫-配置备忘-勿外传.txt`。重复文档已归档到 `Man本地文件\desktop-merged-20261219\`。
- **协作规则**：见 `AGENTS.md` 的“🤝 双 AI 协作” + `Man语言-待修清单.md` 顶部“双 AI 简化规则”。原 `Man双AI协作规则.md` 已删除，不要引用。

## 2. 最近完成

- **主线 GL-11a 首刀（`0695dfe`）**：
  - `const` 标量/单层聚合读；`static`/`static mut` 聚合初始化（数组/结构体/嵌套/`const` 引用/零值）；`static` 初值类型检查。
  - 新 `crates/lanc/tests/const_static.rs` **6 项**；诊断码 **99** 不变；无新关键字/属性/BI/EBNF。
  - 证据：`docs/l9.5/gl-11a-const-static-2026-12-19.md`（§5 验证、§6.2 主线继续项、§6 需修复项）；`21-实测记录` §250。
  - **主线继续项**不要搬进待修清单：算术/位运算/负号/类型转换/比较常量表达式、const 数组长度、嵌套聚合读、枚举/字符串/非零指针/函数指针初值、`LibConst`、`const fn`/fuel/常量折叠/const 泛型/位域/编译期断言/受限编译期代码生成等（详见 evidence §6.2）。
- **修复 AI 待修专项 264（`cb0adee`）**：旧 `manc` 测试稳健化（静默空输出重试；P-18 缓解）；`cargo test -p manc` 58 项；证据 `docs/l6/repair-264-manc-ci-flaky-and-list-cleanup-2026-12-19.md`。
- **修复 AI 待修专项 265（`9f90d78`）**：`lanc test --retry <N>`（1..=20；失败重跑；`test_cmd` 18→19）；证据 `docs/l6/repair-265-lanc-test-retry-2026-12-19.md`。
- **合并/清理**：`feature/gate-l` 已合并回 `main`，`Man语言开发-mainline` worktree 已删除；原目录继续。`main` 上无冲突标记；当前仅修复 AI 的 WIP（见 §1）；旧稿归档见文首。
- **待修清单交接**：GL-11a 首刀遗留的“需修复项”已直接写入 `Man语言-待修清单.md` §3.2（3 项，修复 AI 可认领）；主线继续项留在 evidence §6.2。
- **HANDOFF 重写（2026-12-19）**：本文件按新稿覆盖，只保留当前；旧稿（387 行）归档 `Man本地文件\HANDOFF-archive-20261219.md`。

## 3. 验证状态（2026-12-19 09:2x 核对；不要把“预期”写成“已通过”）

- **合并前官方本地全量门**（`feature/gate-l`，base `0695dfe+cb0adee`，隔离 target/TEMP、串行）：**exit 0 / 1342 passed / 0 failed / 6 ignored / 94 result 行 / 414.1s / 门后孤儿 0**。
- **合并 265 后本地**只跑定向：`test_cmd` **19/19**、`const_static` **6/6**、`cargo fmt --all -- --check` 0；**本地合并后全量门未重跑**。
- **合并后全量 1343 通过（已确认）**：合并提交 `d1c2f3d` 的 Windows CI `Tests` step **success**（`01:11:27Z→01:17:12Z`，job overall success；Ubuntu success；run `50423102495` **completed/success**）。1343 = 合并前官方门 1342 + 修复 265 新增 `test_cmd` 1 项（本地 `test_cmd` 19/19 已验）；`status/manifest.json` 的 `tests: 1343` 现为已确认值（不是预期）。
- **CI**：
  - `0695dfe` CI `50421074068` success；release `50421074010` success；
  - `cb0adee` CI `50421194701` success；`9f90d78` CI `50422706050` success；release `50422706154` success；
  - **合并提交 `d1c2f3d`** CI `50423102495`：**completed/success**（Windows Tests success + Ubuntu success）→ **合并后全量 1343 通过**；
  - 审计文档提交 `0fbf140` CI `50423489862`：Ubuntu success、Windows `Tests` **success**（整 run 收尾中；纯文档）。
- Gate-L 未过；无发布版本；P0 = GAP-03/07/25；GL-11a 🟡 部分；其余 GL/GL-08/09/10 未完成。

## 4. 下一步

- **主线 AI**：合并后 CI 已确认（`d1c2f3d` Windows Tests 绿 → 合并后全量 **1343** 通过）；本地合并后全量门未重跑（如需可补）。然后按优先级：
  1. GL-11a 剩余（evidence §6.2，或按路线继续）；注意修复 AI 当前正在改 `check.rs`/`lower.rs`（266 WIP），避免并发改同文件；
  2. P0 GAP-03 → GAP-07 → GAP-25；
  3. GL-11b/c/d → GL-11f–k → GL-08/09/10、手册/dogfood/契约；
  4. 不抢待修清单小特性；不启动编辑器/Pure（Gate-L 未过）。
- **修复 AI**：当前 WIP 正在修 `Man语言-待修清单.md` §3.2「GL-11a 首刀遗留」3 项（`check.rs`/`lower.rs` + 新 `const_static_repair.rs` + `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`，未提交）；完成后继续 DAP/`lanc test`/Vec/String 等旧待修；只修支线，不碰 P0 设计/GL-11 大题。
- **Lead/用户**：合并 CI 已确认；等修复 AI 266 提交后统一更新状态/交接；对外只写“开发中 / Gate-L 未过 / 未发布”。

## 5. 双 AI 固定规则（简版）

- **同仓库同路径**：都在 `C:\Users\20823\Desktop\Man语言开发`；**不拆 worktree、不新建交接文件**。
- **分工**：主线 = Gate-L 大题；修复 = 待修清单/支线。**主线把需要修的功能直接写 `Man语言-待修清单.md` 原位置**；修复 AI 直接读、认领、修复、删除；主线自己继续的留 evidence。
- **写前排队**：抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读最新 → 改 → 原子写 → 释放；同一时间只一个 AI 写共享文件/提交/跑全量门。
- **提交**：只 `git add` 自己的文件；禁止 `git add -A`/`git add .`；WIP 未清零禁止 `github-sync.ps1`；禁止 `reset --hard`/`checkout -- .`/`clean`/`force push`/改 remote。
- **共享文件**：主线维护 `AGENTS.md`、`KNOWN_PITFALLS.md`、`HANDOFF.md`、`status/manifest.json`、`21-实测记录`、`workspace/`、三环、交接；`Man语言-待修清单.md` 两 AI 共用。修复 AI 的改动摘要交主线合并。
- **验收**：同一时间只一个全量门；轮末只清自己的测试孤儿（`a.out`/`lanc`/QEMU 等）；合并后由 Lead 跑全量门。
- **文档纪律**：当前值只引用 `status/manifest.json`；历史写入 `21-实测记录`；不要在新 HANDOFF 里保留旧“当前”段落。

## 6. 开工阅读顺序

1. 本文件（当前真相）
2. `status/manifest.json`（数字/门禁/阶段）
3. `AGENTS.md`（规则/边界/双 AI/孤儿清理）
4. `KNOWN_PITFALLS.md`（尤其 P-18）
5. 桌面 `Man语言-待修清单.md`（顶部规则 + §3.2）
6. 桌面 `Man三环Gate清单.md`
7. 规范：`C:\Users\20823\Desktop\Man语言设计文档\README.md` + 对应章；历史：`workspace/design/language/21-实测记录（第5轮）.md`

## 7. 关键路径

- 状态/门禁：`status/manifest.json`、`HANDOFF.md`、`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`（镜像 `workspace/planning/Man语言-待修清单.md`）
- GL-11a 证据：`docs/l9.5/gl-11a-const-static-2026-12-19.md`
- 修复证据：`docs/l6/repair-264-*.md`、`docs/l6/repair-265-*.md`、`docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md`（266 WIP）
- 历史：`workspace/design/language/21-实测记录（第5轮）.md`、`docs/l9.5/final-audit-2026-12-18-100.md`
- 桌面归档：`Man本地文件\desktop-merged-20261219\`；旧 HANDOFF 归档：`Man本地文件\HANDOFF-archive-20261219.md`
