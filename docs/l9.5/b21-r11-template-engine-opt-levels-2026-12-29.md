# B21-R11（B21 第十一轮；GAP-25 / GL-11j 批 255）——**模板引擎与占位符渲染 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 272/272；tests 2198；B21 11/40——2026-12-29

> **状态（B21-R11，2026-12-29）**：**B21 第十一轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 255：模板引擎与占位符渲染）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r11/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r11_template_engine_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_single_placeholder | 单占位符：Hello {{name}}! → Hello Man!（10）→ 10*10+1=101 | **101** |
  | T2_multiple_placeholders | 多占位符：{{a}}-{{b}}-{{a}} → x-yz-x（6）、替换 3 次 → 3*10+6=36 | **36** |
  | T3_adjacent_placeholders | 相邻占位符：{{a}}{{b}}{{c}} → ABCD（4）、替换 3 次 → 3*10+4=34 | **34** |
  | T4_filter_upper | upper 过滤器：{{name|upper}}! 对 man → MAN!（4）、替换 1 次 → 4*10+1=41 | **41** |
  | T5_filter_len | len 过滤器：{{name|len}} 对 hello → 5（1 字符）、替换 1 次 → 1*10+1=11 | **11** |
  | T6_literal_braces | 字面花括号：set {x} and {{a}} → set {x} and V（13）、替换 1 次 → 13*10+1=131 | **131** |
  | T7_missing_literal | 缺失占位符保留原文：→ 1+{{missing}}=2（15）、缺失 1 → 15*10+1=151 | **151** |
  | T8_filter_chain | 过滤器组合：{{name|upper}}-{{name|len}} 对 man → MAN-3（5）、替换 2 次 → 5*10+2=52 | **52** |
  | T9_comprehensive | 综合模板：Hi man, you have 5 chars in MAN.（32）、替换 3 次 → 32*10+3=323 → 323%256=67 | **67** |
- **可用**：`{{name}}` 占位符扫描（`{{` 开、`}}` 闭）；`&[&str]` keys/vals 查表（`string_eq_str`）；占位符内 `|upper`/`|len` 过滤器；`uppercase` 用 `string_replace` 映射 m/a/n/h/e/l/o；`len` 用数字串逐位取字符；字面 `{x}` 原样复制；缺失占位符保留 `{{name}}` 并计数；替换次数/缺失次数/输出长度三种返回值
- **注意**：占位符名/值短 ASCII；upper 仅映射 m/a/n/h/e/l/o 七个字母；len 仅单个 0–9；未测嵌套块/条件/循环/转义 `\{{`/HTML 转义；未测 UTF-8/大模板/递归；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r11` → 1 passed（271 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2202/6/2196/2198。
- **矩阵**：JSON `summary.r326` + MD `批 255`；**行数 129 不变**；**`miscompile_probes` **272/272**（271→272）**（新测试 1 passed；`--list` 计数 272）；tests 2197→**2198**；evidence OK（**131/2202/6/2196/2198**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:42`（Asia/Shanghai）。
- **CI**：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10。
- **B20 CI**：B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；R1 起 push 前 `cargo fmt --check` 0；**B21 0/11 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 255 边界：占位符名/值短 ASCII；upper 仅映射 m/a/n/h/e/l/o 七个字母；len 仅单个 0–9；未测嵌套块/条件/循环/转义 `\{{`/HTML 转义；未测 UTF-8/大模板/递归；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r11_template_engine_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r11/`（9 `.man` + README）、矩阵（r326/批 255）、B21 台账、报告、P-623、21 §858、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R12+）**：GL-11j/GAP-25 批 256+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。
