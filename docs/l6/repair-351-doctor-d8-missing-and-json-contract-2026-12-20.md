# 待修专项第 351 轮：`doctor` 无 `--target` 时 D8 整项消失（漏 `checks.push`）修复 + `--json`/文本契约端到端（`cli` 24→25）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 351 轮 = 项目 **209/240**（窗口 10/40）。
> 来源：待修 §3.2 CLI/文档——`lanc doctor` 帮助/主帮助都写「自检（D1–D16）」，但**无 `--target` 时** `D8` 分支只调 `skip("D8", …)` **未 `checks.push`** → 文本与 `--json` 都只列 **15 项**（D1–D7、D9–D16），D8 整项消失；有 `--target` 时 D8 才出现（16 项）。属真实逻辑缺陷 + 机器可读契约缺失（此前 doctor 只有 `--json` 参数存在性/并发探针测试，无 JSON 字段/文本一致性断言）。
> 范围：`crates/lanc/src/cli.rs`（D8 else 分支补 `checks.push`，+3/−1）、`crates/lanc/tests/cli.rs`（+1 端到端）；提交 `e9cdc3a`（基于 `5571ea8`）。

## 1. 修复（`cli.rs::doctor` D8）

```rust
} else {
    // 第 351 轮：此前漏 checks.push → 无 --target 时 D8 整项消失（只列 15 项，帮助写 D1–D16）
    checks.push(skip("D8", "没给 `--target`，跳过目标检查".to_string()));
}
```
- 无 `--target`：`[skip] D8` 显式出现（16 项）；带 `--target <host>`：D8 ok（16 项）；带非 host target：D8 warn（16 项，既有语义不变）。

## 2. 新增端到端（`tests/cli.rs` +1；`cli` 24→**25**）

`lanc_doctor_json_contract_and_text_consistency`：
- `doctor --json` 输出是**纯 JSON**（`{`…`}`，无文本/ANSI 杂讯）；`schema:1`；`checks` 恰 **16 项** D1–D16 各一次；每项含 `id/status/code/message/advice`；`status ∈ {ok,warn,fail,skip}`，总数 16；
- 文本 `[ok]/[warn]/[fail]/[skip]` 行数与 JSON 各状态计数**逐项一致**、总 16；`--json` 与文本 exit code 一致；文本含 `errors, … warnings` 汇总；
- `--target <host>`（host 取自 `env --json`）：`doctor --json` exit 0、D8 变 `ok`、仍 16 项。

## 3. 验证（快照 `C:\tmp\man-origin-351` = `5571ea8` + 2 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`doctor --json 应恰含一次 "id":"D8"`（实际 0 次 / 仅 15 项；1.35s）→ 新代码 **PASS（1.53s）**。
- 全量 `cargo test -p lanc --test cli` → **24→25（2.55s）**；`bin` 63/63；fmt/clippy 0；无残留。
- 落盘 `e9cdc3a`（`cli.rs` +3/−1、`tests/cli.rs` +127；2 文件 +130/−1；仅 own 2 文件；base=`5571ea8`）。

## 4. 主线 / CI / 发布（09:13 认证查询）

- **主线 R3 已落**：`b0cad23`（GAP-25 第四刀：H2 差分扩 `-O0/-O1/-O2/-O3/-Os` 十路 + `h2_diff_opt_levels=5`）+ `3138f5b`（收口）；**R3 官方门 09:09:36 @`2b04894`：1531 passed / 0 failed / 6 ignored（531.7s）→ 最终 1533**（P-51 `cli 24/24 + lsp 1/1`；报告重生成 155.4s）；mainline 08:53:54 持锁 → 约 09:11 释放；**R4 未开始/无锁**（WIP 已随 R3 提交）。
- CI：350 `db617e3` release in_progress；`3138f5b` release pending；349 `a753ea0` release cancelled；`2b04894`/`db617e3`/`f49793a`/`a753ea0`/`5571ea8` CI in_progress（windows runner 慢）→ 下轮核。
- **dev-latest 一致**（updated `01:08:42Z`：5/5+3/3 全 OK）= **348 `d46be08` release**（linux 01:04:05；windows 01:08:38；`SHA256SUMS` 01:08:42；构建含 R1/R2 + 342–348）。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:13 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1533**（R3 最终；R3 门 1531 @`2b04894` + 349 `cli` 1 + 350 `lsp` 1）；351 再 +1 `cli` → **下一门预期 1534**（主线 R4 另计）；`dap` **99**、`cli` **25**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2、`lsp` 1。
- 边界：doctor 的 D8 在无 `--target` 时是 `[skip]`（帮助「D1–D16」现与输出一致）；`--json` 无 errors/warnings 计数字段（文本才有；本轮不做契约扩张）；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；多线程/CFI/内联等长期边界；§18.8 外部开放项不变。
- 下一步（352）：核 CI/release 与 dev-latest；**取锁**：更正待修 350（R3 已落/计数 1533）+ 回填 351+352；继续待修；观察主线 R4 提交/新待修项。

## 6. 更正（2026-12-20 第 360 轮）

- 本文 §2 写「`status ∈ {ok,warn,fail,skip}`」有误：doctor JSON 的真实状态词是 **`ok` / `warning` / `error` / `skip`**，文本标签是 **`[ok]` / `[warn]` / `[FAIL]` / `[skip]`**（`error` ↔ `[FAIL]`，`warning` ↔ `[warn]`）。351 时默认环境 0 warning/0 error，契约测试里的 `"status":"warn"`/`"status":"fail"` 与 `[warn] `/`[fail] ` 计数恒为 0 才没暴露；360 在便携包损坏场景复验 `[FAIL]`/`1 errors` 并已把契约测试改为真实词表。产品行为无变化（仅测试与文档更正）。
