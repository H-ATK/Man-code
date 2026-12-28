# B20-R13（B20 第十三轮；GAP-25 / GL-11j 批 218）——**序列化与配置解析（CSV 字段/INI 键值/分号键值/引号字段/数字解析/数字列表/键值数字扫描/INI 注释/版本号比较） 4 O 级**（9 形状：C1、C2、C3、C4、C5、C6、C7、C8、C9）；`miscompile_probes` 235/235；tests 2161；B20 13/40——2026-12-29

> **状态（B20-R13，2026-12-29）**：**B20 第十三轮**（Lead D447 派 DSH subagent `b20-mainline` 接 B19 40/40；唯一 core writer）；**B19 40/40 收口 `910f778f`（D446；clean 0/40；tests 2148；miscompile 222/222）**；**B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）**；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）**；**CI：**B20**：success 5 轮（R1–R3、R5–R6）；failure R4（保留）；in_progress/queued R7–R13；**B19**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip；**B18**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）；clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 218：序列化与配置解析（CSV 字段/INI 键值/分号键值/引号字段/数字解析/数字列表/键值数字扫描/INI 注释/版本号比较））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b20r13/`**（9 `.man` + README）；新测试 `miscompile_probes::b20_r13_serialization_config_parsing_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | C1_csv_fields | CSV "alice,30,engineer" → 3 字段、数字字段 30 → 60 | **60** |
  | C2_ini_kv | INI "host=localhost\nport=8080\nmode=fast" → 3 键、数字和 8080%256=144 → 174 | **174** |
  | C3_semicolon_kv | 分号键值 "a=1;b=2;c=3" → 3 对、数字和 6 → 36 | **36** |
  | C4_quoted_fields | 带引号 CSV a,"b,c",d → 3 字段、1 个引号字段 → 31 | **31** |
  | C5_parse_int | 数字解析 "123" + "45" → 123+45=168 | **168** |
  | C6_sum_number_list | 数字列表 "10,20,30,40" → 和 100 | **100** |
  | C7_keyvalue_scan | 键值数字扫描 "age:30,count:12" → 30+12=42 | **42** |
  | C8_ini_comments | INI 注释/空行：6 行中有效 3 行、数字 80 → 110 | **110** |
  | C9_version_compare | 版本号比较：1.2.10>1.2.9→1、1.10>1.9→1、2.0=2.0.0→0 → 110 | **110** |
- **可用**：`string_from` + `string_remove(s,0)` + `char as i64` 逐字符解析（`,`=44、`=`=61、`"`=34、`#`=35、`\n`=10、`.`=46）；数字游程 `cur=cur*10+(c-48)`；`string_push_char(s, '\n')`/`string_push_str` 构造带引号/换行文本；引号内逗号不切分（`inq` 翻转）；跳过空行/`#` 注释；`string_remove` 拆 `.` 版本段逐段比较 + 缺段补 0
- **注意**：短文本（≤20 字符）、ASCII；未测 `\n` 转义/Unicode/嵌套 CSV；未测 JSON 数组/对象嵌套；未测负数/小数解析；未测错误输入恢复；版本仅 2–3 段；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b20_r13` → 1 passed（234 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2165/6/2159/2161。
- **矩阵**：JSON `summary.r289` + MD `批 218`；**行数 129 不变**；**`miscompile_probes` **235/235**（234→235）**（新测试 1 passed；`--list` 计数 235）；tests 2160→**2161**；evidence OK（**131/2165/6/2159/2161**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 06:28–06:28`（Asia/Shanghai）。
- **B20 CI**：success 5 轮（R1–R3、R5–R6）；failure R4（保留）；in_progress/queued R7–R13。
- **B19 CI**：success 38 轮（R1–R36、R38–R39）；failure R37（保留）；R40 skip。
- **B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip。
- **B17 CI**：37/37 runs success（全绿；att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/13；不称 clean。
- **并行 Lead**：唯一 core writer `b20-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19 终稿历史。

## 3. 未做 / 边界
- **B20 CI 记录**：success 5 轮（R1–R3、R5–R6）；failure R4（保留）；in_progress/queued R7–R13；R1 起 push 前 `cargo fmt --check` 0；**B20 0/13 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B20 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 218 边界：短文本（≤20 字符）、ASCII；未测 `\n` 转义/Unicode/嵌套 CSV；未测 JSON 数组/对象嵌套；未测负数/小数解析；未测错误输入恢复；版本仅 2–3 段；输入写死
- 全量门未跑 → **B20 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b20_r13_serialization_config_parsing_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b20r13/`（9 `.man` + README）、矩阵（r289/批 218）、B20 台账、报告、P-585、21 §820、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B20-R14+）**：GL-11j/GAP-25 批 219+；跟踪 B20 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B20 40/40 后停手报 Lead（不自行开 B21）**。
