# 待修专项第 352 轮：`doctor --target` 缺值/后接选项静默忽略修复（`cli` 25→26）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 352 轮 = 项目 **210/240**（窗口 11/40）。
> 来源：待修 §3.2 CLI/文档——`doctor --target` 缺值时旧实现 `args.get(i).cloned()` → `None` 就静默当作「没给 `--target`」（exit 0、D8 `[skip]`）；`--target --json` 会把 `--json` 当 triple 用（文本输出 + D8 warn）。与 `build --target`（缺值 → exit 2「`--target` 需要一个 triple」）不一致，属选项校验缺口。
> 范围：`crates/lanc/src/cli.rs`（`doctor` 参数解析，+9/−1）、`crates/lanc/tests/cli.rs`（+1 端到端）；提交 `7e79c76`（基于 `34a1688`）。

## 1. 修复（`cli.rs::doctor`）

`--target`：`match args.get(i) { Some(t) if !t.starts_with('-') => target = Some(t.clone()), _ => { eprintln!("错误：`doctor --target` 需要一个 triple"); return 2; } }`
- 缺值（末尾）或后接 `-` 开头选项（如 `--json`）→ **stderr 报错 + exit 2，stdout 无输出**；
- 非 host triple（如 `i686-unknown-linux-gnu`）仍走 D8 `[warn] E-DOCTOR-TARGET` + exit 0（既有语义不变）；host triple 仍 D8 `[ok]`（351 已测）。

## 2. 新增端到端（`tests/cli.rs` +1；`cli` 25→**26**）

`lanc_doctor_target_requires_value`：
- `doctor --target`、`doctor --json --target`、`doctor --target --json` → 均 **exit 2** + stderr 含「`doctor --target` 需要一个 triple」+ stdout 空；
- `doctor --target i686-unknown-linux-gnu` → exit 0、`[warn] D8`、`E-DOCTOR-TARGET`、`1 warnings`、非 `[skip] D8`。

## 3. 验证（快照 `C:\tmp\man-origin-352` = `34a1688` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`doctor --target` 应 exit 2，旧 exit 0 且打印 16 项文本（1.42s）→ 新代码 **PASS（0.98s）**。
- 全量 `cargo test -p lanc --test cli` → **25→26（2.68s；修后重跑 1.73s）**；`bin` 63/63；fmt/clippy 0（修掉一处 `== false` clippy 告警）；无残留。
- 落盘 `7e79c76`（`cli.rs` +9/−1、`tests/cli.rs` +53；2 文件 +62/−1；仅 own 2 文件；base=`34a1688`）。

## 4. 主线 / CI / 发布（09:16 认证查询）

- **主线 R3 已落**：`b0cad23`+`3138f5b`（R3 门 1531 @`2b04894`；最终 1533）；**R4 未开始/无锁**；无新主线提交；未触碰主线 WIP/共享文件。
- **dev-latest 一致**（updated `01:08:42Z`：5/5+3/3 全 OK）= **348 `d46be08` release**（linux 01:04:05；windows 01:08:38；`SHA256SUMS` 01:08:42）。
- CI：350 `db617e3` release in_progress；`3138f5b` release pending；349 `a753ea0` release cancelled；345–352 CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:16 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351 `cli` 1 + 352 `cli` 1 → **下一门预期 1535**（=1533+2；主线 R4 另计）；`dap` **99**、`cli` **26**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、`lsp` 1。
- 边界：`doctor --target <未知 triple>` 仍按 `target_of` 宽松口径（64 位、非 host → D8 warn）；`doctor --json` 无 errors/warnings 计数字段（文本才有）；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；多线程/CFI/内联等长期边界；§18.8 外部开放项不变。
- 下一步（353）：核 CI/release 与 dev-latest；**取锁**：回填 352+353；继续待修；观察主线 R4 提交/新待修项。
