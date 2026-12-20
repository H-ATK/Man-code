# 待修专项第 396 轮：D16 完整性补全——未列入 manifest 的额外文件 + 重复条目（`checks` 372→373）（2026-12-20）

> 修复 AI 新窗口（383–422）第 14 轮；项目 **254/280**；goal 轮次头 13/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/cli.rs`（+67）、`crates/lanc/tests/checks.rs`（+1 端到端，+85）；提交 `d8bc7e0`（基于 `bc63dbe`）。

## 1. 真 bug ⑱：D16 只校「清单里列出的文件」——塞文件/重复条目不会被发现
旧实测（便携布局 `pkg/bin/lanc.exe` + `README.md` + manifest 只列 README）：
- 塞入 `bin/evil.dll`（未列入 manifest）→ `doctor` **exit 0**、D16 `[ok]「便携包完整（校验 1 个文件）」`；
- 深层残留 `lib/extra/x.txt` → 同样不报；
- manifest 把 `README.md` 列两次（哈希都对）→ 两条各自校验通过、`[ok]`。
即 D16「包有没有被改坏/改过」只覆盖**被列出的**文件：注入额外文件/打包残留/重复条目均不可见。
约定依据：`dist/package.ps1`/`package.sh` 的 manifest 是**先枚举 stage 全部文件**（line 276）再写 `manifest.json`，SBOM 也回填进 `files` → 清单覆盖包内全部文件；唯二例外 = `manifest.json` 自身与正在运行的 exe 本体。

## 2. 修（`cli.rs` `check_portable` + 新 `collect_unlisted_files`）

- 记录已列路径 `BTreeSet`：同一 `path` 第二次出现 → `bad.push("{rel}（manifest 条目重复）")`；
- 表后递归扫描包内文件（新 `collect_unlisted_files`）：跳过 `manifest.json` 与**运行 exe 的相对路径**（`canonicalize` + `strip_prefix(root)`；取不到时退化为 `bin/<exe 文件名>`）；未列入 `listed` 的文件 → `{rel}（未列入 manifest 的额外文件）`（最多列 5 条 +「…另有 N 个」）；
- `bad` 非空即 `E-DOCTOR-MANIFEST`「便携包内容与 manifest 不一致：…」exit 1；正常包仍 `[ok]「便携包完整（校验 N 个文件）」`。

## 3. 新增端到端（`checks` 372→**373** passed；总 374 含 1 ignored）

`doctor_d16_detects_extra_unlisted_files_and_duplicate_entries`：
1. 基线（README 列出 + manifest.json + 运行 `bin/lanc.exe`）→ exit 0、D16 `[ok]`「校验 1 个文件」、无「额外文件」；
2. 塞 `bin/evil.dll` → exit 1 + `E-DOCTOR-MANIFEST` +「未列入 manifest 的额外文件」+ 点名 `bin/evil.dll`（旧代码 `[ok]`）；
3. 深层 `lib/extra/x.txt` → 抓到并点名；
4. `README.md` 列两次（哈希都对）→「manifest 条目重复」exit 1；
5. 恢复 → `[ok]` exit 0（不误报 `bin/lanc.exe` / `manifest.json`）。

## 4. 验证（快照 `C:\tmp\man-origin-396` = `bc63dbe` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧塞 `bin/evil.dll` 后 D16 仍 `[ok]`（1.38s；touch mtime 重编）→ 新代码 PASS。
- `checks doctor` 5/5（含 376 bytes、360 便携清单加固在 cli、361 空清单、2031 篡改）；全量 `cli` 49/49（5.09s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-portable-*`。
- 落盘 `d8bc7e0`（`cli.rs` +67、`tests/checks.rs` +85；仅 own 2 文件；base=`bc63dbe`）。

## 5. 主线 / 发布 / 计数（11:57）

- **主线**：R4–R8 已落/收口（R8 `bd72ae6`+`c491cc5`+`7b6a86e`；门 1585/最终 1589；诊断码 102；init_flow 2；P-65）；**R9 WIP 已开始**：`crates/l-mir/src/lower.rs` 有未提交改动（**未触碰**；无锁）。
- **dev-latest 仍中间态**（`03:50:04Z`：`SHA256SUMS` 03:50:03、win 03:50:00；linux 仍 `03:45:29`）；`0362c45` release **in_progress**、`125ec66` **pending**（CI 积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1 → **下一门预期 1590**；`checks` **373/1 ignored**（374 总）、`cli` 49、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（396=254/280；计数 1590；本轮 396 说明）；保持 ~42 KB。
- 下一步（397）：核 dev-latest 终态与 **R9 动向**；继续发现型修复/待修（避开 R9 WIP）；修完即删。
