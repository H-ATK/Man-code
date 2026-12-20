# 待修专项第 401 轮：`mans.toml` 重复键/重复表不再静默「后者赢」（`cli` 52→53）（2026-12-20）

> 修复 AI 新窗口（383–422）第 19 轮；项目 **259/280**；goal 轮次头 18/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/pkg.rs`（+66/−3）、`crates/lanc/tests/cli.rs`（+1 端到端，+122）；提交 `9398316`（基于 `8b06ff2`）。

## 1. 真 bug ㉓：TOML 重复键/重复表静默覆盖
旧实测：
- `[package]` 里 `name = "a"` 再 `name = "b"` → `pkg lock` **exit 0**（后者赢，无任何提示）；`build` 也按后者名出产物；
- `[dependencies]` 里 `libx = { path = "../one" }` 再 `libx = { path = "../two" }` → `pkg lock` 解析到 `../two`（**静默用错依赖**；若两目录都在则完全无感）；
- 内联表 `{ path = "../one", path = "../two" }` 同；`[package]` 段重复同。
TOML 规范不允许重复键/重复表；`parse_manifest` 直接 `Option = Some` / `BTreeMap::insert` 覆盖 → 误写/粘贴重复被吞。

## 2. 修（`pkg.rs` `parse_manifest`）

- `[package]` 段：`name`/`version`/`edition` 已存在再出现 → `E-PKG-TOML`「第 N 行：`[package]` 里 `{key}` 重复出现（TOML 不允许重复键）」；
- `[dependencies]` 段：同一键再出现 →「依赖 `{key}` 重复出现（TOML 不允许重复键）」；
- 内联表：`path` 已存在 →「依赖 `{key}` 的内联表里 `path` 重复出现」；`version` 重复同理；
- 表头：`[package]` 再出现 →「`[package]` 段重复出现（TOML 不允许重复表）」；`[dependencies]` 同理；
- 效果：`pkg lock` → exit 1 + `E-PKG-TOML` 不写 lock；`build` → exit 2；正常清单/合法依赖不受影响。

## 3. 新增端到端（`cli` 52→**53**）

`lanc_manifest_duplicate_keys_are_rejected`：
1. `[package]` 重复 `name` → `pkg lock` exit 1 + `E-PKG-TOML` +「`name` 重复」+「不允许重复键」；`build` exit 2 报 `name` 重复；不写 `mans.lock`（旧代码 lock exit 0）；
2. 重复 `version` → 拒绝；
3. 重复依赖键 `libx`（`../one` 与 `../two` 都真实存在）→「依赖 `libx` 重复」（旧代码静默用 `../two`）；
4. 内联表 `path` 重复 → 拒绝；
5. `[package]` 段重复 →「`[package]` 段重复」；
6. 正常清单 `one = { path = "../one" }` → lock exit 0「1 个依赖」+ lock 含 `name = "one"` / `source = "path+../one"` + verify 0。

## 4. 验证（快照 `C:\tmp\man-origin-401` = `8b06ff2` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧重复 `name` 的 `pkg lock` exit 0（1.40s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **52→53（7.02s）**；`checks pkg` 1/1；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `9398316`（`pkg.rs` +66/−3、`tests/cli.rs` +122；仅 own 2 文件；base=`8b06ff2`）。
- 过程小坑：测试初版断言 `build` 错误含 `E-PKG-TOML`——build 文案只报「错误：第 N 行…」不带码（锁/verify 才带）；又正例依赖键须等于依赖包名（`libx` vs `one` → `E-PKG-NAME`）——两处测试期望按实际口径修正后通过。

## 5. 主线 / 发布 / 计数（12:11）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 进行中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`（未提交；**未触碰**；无锁/无 R9 commit）。
- **dev-latest 仍中间态**（`04:09:19Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）；`e51843e` release in_progress、`993f38d` pending（release 队列积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1、398 `checks` +1、399 `cli` +1、400 `cli` +1、401 `cli` +1 → **下一门预期 1595**；`cli` **53**、`checks` 374/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（401=259/280；计数 1595；本轮 401 说明）；保持 ~42 KB。
- 下一步（402）：核 **R9 收口/门**与 dev-latest/CI 终态；继续发现型修复/待修（避开 R9 WIP）；修完即删。
