# B21-R14（B21 第十四轮；GAP-25 / GL-11j 批 258）——**路径规范化与文件系统树 4 O 级**（9 形状：T1、T2、T3、T4、T5、T6、T7、T8、T9）；`miscompile_probes` 275/275；tests 2201；B21 14/40——2026-12-29

> **状态（B21-R14，2026-12-29）**：**B21 第十四轮**（Lead D453 派 DSH subagent `b21-mainline` 接 B20 40/40；唯一 core writer）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；**CI：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 success 39 轮（R1–R39）；R40 skip（终稿）；**clean 仍 0/40（全量门未跑）**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 258：路径规范化与文件系统树）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b21r14/`**（9 `.man` + README）；新测试 `miscompile_probes::b21_r14_path_normalization_fs_tree_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_parent_escape | 规范化 /a/b/../c → /a/c：压栈 3 次（a、b、c；b 被 .. 弹出）、长度 4 → 3*10+4=34 | **34** |
  | T2_dot_and_slash | 规范化 /a/./b/ → /a/b：长度 4、组件 2 → 4*10+2=42 | **42** |
  | T3_path_depth | 路径深度 /a/b/c → 3 组件、长度 6 → 3*10+6=36 | **36** |
  | T4_join_and_normalize | 拼接规范化 /home/user + ../docs → /home/docs：压栈 3 次（home、user、docs；user 被弹出）、长度 10 → 3*10+10=40 | **40** |
  | T5_parent_dir | 父目录 /a/b/c → /a/b：长度 4 | **4** |
  | T6_basename_length | basename /a/b/file.txt → file.txt：长度 8 | **8** |
  | T7_extension_lengths | 扩展名：file.tar.gz→gz(2)、main.man→man(3)、README→0 → 合计 5 | **5** |
  | T8_cd_sequence | cd 序列：/home/user → docs → .. → /tmp → . → /tmp：长度 4 | **4** |
  | T9_normalized_checksum | 规范化 /a/b/../c → /a/c：字符码和 47+97+47+99=290 → 290%256=34 | **34** |
- **可用**：`&str` 路径逐字符扫描；`/` 分隔组件累积；`..` 用 `string_pop` 回退到上一个 `/`；`.` 跳过；空组件跳过；`string_push_char`/`string_push_str` 重建规范路径；根 `/` 归一；组件计数/长度；basename 扫描；扩展名取最后 `.` 之后；cd 序列拼接后规范化；字符码和 mod 256
- **注意**：POSIX 风格 `/`；未测 `~`/环境变量/Windows 盘符/UNC/符号链接/大小写；未测长路径/相对路径基准；扩展名仅最后一个点；未测越界 `..` 行为（直接停根）；输入写死
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b21_r14` → 1 passed（274 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2205/6/2199/2201。
- **矩阵**：JSON `summary.r329` + MD `批 258`；**行数 129 不变**；**`miscompile_probes` **275/275**（274→275）**（新测试 1 passed；`--list` 计数 275）；tests 2200→**2201**；evidence OK（**131/2205/6/2199/2201**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 08:50`（Asia/Shanghai）。
- **CI**：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13。
- **B20 CI**：B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- **B19 CI**：success 39 轮（R1–R39）；R40 skip；**B18 CI**：success 35 轮（R5–R39；R24/R27 att2）；failure 保留 R1–R4（Format）；R40 skip；**B17 CI**：37/37 runs success（全绿；att1 R11/R12/R22 保留、att2 success）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/40、B19 0/40、B20 0/40、B21 0/{r}；不称 clean。
- **并行 Lead**：唯一 core writer `b21-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17/B18/B19/B20 终稿历史。

## 3. 未做 / 边界
- **CI 记录**：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；R1 起 push 前 `cargo fmt --check` 0；**B21 0/14 clean**。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B21 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 258 边界：POSIX 风格 `/`；未测 `~`/环境变量/Windows 盘符/UNC/符号链接/大小写；未测长路径/相对路径基准；扩展名仅最后一个点；未测越界 `..` 行为（直接停根）；输入写死
- 全量门未跑 → **B21 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b21_r14_path_normalization_fs_tree_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b21r14/`（9 `.man` + README）、矩阵（r329/批 258）、B21 台账、报告、P-626、21 §861、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B21-R15+）**：GL-11j/GAP-25 批 259+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。

> **⏸ 暂停（用户 08:47；Lead D456）**：R14 为暂停前最后一轮；B21 14/40 停（HEAD `b227c236`）；不开始 R15、不新开 CI/门/任务；未完成、等用户恢复；不自行开 B22。暂停报告 `docs/l9.5/b21-pause-2026-12-29.md`。
