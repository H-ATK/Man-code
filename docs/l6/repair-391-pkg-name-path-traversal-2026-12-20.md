# 待修专项第 391 轮：手写 `mans.toml` 包名路径穿越（`name = "../evil"` 产物写到 `target/` 之外）（`cli` 44→45）（2026-12-20）

> 修复 AI 新窗口（383–422）第 9 轮；项目 **249/280**；goal 轮次头 8/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/pkg.rs`（+20/−1）、`crates/lanc/tests/cli.rs`（+1 端到端，+126）；提交 `3552f24`（基于 `b883fd8`）。

## 1. 真 bug ⑬：包名路径穿越（产物写出 `target/`）
旧实测（`proj/mans.toml` = `name = "../evil"`）：
```
$ lanc build
已构建 `../evil` → C:\tmp\probe391b\proj\target\../evil.exe      # exit 0
```
→ 实际写出 `proj\evil.exe`（项目根，**`target/` 之外**）。同类：`name = "a/b"`、`..`、`.`、`a\b`、绝对路径（`Path::join` 遇绝对路径**直接覆盖前缀**，可写到仓库外）、前导 `-`、空、含空格/点。
- `lanc new` 本有名字规则（字母/数字/`_`/`-`、不以 `-` 开头；实测 `new ../evil` 等已拒），但**手写/外来 `mans.toml` 绕过**；
- `build`/`run` 产物路径 `target/<name>`、`doc` 默认 `target/doc/<pkg>`、`pkg` 全走 `parse_manifest` → 单点校验可覆盖全部；
- 与 370（tar 条目穿越）、371（target remove 穿越）、372（BOM）同族路径安全。

## 2. 修（`pkg.rs` `parse_manifest` 解析入口）

包名必须：非空、**不以 `-` 开头**、仅 ASCII 字母/数字/`_`/`-`；否则 `E-PKG-TOML`：
「包名 `{name}` 非法：只能包含字母、数字、`_`、`-`（不能有路径分隔符、`..`、绝对路径或前导 `-`）」。
与 `lanc new` 规则一致（数字开头/大写仍允许，保持既有限制）；`build`/`run` → exit 2、`pkg lock/verify` → exit 1 `E-PKG-TOML`。

## 3. 新增端到端（`cli` 44→**45**）

`lanc_manifest_name_path_traversal_is_rejected`：
- 10 个恶意名（`../evil`/`..`/`.`/`a/b`/`a\b`/`-evil`/空/`evil name`/`evil.pkg`/绝对路径）：`build`、`run` → **exit 2** +「包名…非法」+ 点名（空名/转义名兼容）且**不建 `target/`**；`pkg lock` → **exit 1** + `E-PKG-TOML` + 包名非法且**不写 `mans.lock`**；
- 断言 `cwd/evil.exe`、`cwd/abs_evil.exe`、`proj/evil.exe` 均不存在（旧代码会写出）；
- 合法名 `demo`/`a_b-2`/`9x`/`X`：`pkg lock` exit 0 写锁；`demo` `build` exit 0 产出 `target/demo.exe`。

## 4. 验证（快照 `C:\tmp\man-origin-391` = `b883fd8` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `build` 输出「已构建 `../evil` → …\proj\target\../evil.exe」（1.68s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **44→45（6.76s）**；`checks pkg/doctor/new/bom` 1+4+3+3 全过；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录（旧代码 FAILED 遗留目录已清）。
- 落盘 `3552f24`（`pkg.rs` +20/−1、`tests/cli.rs` +126；仅 own 2 文件；base=`b883fd8`）。

## 5. 主线 / 发布 / 计数（11:39）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 进行中**：`crates/l-mir/src/lower.rs` + 新 `crates/lanc/tests/init_flow.rs` + 新 `docs/l9.5/gap-03-init-flow-2026-12-20.md`（未提交/无锁；**未触碰**）。
- **dev-latest 中间态**（`03:35:04Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:27:56/53`=`d9bcd27`）；`85bda92` release **pending**、`b79fa16` cancelled、`3552f24` 将触发 → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1、390 `dap`+1、391 `cli`+1 → **下一门预期 1583**；`cli` **45**、`dap` 103、`lsp` 8、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（391=249/280；计数 1583；本轮 391 说明）；保持 ~42 KB。
- 下一步（392）：核 dev-latest 终态与 **R8 收口/门**；继续发现型修复/待修（路径安全/打包/CLI/协议边界；避开 R8 WIP）；修完即删。
