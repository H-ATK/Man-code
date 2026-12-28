# B19-R18（B19 第十八轮；GAP-25 / GL-11j 批 184）——**日期与时间（闰年规则/月天数/年内第几天/星期推算/日期差/加天数/年龄/时分秒换算/闰年 2 月差） 4 O 级**（9 形状：C1、C2、C3、C4、C5、C6、C7、C8、C9）；`miscompile_probes` 201/201；tests 2127；B19 18/40——2026-12-29

> **状态（B19-R18，2026-12-29）**：**B19 第十八轮**（Lead D441 派 DSH subagent `b19-mainline` 接 B18 40/40；唯一 core writer）；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40；tests 2109；miscompile 183/183）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B19**：success 8 轮（R1–R6、R8–R9）；failure R7（保留）；in_progress/queued R10–R18；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 184：日期与时间（闰年规则/月天数/年内第几天/星期推算/日期差/加天数/年龄/时分秒换算/闰年 2 月差））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b19r18/`**（9 `.man` + README）；新测试 `miscompile_probes::b19_r18_calendar_date_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_leap_year | 闰年规则：1900 否、1996 是、2000 是、2023 否、2024 是、2100 否 → 3/6 → 36 | **36** |
  | C2_days_in_month | 月天数：2024-02=29、2023-02=28、2024-04=30、2024-12=31 → 118 | **118** |
  | C3_day_of_year | 年内第几天：2024-03-01=61、2023-03-01=60 → 121 | **121** |
  | C4_weekday | 星期推算：2024-01-01 周一(1)、2024-12-25 周三(3) → 13 | **13** |
  | C5_date_diff | 日期差（当年 1/1→3/1）：2024=60、2023=59 → 119 | **119** |
  | C6_add_days | 加天数：2023-12-25 + 10 天 → 2024-01-04 → 月*100+日=104 | **104** |
  | C7_age | 年龄（生于 2000-02-29）：2024-02-28→23、02-29→24、03-01→24 → 71 | **71** |
  | C8_hms_seconds | 时分秒换算：1:02:03 = 3723 秒，%256 → 139 | **139** |
  | C9_feb_diff | 2/28→3/1 日期差：2024 闰年 2 天、2023 平年 1 天 → 21 | **21** |
- **可用**：闰年 `(y%4==0 && y%100!=0) || y%400==0`；`dim(y,m)` 月天数；`day_of_year`；`days_before_year` 从 2000 起累计 + `days_from_2000`（weekday `(6+days)%7`，0=周日）；日期差/加天数（`doy+10` 跨年）；年龄 `(m,d)<(bm,bd)` 减 1；`h*3600+m*60+s` 取模；`%` 负数避免（用 0 起算）
- **注意**：仅 2000 年后日期；公历规则；未测时区/闰秒/负年份；加天数仅 10 天；星期公式依赖 2000-01-01=周六；未测日期解析/格式化
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b19_r18` → 1 passed（200 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2131/6/2125/2127。
- **矩阵**：JSON `summary.r255` + MD `批 184`；**行数 129 不变**；**`miscompile_probes` **201/201**（200→201）**（新测试 1 passed；`--list` 计数 201）；tests 2126→**2127**；evidence OK（**131/2131/6/2125/2127**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 04:11–04:11`（Asia/Shanghai）。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B19 CI**：success 8 轮（R1–R6、R8–R9）；failure R7（保留）；in_progress/queued R10–R18。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/18；不称 clean。
- **并行 Lead**：唯一 core writer `b19-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18 终稿历史。

## 3. 未做 / 边界
- **B19 CI 记录**：success 8 轮（R1–R6、R8–R9）；failure R7（保留）；in_progress/queued R10–R18；R1 起 push 前 `cargo fmt --check` 0；**B19 0/18 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B19 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 184 边界：仅 2000 年后日期；公历规则；未测时区/闰秒/负年份；加天数仅 10 天；星期公式依赖 2000-01-01=周六；未测日期解析/格式化
- 全量门未跑 → **B19 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b19_r18_calendar_date_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b19r18/`（9 `.man` + README）、矩阵（r255/批 184）、B19 台账、报告、P-550、21 §785、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B19-R19+）**：GL-11j/GAP-25 批 185+；跟踪 B19 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B19 40/40 后停手报 Lead（不自行开 B20）**。
