# GAP-25 第九刀（编译器正确性/性能证据）：H3 压测抓到并修复两处 O(n²) 回归（R19 `is_drop_flag_local` Vec 扫描；borrow 无借用事实仍跑 may-def/NLL；verify 稠密活跃性）＋真实负载峰值 RSS 采集＋Linux 宿主全量测试可移植性审计（诚实：未执行）；H3 预算改硬红线；`real_bench.rs` 4→5；测试 1662→1663

> 台账：**B2** `docs/l9.5/mainline-40-rounds-2026-12-20-b2.md` R7（用户 2026-12-20 约 21:5x：清除旧批次待发送自动目标、重开 40 轮 B2 R1–R40、每轮结束自动下一轮）；起点 HEAD `30c05ef`（B2-R6 收口）。
> 性质：**GAP-25（P0）编译器正确性/性能 + 证据轮**（`l-mir/src/lower.rs`、`l-borrow/src/check.rs`、`l-mir/src/verify.rs`、`scripts/real-bench.ps1`、`scripts/linux-host-audit.ps1`、`crates/lanc/tests/{stress_h3,real_bench}.rs`、`docs/l9.5/*`）；按 D91 本地 **precheck + 全量门 + 完整 conformance**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1662 → 1663（+1：`real_bench.rs` 4→5）**；H3 新增 `many-blocks-4k` 用例（`stress_h3` 仍 1 个 `#[ignore]` 测试）；`real-bench-report*.json` 新增 RSS 字段；新增 `linux-host-audit.json`。

## 1. H3 压测暴露的回归（R7 起始，`30c05ef`，debug）

`scripts\stress-h3.ps1 -Scale 1.0`（2026-12-21 00:31）：
| 用例 | 耗时/峰值 RSS | 预算 | 结论 |
|---|---|---|---|
| 10k-functions | 2.80s / 179.6MB | 10s / 1024MB | OK |
| 10k-fields-struct | 0.24s / 4.7MB | 10s / 512MB | OK |
| **100k-lines-fn** | **42.51s / 286.0MB** | 10s / 2048MB | **OVER-BUDGET（旧 R126 基线 3.3s）** |
| 200-deep-nesting | 0.24s / 4.7MB（exit 1 = E-NEST-DEPTH） | 2s / 256MB | OK |

H3 当时只**打印** `OVER-BUDGET`、测试仍通过 → 回归静默漏过。逐阶段定位（临时计时探针，已移除）：
- 100k `let vN: i64 = Ni64`（单块）：`hover`（parse+resolve+check）0.58s@40k；`--check` 7.9s@40k → 瓶颈在 **lower**；40k 单条 `return v0` 占 6.1s → `release_all_locals` 每局部调 `is_drop_flag_local`。
- `is_drop_flag_local(i) = self.init_flags.contains(&Some(id))`：**Vec 线性扫描**，release 每个局部扫一遍 → O(locals²)。R19（2026-12-20）为「drop 标志延后释放」新增；H3 100k 行函数有 100k 局部 → 一个 `return` 扫 ~10^10 次比较。
- 另用 `readall`（N 个 `let vN` + N 个 `sum = sum + vN`；每个 `+` 带溢出检查 → 约 N 块）暴露：
  - `l-borrow/src/check.rs`：**没有任何借用事实**的函数仍计算 `may_def_after` 不动点（每块 clone BTreeSet）与 NLL 活跃性；readall 500：borrow 9.2s（其中 maydef 2.1s、nll 5.2s）。
  - `l-mir/src/verify.rs`：活跃性为**稠密** `Vec<Vec<bool>>`（blocks × locals）＋每块 `live`/`block_live` 再各 `vec![false; nlocals]` ＋ `transfer` 全量拷贝 → O(blocks × locals) 内存/时间；readall 4k：verify1 2.9s + verify2 2.9s；40k 块×40k 局部 → 数十 GB 级（readall 40k `--check` >600s 未完成）。

## 2. 修复（三处；均为「不改变语义、只去掉无用/重复扫描」）

### 2.1 `l-mir/src/lower.rs`：`drop_flag_locals` 并行位图（O(1)）
- 新增 `drop_flag_locals: Vec<bool>`（按局部下标）；`new_local` push false；**仅在装 flag 的两处**置 true：R19 `<init-flag:#根:名>` 创建（未初始化声明 owned 可变局部）与 B2-R4 `install_value_flag`（`<drop-flag:#根:名>`）。
- `is_drop_flag_local(i)` 改 `self.drop_flag_locals.get(i).copied().unwrap_or(false)`（旧 `init_flags.contains(&Some(id))` 线性扫描）。
- 释放循环逻辑不变（`release_all_locals`/`release_scope` 仍把 flag 延后到根析构之后 StorageDead）。

### 2.2 `l-borrow/src/check.rs`：无借用事实早退 + `need_maydef` 门控
- `check` 所有诊断都是 `E-BORROW-CONFLICT`（需 `facts`/`state`；`check_moves` 的移出/未初始化检查是另一 pass）。事实收集后 `if facts.is_empty() { return; }`——无 `&x`/`&mut x`/含引用聚合事实 → 借用检查不可能报任何错，跳过 may-def / NLL / 数据流。
- `need_maydef`：仅当存在「待定义持有者」事实（`pass_edges` 非空，或事实创建时目标非简单局部 / 持有者 ≠ 赋值目标）才计算 `may_def_after`（旧代码对所有函数无条件算）；纯 `let r = &x` 事实的持有者由创建语句自身定义，不需要。
- 效果：readall 500 borrow 9.2s → ~0.01s；readall 4k 总 6.07s → 0.48s。

### 2.3 `l-mir/src/verify.rs`：活跃性改位集（`Vec<u64>`）+ 块内 `HashSet`
- `liveness(f) -> Vec<Vec<u64>>`：每块 `nlocals/64` 个字；`global`、`live_in`、`transfer`、`set_live` 全部位集；新增 `is_live(&[u64], local)`。
- 逐块 `live` 从 `live_in[bi].clone()`（位集）；`block_live` 改 `HashSet<u32>`（判块内重复 StorageLive）；正文 live 查询改 `!is_live(&live, local)`。
- 内存/时间从 O(blocks × locals) 降为 O(blocks × locals/64) + O(statements)；readall 4k verify1+verify2 5.8s → <0.3s；readall 40k >600s → 14.9s（**仍超线性**，见边界）。
- 语义：may-live 并集/不可达块 global 打底/入口 ⊥ 全部保持（原注释与算法逐字保留，仅数据结构替换）；`l-mir`/`l-borrow`/`checks`/`conformance` 回归验证。

## 3. 修复后 H3（`30c05ef` + R7 修复；debug）

**Scale 1.0**（`scripts\stress-h3.ps1 -Scale 1.0`，2026-12-21 01:15）：
| 用例 | 修复前 | 修复后 | 预算（scale=1.0 现为**硬红线**） |
|---|---|---|---|
| 10k-functions | 2.80s / 179.6MB | **2.08s / 182.1MB** | 10s / 1024MB ✓ |
| 10k-fields-struct | 0.24s / 4.7MB | 0.24s / 4.6MB | 10s / 512MB ✓ |
| **100k-lines-fn** | **42.51s / 286.0MB** | **2.05s / 250.9MB**（**20.7×**） | 10s / 2048MB ✓ |
| 200-deep-nesting | 0.24s exit 1 | 0.25s exit 1 | 2s / 256MB ✓ |
| **many-blocks-4k（新）** | —（readall 4k `--check` 6.07s） | **0.76s / 50.2MB** | 10s / 1024MB ✓ |
测试总耗时 45.84s → **5.44s**。

**Scale 2.0**（更大负载；`-Scale 2.0`）：
| 用例 | 耗时/峰值 RSS | 预算 |
|---|---|---|
| 10k-functions → 20k | 4.20s / 379.1MB | 10s / 1024MB ✓ |
| 10k-fields → 20k | 0.25s / 4.6MB | 10s / 512MB ✓ |
| 100k-lines → 200k | 3.73s / 494.5MB | 10s / 2048MB ✓ |
| 200-deep | 0.24s exit 1 | 2s / 256MB ✓ |
| many-blocks-4k → 8k | 1.51s / 156.3MB | 10s / 1024MB ✓ |
测试总耗时 10.00s；scale≠1.0 时预算仍为**软记录**（不 panic）。

**H3 硬化**：① 新增 `many-blocks-4k` 用例（`gen_many_blocks`：4k 局部 + 4k 溢出检查 `+`，约 4k 块）；② scale=1.0 预算从「只打印 OVER-BUDGET」改为 **panic（硬红线）**——42.5s 那次回归若在今日会直接失败；scale≠1.0 保持软记录。`scripts\stress-h3.ps1` 入口不变。

**边界（如实）**：`readall` 极端规模仍超线性——`readall 40k`（40k 局部 × 40k 块）`--check` 14.9s（修复前 >600s）；readall 10k 1.55s、4k 0.48s、500 0.12s。剩余原因是 verify `liveness` 不动点在长链块上的迭代次数与每块位集大小（O(blocks × words × iters)）；**未做** worklist/逆后序优化。H3 的真实基线（10k 函数/10k 字段/100k 行单函数/200 层）已全部回到预算内；建议后续把 `many-blocks-40k` 纳入夜间观测并优化 liveness 迭代顺序。

## 4. 真实负载峰值 RSS（`scripts/real-bench.ps1` + 报告重采）

- `Measure-Exe` 改：每次运行 `Start-Process` 起子进程（重定向 stdout/err 到 `target\real-bench\rss-*.out`），运行中轮询 `PeakWorkingSet64`、退出后再读一次取最大；取 `Reps` 次最大值作为该 exe 峰值 RSS；保留每次样本；计时仍为墙钟（含进程创建/退出，Man/C 同口径）。
- 每行新增 `man_rss_kb`/`c_rss_kb`/`man_rss_samples_kb`/`c_rss_samples_kb`；报告新增 `rss_definition`（Windows `PeakWorkingSet64`；含运行时堆/栈映射页；每项取 Reps 次最大）；`note` 补「仍单机单核、无多机/多核扩展性证据」。
- **重采**（2026-12-21 00:30，debug lanc；00:30–00:31 release lanc；`-Reps 5`）：
  | 负载 | debug man/c ms（c/man） | debug RSS man/c | release man/c ms（c/man） | release RSS man/c |
  |---|---|---|---|---|
  | sort_heap（排序） | 74.49 / 52.78（0.71） | 12,716 / 8,236 KB | 63.75 / 48.39（0.76） | 12,708 / 8,236 KB |
  | hashmap_kv（哈希表） | 41.88 / 28.55（0.68） | 9,612 / 15,700 KB | 43.96 / 27.11（0.62） | 9,604 / 16,020 KB |
  | bytes_parse（解析） | 24.59 / 28.22（1.15） | 8,600 / 6,648 KB | 26.22 / 27.71（1.06） | 8,612 / 6,624 KB |
  | text_build（文本） | 58.28 / 57.65（0.99） | 4,568 / 3,548 KB | 58.84 / 58.84（1.00） | 4,560 / 3,548 KB |
  | matmul（数值） | 28.11 / 26.92（0.96） | 5,148 / 4,536 KB | 27.00 / 27.40（1.02） | 5,312 / 4,600 KB |
  | alloc_churn（分配） | 27.52 / 27.97（1.02） | 3,544 / 3,540 KB | 26.14 / 27.57（1.06） | 3,540 / 3,536 KB |
  | **真中位 c/man** | **0.97** | | **1.007** | |
- **口径变化（如实）**：旧报告（R1：debug 0.752 / release 0.74）用 `& $exe` 直接调用；本轮为采 RSS 改 `Start-Process`，计时含进程创建/退出开销（对 Man/C 对称，压缩比值向 1），且系统负载有波动 → **新旧中位不可直接比较**；同口径结果仍为「与 C 同量级」（0.62–1.15）；不宣称性能提升/回归。旧报告历史保留于 git（R1 提交）。
- **RSS 观察**：Man 3.5–12.7MB、C 3.5–16.0MB；`hashmap_kv` C 15.7–16.0MB 明显高于 Man 9.6MB（C 预分配大表）；`sort_heap` Man 12.7MB 高于 C 8.2MB；其余接近；全部远低于 2GB 预算（H3 另测）。
- 测试：`real_bench.rs` 4→**5**：新增 `real_bench_reports_record_peak_rss`（debug+release 报告：`rss_definition` + `PeakWorkingSet64` + 单机声明；每个负载 `man_rss_kb`/`c_rss_kb` ∈ (512KB, 2GB)；保留样本键）。

## 5. Linux 宿主全量测试审计（`scripts/linux-host-audit.ps1` → `docs/l9.5/linux-host-audit.json`）

- 产物：`docs/l9.5/linux-host-audit.json`（schema `man-linux-audit/v1`）；脚本只读、可复现。
- 计数（`30c05ef`+R7 树）：`rs_files=176`、`test_files=117`、`cfg(windows)=85`、`cfg(unix)=2`、`cfg(not(windows))=4`、`cfg(not(unix))=0`、`cfg(target_os)`=0（linux/windows 均 0）、`#[test]=1778`、`#[ignore]=11`（正则粗计，含注释/字符串；与 gate 的 1663/ignored 6 口径不同）。
- CI（`.github/workflows/ci.yml`）：matrix `windows-latest / ubuntu-latest / ubuntu-24.04-arm`；`cargo test --workspace` **仅 Windows**（`if: runner.os == 'Windows'`；OQ-U-01 用户 2026-12-12 决定：全量套件是 Windows oracle）；Linux job = fmt + build + CLI/build/install smoke；arm64 job = fmt + build + CLI（不跑 `lanc build`/产物）；Windows-only 步骤（clippy/tests/conformance/package/smoke）由 `runner.os == 'Windows'` 门控。
- 本机：**WSL 不可用**（`wsl.exe` 缺失）、**Docker 不可用**（`docker` 缺失）、QEMU 可用（`C:\Program Files\qemu`，用于目标机仿真测试）。
- **结论（诚实）**：**Linux 宿主全量测试未执行**；不声称 Linux 全量绿。CI Linux 只验证 build/CLI/install smoke；跨目标/目标机（riscv32/riscv64/aarch64 QEMU）在 Windows 上经 QEMU 覆盖，不依赖 Linux 宿主。
- 风险/后续：测试驱动假设 Windows PE（clang）与 QEMU x86_64、DAP 断点、`lanc test` 等 → 移植测试驱动（host triple / PE vs ELF 参数化）后跑 Linux 原生 `cargo test`；加 macOS 宿主矩阵；多机/多核基准（GL-11d / 独立验证；1.x OQ-U-01）。已记入 22 GAP-25 / 17 GL-11d / 三环。

## 6. 测试与回归（`real_bench` 4→5；测试 1662 → 1663）
- `stress_h3.rs`：新增 `gen_many_blocks` + `many-blocks-4k` 用例 + scale=1.0 硬预算（仍 1 个 `#[ignore]` 测试；`scripts\stress-h3.ps1` 通过）。
- `real_bench.rs`：5 测试（新增 RSS 报告契约）。
- 回归（本地定向）：`checks` 383/1 ignored、`tuple_syntax` 3、`real_bench` 5、`init_flow` 6、`enum_drop` 3、`box_heap` 5、`box_field_move` 2、`field_moves` 3、`hashmap` 5、`target32_heap` 2、`user_addr_limit_32` 3、`closure_owned_capture` 3、`ref_container_borrow` 2、`nll` 2、`array_init` 2、`partial_init` 2、`for_borrow` 2、`string_ops`、`vec_ops` 等全过；`l-frontend`/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 全过（含 `l-mir` verify 单测、`l-borrow` conflicts/mir_check、`nll`）。
- `evidence-counts -Update`：bins 125、tests **1667**、ignored 6、cargo-passed **1661**、门预期 **1663** = manifest ✓。

## 7. precheck、门、提交（回填）
- 测试数：1662 → **1663**（+1）；诊断码 **102**；内建名 **32 行**；H3 基线见 §3；RSS 见 §4；Linux 审计见 §5。
- precheck 1（2026-12-21 01:23:05–01:27:47，≈281.8s；开跑 HEAD `30c05ef`（B2-R6 收口；修复 AI 窗口 423–462 已收尾；D91 门中只读/待命）+R7）：musl 0、crates 0、lanc 定向 0、fmt 0、evidence-counts 0 → **64 行 / 976 passed / 0 failed / 1 ignored**（测试全过）；但 **clippy 101**：`crates/l-mir/src/verify.rs` `(nlocals + 63) / 64` 手动 div_ceil → 改 `nlocals.div_ceil(64)`；**未跑门**（precheck 失败不进门）。 precheck 2（2026-12-21 01:28:02–01:33:14，≈311.5s；同一树 + clippy 修复）：musl 0、crates 0、lanc 定向 0、**clippy 0**、fmt 0、evidence-counts 0 → **64 行 / 976 passed / 0 failed / 1 ignored**（22 个 lanc 定向测试二进制 + crates 6 个；`checks` 383/1 ignored、`real_bench` 5、`tuple_syntax` 3、`init_flow` 6、`nll` 2、`cli` 64、`dap` 107 等；未含 conformance 15）。
- **官方门尝试 1 通过（2026-12-21 01:33:14–01:44:16，≈661.5s；开跑 HEAD `30c05ef`（B2-R6 收口；树含 R7 未提交改动；D91 门中修复 AI 只读/待命 → 窗内无提交）**：**exit 0 / 1663 passed / 0 failed / 6 ignored / 142 行 / 661.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；**`checks` 383/1 ignored、`conformance` 15（完整）、`real_bench` 5、`tuple_syntax` 3、`init_flow` 6、`nll` 2、`cli` 64、`dap` 107、`fmt` 7、`test_cmd` 26 等；`evidence counts` 步骤门内执行 → `EVIDENCE COUNTS OK`**。**P-51**：窗内无提交（`30c05ef..HEAD` 空；修复 AI 窗口 423–462 已收尾待命）→ 无需 P-51 复跑（门即稳定树）→ **最终 1663 = 门 1663 + 0**（R6 1662 + `real_bench` +1）。**D91 实测**：precheck 2 次（首轮 clippy div_ceil 修）+ 门 1 次；无门重试/无并发 flake；门 661.5s；一次通过；conformance 完整。
- **P-51**：窗内无提交 → 无需 P-51 复跑（门即稳定树；R7 改动在门快照工作树内）；见上。
- 最终：**1663 = 门 1663 + 0**；**提交**：**`c625871`**（`l-mir/src/{lower,verify}.rs`、`l-borrow/src/check.rs`、`lanc/tests/{stress_h3,real_bench}.rs`、`scripts/{real-bench,linux-host-audit}.ps1`、`real-bench-report*.json`、`linux-host-audit.json`、`evidence-counts.json`、R7 证据、P-86、21 §319、22 GAP-25、17 编译器正确性、三环 GL-11j + 状态提交）；CI：R22 `44a02eb` ci+release success；B2 admin `f0cec6c` ci success；R1 `ab6fbe3` ci success；R2 `3ae47f2` ci+release success；R3 `e8890a5` ci+release success；R4 `4b95fa6` ci+release success；R5 `5789171` ci+release success、`a7a1a1b` failed（漏文件树）、`ba9f6d1` ci success；R6 `30c05ef` ci+release success（`4c507d9` 无 runs）；**R7 `c625871` 推送后 pending（B2-R8 回填）**；**门后孤儿 0**。

## 8. 边界（如实）与后续
- **H3 剩余**：`readall 40k` 仍 14.9s（超线性；liveness 不动点迭代/位集规模）；未做 worklist/逆后序；`many-blocks-40k` 未入 H3 常规用例（夜间观测建议）。
- **RSS**：Windows `PeakWorkingSet64`（含映射页；非 PSS/USS）；单机、单次运行取最大；未做多机/多核/跨 OS RSS 对比；计时口径因 `Start-Process` 改变，与 R1 报告不可直接比较。
- **Linux 宿主**：全量测试未执行（WSL/Docker 不可用；CI Linux=build+smoke；测试驱动 Windows oracle 按 OQ-U-01）；`linux-host-audit.json` 为可移植性风险登记，不是 Linux 通过证据；`cfg(target_os="linux")=0` 说明测试代码几乎不区分 Linux；`cfg(windows)=85`/`cfg(unix)=2` 为粗略正则计数（含注释/字符串，仅供量级参考）。
- **H3 硬预算**：scale=1.0 超预算即 panic；慢机/高负载下可能失败（H3 不进 `check.cmd`，手动/夜间跑）；scale≠1.0 仍软记录。
- 仍缺（D90 全部 1.0 必做）：GAP-03 字段级运行时 drop 标志/FnMut/FnOnce/动态下标元素移出/`*r` 引用 T/自定义迭代器/OQ-U-07/08/09/线程锁 SMP；GAP-07 `validate`/EFAULT/页表/CR3/32 位 hosted-内核堆/`cap_revoke_all(domain)`/TOCTOU/DMA；GAP-25 H3/连续夜间、Linux 宿主原生全量、多机 RSS、parser 形式等价、`entry_alloca` 全槽类循环覆盖；GL-04f 余项；GL-11c 余项；GL-11a/b/d/f–k；GL-08/09/10；手册/dogfood/契约；COMMON-01。
- **GAP-25 仍 🟡；GAP-03/07/30 仍 🟡；GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布**；诊断码 **102**；测试 **1663**。
