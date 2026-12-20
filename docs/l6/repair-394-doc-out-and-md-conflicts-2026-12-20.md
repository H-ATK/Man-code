# 待修专项第 394 轮：`lanc doc` 的 `--out` 缺值/空/`-` 开头 + `--format md --out` 冲突（`cli` 47→48）（2026-12-20）

> 修复 AI 新窗口（383–422）第 12 轮；项目 **252/280**；goal 轮次头 11/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+19/−1）、`crates/lanc/src/cli.rs`（+1/−1）、`crates/lanc/tests/cli.rs`（+1 端到端，+84）；提交 `0362c45`（基于 `508330e`）。

## 1. 真 bug ⑯：`doc --out` 缺值被静默忽略；`--format md --out` 静默丢 `--out`
旧实测：
| 命令 | 旧行为 |
|---|---|
| `lanc doc d.man --out`（缺值） | **exit 0**，`--out` 被吞，照常写默认 `target/doc\d`（输出「文档已生成：target/doc\d」） |
| `lanc doc --out --format md d.man` | `--out` 把 `--format` 当目录、`md` 当输入 → 报「只接受一个输入文件（多给了 `d.man`；已有 `md`）」（误导） |
| `lanc doc --format md --out outmd d.man` | **exit 0**，只打 markdown 到 stdout，`outmd` 不创建（`--out` 静默忽略） |

背景：`--format md` 打到 stdout 是既有行为（`doc_generates_markdown_from_doc_comments` 抓 stdout），`--out` 只对 html 生效。

## 2. 修（`run_doc` + `cli.rs` doc help）

- `--out` 必须**非空且不以 `-` 开头**，否则「错误：`--out` 需要一个输出目录」exit 2；
- `format == "md" && out_dir.is_some()` → 「错误：`--format md` 输出到 stdout，不能和 `--out` 一起用（要写文件请用 `--format html`，或重定向 stdout）」exit 2（在读文件/收集之前）；
- `doc` help 补：「`--format md` 打到 stdout，不能和 `--out` 一起用」；
- 保持：`--format md`（stdout）、`--out`（html 文件）、默认 `target/doc/<包>`、`doc` 多输入拒绝（373）、`--format` 非法（只接受 html/md）。

## 3. 新增端到端（`cli` 47→**48**）

`lanc_doc_out_and_md_conflicts`：
1. `d.man --out` / `--out ""` / `--out --format md` → 均 **exit 2** +「`--out` 需要一个输出目录」+ 不误报多输入 + **不建 `target/doc`**；
2. `--format md --out outmd` → **exit 2** +「`--format md`」+「不能和 `--out` 一起用」+ 无 stdout + 不写 `outmd`；
3. 正常路径：`--format md` → stdout markdown（`# d` + 文档正文）；`--out outdir` → `outdir/d/index.html` + `search-index.json`；默认 → `target/doc/d/index.html`。

## 4. 验证（快照 `C:\tmp\man-origin-394` = `508330e` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `doc d.man --out` exit 0 输出「文档已生成：target/doc\d」（1.10s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **47→48（6.23s）**；`checks doc` 7/7；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `0362c45`（`main.rs` +19/−1、`cli.rs` +1/−1、`tests/cli.rs` +84；仅 own 3 文件；base=`508330e`）。

## 5. 主线 / 发布 / 计数（11:48）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 收口准备/预检中**：`crates/l-mir/src/lower.rs`、新 `crates/lanc/tests/init_flow.rs`、新 `docs/l9.5/gap-03-init-flow-2026-12-20.md`、`KNOWN_PITFALLS.md`/`mainline-40-rounds`/三环/设计文档 10/17/21/22（未提交/无锁；**未触碰**）。
- **dev-latest 中间态**（`03:45:29Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:39:40/36`）；`c1758f6` release **pending**、`268f833` cancelled、`0362c45` 将触发 → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1、390 `dap`+1、391 `cli`+1、392 `cli`+1、393 `cli`+1、394 `cli`+1 → **下一门预期 1586**；`cli` **48**、`dap` 103、`lsp` 8、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（394=252/280；计数 1586；本轮 394 说明）；保持 ~42 KB。
- 下一步（395）：核 dev-latest 终态与 **R8 收口/门**；继续发现型修复/待修（避开 R8 WIP）；修完即删。
