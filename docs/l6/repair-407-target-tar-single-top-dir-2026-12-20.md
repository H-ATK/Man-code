# 待修专项第 407 轮：`target add --file` 支持单层顶层目录的 `.tar`（`checks` 376→377）（2026-12-20）

> 修复 AI 新窗口（383–422）第 25 轮；项目 **265/280**；goal 轮次头 24/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/targets.rs`（+38/−1）、`crates/lanc/tests/checks.rs`（+1 端到端，+107）；提交 `76a8706`（基于 `3519cb0`）。

## 1. 真 bug ㉘：`tar -czf demo.tar mypkg/` 形态的 target 包装不上
旧实测（标准打包形态：`tar -cf pkg.tar -C parent pkg`，条目 `pkg/target.toml`、`pkg/std/core.mans`）：
- `lanc target add --file prefix.tar` → **exit 2**「错误：目标包缺 `target.toml`（必须含 [target] triple/pointer_bits）」；
- 而 `tar -C pkg .`（`./` 前缀）能装（`read_tar` 已归一 `./`）；解压后 `--file <解压目录>` 也能装 → **常见 tar 形态被拒**（打包者按习惯 `tar -czf demo.tar demo/` 就会踩）。

## 2. 修（`targets.rs` `add_from_file`）

根无 `target.toml` 时：若**所有条目共享同一顶层目录**（新 `common_top_dir`：每个名字都有 `/`、顶层名一致；有根级文件/多顶层 → None）且该层有 `target.toml` → 剥掉该前缀（`pkg/`）再安装——等价于先解压再 `--file <解压目录>`。保持：根上有 `target.toml`（含 `./` 前缀）不变；多顶层目录、根文件+子目录混合、真缺 `target.toml` 仍报「缺 target.toml」；路径穿越校验仍在剥前缀之前（`mypkg/../x` 先被拒）；安装目录仍按 `target.toml` 里的 triple（不是顶层目录名）。

## 3. 新增端到端（`checks` 376→**377** passed；总 378 含 1 ignored）

`target_add_file_tar_with_single_top_dir`：
1. `mypkg/target.toml` + `mypkg/std/core.mans` → **exit 0**、输出含 `wrap-unknown-none` 与 `2 个文件`；`targets/wrap-unknown-none/{target.toml,std/core.mans}` 就位；**不建 `targets/mypkg`**；`target list` 可见（旧代码 exit 2「缺 target.toml」→ FAILED）；
2. 两个顶层目录 `a/`、`b/`（无根 target.toml）→ exit 2「目标包缺 target.toml」（不瞎猜）；
3. 根 `README.md` + `mypkg/target.toml` 混合 → 仍 exit 2「缺 target.toml」（不剥前缀）。

## 4. 验证（快照 `C:\tmp\man-origin-407` = `3519cb0` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `mypkg/` tar 报缺 target.toml（0.97s；touch mtime 重编）→ 新代码 PASS。
- `checks target` **15/15**（含 371 tar 穿越、370/377）；全量 `cli` 56/56（8.04s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `76a8706`（`targets.rs` +38/−1、`tests/checks.rs` +107；仅 own 2 文件；base=`3519cb0`）。

## 5. 主线 / 发布 / 计数（12:41）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22（未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`e383965` release **in_progress**（linux-full 在「Build full .rpm」步骤，5 分钟；**含 404 修复 + 405**，Inno 验收应转绿）；`f15c2d4` pending；dev-latest 中间态（`04:31:47Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）→ 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–407 累计 +12（`cli` +6、`checks` +6）→ **下一门预期 1601**；`checks` **377/1 ignored**（378 总）、`cli` 56、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（407=265/280；计数 1601；本轮 407 说明）；保持 ~43 KB。
- 下一步（408）：核 **release**（`e383965`/`f15c2d4`：Inno 验收是否转绿）与 **R9 收口/门**；继续发现型修复/待修；修完即删。
