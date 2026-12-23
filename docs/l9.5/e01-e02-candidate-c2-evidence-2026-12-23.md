# 29FI E01/E02 P0：候选 C+2（E2 `be292d70`）证据重生成（B5-R25，2026-12-23 17:35 开工后首轮）

> 性质：**29 FI P0 证据轮（E01/E02；NEEDS_MAINLINE）**；B5 批第 25 轮（17:35 用户“暂时就先这样。开始动工”：HOLD 解除、清单冻结、工程恢复后主线首轮）。
> 边界：**不是** Gate-L/1.0 通过、**不是** 29/29、**不是** E01/E02 关闭、**不是**发布/候选移动声明；C+2 E2 仍冻结、非 release-ready；B5 不入候选；**E01/E02 仍 OPEN**（E02 的 H3 8h 部分待 Lead 今晚 22:00 C+2 worktree 后台 + independent P10/P11 审计/定稿）；P0 不 waiver；L2。
> 角色：主线 AI（M-01 证据侧）。执行位置：候选 C+2 worktree `C:\Users\20823\Desktop\Man大文件\candidate-c2-work`（`candidate-c2` 分支，HEAD **`be292d70`** = E2；crates 树 = 源 F2b `dee27428`）。**只运行测试/报告，不改候选代码、不提交候选 worktree、不移动 C/C+1/C+2 归档**；运行后 `git status --short` 为空（worktree clean），候选归档 mtime 未变。
> 背景：verify 29FI 计划（`docs/l9.5/verify-29fi-execution-plan-2026-12-23.md`）记 E01「候选 commit 重生成 conformance/差分/探针（-O 级/Man↔C）并审计」、E02「候选 commit 安全负例/回归/H1/H2 重跑 + H3 8h overnight」；此前 C+2 的 CONFORMANCE/REALBENCH×2/ELF 为 tree-equiv（crates 同 C/F），C+2 未重生成。本轮在 C+2 E2 上**实际重生成** E01/E02 证据。

## 1. 命令（可复现；均在 `candidate-c2-work`，HEAD `be292d70`）
```powershell
# 1) E01：conformance + miscompile_probes + grammar_contract + 差分/H2 计数（输出到临时，避免脏候选 worktree）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\conformance-report.ps1 -Output "$env:TEMP\e01-c2-conformance-report.json"
# 2) E01/E02：候选 commit 全量测试（安全负例/回归/越界/溢出/未初始化/UAF/double-free 等全部在 tests 内）
cargo test --quiet
# 3) E02：fuzz（H1 120 + H2 30 新种子；附带 lex/parse 2000、resolve/check 1000、lower/verify 500 smoke）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\fuzz-long.ps1 -Frontend 2000 -Hir 1000 -Mir 500 -H1 120 -H2 30 -H2SeedBase 2026122301
git status --short   # → 空（候选 worktree 保持 clean）
```
- 时间：17:38:41–17:57:10（约 18.5min；step1 17:38:41–17:42:09，step2 17:42:09–17:53:56，step3 17:53:56–17:57:10）。
- 产物：`docs/l9.5/e01-candidate-c2-conformance-report-2026-12-23.json`（conformance-report 输出；commit=`be292d70`，wall=206.02s）；关键日志 `docs/l9.5/e01-e02-candidate-c2-evidence-2026-12-23.txt`；完整日志在 `%TEMP%\r25-e01e02-c2.log`（未入库）。

## 2. 结果（实测）
### E01（静默错值：-O 级 / Man↔C 差分 / 错编译）
- **conformance**：status=**ok**；**15 passed / 0 failed / 0 ignored**；positive **108** + negative **118** = **226**；`target_runs=15`；耗时 194.74s。
- **H2 差分**：stdout_diff=**8**、diff_exit=**12**、generated_diff=**6**、opt_levels=**5**（`-O0/-O1/-O2/-O3/-Os`）。
- **conformance 系统分组**：total=**226** / expected=226 / min_total_met=**True**（capability 10、concurrency 39、borrow 20、abi 4、pattern 6、control 23、aggregate 49、tooling 19、type 56）。
- **linux_elf_repro**：present=True、equal=**True**、smoke_ok=**True**、hash=`de2842ba04dc7dbb519ecad271a6c1e4cfcda59cc929f5099673b02f499a13c1`。
- **miscompile_probes**（错编译探针）：status=**ok**；**8 passed / 0 failed**；regression_cases=10；6.89s。
- **grammar_contract**：status=**ok**；**5 passed / 0 failed**；rules=69、decisions=17、precedence_levels=11、samples=95（accept 85 / reject 10）；0.06s。
- 与主线段基线（B4-R8 `34ce4f98`：15/0；108+118=226；target 15；H2 8/12/6/4；grammar 69/17/11/5/95；probes 8/0；wall 243.3s）一致/不低于；opt_levels 5、generated_diff 6、target_runs 15、groups 226/226 均达标。

### E02（数据损坏/内存安全回归：安全负例/回归/H1/H2）
- **`cargo test --quiet`（候选 commit be292d70 全量）**：**1747 passed / 0 failed / 6 ignored**（cargo 行 142；与 E2 gate attempt2 的 cargo-passed **1747** 一致；gate 另含 2 个显式 ignored 重跑 → E2 gate 记录 **1749/0/6**，未变）。含 `checks`（越界/溢出/未初始化/use-after-move/double-free 等负例）、`array_init`/`partial_init`/`move_borrow`/`borrow_soundness`/`move_out_of_ref`/`box_field_move`/`field_moves`/`enum_drop`/`replace_drop`/`nll`/`atomics` 等全部；**0 failed**。
- **H1 结构化 fuzz**：**120 cases → PASSED**（`MAN_H1_CASES=120`；`fuzz_h1_structural_long`）。
- **H2 差分 fuzz**：**30 cases → PASSED**（seed base **2026122301**；`fuzz_h2_differential_long`；另 `fuzz_h2_differential_smoke` 通过）。
- **fuzz smoke**：lex/parse **2000**、resolve/check **1000**、lower/verify **500** → 全过（`fuzz_smoke` 3/3）。
- **H3 8h overnight**：**未执行/待 22:00**（Lead 今晚 22:00 C+2 worktree 后台 job，非 Windows 定时任务；`C:\ManVM\h3-overnight-c2.log`）；**E02 的 H3 部分仍 OPEN**。
- **D01/B08 安装级数据保持**：由 B10/D02（Linux clean VM sha 逐字节保留 + clean Win11 外部数据保留）覆盖，不在本轮范围。

## 3. 对 E01/E02 的结论（保守）
- E01 的「候选 commit 重生成 conformance/差分/探针」**已在本轮完成**（candidate E2 实跑 + 报告/日志入库）；**是否关闭 E01 由 independent P10/P11/Lead 审计定**（29FI 表仍列 E01/E02 NEEDS_MAINLINE；本轮不自行改 verify 的 29FI 结论，不写 29/29）。
- E02 的「候选 commit 安全负例/回归/H1/H2 重跑」**已在本轮完成**；**H3 8h 待 22:00**（E02 仍 OPEN 至 H3 结果 + P10/P11）。
- 候选/归档：C+2 E2 `be292d70` 未移动；候选 worktree 运行后 clean；C/C+1 归档未动；B5 不入候选；无发布/无 release-ready 声明。
- 建议（交 Lead/verify/independent）：把本证据并入 29FI E01/E02 行与 P10/P11/readiness（E01/E02 从 NEEDS_MAINLINE 降为「候选证据已重生成，待 H3/审计」——由 Lead/independent 定口径；**不写 29/29、不写 E01/E02 全关**）。

## 4. 联动修复：repair-485 与新 install 校验 → 主线 `checks.rs` install 夹具（B5-R25 内含）
- 背景：repair **485（`28cecbb6`，FI-FIND-01/02）** 提交后，`dist/linux/install.sh` 新增 payload 校验（要求包 `manifest.json` 的 `files` 有 path/bytes/sha256）；主线 `checks.rs::install_sh_installs_and_uninstalls` 的旧夹具 `manifest.json={"schema":1,"files":[]}` 被拒 → 主线门 **install_sh_installs_and_uninstalls FAILED**（R25 门尝试 1：`17:58:57–18:04:26`，329.2s；当时 repair-485 尚未提交，WIP 已改 install.sh；repair 提交后单跑仍失败 `no verifiable files/bytes/sha256 list`/`mkdir: command not found`/`cannot compute sha256`）。
- 主线修复（仅测试夹具；**无编译器/语言语义改动**；`crates/lanc/tests/checks.rs`）：① 夹具 `manifest.json` 写入 `files`（`bin/lanc` 35B/`README.md` 6B/`mans.toml` 35B 固定内容真实 sha256；install.sh 本身不列入）；② Windows/git-bash 无 `sha256sum/shasum/openssl` → 测试提供 `stubbin/sha256sum`（certutil→python 回退；Linux CI 原生工具优先，不启用 stub）；③ git-bash PATH 用 POSIX 段（`/c/...`；`C:/...` 在非前缀位置 MSYS 不搜索；`path_override` 不能按第一个 `:` 切，会切在盘符上）。
- 验证：`cargo test -p lanc --test checks install` → **5 passed / 0 failed**（4.15s；含 `install_sh_installs_and_uninstalls`、`installer_scripts_keep_the_documented_promises` 等）；**测试总数仍 1771**（改既有夹具，不新增测试）；`crates` 生产代码 0 改动（仅 `lanc/tests/checks.rs`）。
- 边界：`install.sh` 的 payload 校验/ENOSPC/回滚等属 repair-485 范围（`docs/l6/repair-485-*`；verify clean VM 19/19 PASS `6f169526`）；主线只负责恢复 `checks` 夹具兼容。

## 5. 状态对齐（18:2x–18:4x；Lead/verify/independent 最新）
- **P10 定稿**：`59b643d5`（33 发现；CLOSED_BY_REVIEW 15 含 IR-30；CLOSED_WITH_LIMITATIONS 1；FIXED 4；PARTIAL 4；OPEN 9；FI-FIND-01 **P0/IR-31**、FI-FIND-02 **P1/IR-32**；IR-29/33/28/24 仍开；F-04 不变）；**29 FI 现 16 / 11 / 2 / 0**（C03 限定 PASS；E01/E02 仍 NEEDS_MAINLINE：2）；repair-485 `28cecbb6` + verify clean VM **19/19 PASS**（`6f169526`）；**D114**：C+3 = C+2 E2 + repair-485（无 B5；`install.sh` 为第 10 个资产；C+3 未构建/未发布；P11 待 C+3）。
- 本证据已被 Lead 记入 `status/manifest.json` `fi29.e01_e02`（"candidate evidence 17:58（E01 conformance 15/0/226；E02 1747/0/6 + H1 120 + H2 30）；still NEEDS_MAINLINE/H3; not closed"）。**E01/E02 仍 OPEN**：待 H3 8h（今晚 22:00）+ independent P11/Lead 审计；**不写 29/29、不写关闭**；C+2 仍冻结/非 release-ready；B5 不入 C+2/C+3。
- 注意：`docs/l9.5/e01-candidate-c2-conformance-report-2026-12-23.json` 内 `commit` 字段=`be292d70`（E2）；候选 worktree 运行后 clean；报告由 candidate worktree 生成、入库于主线 docs/l9.5；候选归档未动。

## 6. 全量门 / CI / 提交（B5-R25）
- 全量门（主线树；含 `checks.rs` 夹具）：**门尝试 2 通过：`18:18:43–18:32:07`（803.9s ≈13.4min；exit 0；1771 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；尝试 1（`17:58:57–18:04:26`，329.2s，exit 1）：仅 `install_sh_installs_and_uninstalls` 失败——repair-485 新 `install.sh` payload 校验要求包 `manifest.json.files`（sha256/bytes），主线旧夹具 `{"schema":1,"files":[]}` 被拒（当时 repair-485 尚未提交；提交后单跑仍失败）→ R25 修 `checks.rs` 夹具（见 §4）；修后 `checks` 401/0/1 ignored、install* 5/5。窗口（`cfb3e59e..969f12cd` 至提交）：Lead/verify/independent/docs/repair 多个提交（P10 定稿 `59b643d5`、verify `6f169526`、repair-485 `28cecbb6`、D114 `d3dd07c2`/`969f12cd`、docs `4071026d`、Lead 状态同步 `4a53a321`/`d583a9d9`）；**committed `crates`/`Cargo`/`check.ps1`/`ci.yml` 零改动（主线仅本轮未提交 `crates/lanc/tests/checks.rs` 夹具）**；门耗时偏长因并发 verify/repair。
- CI/release：R21–R24 ci+release success（dev-latest=R24）；R25 推送后 CI/release 待回填；候选 C/C+1/C+2 冻结；D114 C+3=C+2 E2+repair-485（无 B5；未构建/未发布）；B5 不入候选；无发布。
- 提交：本文件 + `e01-candidate-c2-conformance-report-2026-12-23.json` + `e01-e02-candidate-c2-evidence-2026-12-23.txt` + `crates/lanc/tests/checks.rs`（仅夹具）+ 台账/21/P-162/17/三环/HANDOFF/manifest/`gl-05` 刷新。
- 复核/接续
- H3 22:00 完成后：把 H3 结果与 E02 合并；E01/E02 证据 + H3 → independent P10 定稿/P11。
- 后续主线：B5-R26+ 回到 P0 代码增量（GAP-03 重借用链根借约等；见 `docs/l9.5/mainline-checklist-review-2026-12-23.md` §4）；E01/E02/H3 余项按 Lead 排期。
- 本轮无主线代码改动：`crates`/`Cargo`/`check.ps1`/`ci.yml` 相对 `c5f02341` 零改动；测试仍 **1771**；诊断码 102。
