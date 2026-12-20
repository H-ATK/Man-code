# Man 语言开发 · 交接文档（新窗口第一读）

> 更新：**2026-12-20 10:2x**（双 AI；同仓库同路径、不拆 worktree；**主线新一批 40 轮进行中：R3/40**；R1 GAP-03 enum match、R2 GAP-07 user_read/write_checked、R3 GAP-25 `-O1/-O3` 十路差分；上一批 R1–R40 已收口（`docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`）；修复 AI goal 40/40 已收口（341=199/200；最终门 1521），**新窗口 342–381 进行中**（342–350 已落；dap 92→99、cli 23→24、新 lsp +1））
> 本文件只写**当前**；历史实测见 `设计文档/21-实测记录（第5轮）.md` 与 Git 历史。
> 数字/门禁最终真源：`status/manifest.json`；本文件与其冲突时先核对 CI/实测再改。

> **📢 2026-12-19 设计文档/规划清单已迁入项目仓（所有 AI 必读；旧路径失效）**：语言设计文档=`Man语言开发\设计文档\`；共享清单=`Man语言开发\规划清单\`（三环/待修/暴力/交接）；编辑器=`Man编辑器开发\设计文档\`；Pure=`Pure系统开发\设计文档\`；`workspace/design|gates|planning` 镜像已删除。**双 AI：待修清单=`Man语言开发\规划清单\Man语言-待修清单.md`；交接=`规划清单\Man交接清单.md`；锁=`C:\Users\20823\Desktop\Man本地文件\ai-write.lock`。**

## 0. 一句话

**语言 Gate-L 未过、无发布；P0 = GAP-03 / GAP-07 / GAP-25 仍 🟡。** 主线**新一批 40 轮（R1–R40，2026-12-20 起）**进行中：**R1 完成**（GAP-03 细化第一刀：owned enum `match` 静态 move + 未绑定载荷析构；修 double-free）、**R2 完成**（GAP-07 第六刀：`user_read_checked`/`user_write_checked` 单元素 checked 读/写）、**R3 完成**（GAP-25 第四刀：三套 H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`；tests 1533）。修复 AI goal 40/40 已收口（199/200），新窗口 342–381 进行中（dap 92→98）；两个 AI 并行：主线推 Gate-L，修复 AI 清待修清单。**不写编辑器/Pure 代码（D72）**。

## 1. 当前基线（2026-12-20）

- **仓库**：`C:\Users\20823\Desktop\Man语言开发`（`main`，已 push；无 worktree、无 `feature/gate-l` 分支）。
- **HEAD**：主线 R3 **`b0cad23`**（+状态提交）；其前 `2b04894`（修复 AI 350 证据）/`db617e3` 350/`f49793a` 349/`a753ea0` 349/`657cce6` 348/`d46be08` 348/`7912918` 347 补记/`58b0e8b` R2/`9906d77` R2 收口/`f65c10a` R1。
- **主线新一批 40 轮**：台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md`（R1..R40；R1、R2、R3 完成；R4 待开）；上一批：`docs/l9.5/mainline-40-rounds-2026-12-19.md` + `docs/l9.5/mainline-40-rounds-final-audit-2026-12-20.md`。
- **测试基线**：修复 AI 341 最终稳定树门 1521；R1 官方门 1523；R2 官方门 1528；**R3 官方门 1531**（= 基线 1531：R2 最终 1530 + 348 `dap` 1；cargo workspace 1529 + 2 显式 ignored；R3 无新测试函数）；**最终 1533**（+窗内 349 `cli` 1 + 350 新 `lsp` 1；P-51 定向 cli 24/24 + lsp 1/1）；诊断码 **100**。
- **诊断码**：**100**（`E-*` 97 + `W-*` 3）；18 章 §3.0 由 `scripts/gen-diag-list.ps1` 重生成。
- **修复 AI**：goal 40/40 收口（窗口 300–339 满 + 340–341；341=199/200）；**新窗口 342–381 进行中**：342 能力位（dap 92→93）、343 断点拒绝（93→94）、344 stepIn 间接返回行（94→95）、345 stackTrace 分页（95→96）、346 畸形请求（96→97）、347 stepOut 返回地址有断点（97→98）、348 运行中 scopes/variables failure（98→99）、349 env/--version 契约（cli 23→24）、350 新 `lsp` 协议测试（新测试目标 +1）；351+ 观察中，不碰。
- **滚动交接**：`规划清单\Man交接清单.md`；**待修清单**：`规划清单\Man语言-待修清单.md`（修复 AI 维护；主线只把需修复项写入）；**坑**：`KNOWN_PITFALLS.md`（P-58 最新）。
- **协作规则**：见 `AGENTS.md`“🤝 双 AI 协作” + 待修清单顶部“双 AI 简化规则”：共享文件写前抢锁→重读→改→原子写→释放；只 `git add` 自己文件；不用 `github-sync.ps1`；同一时间只一个全量门；修复 AI 快速提交按 P-51（门开跑快照；窗内 Cargo 提交→touch 后定向复跑；如实记账）。

## 2. 最近完成

- **主线新一批 R3/40（2026-12-20）**：**GAP-25 第四刀——三套 H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路（Man/clang 各 5 档）+ 报告 `h2_diff_opt_levels=5`**。证据 `docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`、21 §293、P-60。
  - **交付**：`crates/lanc/tests/conformance.rs` 三套差分（退出码 12 例 / stdout 8 例 / 生成式 6 seeds）Man/clang 档位 `["-O0","-O2","-Os"]` → `["-O0","-O1","-O2","-O3","-Os"]`；`match opt` 标签增 `-O1`/`-O3`；「六路」→「十路」；`CONFORMANCE_INVENTORY diff_opt_levels=5`；断言不变（十路退出码一致/stdout 与手算期望一致/生成式十路一致）；`scripts/conformance-report.ps1` 动态读库存（头注更新）；重生成 `docs/l9.5/conformance-report.json`（155.4s，`commit=d46be08`，`wall=154.15`，conformance `ok/14/146.76s`（10 路 vs 6 路 +50.35s），`h2_diff_opt_levels=5`，positive 108/negative 118/target 6/stdout_diff 8/diff_exit 12/generated_diff 6；probes 8/reg 10；grammar 65/12/11/38；groups 226/226）。
  - **边界**：QEMU 目标机仍 `-O0/-O2`；`fuzz_h2.rs` 夜间 30 例仍 `-O0/-O2`；H2 全量随机非常驻；生成式常驻 6 seeds；报告 `commit`=生成时 HEAD；CI 工件步骤不变（R3 推送后核验新工件，R4 回填）；**CI 工件 ≠ 独立评审**；真机/Linux 宿主原生全量/parser 完整等价性/真实负载基准（GAP-13）/H2 夜间扩量仍缺；**GAP-25 仍 🟡**。
  - **测试/门**：无新测试函数；基线 1531 → **门 1531**（cargo workspace 1529 + 2 显式 ignored）→ **最终 1533**（+窗内 349 cli 1 + 350 lsp 1）；precheck 178.6s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；官方门 09:00:44–09:09:36（开跑 `657cce6`（348 证据）+R3；窗内 349/350 仅 `tests/cli.rs` + 新 `tests/lsp.rs` → 门末 `2b04894`；P-51 定向 cli 24/24 + lsp 1/1）：**exit 0 / 1531 passed / 0 failed / 6 ignored / 124 行 / 531.7s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14（146.76s）。
- **主线新一批 R2/40（2026-12-20）**：**GAP-07 第六刀——checked 单元素用户内存读/写 `user_read_checked`/`user_write_checked`**（`0`=成功、`-1`=算术非法/空指针/`index >= s.len` 越界；失败不触碰内存；元素纯数据非零大小含聚合；`unsafe`+审计计入；`#[no_alloc]` 允许；逐元素 helper `@__man_user_read_chk_*`/`@__man_user_write_chk_*`；无新诊断码/关键字/EBNF/样本）。证据 `docs/l9.5/gap-07-user-rw-checked-2026-12-20.md`、21 §292、P-59。
  - **2 新内建**：`user_read_checked(s: UserSlice<T>, index: usize, out: &mut T) -> i64`（成功读入 `*out` 返回 0；失败 `*out` 不变返回 -1）；`user_write_checked(s: UserSlice<T>, index: usize, value: T) -> i64`（成功写用户内存返回 0；失败不触碰返回 -1）。`-1` 条件：空指针、`index >= s.len`、`index > LIMIT/esz`、`base > LIMIT`、`base+idx*esz` 回绕、`end` 回绕或 `> LIMIT`。
  - **规则**：元素=可复制纯数据且大小>0（零大小 → `E-UNSUPPORTED`）；`index: usize`；读的 `out` 必须 `&mut T`；写的值必须 `T`；结果 `i64`；非尾丢弃 `E-UNUSED-RESULT`；`&out`/`&mut out` → `E-BORROW-CONFLICT`；必须 `unsafe`；`#[no_alloc]` 允许；审计计入 `user_copy_sites`（read+write 计 2）。
  - **测试**：新文件 `crates/lanc/tests/user_rw_checked.rs` 2 项（正向 12 场景 + IR/MIR 证据 + 14 负例 + 审计 bad/good/both）；定向 2/2（0.94s）；旧代码不存在该内建（新功能，不声称旧代码 FAILED）。
  - **门**：precheck 225.9s（48 行/772 passed/0 failed/1 ignored；clippy 7 crate 0；fmt 全仓 0）；官方门 08:41:29–08:50:12（开跑 `6b1af90`（345 证据）+R2；窗内 346/347 仅 `tests/dap.rs` → 门末 `e29e424`；P-51 定向 dap 98/98）：**exit 0 / 1528 passed / 0 failed / 6 ignored / 124 行 / 503.4s / QUALITY GATE PASSED / 门后孤儿 0**；conformance 14/14；**最终 1530**（= 门 1528 + 346/347 dap 2）。
  - **边界**：无页表/CR3/映射权限/硬件 EFAULT/故障处理/validate（`-1` 只算术非法/空指针/越界；算术合法坏地址仍 UB）；TOCTOU；仅单元素（非批量/字节级/非纯数据）；`UserSlice.len` 是调用方声称长度；`index` 是元素索引；用户内存 `align 1` 只 x86_64 宿主验过；`user_slice_addr`/32 位/重叠/`cap_revoke_all`/跨包域/syscall 边界仍缺；**GAP-07 仍 🟡**。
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
- **主线新一批 R2**：precheck 225.9s 全过（48 行 / 772 passed / 0 failed / 1 ignored）；**官方门 1528 passed / 0 failed / 6 ignored / 503.4s / QUALITY GATE PASSED / 门后孤儿 0**（`6b1af90`+R2；窗内 346/347 仅 tests/dap.rs → P-51 定向 dap 98/98；最终 1530）。
- **主线新一批 R3**：precheck 178.6s 全过（48 行 / 772 passed / 0 failed / 1 ignored）；**官方门 1531 passed / 0 failed / 6 ignored / 531.7s / QUALITY GATE PASSED / 门后孤儿 0**（`657cce6`+R3；窗内 349/350 仅测试 → P-51 定向 cli 24/24 + lsp 1/1；最终 1533）；报告重生成 155.4s（conformance 14/14、146.76s、opt_levels 5）。
- **修复 AI 341 最终门**：1521 passed / 0 failed / 6 ignored（cargo 1519+2 显式；约 9min）。
- **诊断码**：100；**EBNF** 65 规则/38 样本；**conformance** 14 tests（正 108×5 档 + 负 118、226 组；target_runs 6；H2 差分 12/8/6 × `-O0/-O2/-Os`；归档 10；探针 8 测试）。
- **Gate-L**：**未过**（P0 GAP-03/07/25 仍 🟡）；**无发布**（`dev-latest` 滚动预发布 ≠ 1.0 发布；对外只写“开发中 / Gate-L 未过 / 未发布”）。

## 4. 下一步

- **主线 AI（新一批 40 轮）**：**R4/40** 候选——① GAP-03 继续：`*r` 通过引用移动 / 闭包捕获 owned / `Box` 字段部分移动 / binding 按 arm 结束 Drop；② GAP-07 第七刀：`user_slice_addr`、`cap_revoke_all(domain)`、validate/页表最小设计评估；③ GL-11c 剩余（`Box` 非 Copy `*b=`/`box_set`；HashMap 其他键值/`Entry`/`for`/`try_reserve`/`shrink_to_fit`；std/async/TLS/threads）；④ GAP-25 余项（H2 随机常驻、QEMU 五档、parser 等价性、真实负载基准）；⑤ GL-11a/b、GL-11d/11f–k、GL-08/09/10、手册/dogfood/契约。按台账 `docs/l9.5/mainline-40-rounds-2026-12-20.md` 路线图推进；**Gate-L 未过前不得宣称完成/发布**。
- **修复 AI**：新窗口 342–381 继续待修清单；只修支线，不碰主线 core；345+ 待修回填继续。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外口径不变；OQ-U-10 已裁决并 R34 实现；GAP-07 其余项仍 P0。
- **注意**：同一时间只一个全量门；修复 AI 快速提交按 P-51；P-48/52/53/54/55/56/57/58 见 `KNOWN_PITFALLS.md`；先全仓 `cargo fmt --check` 再开 gate；precheck 清单含 `checks`/`move_borrow`/`enum_drop`/`audit_cap`/`cap_lifecycle`/`hashmap`/`user_copy`/`user_ptr`/`user_range`/`box_heap`/`test_cmd`/`cli`/`l-types`/`--bin lanc`（全量门再含 `dap`/`conformance`/`cap_qemu` 等）。

## 5. 关键文档索引

- 账本：`docs/l9.5/mainline-40-rounds-2026-12-20.md`（新批）、`mainline-40-rounds-2026-12-19.md`（上批）、`mainline-40-rounds-final-audit-2026-12-20.md`（上批审计）。
- 本轮：`docs/l9.5/gap-25-o1-o3-diff-2026-12-20.md`；21 §293；22 GAP-25；17；三环；P-60；`docs/l9.5/conformance-report.json`（`h2_diff_opt_levels=5`）。
- 上轮：`docs/l9.5/gap-07-user-rw-checked-2026-12-20.md`；21 §292；22 GAP-07；P-59。
- 上上轮：`docs/l9.5/gap-03-enum-match-move-2026-12-20.md`；21 §291；22 GAP-03；P-58。
- 上批：`docs/l9.5/gap-{25-differential,07-cap-lifecycle,25-diff2,30-hashmap,07-efault,30-hashmap-cap,25-os-ci}-2026-12-19.md`、P-54–P-57。
- 修复：`docs/l6/repair-*.md`、`docs/l7/acceptance-18.8.md`、待修清单。
- 规范/清单：`设计文档/README.md`、`规划清单/Man三环Gate清单.md`、`规划清单/Man交接清单.md`、`规划清单/Man语言-待修清单.md`。
