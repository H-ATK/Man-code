# 待修专项第 417 轮：`lanc doc` 解析出错时仍出残缺文档但 **exit 1**（`cli` 59→60）（2026-12-20）

> 修复 AI 新窗口（383–422）第 35 轮；项目 **275/280**；goal 轮次头 34/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+22/−6 含注释）、`crates/lanc/src/cli.rs`（+2/−2 help）、`crates/lanc/tests/cli.rs`（+1 端到端，+88）；提交 `4f5bf75`（基于 `42e2d5f`，R10 WIP 未触碰）。

## 1. 真 bug ㊱：`lanc doc` 解析错仍 exit 0
旧实测（`bad.man` = `/// 点结构\nstruct Point { x: i64 }\n\n/// 坏函数\nfn broken() i64 {\n    let = 1\n}\n`）：
- `lanc doc --format md bad.man` → stderr `error[E-PARSE-TOKEN]`，stdout 打出**残缺 markdown**，**exit 0**；
- `lanc doc --out out bad.man` → stderr 报错、写出残缺 `out/bad/index.html`，**exit 0**（`文档已生成：…（1 个公开项）`）；
- 同族比较：`--check`/`audit`/`test`/`--hints`/`--hover` 解析错一律 exit 1；只有 `doc` 例外 → 脚本 `lanc doc && 发布` 会把残缺文档当成功。
- 代码注释（main.rs）：「诊断照报，但不阻止出文档（语法错时条目会少，这是可以接受的）」——**保留**这一旧行为（仍尽量出文档），但退出码必须能表达"有错"。

## 2. 修（`main.rs` `run_doc`）

`let had_error = report(&src, false, &diags);`（旧 `let _ = report(..)` 丢返回值）→ 诊断照报、md/html 照出；`--format md` 与 `--out` 两条路径末尾都 `return if had_error { ExitCode::FAILURE } else { ExitCode::SUCCESS }`；无错仍 0、用法/读文件错仍 2。`--help` 顶层与 `doc --help` 补「解析出错仍出残缺文档但 exit 1」；`run_doc` 头注释同步。

## 3. 新增端到端（`cli` 59→**60**）

`lanc_doc_parse_error_still_outputs_but_exits_1`：
1. 好文件：`doc --format md` exit 0、无诊断、含「点结构/struct Point」；`doc --out outgood` exit 0、写 `index.html`；
2. 坏文件 `--format md`：**exit 1**（旧 0）、stderr `error[E-PARSE-`、stdout 仍含「点结构/struct Point」（保留旧行为）；
3. 坏文件 `--out outbad`：**exit 1**（旧 0）、stderr 报错、仍写 `outbad/bad/index.html` 且含「点结构」；
4. `doc` 缺文件仍 exit 2；`doc --help` exit 0 且含「解析出错仍出残缺文档但 exit 1」。

## 4. 验证（快照 `C:\tmp\man-origin-417` = `42e2d5f` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧坏文件 `doc --format md` exit 0（1.16s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **59→60（6.34s）**；`checks doc` 11/11；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `4f5bf75`（`main.rs` +22/−6、`cli.rs` +2/−2、`tests/cli.rs` +88；仅 own 3 文件；base=`42e2d5f`）。

## 5. 主线 / 发布 / 计数（13:29）

- **主线**：**R9 已落+收口**（`eaf0087`+`a46faaa`；官方门 1603/0/6/131 行/758.6s；最终 1608；P-66；诊断码 102）；**R10 WIP 进行中**（`l-borrow/check.rs`、`move_check.rs`、`l-codegen-llvm/emit.rs`、`l-hir/*`、`l-mir/{dce,lower,mir,print,verify}.rs` 等，**未触碰**；无锁）。
- **发布**：`2c0a880`（416）pending（05:24:54 起）；`eaf0087` cancelled；`5437f95` 已不在前列（被取代/cancelled）；dev-latest 中间态（`05:27:08Z`：linux 已更新；`SHA256SUMS`/win 仍 `05:20:22/18` = `b613728`）→ 下轮核。
- **计数**：当前 **1608**（R9 收口口径）；416 +2、417 +1 → **下一门预期 1611**；`cli` **60**、`checks` 381/1 ignored（382 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、bin 63、l-frontend 67；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（417=275/280；计数 1611）；保持 ~39 KB。
- 下一步（418）：核 **R10 WIP** 与 `2c0a880`/`4f5bf75` release；继续发现型修复/待修；修完即删。
