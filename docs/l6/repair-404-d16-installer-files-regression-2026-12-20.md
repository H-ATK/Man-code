# 待修专项第 404 轮：D16 额外文件检查排除安装器生成文件（修 396 回归——release `9398316` windows-full FULL Inno 验收失败）（`checks` 375→376）（2026-12-20）

> 修复 AI 新窗口（383–422）第 22 轮；项目 **262/280**；goal 轮次头 21/40。
> 来源：CI 证据（release `50579445673` windows-full 的 FULL Inno acceptance 失败日志）——**自己 396 轮引入的回归**，优先修。
> 范围：`crates/lanc/src/cli.rs`（+14/−1）、`crates/lanc/tests/checks.rs`（+1 端到端，+80）、`crates/lanc/tests/cli.rs`（403 清扫测试稳定化 +18/−15）；提交 `fc7d530`（基于 `c52a0f5`）。

## 1. 回归：396 的「额外文件」检测把安装器文件判成塞文件

release `9398316`（401）windows-full 日志（job 156071278641）：
- `linux-full` success；`windows-full` **failure**，失败步骤 = 「FULL Inno installer acceptance (D53: … clean-PATH doctor/hello + zero-residue uninstall)」；
- 日志：`FAIL: clean PATH: doctor not clean: … [FAIL] D16 (E-DOCTOR-MANIFEST) 便携包内容与 manifest 不一致：install-manifest.json（未列入 manifest 的额外文件）、manifest-helper.log（…）、manifest-helper.ps1（…）、unins000.dat（…）、unins000.exe（…）`。
根因：Inno 安装目录里这些文件是**安装器生成/自带**，不在便携包 `manifest.json`（只覆盖 `dist/package.ps1` 的 stage 文件）：`install-manifest.json`（D61 安装清单，inno.iss `[Code]` 安装后写）、`manifest-helper.ps1`/`.log`（inno.iss 的 D61 辅助脚本/日志）、`unins000.dat`/`unins000.exe`（Inno 卸载器）；Linux `install.sh` 同样在 `$prefix/lib/man/install-manifest.json` 写安装清单（D16 在 Linux 安装布局也会误报）。396 的额外文件扫描未排除 → 真实安装验收 `doctor` 不绿。

## 2. 修（`cli.rs` `collect_unlisted_files`）

额外文件扫描跳过：`manifest.json`、运行 exe 相对路径、**`install-manifest.json`**、**`manifest-helper.ps1`**、**`manifest-helper.log`**、**包根 `unins*`**（`rel.starts_with("unins") && !rel.contains('/')`，嵌套 `lib/unins000.exe` 不豁免）。仍抓真正的塞文件/重复条目（`bin/evil.dll`、`lib/extra/x.txt`、同 path 两次）。

## 3. 新增端到端（`checks` 375→**376** passed；总 377 含 1 ignored）

`doctor_d16_ignores_installer_generated_files`：
1. 便携布局 + README 列出，另加 5 个安装器文件（`install-manifest.json`/`manifest-helper.ps1`/`manifest-helper.log`/`unins000.dat`/`unins000.exe`）→ D16 **`[ok]` exit 0**（旧 396 代码 exit 1 报额外文件 → FAILED）；
2. 仍塞 `bin/evil.dll` → exit 1 + `E-DOCTOR-MANIFEST` +「未列入 manifest 的额外文件」+ 点名（检测本身不放松）；
3. 嵌套 `lib/unins000.exe`（不在包根）→ 仍抓（防借名塞文件）。

## 4. 另修：403 清扫测试偶发

`lanc_dap_and_doctor_sweep_dead_temp_dirs`（403）用「刚退出的 `lanc --version` 子进程 PID」当死进程：并行满负载下该 PID 会被其它测试 spawn 的 `lanc` 很快复用 → `pid_alive` 判活 → 清扫跳过 → 偶发 FAIL（404 全量 cli 实测一次；403 自身跑 3 次都过）。改**固定高位空 PID `4_294_967_000`**（系统不分配，`OpenProcess` 必然失败 = 稳定判死）。

## 5. 验证（快照 `C:\tmp\man-origin-404` = `c52a0f5` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：HEAD（396 无排除）下安装器文件被报额外文件（1.75s；touch mtime 重编）→ 新代码 PASS。
- `checks doctor` **7/7**（396 塞文件/重复、398 rooted、376 bytes、2031 篡改、360/361 兼容）；全量 `cli` **54/54 连跑两次**（6.39s / 3.81s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `fc7d530`（`cli.rs` +14/−1、`tests/checks.rs` +80、`tests/cli.rs` +18/−15；仅 own 3 文件；base=`c52a0f5`）。

## 6. 发布 / 主线 / 计数（12:26）

- **发布**：`9398316` release **failure**（windows-full FULL Inno 验收——上述 396 回归）；`aecd26f`/`993f38d` cancelled；`f0f8713` in_progress（含回归，预计同样失败）；dev-latest 中间态（`04:19:34Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）。**`fc7d530` 推送后的 release 为验证轮**（Inno 验收应转绿）→ 下轮核。
- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/设计文档 10/17/21/22（未提交；**未触碰**；无锁/无 R9 commit）。
- **计数**：当前 **1589**（R8 最终）；396–404 累计 +9（`cli` +4、`checks` +5）→ **下一门预期 1598**；`checks` **376/1 ignored**（377 总）、`cli` 54、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（404=262/280；计数 1598；本轮 404 说明 + release failure/回归修复）；保持 ~43 KB。
- 下一步（405）：核 **`fc7d530` release/CI**（Inno 验收转绿？）与 **R9 收口/门**；继续发现型修复/待修；修完即删。
