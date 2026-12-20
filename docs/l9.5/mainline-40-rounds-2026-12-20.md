# 主线 40 轮台账（新一批，2026-12-20 用户指示：“继续。每轮结束后自动下一轮。直接开40轮”）

> **用户指示（2026-12-20 08:14）**：“继续。每轮结束后自动下一轮。直接开40轮” → 主线**新一批 40 轮：R1..R40**（2026-12-20 起）。
> **上一批**：R1–R40（2026-12-19→20）已完成并收口，见 `docs/l9.5/mainline-40-rounds-2026-12-19.md` 与 `docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`（R33–R40 本会话增量：stdout 差分、Cap 生命周期、退出码/生成式差分、HashMap 两刀、EFAIL 可区分、`-Os` 六路 + CI 工件；最终 tests 1497，修复 AI 后续到 1521）。
> **修复 AI**：其 goal 40/40 已收口（窗口 300–339 满 40 轮 + 340–341 续行；项目 199/200；最终稳定树门 **1521 passed / 0 failed / 6 ignored**；HEAD `51d4e13`；无锁、无 WIP、工作树干净）。本批主线以 **1521** 为基线起算。
> **执行方式**：本台账 R1..R40；每轮 = 一个可验证主线增量（实现 + 测试 + 证据/文档 + 状态/交接 + 提交推送 + 孤儿清理）；轮末自动进入下一轮（不逐轮等用户）。
> **协作规则**（双 AI 简化规则）：同仓库/同路径、不拆 worktree；不碰修复 AI 的待修支线/WIP；共享文件写前抢 `Man本地文件\ai-write.lock`；只 `git add` 自己的文件；不用 `github-sync.ps1`；同一时间只一个全量门；主线未完成项留 evidence，需修复项进 `规划清单\Man语言-待修清单.md`。
> **Gate-L 未过、无发布**；每轮如实记录，不把“预期”写成“通过”；测试数以官方门（`scripts\check.cmd`）为准。

## 1. 当前

- **当前轮**：R5 完成（`043d5fd`）；自动下一轮 = **R6/40**（GAP-03 继续：`Box` 非 Copy `*b=`/`box_set` / 按 arm 结束 Drop / FnMut·FnOnce / 瘦引用存聚合跟踪 / 下标移出；或 GAP-07 第七刀 / GL-11c 剩余 / GL-11a）
- **当前 HEAD**：`043d5fd`（R5 feature/tests/evidence/docs；状态提交紧随；上一基线 `6dcdf6f` 修复 AI 366 待修回填 / `4b4515d` 366 / `bb0e099` 365 / `6ad8b2c` 364 P0 / `22d8696` 364 / `706d965` 363 / `d211c84` 362 / `82acbaa` 361 / `30f629d` 360 / `ba8314e` 359 / `2a8f697` 358 / `122c1c6` R4）
- **基线**：修复 AI 341 最终稳定树门 **1521 passed / 0 failed / 6 ignored**（cargo workspace 1519 + 2 显式 ignored；121 测试二进制；`checks` 365+1 ignored、`conformance` 14、`dap` 92、`cli` 23、`test_cmd` 24、`bin` 63）；诊断码 **100**；主线上一批收口 1497。
- **并行**：修复 AI goal 收口（199/200，窗口 300–339 满）；318+ 后续由修复 AI 维护（本轮开始前已收口，无 WIP）；Lead 文档提交照常；主线只 add 自己文件。
- **Gate-L 状态**：**未过**（P0 = GAP-03/07/25 仍 🟡）；无发布；对外只写“开发中 / Gate-L 未过 / 未发布”。

## 2. 新一批 40 轮路线图（可调整；以台账/证据为准）

- **R1–R4：P0 GAP-03 细化** — R1：owned enum `match` 静态 move 追踪（修 double-free：match 绑定后 `drop(m)`/复用旧代码放行、运行时 exit 116）+ 部分绑定/未命中 arm 未绑定 owned 载荷析构（隐藏 `unbound`/`unbound_enum`；temp scrutinee 消费）；后续：`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、`match` 绑定 drop 时机/按 arm、线程/锁/SMP/litmus 评估。
- **R5–R10：P0 GAP-07 第六刀起** — `read_checked`/`write_checked`/`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估、跨包域/syscall 边界等。
- **R11–R16：P0 GAP-25 收口** — `-O1/-O3` 差分（10 路）、H2 随机常驻/扩量、parser 等价性、真实负载基准（GAP-13）、Linux 宿主原生全量评估、独立评审清单。
- **R17–R24：GL-11c 剩余** — HashMap 其他键值/`Entry`/`for` 迭代/`try_reserve`/`shrink_to_fit`；`Box` 剩余（`box_set`/非 Copy `*b=`/`Box<dyn Trait>`/模式解构）；std 系统子集（`Rc`/`Arc`/`BTreeMap` 等）；async/事件循环；TLS/threads。
- **R25–R30：GL-11a/b 剩余** — 位域（OQ-U-05）、const 泛型（OQ-U-06）、`const fn` 长度位置、枚举 `==`、`const fn` unsafe；返回借用传播、Index·Deref 精确路径。
- **R31–R36：GL-11d/11f–k（真机/性能/独立验证/调试/测试/工具链）** — 调试信息、性能基准、独立验证脚本、测试工具链、真实目标/裸机覆盖。
- **R37–R40：GL-08/09/10、手册/dogfood/契约 + 收口** — 平台契约、稳定性、手册、dogfood、契约生成、最终审计（Gate-L 未过前不宣称完成/发布）。

## 3. 轮次记录

| 轮 | 日期 | 主题（P0/GL） | 交付/证据 | 状态 | 提交 | 测试 | 门/CI |
|---|---|---|---|---|---|---|---|
| R1 | 2026-12-20 | **GAP-03 细化 第一刀：owned enum `match` 的静态 move 追踪（修 double-free）+ 未绑定/兜底/temp owned 载荷析构** | 证据 `docs/l9.5/gap-03-enum-match-move-2026-12-20.md`；21 §291；22 GAP-03；17；三环；P-58；`tests/enum_drop.rs` 2→3 项（正例 9 场景 + MIR/IR 证据 + 5 负例）；旧代码探针 p1/p2 `--run` 116 → 修复后 `--check` 1（E-DOUBLE-DROP / E-USE-AFTER-MOVE） | ✅ | `f65c10a`（+状态提交） | precheck 223.8s（47 行/770 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0）；**官方门 08:23:21–08:31:53（开跑 `ba507ca`（342 证据）+R1；门末 HEAD 仍 `ba507ca` → 门期间无其他提交）：exit 0 / 1523 passed / 0 failed / 6 ignored / 123 行 / 511.7s / QUALITY GATE PASSED / 门后孤儿 0**（1523 = 基线 1521 + R1 enum_drop 1 + 342 dap 1；cargo workspace 1521 + 2 显式 ignored）；conformance 14/14；CI：R1 推送后触发 pending（R2 回填） |
| R2 | 2026-12-20 | **GAP-07 第六刀：checked 单元素用户内存读/写 `user_read_checked`/`user_write_checked`（i64 `0`=成功/`-1`=算术非法/空指针/`index>=len` 越界；失败不触碰内存；元素纯数据非零大小含聚合；`unsafe`+审计计入；`#[no_alloc]` 允许；逐元素 helper align 1；无新诊断码/关键字/EBNF/样本）** | 证据 `docs/l9.5/gap-07-user-rw-checked-2026-12-20.md`；21 §292；22 GAP-07；17；三环；03 BI-09；10 §3.6.3；手册；P-59；新测试 `crates/lanc/tests/user_rw_checked.rs` 2 项（正向 12 场景 + IR/MIR + 14 负例 + 审计 bad/good/both） | ✅ | `58b0e8b`（+状态提交） | precheck 225.9s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0；user_rw_checked 2/2）；**官方门 08:41:29–08:50:12（开跑 `6b1af90`（345 证据）+R2；窗内 346/347 仅 tests/dap.rs → 门末 `e29e424`；P-51 定向 dap 98/98）：exit 0 / 1528 passed / 0 failed / 6 ignored / 124 行 / 503.4s / QUALITY GATE PASSED / 门后孤儿 0**（1528 = 基线 1525 + 343/344/345 dap 3 + R2 2；cargo workspace 1526 + 2 显式 ignored）；conformance 14/14；**最终 1530 = 门 1528 + 346/347 dap 2**；CI：R2 推送后触发 pending（R3 回填） |
| R3 | 2026-12-20 | **GAP-25 第四刀：三套 H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路（Man/clang 各 5 档）+ 报告 `h2_diff_opt_levels=5`**（退出码 12/stdout 8/生成式 6；`-O1/-O3` 进 H2 差分；无新测试函数；QEMU 目标机仍 `-O0/-O2`；CI 工件步骤不变） | 证据 `docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`；21 §293；22 GAP-25；17；三环；P-60；报告重生成（155.4s，commit=d46be08，conformance 14/14 146.76s，`h2_diff_opt_levels=5`） | ✅ | `b0cad23`（+状态提交） | precheck 178.6s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 0）；**官方门 09:00:44–09:09:36（开跑 `657cce6`（348 证据）+R3；窗内 349/350 仅 tests/cli.rs + 新 tests/lsp.rs → 门末 `2b04894`；P-51 定向 cli 24/24 + lsp 1/1）：exit 0 / 1531 passed / 0 failed / 6 ignored / 124 行 / 531.7s / QUALITY GATE PASSED / 门后孤儿 0**（1531 = 基线 1531；cargo workspace 1529 + 2 显式 ignored）；conformance 14/14（146.76s，十路）；**最终 1533 = 门 1531 + 349 cli 1 + 350 lsp 1**；CI：R3 推送后触发 pending（R4 回填/核验新工件） |
| R4 | 2026-12-20 | **GAP-03 第二刀：禁止从引用/解引用后移出/释放 owned 值（`*r`、`h.s` 经 `&`/`&mut`、`match *e`、`return h.s`、`consume(h.s)`、`W(r.s)`、`vec_push/set/insert(v, …, r.s)`、`string_free(r.s)`、`vec_free(r.v)`、`box_take(r.b)`、`box_new(r.s)`、`cap_revoke(r.c)`）——新诊断码 `E-MOVE-OUT-OF-REF`（101，Rust E0507）；`move_check` 10 处 move 点守卫（拒绝时不标移走）；引用只读/owned 局部字段 move/`box_take(b)` 允许；修旧代码 `--run` exit 116 双 free/UAF；`arr[i]` 下标移出仍保守整根 move（泄漏不双 free）** | 证据 `docs/l9.5/gap-03-move-out-of-ref-2026-12-20.md`；21 §294；22 GAP-03；17；三环；08/09/10；18（§3.0 重生成 101 + 口径）；P-61；新测试 `crates/lanc/tests/move_out_of_ref.rs` 2 项（16 负例 + 引用只读/owned 局部 move 正向） | ✅ | `122c1c6`（+状态提交） | precheck 208.3s（49 行/778 passed/0 failed/1 ignored；clippy 首轮 101 修 test doc 后复跑 0；fmt 0）；**门尝试 1 失败**（09:24:29–09:24:36，HEAD afb7488：contract 缺 `docs/l2/diagnostics.md` 行 → 修后 `l-frontend` 31 passed）；**门尝试 2：09:30:53–09:39:07（开跑 `e9cf812`（355 证据）+R4；窗内 356/357 落盘 → 门末 `9f91f29`；P-51 定向 bin 63 + cli 28 + lsp 3 + test_cmd 24）：exit 0 / 1540 passed / 0 failed / 6 ignored / 126 行 / 494.5s / QUALITY GATE PASSED / 门后孤儿 0**（1540 = 基线 1538 + R4 2；cargo workspace 1538 + 2 显式 ignored）；conformance 14/14（147s）；**最终 1542 = 门 1540 + 356 lsp 1 + 357 cli 1**；CI：R4 推送后触发 pending（R5 回填）；R1/R2/R3 CI 已核验（R1 ci+release success；R2/R3 ci success、release cancelled；R3 工件 `conformance-report-windows` 1602B=run 50565157541） |
| R5 | 2026-12-20 | **GAP-03 第三刀：闭包捕获 owned 值——Copy 捕获仍快照；String/Vec/Box/HashMap/纯数据聚合 move 进闭包 env（源移走）；闭包体只见 `&T`（只读 Fn）；`needs_drop(Closure)=env`、`is_copy=env`；`@__man_drop_<closure>` 只析构 env；非 Copy 闭包地点调用借用 code/env（Fn 可重复，不移动闭包），`let g=f` 移动、`drop(f);f()` 拒绝；非地点临时 `closure_tmp`；`E-CAP-COPY` 仅留独占句柄/非 Copy 闭包；无新诊断码（101）** | 证据 `docs/l9.5/gap-03-closure-owned-capture-2026-12-20.md`；21 §295；22 GAP-03；17；三环；06/10；P-62；新测试 `crates/lanc/tests/closure_owned_capture.rs` 3 项（正向 6 组 + 9 负例 + Copy 快照/`*r` 正向 + dyn 胖指针借用 7 负例/NLL 正向）；**第二半：`&dyn Fn`/`&dyn Trait` data 借用跟踪（`borrow/check.rs` pass_edges 传播给持有者；`drop/move` 来源 → `E-BORROW-CONFLICT`；NLL 放行）** | ✅ | `043d5fd`（+状态提交） | precheck 195.3s（58 行/850 passed/0 failed/1 ignored；cli 30；clippy 首轮 101 修 collapsible_match 后复跑 0；fmt 0）；**门尝试 1 失败**（09:56–10:03，HEAD d211c84：修复 AI 359 漏 `#[cfg(windows)]` 致 Linux musl check 失败；364 P0 `6ad8b2c` 修复后 musl exit 0；与 R5 无关）；**门尝试 2：10:03:25–10:11:37（开跑 `6ad8b2c`（364 P0）+R5；窗内 365/366 仅测试 → 门末 `6dcdf6f`；P-51 定向 cli 33 + lsp 5）：exit 0 / 1552 passed / 0 failed / 6 ignored / 127 行 / 492.3s / QUALITY GATE PASSED / 门后孤儿 0**（1552 = 基线 1549 + R5 3；cargo workspace 1549 + 2 显式 ignored）；conformance 14/14（147s）；**最终 1554 = 门 1552 + 365 lsp 1 + 366 cli 1**；CI：R4 `c747555` ci success（release cancelled；R4 工件 1601B=run 50568203488）；R5 推送后 pending（R6 回填） |
| R6 | | GAP-03 继续（`Box` 非 Copy `*b=`/`box_set`；按 arm 结束 Drop；FnMut/FnOnce）；或 GAP-07 第七刀（`user_slice_addr`/`cap_revoke_all`/validate 评估）；或 GL-11c 剩余；或 GL-11a 剩余 | ⬜ | | | |

## 4. 说明

- 上批 R1–R40 证据/审计保留：`docs/l9.5/mainline-40-rounds-2026-12-19.md`、`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`、`docs/l9.5/gap-*`（2026-12-19/20）。
- 21 章新节从 **§291** 起（上批止于 §290）。
- 修复 AI 的 300–341 轮证据在 `docs/l6/repair-*.md`、`docs/l7/acceptance-18.8.md`、待修清单；本台账不重复。
