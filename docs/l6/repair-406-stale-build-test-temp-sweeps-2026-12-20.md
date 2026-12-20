# 待修专项第 406 轮：陈旧 `lanc-<pid>` 与死进程 `man-test-<pid>`/`lanc-boot-image-<pid>` 临时目录清扫（`cli` 55→56）（2026-12-20）

> 修复 AI 新窗口（383–422）第 24 轮；项目 **264/280**；goal 轮次头 23/40。
> 来源：新窗口自查 / 待修 §3.2 第 2 项「临时目录卫生」续（403 补了 dap/doctor；本轮补编译/测试/boot-image 三个口）。
> 范围：`crates/lanc/src/main.rs`（+65，含 helper）、`crates/lanc/src/test_runner.rs`（+22）、`crates/lanc/src/image.rs`（+23）、`crates/lanc/tests/cli.rs`（+1 端到端，+109）；提交 `f15c2d4`（基于 `8d8daf9`）。

## 1. 真 bug ㉗：`lanc-<pid>` / `man-test-<pid>` / `lanc-boot-image-<pid>` 残留
旧行为：
- **无 `-o` 的普通编译**（`lanc f.man`）与 **`--emit-asm` 无 `-o`**：在 `%TEMP%\lanc-<pid>` 留 `a.out`/`a.out.s`（`--emit-asm` 会打印路径）；进程退出后无人回收 → 逐次累积（本机 `%TEMP%` 实测多条 `lanc-<pid>` 历史残留；checks 测试只在跑全量 checks 时清 >15min 的）；
- **`lanc test`** 的 `man-test-<pid>`：正常走末尾 `remove_dir_all`，但被强杀/超时中断时走不到 → 残留；
- **`--boot-image` / x86_64 `--freestanding`** 的 `lanc-boot-image-<pid>`：`TempDirGuard` 在强杀时走不到 → 残留（中间目录无保留价值）。

## 2. 修

- `main.rs`：新建 `lanc-<pid>` 前 `sweep_stale_lanc_dirs`——清「**PID 已死且目录内最新文件 mtime 早于 15 分钟**」的 `lanc-<pid>`；最近 15 分钟保留（`--emit-asm` 刚打印的路径仍可用；与 checks 侧既定「>15min 后可能被清」语义一致）；活进程/自己/非 `lanc-<数字>` 不动；判龄用**目录树内最新文件 mtime**（Windows 上写文件不更新目录 mtime——首版用目录 mtime 被测试抓到未清）；
- `test_runner.rs`：`run` 开头 `sweep_dead_man_test_dirs`（清死 PID `man-test-<pid>`，非自己）；
- `image.rs`：`build` 开头 `sweep_dead_boot_image_dirs`（清死 PID `lanc-boot-image-<pid>`，非自己）；
- 三处均复用 `crate::lsp::pid_alive`（403 已 `pub(crate)`；Windows OpenProcess / Linux `/proc` / 其它保守 true）。

## 3. 新增端到端（`cli` 55→**56**）

`lanc_stale_temp_dirs_are_swept`（自定义 `TEMP/TMP/TMPDIR`；固定高位死 PID `4_294_967_000`/`4_294_966_999`）：
1. `lanc -o out.exe r7.man` → 清 1h 前 `lanc-<dead>`；保留最近（<15min）`lanc-<dead2>`、自己 PID、无关目录；
2. `lanc test t.man` → 清死 `man-test-<dead>`；保留活 `man-test-<mypid>`；`man-test-*` 只剩 1 个活目录；
3. `lanc --freestanding -o boot.elf r7.man` → 产 `boot.elf`；清死 `lanc-boot-image-<dead>`；保留活 `lanc-boot-image-<mypid>`。

## 4. 验证（快照 `C:\tmp\man-origin-406` = `8d8daf9` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 stale `lanc-<dead>` 未清（1.19s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **55→56（9.32s）**；`test_cmd` 25/25（11.83s）；`checks boot` 2/2；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-sweep2-*` 等。
- 落盘 `f15c2d4`（`main.rs` +65、`test_runner.rs` +22、`image.rs` +23、`tests/cli.rs` +109；仅 own 4 文件；base=`8d8daf9`）。
- 过程小坑：① 三个 helper 初版追加在 `#[cfg(test)]` 之后 → clippy `items-after-test-module`（-D warnings）；已移到测试模块前（`main.rs` 测试模块名是 `find_tool_tests`）。② 陈旧判定首版用**目录 mtime**——Windows 上写文件不更新目录 mtime → 测试抓到没清；改「目录树内最新文件 mtime」。

## 5. 主线 / 发布 / 计数（12:35）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/设计文档 10/17/21/22 仍为未提交改动；**未触碰**；无锁/无 R9 commit）。
- **发布**：`f0f8713` release **in_progress**（linux-full 的 rpm sanity 步骤持续 7+ 分钟）；`fc7d530` cancelled（被后续推送取代）；`e383965`/`f15c2d4` 排队；dev-latest 中间态（`04:19:34Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）→ 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–406 累计 +11（`cli` +6、`checks` +5）→ **下一门预期 1600**；`cli` **56**、`checks` 376/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（406=264/280；计数 1600；本轮 406 说明）+ §3.2 临时目录卫生项补 406 现状（lsp 311 / dap 403 / doctor 403 / lanc-<pid> 陈旧 406 / man-test 406 / boot-image 406）；保持 ~43 KB。
- 下一步（407）：核 **release/CI**（`f0f8713`/`fc7d530`/`e383965`/`f15c2d4`：Inno 验收是否转绿）与 **R9 收口/门**；继续发现型修复/待修；修完即删。
