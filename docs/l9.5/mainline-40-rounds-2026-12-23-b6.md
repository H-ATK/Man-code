# 主线 40 轮台账 — B6（2026-12-23 21:0x 重开；R1–R40）

> **用户 2026-12-23 21:0x 指示**：“先清除后台准备好的待发送目标轮次。然后重新开40轮并每轮结束后自动继续下一轮。就是说重新从第一轮开始跑。跑40轮。继续。”
> **处理**：① 后台待发送目标：**scheduled tasks 0 项、无运行中/待发送后台作业**（旧 B4/B5 历史 job 均 completed/killed，不再运行）；旧 **B5 goal 收口于 R28/40**（用户重置终止；历史保留；台账 `mainline-40-rounds-2026-12-22-b5.md`）；旧 goal 已 complete（历史批次收口），**新 goal `goal-4a9602e2-3785-4248-9ef6-f1ab11aa7ad9`**（B6 R1–R40，`maxGoalRounds=40`，active/armed，**每轮结束自动进入下一轮**）。② 新一批 **B6 R1–R40**：起点 main HEAD `c858192a`（2026-12-23 21:1x；B5 收口 `c798dec7`+回填 `7cfeba91`/`a27a6530`/他人文档）；B5 于 R28 终止（28 轮），B6 从第一轮重新计数。③ 口径：D90/D91/D103/D108–D129（1.0 = Gate-L + 全部设计清单项、无排除项；主线核心先；不新增 Gate/语法）；**发布冻结 D121–D129**（不发/不上传任何 GitHub Release/dev-latest/Assets；`release.yml` 已停 `56b9f52b`；产物仅本地/内部；正式发布待全部设计清单+全测试+用户同意；dev-latest 仍存在 R27、IR-39 将删除/尚未删、不写“已删”；C+3 仅内部冻结 D119/D120，IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；Gate-L NOT PASSED；1.0 未完成；P0 不 waiver；L2；B5 产品不入候选。
> **每轮定义**：一个可验证 Gate-L 主线增量（代码/测试/证据）+ 全量门 `scripts\check.cmd` + 文档/状态/交接 + `git commit --only` 自己文件 + push main + CI（仅 ci；release 已停）+ 孤儿清理；门中锁 `ai-write.lock`；不碰修复/并行 AI/Lead WIP。

## 轮次表（B6）

| 轮次 | 日期 | 增量（Gate-L 主线） | 证据 | 全量门 | 提交/CI |
|---|---|---|---|---|---|
| B6-R1 | 2026-12-23 晚 | **GAP-03（P0）续：聚合/字段/数组元素中的引用重借用链**——`let w = Rm(&mut s); let q: &mut String = &mut *w.r; s = ...; *q`、`[&mut a]` 的 `&mut *arr[0]`、共享字段 `R(&s)` 的 `&*w.r` 后 `drop(s)`、`*w.r` 读与派生 q 冲突；旧允许（R6 传播只到持有者，未覆盖经字段/元素再重借用）；`holder_base` 基贷款记录 + 重借事实改挂基 root + `map_read_place` 聚合字段读映射；`borrow_soundness` 47→48（+1 测试：6 冲突+4 正例）；测试 1775；`checks` 401/0/1；无新诊断码（102）；GAP-03 仍 OPEN | 见 `gap-03-aggregate-ref-reborrow-2026-12-23.md`；**全量门尝试1 通过 21:18:49–21:32:50（841.4s；1775/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）** | ✅ 门绿；**R1 ci success（仅 ci；release 未触发）** | 本提交（`4eec1911`） |
| B6-R2 | 2026-12-23 晚 | **GAP-03（P0）续：多基引用字段的逐字段基贷款**——`struct P{a:&mut i64,b:&mut i64}` 的 `let w=P(&mut x,&mut y); let q=&mut *w.a; x=5; *q`（及 `w.b`/写 q 后根写）旧允许 → 现 `E-BORROW-CONFLICT`；`field_base` 聚合赋值按字段记基（struct 字段名/tuple `Field(i)`/数组同基 `Index`）+ 创建期先字段前缀后整持有者回退；字段拆分保持；`borrow_soundness` 48→49（+1 测试：4 冲突+4 正例）；测试 1776；`checks` 401/0/1；无新诊断码（102）；GAP-03 仍 OPEN（多基字段读/写经字段未映射=下一轮） | 见 `gap-03-multi-base-fields-2026-12-23.md`；**全量门尝试1 通过 21:55:35–22:09:50（854.8s；1776/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）** | ✅ 门绿；**R2 ci success（仅 ci；release 未触发）** | 本提交（`32040a04`） |
| B6-R3 | 2026-12-23 晚 | **GAP-03（P0）续：多基引用字段的读/写经字段映射**——`q=&mut *w.a; let n=*w.a`、`*w.a=5; *q`（`w.b` 同）旧允许 → 现拒；`Borrow.holder_path`（聚合字段事实字段偏移）+ `field_list` 创建后标记 + `map_read_place` 先按字段前缀选事实（多基各归各的）再回退唯一基；字段拆分/无 q 读写/写 q 后读写保持；`borrow_soundness` 49→50（+1 测试：4 冲突+4 正例）；测试 1777；`checks` 401/0/1；无新诊断码（102）；GAP-03 仍 OPEN | 见 `gap-03-multi-base-rw-2026-12-23.md`；**全量门尝试1 通过 22:35:11–22:48:04（772.8s；1777/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）** | ✅ 门绿；**R3 ci success（仅 ci；release 未触发）** | 本提交（`cafe99ec`） |
| B6-R4 | 2026-12-23 晚 | **GAP-03（P0）续：枚举 payload/match 绑定来源的重借用链**——`enum E{A(&mut i64),B}`：`let e=E::A(&mut x); let q=match e { E::A(r)=>&mut *r, E::B=>&mut y }; x=5; *q=6`（及 `*q=6; x=5; *q`、共享 `E::A(&s)` 的 `&*r` 后 drop、两 payload 第 2 个）旧允许 → 现拒；`enum_base`（局部/变体/payload 下标）+ 聚合 Enum 记基 + `EnumPayload` 绑定继承（祖先补 e）；q 仅操作/q 死后根写/共享读后 drop/arm 内读 `*r` 保持；`borrow_soundness` 50→51（+1 测试：4 冲突+4 正例）；测试 1778；`checks` 401/0/1；无新诊断码（102）；GAP-03 仍 OPEN（数组混合基/Vec 多元素未修=下一轮候选） | 见 `gap-03-enum-payload-reborrow-2026-12-23.md`；**全量门尝试1 通过 23:11:56–23:25:06（789.8s；1778/0/6/146；QEMU 8/8；PASSED；evidence OK；孤儿 0）** | ✅ 门绿；R4 CI 待回填 | 本提交 |
| B6-R5–R40 | — | 待续（GAP-03 余项 → GAP-07/GAP-25 → GL-11c → …；每轮自动继续） | — | — | — |

## 计划（按优先级滚动；D103/D108）

1. **P0 GAP-03 余项**：聚合/字段/数组引用重借用链（R1）→ match/EnumPayload 绑定来源进 `ref_bases` → 跨函数返回/逃逸、`mem_replace` 保守等（逐项探测后修，非关闭 GAP-03）。
2. **P0 GAP-07/GAP-25**：32 位/裸内存/volatile/性能（按既有台账余项与探测）。
3. **GL-11c**：字符串/Vec/HashMap 内建余项。
4. 之后：GAP-28/GL-11a、GL-04f/GAP-19、GL-11b/d/f–k、GL-08/09/10、手册/dogfood/契约/COMMON-01（并行线）。
5. 发布冻结遵守 D121–D129；C+3 冻结不触碰；每轮门/提交/CI/交接；`docs/l9.5/` 证据 + 21 章 + KNOWN_PITFALLS + 17/三环 + HANDOFF + manifest。

## B6-R1（2026-12-23 晚）— GAP-03：聚合/字段/数组元素中的引用重借用链
- **问题（R6/R26–R28 余项）**：`let w = Rm(&mut s); let q: &mut String = &mut *w.r; s = ...; *q`、`H{r:&mut i64}`、`[&mut i64;1]` 的 `&mut *arr[0]`、`*q=...; s=...; *q`、`R(&s)` 的 `&*w.r` 后 `drop(s)`、`*w.r` 读与 q 同时活跃——旧 exit 0；w 的贷款（root=s holder=w）随 w 最后使用释放 → q 事实 root=w 字段路径，写/析构 s、读 `*w.r` 不匹配。
- **修**（`crates/l-borrow/src/check.rs`；无 lib.rs）：① `holder_base`（创建事实时记录持有引用的局部 h 的基贷款 root/path/祖先/base_mut；多基→None）；② 创建期：Deref 前有 Field/Index 前缀且 h 唯一基 → 改挂基 root + ancestors=[h,...]（共享且 base_mut → R27 soft）；③ `map_read_place`：聚合字段读（`*w.r`/`*arr[i]`）经 `holder_fact` 映射基 root+余下投影并排除 h 事实。
- **验证**：拒绝 6 类（Rm 字段重借写根/struct i64/数组元素/写 q 后写根/共享字段重借后 drop/读 `*w.r` 与 q 冲突）；允许（写读 q 后根写、共享字段读后 drop、字段 i64 读后根写、仅 q 操作、R6/R26–R28 正例）；rustc 对照一致。
- **测试**：`borrow_soundness::aggregate_ref_reborrow_keeps_base_loan`（6 冲突+4 正例）；`borrow_soundness` 47→48；测试 **1775**；`checks` 401/0/1（163.34s）；`l-borrow` 15+6；`ref_container_borrow`、`nll`、`move_borrow`、`method_receiver`、`box_heap`、`for_borrow`、`replace_swap`、`closure_owned_capture`、`box_field_move`、`replace_drop` 全过；`evidence -Update` 129/1779/6/1773/1775、`-CheckOnly` OK。
- **边界（GAP-03 仍 OPEN）**：唯一基才覆盖；多不同基引用字段（`struct P{a:&mut i64,b:&mut i64}`）歧义回退；字段重赋值/部分 move/嵌套多基；`Vec<&mut T>` 多基；EnumPayload/match 来源；参数/跨函数返回/逃逸；`mem_replace` 保守；GAP-02。
- **发布冻结 D121–D132**：B6 起仅 CI（`release.yml` 已停 `56b9f52b`）；**R1（`4eec1911`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D132 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。
- **文档/证据**：`docs/l9.5/gap-03-aggregate-ref-reborrow-2026-12-23.md`、P-166、21 §401、B6 台账 R1、17/三环 R1、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：`21:18:49–21:32:50`（841.4s ≈14min；exit 0；1775 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `39b7af47..f7acd46c`：Lead D130/D131/D132（品牌图标/彼岸花概念稿）；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D132：`release.yml` 已停（`56b9f52b`）；R1 只跑 CI。；CI：**R1（`4eec1911`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D132 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## B6-R2（2026-12-23 晚）— GAP-03：多基引用字段的逐字段基贷款
- **问题（R1 边界）**：`struct P { a: &mut i64, b: &mut i64 }`：`let w=P(&mut x,&mut y); let q=&mut *w.a; x=5; *q=6` 旧 exit 0（`w.b` 对 y 同；`*q=...; x=...` 同）；R1 `holder_base` 多基歧义 None → 回退旧行为。
- **修**（`crates/l-borrow/src/check.rs`；无 lib.rs）：`field_base` 聚合赋值按字段记基（struct `fields[i].name`；tuple `Field(i)`；数组仅同基 `Index`；操作数 ref 临时经 `ref_bases` 给基）+ 创建期经字段/下标重借先查字段前缀、再回退 R1 `holder_base`；改挂基 root + 祖先链（共享且 base_mut → soft）。
- **验证**：拒绝 4 类（m1/m2 写根、写 q 后写根×2）；允许（字段拆分写 y、b-only、写 q 后根写、无 q 读字段、R1/R6/R26–R28 正例）；rustc 对照一致；预存 `[&mut a,&mut a]` 拒绝不变。
- **测试**：`borrow_soundness::aggregate_multi_base_fields_keep_own_loans`（4 冲突+4 正例）；`borrow_soundness` 48→49；测试 **1776**；`checks` 401/0/1（162.74s）；`l-borrow` 15+6；suites 全过；`evidence -Update` 129/1780/6/1774/1776、`-CheckOnly` OK。
- **边界（GAP-03 仍 OPEN）**：多基字段读 `*w.a`/写经字段 `*w.a=5` 未映射（下一轮）；数组混合基、`Vec<&mut T>` 多基、嵌套聚合、字段重赋值/部分 move、EnumPayload/match、参数/返回/逃逸、`mem_replace`、GAP-02。
- **发布冻结 D121–D138**：B6 起仅 CI（`release.yml` 已停 `56b9f52b`）；dev-latest 仍存在（R27；非 C+3；IR-39 将删除/尚未删；不新增/不宣传）；C+3 仅内部冻结；无发布；P0 不 waiver；L2；H3 22:02:06 启动 8h（C+2；与主线门/CI 并发→elapsed 带噪声；未复核不更新 E02/IR-24/29FI）。
- **文档/证据**：`docs/l9.5/gap-03-multi-base-fields-2026-12-23.md`、P-167、21 §402、B6 台账 R2、17/三环 R2、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：`21:55:35–22:09:50`（854.8s ≈14.2min；exit 0；1776 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `f1081fa7..b77577d1`：Lead D134–D138（图标概念稿/H3 启动与夜间授权）；**H3 22:02:06 已启动 8h（C+2 worktree；与主线门/CI 并发→elapsed 带噪声，D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R2 只跑 CI。；CI：**R2（`32040a04`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## B6-R3（2026-12-23 晚）— GAP-03：多基引用字段的读/写经字段映射
- **问题（R2 边界）**：`struct PM{a:&mut i64,b:&mut i64}`：`q=&mut *w.a; let n=*w.a`、`*w.a=5; *q`（`w.b` 同）旧允许；R2 `field_base` 只用于创建期重借，读/写经字段仍 `holder_fact(w)` 不唯一 → root=w probe。
- **修**：`lib.rs` `Borrow.holder_path`（仅映射用）+ `check.rs` `field_list` → 创建后标记聚合字段事实；`map_read_place` 聚合分支先按 `holder_path==前缀` 选存活事实（唯一），再回退 R1 `holder_fact`。
- **验证**：拒绝 4 类（读/写 `*w.a` 与 q(a) 并存、读/写 `*w.b` 与 q(b) 并存）；允许（q(a) 时读/写 `*w.b`、无 q 读写、写 q 后读/写 `*w.a`、q(b) 时读 `*w.a`、R1/R2 正例）；rustc 对照一致。
- **测试**：`borrow_soundness::aggregate_multi_base_fields_rw_mapped`（4 冲突+4 正例）；`borrow_soundness` 49→50；测试 **1777**；`checks` 401/0/1（160.62s）；`l-borrow` 15+6；suites 全过；`evidence -Update` 129/1781/6/1775/1777、`-CheckOnly` OK。
- **边界（GAP-03 仍 OPEN）**：数组混合基、`Vec<&mut T>` 多基、嵌套聚合、字段重赋值/部分 move、EnumPayload/match、参数/返回/逃逸、`mem_replace`、GAP-02。
- **发布冻结 D121–D138**：B6 起仅 CI；dev-latest 仍存在（R27；IR-39 将删除/尚未删；不新增/不宣传）；C+3 仅内部冻结；H3 22:02:06 起 8h 并发（elapsed 带噪声；未复核不更新 E02/IR-24/29FI）；无发布；P0 不 waiver；L2。
- **文档/证据**：`docs/l9.5/gap-03-multi-base-rw-2026-12-23.md`、P-168、21 §403、B6 台账 R3、17/三环 R3、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：`22:35:11–22:48:04`（772.8s ≈12.9min；exit 0；1777 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `8f17aa86..HEAD`（无他人提交；Lead D136–D138 H3 启动/夜间授权已在前）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R3 只跑 CI。；CI：**R3（`cafe99ec`）CI success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 dev-latest/Release；H3 22:02:06 起 8h 在 C+2 独立 worktree 并发→elapsed 带噪声，未复核不更新 E02/IR-24/29FI）**；dev-latest 仍存在（R27 `bba86dac`；非 C+3；IR-39 将删除/尚未删；不新增/不宣传；不得写“已删”）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；29FI 22/7/0/0；F-02/F-03/F-04 不变；无发布；P0 不 waiver；L2。

## B6-R4（2026-12-23 晚）— GAP-03：枚举 payload / match 绑定来源的重借用链
- **问题**：`enum E { A(&mut i64), B }`：`let e = E::A(&mut x); let q: &mut i64 = match e { E::A(r) => &mut *r, E::B => &mut y }; x = 5; *q = 6` 旧允许（`*q=6; x=5; *q`、共享 `E::A(&s)` 的 `&*r` 后 drop、两 payload 第 2 个 同）；`EnumPayload` 绑定的 r 未继承枚举变体字段基 → `&mut *r` 挂 root=r，e 死后失约束。
- **修**（`crates/l-borrow/src/check.rs`；无 lib.rs）：`enum_base: HashMap<(局部, 变体, payload 下标), RefBase>`；聚合 Enum：变体=`fields[0]` `ConstValue::Int`、payload=`fields[1..]` 操作数基；`EnumPayload` 绑定继承基（祖先补 e）；R26 重借链改挂 x、祖先 `[r,e]`。
- **验证**：拒绝 4 类（mut match 写根、写 q 后写根、共享 drop、两 payload 第 2 个）；允许（q 仅操作、q 死后根写、共享读后 drop、arm 内读 `*r`、R1–R3 正例）；rustc 对照一致。
- **测试**：`borrow_soundness::enum_payload_reborrow_keeps_base_loan`（4 冲突+4 正例）；`borrow_soundness` 50→51；测试 **1778**；`checks` 401/0/1（162.05s）；`l-borrow` 15+6；suites 全过；`evidence -Update` 129/1782/6/1776/1778、`-CheckOnly` OK。
- **边界（GAP-03 仍 OPEN）**：数组混合基（`[&mut a, &mut b]`）与 `Vec<&mut T>` 多元素未修（下一轮候选）；嵌套枚举 payload、多分支同字段不同基、match ref 模式、字段重赋值、参数/返回/逃逸、`mem_replace`、GAP-02。
- **发布冻结 D121–D138**：B6 起仅 CI；dev-latest 仍存在（R27；IR-39 将删除/尚未删；不新增/不宣传）；C+3 仅内部冻结；H3 22:02:06 起 8h 并发（elapsed 带噪声；未复核不更新 E02/IR-24/29FI）；无发布；P0 不 waiver；L2。
- **文档/证据**：`docs/l9.5/gap-03-enum-payload-reborrow-2026-12-23.md`、P-169、21 §404、B6 台账 R4、17/三环 R4、HANDOFF、manifest、B2 同步。
- **全量门/CI**：**通过：`23:11:56–23:25:06`（789.8s ≈13.2min；exit 0；1778 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `eed91b29..HEAD`（无他人提交）；**H3 22:02:06 起 8h 并发（C+2 独立 worktree；elapsed 带噪声；D136–D138；未复核不更新 E02/IR-24/29FI）**；committed crates（除本轮 `crates/l-borrow`+tests）/Cargo/check.ps1/ci.yml 零改动；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R4 只跑 CI。；CI：R4 只跑 `ci`（待回填）；`release.yml` 已停；dev-latest 仍存在（R27；IR-39 将删除/尚未删；不新增/不宣传）；C+3 仅内部冻结；无发布。
