# 待修专项第 413 轮：`.tar` 同名条目拒绝（`checks` 380→381）（2026-12-20）

> 修复 AI 新窗口（383–422）第 31 轮；项目 **271/280**；goal 轮次头 30/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/targets.rs`（+10）、`crates/lanc/tests/checks.rs`（+1 端到端，+100）；提交 `b613728`（基于 `bc54ee8`）。

## 1. 真 bug ㉝：tar 里同名条目两份 → 装出的目录名与 manifest triple 不一致
旧行为（tar 条目：`target.toml`（triple `dupa`）、`std/core.mans`、`target.toml`（triple `dupb`））：
- `lanc target add --file dup.tar` → **exit 0**；
- `read_tar` 两项都收；`add_from_file` 用**第一条** `target.toml` 解析 triple → 装到 `targets/dupa-unknown-none/`；安装循环却把两条都写进去 → 磁盘 `target.toml` 被**第二条**（`dupb`）覆盖；
- 结果：`target list` 显示 `dupb`（读磁盘 manifest）而目录是 `dupa-unknown-none`；`target remove dupa-unknown-none` 删目录、`remove dupb-unknown-none` 找不到 → 名字/目录自相矛盾。普通文件重复同样静默后者覆盖。
重复条目本身是可疑包（tar 追加/拼包残留）→ 应拒绝。

## 2. 修（`targets.rs` `read_tar`）

`seen: BTreeSet<String>`：最终名字（经 LongLink/PAX/prefix/`./` 归一后）第二次出现 → `Err("tar 里同名条目 `{name}` 重复出现（会被后一条覆盖；装出来的包可能自相矛盾），拒绝安装")` → `add_from_file`「解析 tar 失败：…」**exit 1**、不建 `targets/<triple>`、不装任何文件。正常单份 tar 行为不变（407/409/412 测试回归）。

## 3. 新增端到端（`checks` 380→**381** passed；总 382 含 1 ignored）

`target_add_file_tar_rejects_duplicate_entries`：
1. `target.toml` 两份（triple a/b）+ `std/core.mans` → **exit 1** +「同名条目 `target.toml` 重复」+「解析 tar 失败」+ `targets/` 无残留 + list 无 dupa/dupb（旧代码 exit 0 → FAILED）；
2. `std/core.mans` 两份 → exit 1 点名 `std/core.mans`；
3. 正常单份 tar（target.toml + std/core.mans）→ exit 0 装上 `dupa-unknown-none`（回归）。

## 4. 验证（快照 `C:\tmp\man-origin-413` = `bc54ee8` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧重复 tar exit 0（1.20s；touch mtime 重编）→ 新代码 PASS。
- `checks target` **18/18**（含 407/409 tar、412 空白 triple）；全量 `cli` 57/57（8.84s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `b613728`（`targets.rs` +10、`tests/checks.rs` +100；仅 own 2 文件；base=`bc54ee8`）。

## 5. 主线 / 发布 / 计数（13:10）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`dap.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`d81735e`（410）**success**（05:08:23）→ **dev-latest 一致于 `d81735e`**（`05:08:18Z`：SHA256SUMS 05:08:18、win 05:08:15、linux 05:04:47）；`7e0a9c9`（412）release **failure**——**基础设施 flake**：linux-full 的「LLVM 23.1.7 (host tools)」步骤 `curl: (56) Recv failure: Connection reset by peer`（下载被重置），windows-full skipped（needs linux-full）——**非代码问题**；`70895eb`/`4622b00` cancelled（被后续推送取代）；`b613728`（413）release queued → 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–413 累计 +17（`cli` +7、`checks` +10）→ **下一门预期 1606**；`checks` **381/1 ignored**（382 总）、`cli` 57、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（413=271/280；计数 1606；本轮 413 说明 + release 状态）；保持 ~44 KB。
- 下一步（414）：核 **R9 收口/门**（`dap.rs` 亦改）与 `b613728` release；继续发现型修复/待修；修完即删。
