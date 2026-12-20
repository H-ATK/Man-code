# 待修专项第 358 轮：CLI 校验收尾——`pkg` 错误优先级 + `target add --file` 重复选项（`cli` 28→29）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 358 轮 = 项目 **216/240**（窗口 17/40）。
> 来源：待修 §3.2 CLI/文档——① 357 轮把「多余目录」检查放在 `pkg` 子命令匹配之前 → `pkg bogus a b` 报「只接受一个目录（多给了 `b`）」而不是「不认识的 `lanc pkg bogus`」（**错误优先级错位**，357 自身引入）；② `target add --file a --file b` 旧「后者赢」静默覆盖（与 357 修的「多 positional」同类吞参数）。
> 范围：`crates/lanc/src/main.rs`（`run_pkg` 先判 cmd 再判多余参数，+8/−4）、`crates/lanc/src/targets.rs`（重复 `--file` 报错，+6）、`crates/lanc/tests/cli.rs`（+1 端到端）；提交 `4d604d8`（基于 `9bbb89e`）。

## 1. 修复

- `run_pkg`：先校验 `cmd` ∈ {`lock`, `verify`}（否则「错误：不认识的 `lanc pkg {cmd}`（只有 lock / verify）」exit 2），**再**校验多余目录（`args[2]`）；`match` 的 `other` 分支改为防御性 `_ => ExitCode::from(2)`。
- `targets::add`：`--file` 已给过再遇 `--file` → 「错误：`target add` 的 `--file` 只能给一次」exit 2（不读文件、不登记）。

## 2. 新增端到端（`cli` 28→**29**）

`lanc_pkg_error_order_and_duplicate_file_flag`（临时 cwd + 临时 `MAN_HOME`）：
- `pkg bogus a b` → exit 2 + 「不认识的 `lanc pkg bogus`」且**不含**「只接受一个目录」；`pkg bogus` 同；
- `pkg lock a b` → 仍「只接受一个目录（多给了 `b`）」（357 行为保留）；
- `target add --file first.tar --file second.tar` → exit 2 + 「`--file` 只能给一次」+ stdout 空；
- `target add --file x.tar triple` → 仍「只能给一个」（357 保留）；
- 正常 `target add demo-triple` / `target remove demo-triple` → exit 0（临时 `MAN_HOME` 内，随后清理）。

## 3. 验证（快照 `C:\tmp\man-origin-358` = `9bbb89e` + 3 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`pkg bogus a b` 旧报「只接受一个目录（多给了 `b`）」（0.96s）→ 新代码 **PASS（0.88s）**。
- 全量 `cargo test -p lanc --test cli` → **28→29（2.28s）**；`bin` 63/63；fmt/clippy 0；清 `lanc-orderargs-*` 2 个；无残留。
- 落盘 `4d604d8`（`main.rs` +8/−4、`targets.rs` +6、`tests/cli.rs` +87；3 文件 +101/−4；仅 own 3 文件；base=`9bbb89e`）。

## 4. 主线 / CI / 发布（09:44 认证查询）

- **主线 R4 已落**：`122c1c6`（GAP-03 第二刀：禁止从引用/解引用后移出/释放 owned 值；`E-MOVE-OUT-OF-REF`=101；诊断码 101；修 double-free/UAF）+ `c747555`（收口）；**R4 官方门 1540 passed / 0 failed / 6 ignored @`9f91f29`（494.5s）→ 最终 1542**；**R5 未开始/无锁**；无新提交。
- **dev-latest 发布中间态**（updated `01:40:51Z`：linux/`SHA256SUMS-linux` 已更新 01:40:51；windows/`SHA256SUMS` 仍 01:33:53 = 353 `5d5ded1` release）= 355 `a1f93bf` release 更新中 → 下轮核最终。
- CI：355 `a1f93bf` release in_progress；R4 `c747555` release pending；357 `cbbe128` release cancelled；356 `1153631` release cancelled；`9bbb89e`/`c747555`/`9f91f29`/`cbbe128`/`54edb4b`/`1153631` CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:44 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 → **下一门预期 1543**（=1542+1；主线 R5 另计）；`dap` **100**、`cli` **29**、`lsp` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：`--version extra`/`--help extra` 仍宽松（顶层请求标志）；`target add` 仍接受未知 triple 字符串（宽松登记）；`new` 仍允许数字开头/大写；`--file a --file b` 已修（358）；`pkg` 未知子命令+多余参数已修（358）；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（359）：核 dev-latest 终态（355 release?）与 CI/R4 release；**取锁**：回填 358+359（若 R5 开始则如实记录）；继续待修；观察主线 R5 提交/新待修项。
