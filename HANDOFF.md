# Man 语言开发 · 交接文档（新窗口第一读）

> 更新：**2026-12-20 08:4x**（双 AI；同仓库同路径、不拆 worktree；**主线新一批 40 轮进行中：R1/40**；上一批 R1–R40 已收口（`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 已启动**（342 已落：DAP `supportsExceptionInfoRequest=true`，dap 92→93））
> 本文件只写**当前**；历史实测见 `设计文档/21-实测记录（第5轮）.md` 与 Git 历史。
> 数字/门禁最终真源：`status/manifest.json`；本文件与其冲突时先核对 CI/实测再改。

> **📢 2026-12-19 设计文档/规划清单已迁入项目仓（所有 AI 必读；旧路径失效）**：语言设计文档=`Man语言开发\设计文档\`；共享清单=`Man语言开发\规划清单\`（三环/待修/暴力/交接）；编辑器=`Man编辑器开发\设计文档\`；Pure=`Pure系统开发\设计文档\`；`workspace/design|gates|planning` 镜像已删除。**双 AI：待修清单=`Man语言开发\规划清单\Man语言-待修清单.md`；交接=`规划清单\Man交接清单.md`；锁=`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`。**

## 0. 一句话

**语言 Gate-L 未过、无发布；P0 = GAP-03 / GAP-07 / GAP-25 仍 🟡。** 主线**新一批 40 轮（R1–R40，2026-12-20 起）**进行中：**R1 完成**（GAP-03 细化第一刀：owned enum `match` 静态 move 追踪 + 未绑定 owned 载荷析构；修 double-free；tests 1523）。修复 AI goal 40/40 已收口（199/200），新窗口 342–381 已起；两个 AI 并行：主线推 Gate-L，修复 AI 清待修清单。**不写编辑器/Pure 代码（D72）**。

## 1. 当前基线（2026-12-20）

- **仓库**：`C:\Users\20823\Desktop\Man语言开发`（`main`，已 push；无 worktree、无 `feature/gate-l` 分支）。
- **HEAD**：主线 R1 **`f65c10a`**（+状态提交）；其前 `ba507ca`（修复 AI 342 证据）/`4cc8e73` 342/`51d4e13` 341 待修回填/`2857fdb` 341 收尾/`e96c0b6` 上批 R40 回填。
- **主线新一批 40 轮**：台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md`（R1..R40；R1 完成；R2 待开）；上一批：`docs/l9.5/mainline-40-rounds-2026-12-19.md` + `docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`。
- **测试基线**：修复 AI 341 最终稳定树门 **1521 passed / 0 failed / 6 ignored**（cargo workspace 1519 + 2 显式 ignored；121 二进制）；**R1 官方门 1523**（= 基线 1521 + R1 `enum_drop` 1 + 342 `dap` 1；cargo workspace 1521 + 2 显式 ignored；123 结果行）；诊断码 **100**。
- **诊断码**：**100**（`E-*` 97 + `W-*` 3）；18 章 §3.0 由 `scripts/gen-diag-list.ps1` 重生成。
- **修复 AI**：goal 40/40 收口（窗口 300–339 满 + 340–341；341=199/200）；**新窗口 342–381**（342 已落：`4cc8e73` DAP 能力位 `supportsExceptionInfoRequest=true`，dap 92→93 + `ba507ca` 证据；342 待修回填/343+ 进行中，不碰）。
- **滚动交接**：`规划清单\Man交接清单.md`；**待修清单**：`规划清单\Man语言-待修清单.md`（修复 AI 维护；主线只把需修复项写入）；**坑**：`KNOWN_PITFALLS.md`（P-58 最新）。
- **协作规则**：见 `AGENTS.md`“🤝 双 AI 协作” + 待修清单顶部“双 AI 简化规则”：共享文件写前抢锁→重读→改→原子写→释放；只 `git add` 自己文件；不用 `github-sync.ps1`；同一时间只一个全量门；修复 AI 快速提交按 P-51（门开跑快照；窗内 Cargo 提交→touch 后定向复跑；如实记账）。

## 2. 最近完成

- **主线新一批 R1/40（2026-12-20）**：**GAP-03 细化第一刀——owned enum `match` 静态 move 追踪（修 double-free）+ 未绑定 owned 载荷析构**。证据 `docs/l9.5/gap-03-enum-match-move-2026-12-20.md`、21 §291、P-58。
  - **旧代码实测 P0**：`match m { Msg::Text(s) => ... }` 后 `drop(m)`/再 `match m`/`take(m)` → `--check` 0、`--run` **116**（双 free；lowering 的 moved 只抑制自动 Drop，move_check 对 `EnumPayload` 不标移走）。
  - **修**：`move_check` `EnumPayload` owned 字段 → 标 scrutinee 移走（同地点多次拆取放行；Copy 不标）→ `drop(m)`=`E-DOUBLE-DROP`、复用/再匹配/传参=`E-USE-AFTER-MOVE`、`match h.p` 后 `drop(h)`=`E-USE-AFTER-MOVE`；`lower_match` 消费判定 `needs_drop && (arms_bind_owned || temp)`：未绑定 owned 字段→隐藏 `unbound`、wildcard 兜底→隐藏 `unbound_enum`（整 enum）、temp 一律消费；非消费（`Text(_)`/Copy 绑定）语义不变；纯数据 enum 不变。
  - **测试**：`crates/lanc/tests/enum_drop.rs` 2→**3** 项 `owned_match_moves_scrutinee_and_drops_unbound_payloads`（正例 9 场景 + MIR/IR 证据 + 5 负例）；旧探针 run 116 → check=1。
  - **门**：precheck 223.8s（47 行/770 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；官方门 08:23:21–08:31:53（开跑 HEAD `ba507ca` 含 342；门末 HEAD 仍 `ba507ca` → 门期间无其他提交）：**exit 0 / 1523 passed / 0 failed / 6 ignored / 123 行 / 511.7s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14；fmt/clippy 0；QEMU+QEMU boot+H1 fuzz 过。
  - **边界**：无按 arm 路径敏感 move（并集保守）；binding 仍函数末 Drop；arm body 语法仅单表达式（`return`/`break`/`if` 块不可作 arm body；提前退出不可达；隐藏局部随函数返回/外层作用域 Drop）；`match` 按引用绑定仍不支持；`*r` 移动、闭包捕获 owned、`Box` 字段部分移动、线程/锁/SMP/litmus 仍缺。
- **上一批 R1–R40（2026-12-19→20，已收口）**：R33 stdout 差分、R34 Cap 生命周期、R35 退出码/生成式差分、R36/R38 HashMap 两刀、R37 EFAULT 可区分（`*_checked`）、R39 `-Os` 六路差分 + CI 工件、R40 收口；最终 1497（后修复 AI 到 1521）。最终审计 `docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`。
- **修复 AI 341 收口（2026-12-20）**：窗口 300–339 满 + 340–341；项目 199/200；最终门 1521；真实修复：326/328/329/331/333/334/337/327/336/325/330/321/322 等；证据 `docs/l6/repair-306..341-*.md`、`docs/l7/acceptance-18.8.md`。342 起新窗口。

## 3. 验证状态（不要把“预期”写成“已通过”）

- **主线新一批 R1**：precheck 223.8s 全过（47 行 / 770 passed / 0 failed / 1 ignored）；**官方门 1523 passed / 0 failed / 6 ignored / 511.7s / QUALITY GATE PASSED / 门后孤儿 0**（`ba507ca`+R1；门期间无其他提交）。
- **CI**：R1 `f65c10a` 推送后触发（pending；R2 回填）；342 `4cc8e73`/`ba507ca` CI 由修复 AI 跟踪；上批 R38–R40 CI/工件已核验（`conformance-report-windows` 6 个工件）。
- **修复 AI 341 最终门**：1521 passed / 0 failed / 6 ignored（cargo 1519+2 显式；约 9min）。
- **诊断码**：100；**EBNF** 65 规则/38 样本；**conformance** 14 tests（正 108×5 档 + 负 118、226 组；target_runs 6；H2 差分 12/8/6 × `-O0/-O2/-Os`；归档 10；探针 8 测试）。
- **Gate-L**：**未过**（P0 GAP-03/07/25 仍 🟡）；**无发布**（`dev-latest` 滚动预发布 ≠ 1.0 发布；对外只写“开发中 / Gate-L 未过 / 未发布”）。

## 4. 下一步

- **主线 AI（新一批 40 轮）**：**R2/40** 候选——① GAP-03 继续：`*r` 通过引用移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop；② GAP-07 第六刀：`read_checked`/`write_checked`/`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；③ GAP-25：`-O1/-O3` 差分（10 路）、H2 随机常驻/扩量、parser 等价性、真实负载基准；④ GL-11c 剩余（HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；`Box` 剩余；std/async/TLS/threads）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core；345+ 待修回填继续。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外口径不变；OQ-U-10 已裁决并 R34 实现；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 P-51；P-48/52/53/54/55/56/57/58 见 `KNOWN_PITFALLS.md`；先全仓 `cargo fmt --check` 再开 gate；precheck 清单含 `checks`/`move_borrow`/`enum_drop`/`audit_cap`/`cap_lifecycle`/`hashmap`/`user_copy`/`user_ptr`/`user_range`/`box_heap`/`test_cmd`/`cli`/`l-types`/`--bin lanc`（全量门再含 `dap`/`conformance`/`cap_qemu` 等）。

## 5. 关键文档索引

- 账本：`docs/l9.5/mainline-40-rounds-2026-12-20.md`（新批）、`mainline-40-rounds-2026-12-19.md`（上批）、`mainline-40-rounds-final-audit-2026-12-20.md`（上批审计）。
- 本轮：`docs/l9.5/gap-03-enum-match-move-2026-12-20.md`；21 §291；22 GAP-03；17；三环；P-58。
- 上批：`docs/l9.5/gap-{25-differential,07-cap-lifecycle,25-diff2,30-hashmap,07-efault,30-hashmap-cap,25-os-ci}-2026-12-19.md`、P-54–P-57。
- 修复：`docs/l6/repair-*.md`、`docs/l7/acceptance-18.8.md`、待修清单。
- 规范/清单：`设计文档/README.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man交接清单.md`、`规划清单/Man语言-待修清单.md`。
