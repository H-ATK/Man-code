# B21-R15（B21 第十五轮；GAP-25 / GL-11j 批 259）——**URL 解析与查询串 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 276/276；tests 2202；B21 15/40——2026-12-29

> **状态（B21-R15，2026-12-29）**：**B21 第十五轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 success 14 轮（R1–R14）；B20 success 39 轮（R1–R39）；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 259：URL 解析与查询串）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r15/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r15_url_parsing_query_string_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_scheme_length | scheme 长度：https://example.com/x → 读到 : 前 5 字符 → 5 | **5** |
  | T2_query_param_count | 查询参数数：a=1&b=2&c=3 → & 2 个 +1 → 3 | **3** |
  | T3_query_get | 取参数 b：a=1&b=2&c=3 中 b= 后一位 → 2 | **2** |
  | T4_percent_decode | 百分号解码：%41%42%43 → 65+66+67=198 | **198** |
  | T5_default_ports | 默认端口：http→80、https→443 → (80+443)%256=11 | **11** |
  | T6_path_segments | 路径段数：/a/b/c → 3 | **3** |
  | T7_port_parse | 端口解析：example.com:8080 → 8080 → 8080%256=144 | **144** |
  | T8_scheme_valid_count | scheme 合法性：http://a、https://b 合法，ftp://c 非法 → 2 | **2** |
  | T9_query_checksum | 查询串校验和：x=1&y=2 字符码和 %256 → 244 | **244** |
- **可用**：`&str`/String 逐字符扫描；`str_find` 定位 `:`/`=`；查询串 `&` 分段计数；参数值定位后取字符；`%HH` 十六进制解码（hexv）；默认端口表；路径段计数；端口串转整数；scheme 合法性；字符码和校验
- **注意**：URL 子集：scheme/http(s)、query 简单 kv、%HH；未测 fragment/userinfo/IPv6/相对 URL/编码 UTF-8/重复键/空值；端口 ≤65535 未校验；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r15` → 1 passed（275 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2206/6/2200/2202。
- **矩阵**：JSON `summary.r330` + MD `批 259`；**行数 129 不变**；**`miscompile_probes` **276/276**（275→276）**（新测试 1 passed；`--list` 计数 276）；tests 2201→**2202**；evidence OK（**131/2206/6/2200/2202**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 12:07`（Asia/Shanghai）。
- **CI**：B21 success 14 轮（R1–R14）。
- **B20 CI**：B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 success 14 轮（R1–R14）；R1 起 push 前 `cargo fmt --check` 0；**B21 0/15 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 259 边界：URL 子集：scheme/http(s)、query 简单 kv、%HH；未测 fragment/userinfo/IPv6/相对 URL/编码 UTF-8/重复键/空值；端口 ≤65535 未校验；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r15_url_parsing_query_string_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r15/`（9 `.man` + README）、矩阵（r330/批 259）、B21 台账、报告、P-627、21 §863、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R16+）**：GL-11j/GAP-25 批 260+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。

> **⏹ 停手回主线 AI（用户 12:03 D459）**：R15 为 b21-mainline 最后一轮（B21 15/40；HEAD 本 R15 提交；parent `ad08aa3f`；tests 2202；miscompile 276/276；CI：B21 success 14 轮（R1–R14））；不再 R16/后续批、不自行开 B22、不双写；外部主线 AI 接回唯一 core writer；未完成、等 Lead/用户安排。轻量快跑（D458）仅完成 R15；未跑全量 checkpoint（最近 R10 271/0/899.52s）。停手记录见 B21 台账/`b21-pause-2026-12-29.md` 后记。
