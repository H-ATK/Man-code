# 待修专项第 371 轮：`target remove` 的 triple 路径穿越修复（删 targets 之外任意目录）+ 回归（`checks` 366→367）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 371 轮 = 项目 **229/240**（窗口 30/40）。
> 来源：待修 §3.2 打包/安全健壮（370 同类排查）——`lanc target add` 早已校验 `/`/`\`/`..`，但 **`target remove` 漏查**：`lanc target remove ../outside-victim` → `targets_dir().join(triple)` = `MAN_HOME/targets/../outside-victim` → `remove_dir_all` **直接删掉 `targets/` 之外的任意目录**（实测 exit 0「已移除」、victim 被删；`..` 甚至相当于删整个 `MAN_HOME`）。
> 范围：`crates/lanc/src/targets.rs`（+16/−2）、`crates/lanc/tests/checks.rs`（+1 端到端，+41）；提交 `a2164f8`（基于 `9722bd8`）。

## 1. 修复（`targets.rs`）

- 抽 `triple_has_path_chars(t)` = 空 / 含 `/` / `\` / `..` / `:`，**统一用于**：`target add <triple>`、`target add --file` 的 `target.toml` triple、**`target remove <triple>`**。
- `remove` 命中（在 `is_host` 与 `exists` 之前）→「错误：triple 里有路径分隔符，拒绝（防止删到 targets/ 之外）」**exit 2**，不删任何东西；正常已装 target 的 remove 不变。

## 2. 新增端到端（`checks` 366→**367**）

`target_remove_rejects_path_traversal`（`target_home("removetrav")`；home 内建 `targets/` 与 targets 之外的 `outside-victim/keep.txt`）：
- 五个恶意 triple：`../outside-victim`、`sub/victim`、`..`、`a\b`、`C:\tmp\lanc-victim` → 均 **exit 2** + stderr「路径分隔符」「拒绝」；**`outside-victim/keep.txt` 始终在**；
- 对照：`target add riscv32-unknown-elf` → exit 0 → `target remove` → exit 0 → `list` 不再列出（正常路径不回归）。

## 3. 验证（快照 `C:\tmp\man-origin-371` = `9722bd8` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`target remove ../outside-victim` 旧 **exit 0**（victim 被删，1.10s）；新代码 **PASS**（`target_` 定向 **6/6**，1.26s）。
- `bin` 63/63；fmt/clippy 0；`cargo check --target x86_64-unknown-linux-musl -p lanc` 0；清理测试 home。
- 落盘 `a2164f8`（`targets.rs` +16/−2、`checks.rs` +41；仅 own 2 文件；base=`9722bd8`）。

## 4. 主线 / CI / 发布（10:26 认证查询）

- **主线 R5 已落/收口**（`043d5fd`+`5347fba`；R5 门 1552 @`6dcdf6f`；最终 1554）；**R6 WIP 进行中（未提交、无锁）**：`crates/l-borrow/src/check.rs`、`crates/l-hir/src/check.rs`、`KNOWN_PITFALLS.md`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、`设计文档/10-借用、能力与域.md`（另见 R6 新增 `crates/lanc/tests/ref_container_borrow.rs`）；**未触碰**；无新主线提交。
- **dev-latest 一致**（`02:25:53Z`；**5/5=True、3/3=True**；windows 02:25:49、linux 02:22:02）= **`31108e3` release `50569240336` completed `success`**（02:25:58）——R5 代码 + 367 测试构建（此前 358→`6ad8b2c`(364 修复版)→`31108e3`）。
- 后续：`0107cd8`（370 修复）release `50570095595` **in_progress**（将再进入中间态）；`cc8142e`/`cc327db` release cancelled；362/363/364a failure（历史=359 回归）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 + 369 `cli` +1 + 370 `checks` +1 + 371 `checks` +1 → **下一门预期 1558**（=1554+4；368 无新测试；主线 R6 另计）；`dap` **102**、`cli` **34**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`checks` **367/1 ignored**、`enum_drop` **3**、`test_cmd` 24、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。
- 下一步（372）：核 `0107cd8`/`a2164f8` release / dev-latest 终态与 R6 动向；取锁回填 371+372；继续待修；观察主线 R6。
