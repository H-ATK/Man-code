# 待修专项第 420 轮：`lanc test --filter`/`--exact` 也匹配多文件标签 `文件::测试名`（`test_cmd` 25→26）（2026-12-20）

> 修复 AI 新窗口（383–422）第 38 轮；项目 **278/280**；goal 轮次头 37/40。
> 来源：新窗口自查（发现型真问题；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/test_runner.rs`（+14/−4 含注释/help）、`crates/lanc/tests/test_cmd.rs`（+1 端到端，+72）；提交 `ea52847`（基于 `3ac535b`，R10 WIP 未触碰）。

## 1. 问题：多文件模式下 `--filter`/`--exact` 只比测试名，标签选不到
旧实测（`t/a.man` = `ok`+`other`；`t/b.man` = `ok`；`lanc test --list t` 输出标签 `a.man::ok`/`a.man::other`/`b.man::ok`）：
- `test --filter a.man::ok t` → **exit 1「没有匹配 `--filter a.man::ok` 的测试」**（`--list` 打印的标签就是 `a.man::ok`，却过滤不到）；
- `test --exact --filter ok t` → 跑 **2 个**（a/b 的 `ok`）——多文件中同名测试很常见，无法只选一个；
- `--filter a.man` 同样「没有匹配」。
根因：选测逻辑只比 `t.name`（`exact ? t.name == f : t.name.contains(f)`）；多文件标签 `文件::测试名` 只用于显示。help 写「只跑**名字**含子串的测试」，但多文件时用户看到/想用的是标签。

## 2. 修（`test_runner.rs` 选测 + help/注释）

- `exact`：`t.name == *f || label == *f`；
- 子串：`t.name.contains(f) || label.contains(f)`；
- 旧用法（只给测试名：`--filter ok` / `--exact --filter ok`）行为**不变**；给完整标签 `a.man::ok` 可精确选一个；
- `test --help` 两行与模块注释同步：「多文件时 `文件::测试名` 标签也可匹配」「测试名或标签完全相等」。

## 3. 新增端到端（`test_cmd` 25→**26**）

`lanc_test_filter_and_exact_match_file_labels`：
1. `--list --filter a.man::ok` → exit 0、只列 `a.man::ok`（旧代码 0 tests/exit 1 → FAILED）；
2. `--list --exact --filter a.man::ok` → 只列一个；
3. 旧用法不变：`--exact --filter ok` → 跑两个文件的 `ok`（2 passed）；`--filter other` → 只 `a.man::other`；
4. 单文件 `--filter ok` 不变（`label == name`）；`--exact --filter a.man`（非完整标签）→ exit 1「没有匹配」。

## 4. 验证（快照 `C:\tmp\man-origin-420` = `3ac535b` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `--list --filter a.man::ok` 列 0 个（1.04s；touch mtime 重编）→ 新代码 PASS。
- `test_cmd` **25→26（26.32s）**；全量 `cli` 61/61（7.63s）；`bin` 64/64；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `ea52847`（`test_runner.rs` +14/−4、`tests/test_cmd.rs` +72；仅 own 2 文件；base=`3ac535b`）。

## 5. 主线 / 发布 / 计数（13:42）

- **主线**：**R9 已落+收口**（`eaf0087`+`a46faaa`；门 1603/0/6/131 行/758.6s；最终 1608；P-66；诊断码 102）；**R10 WIP 进行中**（`l-borrow/*`、`l-codegen-llvm/emit.rs`、`l-hir/*`、`l-mir/*`、新 `tests/replace_swap.rs`、`KNOWN_PITFALLS.md`/`docs/l9.5`/三环/设计文档 03/10/17/18/21/22 等；**未触碰**；无锁）。
- **发布**：`ea52847`（420）queued（05:42:33）；`eec0085`/`01e23d3`/`2c0a880`/`eaf0087` cancelled（连续推送互相取代）；`4f5bf75` 仍 in_progress（05:31:58 起，13 分钟）；dev-latest 中间态（`05:38:47Z`：linux 已更新；`SHA256SUMS`/win 仍 `05:31:46/42`）——**发布链落后 HEAD 数轮**，本轮如实记录；R10 收口/后续推送后会再触发。下轮核。
- **计数**：当前 **1608**（R9 收口口径）；416 +2、417 +1、418 +1、419 +2、420 +1 → **下一门预期 1615**；`test_cmd` **26**、`cli` 61、`bin` 64、`checks` 382/1 ignored（383 总）、`dap` 103、`lsp` 8、`fmt` 7、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、l-frontend 67；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（420=278/280；计数 1615）；保持 ~39 KB。
- 下一步（421）：核 **R10 收口** 与 release 终态；继续发现型修复/待修；修完即删。
