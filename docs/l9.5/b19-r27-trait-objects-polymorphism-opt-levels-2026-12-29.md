# B19-R27（B19 第二十七轮；GAP-25 / GL-11j 批 193）——**trait 对象与多态组合（Vec<&dyn>/&dyn 参数/双 trait 对象/切片聚合/String 返回/enum 实现 trait/match 选 dyn/数组 dyn/&mut dyn 累加） 4 O 级**（9 形状：W1、W2、W3、W4、W5、W6、W7、W8、W9）；`miscompile_probes` 210/210；tests 2136；B19 27/40——2026-12-29

> **状态（B19-R27，2026-12-29）**：**B19 第二十七轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 17 轮（R1–R17）；in_progress/queued R18–R27；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 193：trait 对象与多态组合（Vec<&dyn>/&dyn 参数/双 trait 对象/切片聚合/String 返回/enum 实现 trait/match 选 dyn/数组 dyn/&mut dyn 累加））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r27/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r27_trait_objects_polymorphism_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_vec_dyn | Vec<&dyn Op>：A(1)+10=11、B(2)*10=20、C(3) 10−3=7 → 38 | **38** |
  | W2_dyn_param | &dyn 参数直接分派：A(5+10)=15、B(5*2)=10 → 25 | **25** |
  | W3_pair_holder | struct Pair 双 &dyn Op：x=A(5)+1=6、y=B(4)*2=8 → 68 | **68** |
  | W4_two_traits | 同一 struct 实现两 trait：P(5)=10、Q(5)=15 → 25 | **25** |
  | W5_slice_agg | trait 切片聚合：sum([3,7,2,9])=21、max=9 → 30 | **30** |
  | W6_string_trait | trait 返回 String："alpha"(5)+"beta"(4)=9、2 个 → 92 | **92** |
  | W7_enum_impl_trait | enum 实现 trait：Rect(3,4)=12、Sq(5)=25 → 37 | **37** |
  | W8_dyn_two_layers | &dyn 经两层函数分派并 +1：A(8) outer(3)=12、B(2) outer(4)=9 → 21 | **21** |
  | W9_dyn_array_mut | 数组 [&dyn Op;2] → A(1)+2=3、B(3)*2=6 和 9；&mut dyn Acc 累加 10+6=16 → 9+16=25 | **25** |
- **可用**：`trait Op { fn run(&self, x: i64) i64 }` + `impl Op for A`；`&a as &dyn Op`；`Vec<&dyn Op>` for-in；函数不能返回引用（E-BORROW-ESCAPE：`fn f(...) &dyn Op` 拒绝；改为参数传入）；`struct Pair { x: &dyn Op, y: &dyn Op }`；同一 struct 实现两个 trait（`&dyn P` + `&dyn Q`）；trait 方法收 `&[i64]` 切片；trait 方法返回 `String`；enum 实现 trait 后 `&s as &dyn Area`；`[&dyn Op; 2]` 数组；`&mut dyn Acc` 累加
- **注意**：无默认方法/关联类型/泛型 trait/超 trait；trait 对象仅 `&dyn`（无 Box<dyn>）；未测生命周期显式标注；String 返回仅长度比较（`string_len` 是 u64，需 `as i64`）；impl 数 2–3；未测 trait 对象嵌套 trait
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r27` → 1 passed（209 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2140/6/2134/2136。
- **矩阵**：JSON `summary.r264` + MD `批 193`；**行数 129 不变**；**`miscompile_probes` **210/210**（209→210）**（新测试 1 passed；`--list` 计数 210）；tests 2135→**2136**；evidence OK（**131/2140/6/2134/2136**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:41–04:41`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 17 轮（R1–R17）；in_progress/queued R18–R27。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/27；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 17 轮（R1–R17）；in_progress/queued R18–R27；R1 起 push 前 `cargo fmt --check` 0；**B19 0/27 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 193 边界：无默认方法/关联类型/泛型 trait/超 trait；trait 对象仅 `&dyn`（无 Box<dyn>）；未测生命周期显式标注；String 返回仅长度比较（`string_len` 是 u64，需 `as i64`）；impl 数 2–3；未测 trait 对象嵌套 trait
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r27_trait_objects_polymorphism_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r27/`（9 `.man` + README）、矩阵（r264/批 193）、B19 台账、报告、P-559、21 §794、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R28+）**：GL-11j/GAP-25 批 194+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
