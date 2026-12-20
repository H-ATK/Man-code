# 待修专项第 370 轮：`target add --file` 装包路径穿越修复 + `.tar` 安装正路径（`checks` 365→366）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 370 轮 = 项目 **228/240**（窗口 29/40）。
> 来源：待修 §3.2 打包/验收 + 安全健壮——`lanc target add --file <目录|.tar>` 的 `.tar` 形态（`read_tar` 外部输入）旧 `add_from_file` **直接 `dir.join(name)` 写每个条目**：tar 里 `../escape.txt`、`..\escape.txt`、`a/../../escape2.txt`、绝对路径/盘符 会**逃出 `MAN_HOME/targets/<triple>/`**（可覆盖任意可写文件）；且 `.tar` 安装正路径此前无测试（只测了目录形态与压缩包拒绝）。
> 范围：`crates/lanc/src/targets.rs`（条目路径校验，+24）、`crates/lanc/tests/checks.rs`（+1 端到端，+94）；提交 `0107cd8`（基于 `2b43e08`）。

## 1. 修复（`targets.rs::add_from_file`）

- 安装前逐条校验：`target_entry_is_unsafe(name)` = 空名 / 含 `\` / 含 `:` / `Path::is_absolute` / 任一分段为空、`.`、`..` → 任一命中：
  「错误：目标包条目 `<name>` 路径非法（不允许绝对路径、`..`、反斜杠/盘符），拒绝安装」**exit 2**；**不建 `targets/<triple>` 目录、不落任何文件**（校验在 `create_dir_all` 之前）。
- 目录形态由 `collect_dir` 从真实文件名拼出（不含分隔符/`..`），本就不受穿越影响；tar 形态是外部输入，必须校验。

## 2. 新增端到端（`checks` 365→**366**）

`target_add_file_tar_installs_and_rejects_traversal`（`checks.rs`；自造 tar 字节——`read_tar` 只读 name/size，不校验 checksum）：
1. **合法 `.tar`**：`./target.toml`（`triple = "demo-unknown-none"`）+ `./std/core.mans` → `target add --file good.tar` exit 0；文件落到 `targets/demo-unknown-none/target.toml` 与 `.../std/core.mans`；`target list` 可见（`read_tar` 去 `./` 前缀）。
2. **三个恶意条目**（各配合法 `target.toml`，独立 triple）：`../escape.txt`、`..\escape.txt`、`a/../../escape2.txt` → 均 **exit 2** + stderr「路径非法」+ 点名条目；**不建 `targets/evil*`**；**不写出 `targets/escape*.txt`**。

## 3. 验证（快照 `C:\tmp\man-origin-370` = `2b43e08` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`条目 ../escape.txt 应被拒绝（exit 2）`——旧 exit 0（未拒绝，直接写出）；新代码 **PASS（1.42s）**。
- `target_` 定向 **5/5**（含既有目录安装/压缩包拒绝/roundtrip）；`bin` 63/63；fmt/clippy 0（修 `is_multiple_of` clippy）；`cargo check --target x86_64-unknown-linux-musl -p lanc` 0；清理测试 home。
- 落盘 `0107cd8`（`targets.rs` +24、`checks.rs` +94；2 文件 +118；仅 own 2 文件；base=`2b43e08`）。

## 4. 主线 / CI / 发布（10:23 认证查询）

- **主线 R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`、**新 `crates/lanc/tests/ref_container_borrow.rs`**（**未触碰**；与我的 2 文件无重叠）；无新主线提交。
- **dev-latest 中间态**（`02:22:02Z`：linux/`SHA256SUMS-linux` 已换 `31108e3` 构建；windows/`SHA256SUMS` 仍 `02:14:49/45`=6ad8b2c；3/3=True；5/5=False）= `31108e3`（367 测试）release `50569240336` **in_progress** 更新中 → 下轮核终态。
- 其他 release：`0107cd8` release `50570095595` pending；`cc8142e`/`cc327db` release cancelled（新推送 supersede）；`6ad8b2c` success（02:14:55）；362/363/364a failure（历史=359 回归）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 → **下一门预期 1557**（=1554+3；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **34**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **366/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。
- 下一步（371）：核 `31108e3` release / dev-latest 终态与 R6 动向；取锁回填 370+371；继续待修；观察主线 R6。
