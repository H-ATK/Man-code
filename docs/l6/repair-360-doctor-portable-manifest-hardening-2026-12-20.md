# 待修专项第 360 轮：便携包 D16 清单条目硬化 + doctor 状态词表更正（`cli` 29→30）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 360 轮 = 项目 **218/240**（窗口 19/40）。
> 来源：待修 §3.2 打包/验收 + doctor——① `check_portable`（D16）旧对**缺 `path`/`sha256` 的条目直接 `continue` 静默忽略**：把清单里某文件的 `sha256` 删掉，它就不被校验、D16 仍 `[ok]`（甚至「校验 0 个文件」也算「便携包完整」）；`../x` 路径还能读到包外文件并「校验通过」；② 351 轮契约测试把 doctor 状态词表写成 `ok/warn/fail/skip` + 文本 `[warn]/[fail]`，**真实是 JSON `ok/warning/error/skip`、文本 `[ok]/[warn]/[FAIL]/[skip]`**（默认环境 0 warning/0 error 才没暴露；`--target <非 host>` 或便携包损坏时才出现）。
> 范围：`crates/lanc/src/cli.rs`（`check_portable` 条目校验，+16 左右）、`crates/lanc/tests/cli.rs`（+1 新测试 + 更正 351 契约测试；+140/−12）、`docs/l6/repair-351-*.md`（更正说明）；提交 `30f629d`（基于 `76565ae`）。

## 1. 修复（`cli.rs::check_portable`）

- 缺 `path` 或 `sha256` 的条目 → 不再 `continue`，记 `bad.push("manifest 条目缺 path 或 sha256")`；
- 非法条目：`rel` 为空 / 含 `..` / 绝对路径，或 `sha256` 非 64 位十六进制 → `bad.push("{rel}（条目非法：路径越界/绝对，或 sha256 不是 64 位十六进制）")`；
- 哈希比对 `got != want.to_ascii_lowercase()`（大小写不敏感，仍要求 64 位 hex）；
- 任一 `bad` → D16 `error` `E-DOCTOR-MANIFEST`「便携包内容与 manifest 不一致：…」+ 现有 advice，exit 1。

## 2. 新增端到端（`cli` 29→**30**）

`lanc_doctor_portable_manifest_hardening`（临时便携布局：`pkg/bin/lanc.exe` + README + manifest；`MAN_HOME` 隔离）：
1. **正路径 + BOM 清单**（README `hello`，sha `2cf24dba…9824`）→ D16 `ok`「便携包完整（校验 1 个文件）」、文本 `[ok]   D16`、exit 0；
2. 清单条目**缺 sha256**（只留 `path`）→ D16 `error` `E-DOCTOR-MANIFEST` +「缺 path 或 sha256」，文本 `[FAIL] D16` + `1 errors`、exit 1（旧：静默跳过 → D16 ok、exit 0）；
3. **`../outside.txt` 越界**（包外文件内容哈希正确）→ D16 `error` +「条目非法」+ 指名 `outside.txt`、exit 1（旧：读包外文件并判通过）；
4. README 被改（哈希不符）→ D16 `error` + `sha256 不符`、exit 1（既有行为回归）。

**351 契约测试更正**：`lanc_doctor_json_contract_and_text_consistency` 状态计数改为真实词表——JSON `["ok","warning","error","skip"]` ↔ 文本 `["[ok]","[warn]","[FAIL]","[skip]"]`（逐项一致、总 16）；doc 注释同步更正。

## 3. 验证（快照 `C:\tmp\man-origin-360` = `76565ae` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`畸形清单条目应 exit 1`——旧 D16 返回 ok（exit 0，1.39s）→ 新代码 **PASS（1.51s）**；更正后的 351 契约测试在旧/新代码均通过（纯测试更正）。
- 全量 `cargo test -p lanc --test cli` → **29→30（4.56s）**；`bin` 63/63；fmt/clippy 0；清 `lanc-portable-hard-*` 4 个。
- 落盘 `30f629d`（`cli.rs` +16 左右、`tests/cli.rs` +140/−12；2 文件 +144/−12；仅 own 2 文件；base=`76565ae`）。

## 4. 主线 / CI / 发布（09:52 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`KNOWN_PITFALLS.md`、`l-borrow/src/check.rs`、`l-codegen-llvm/src/emit.rs`、`l-hir/src/check.rs`、`l-mir/src/lower.rs`、`l-types/src/lib.rs`、`docs/l9.5/mainline-40-rounds-2026-12-20.md`、`规划清单/Man三环Gate清单.md`、新 `crates/lanc/tests/closure_owned_capture.rs`（**未触碰**；与我的 2 文件无重叠）；无新主线提交。
- **dev-latest 发布中间态**（updated `01:52:34Z`：linux/`SHA256SUMS-linux` 已更新 01:52:34；windows/`SHA256SUMS` 仍 01:45:31/27 = **355 `a1f93bf` release success**）= **358 `4d604d8` release 更新中** → 下轮核最终。
- CI：359 `ba8314e` release cancelled；358 `4d604d8` release in_progress；360 `30f629d` release pending + CI queued；356/357 release cancelled；`76565ae`/`f2f0e8b`/`ba8314e`/`2a8f697`/`23f0756` CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:52 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 + 359 `dap` +1 + 360 `cli` +1 → **下一门预期 1545**（=1542+3；主线 R5 另计）；`dap` **101**、`cli` **30**、`lsp` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：D16 仍是「内容没变」校验（不是签名；签名是后续工作）；`files` 为空数组仍会 `ok`（校验 0 个文件；未收紧——本次只硬化畸形/越界条目）；`--version extra`/`--help extra` 仍宽松；`target add` 仍接受未知 triple 字符串；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（361）：核 CI/release 与 dev-latest（358 release?）；**取锁**：回填 360+361（含 R5 状态）；继续待修；观察主线 R5 提交/新待修项。
