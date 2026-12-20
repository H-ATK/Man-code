# 待修专项第 359 轮：别的文件的断点不得按主源行表验证/安装（`setBreakpoints` 校验主源；`dap` 100→101）（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 359 轮 = 项目 **217/240**（窗口 18/40）。
> 来源：待修 §3.2「`lanc dap` 当前剩余边界」——`setBreakpoints` 旧实现**完全不看 `source.path`**：只要行号在主源行表里就 `verified=true` 并装到主源对应行（在库源码/别的文件设断点会**停到主源同号行**）；且外来文件会进 `breakpoints` 映射，`configurationDone` 取 BTreeMap 首 key 当 frame source → 帧报错文件。
> 范围：`crates/lanc/src/dap.rs`（DWARF 主源解析 + `setBreakpoints` 校验，+123 左右）、`crates/lanc/src/cli.rs`（dap 帮助同步）、`crates/lanc/tests/dap.rs`（+1）、`crates/lanc/tests/cli.rs`（帮助 needle）；提交 `ba8314e`（基于 `2a8f697`）。

## 1. 修复（`dap.rs`）

- `launch` 时 `self.compiled_source = load_compiled_source(&exe)`：跑 `llvm-dwarfdump --debug-info`，由 `parse_compiled_source` 取第一个 compile unit 的 `DW_AT_name` + `DW_AT_comp_dir`（`unescape_dwarf` 还原 `\\`/`\"`；name 绝对则直接用，否则 `comp_dir.join(name)`）。解析失败/缺字段 → `None`（保持既有宽松行为）。
- `setBreakpoints`：`same_source(&path, compiled_source)`（优先 `canonicalize`；请求路径不存在时回退「规范化字符串忽略大小写」）。**外来文件**：逐项 `verified=false` + 说明「该文件不在本次调试的源码里（当前只支持主源文件行断点：<主源>）」（条件/命中/日志理由优先）；**不安装、不写 `breakpoints` 映射（并移除同名旧键）、不调 `dbg.set_breakpoints`（以免清掉主源已装断点）**；主源行为不变。
- `dap --help` 同步：「setBreakpoints 仅普通行断点、只支持本次调试的主源文件——其它文件 verified=false + 说明」。

## 2. 新增端到端（`dap` 100→**101**）

`dap_breakpoints_in_other_file_are_rejected`：
1. `other.man` 上设主源合法行号（`let b` 行）→ **`verified:false`**（旧为 true）+ 说明含「不在本次调试的源码里」且点名 `src.man`；
2. 主源 `src.man` 同号行 → `verified:true`；
3. `configurationDone` → 停主源该行；`stackTrace` 帧 `source` 为 **`src.man`**、不含 `other.man`（旧帧源会被 `other.man` 污染）；
4. `continue` → `exited exitCode=3`。

## 3. 验证（快照 `C:\tmp\man-origin-359` = `2a8f697` + 4 文件；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：`外来文件断点不应 verified=true`——旧响应 `{"verified":true,"line":7,"source":{"name":"other.man",...}}`（1.06s）；旧帮助缺「只支持本次调试的主源文件」→ FAILED。
- 新代码 **PASS（0.93s）**；全量 `dap` **100→101（21.20s）**；`cli` 29/29（1.46s）；`bin` 63/63；fmt/clippy 0；无残留。
- 探针插曲：初版测试误用 `dap.response(3)` 等 `configurationDone`（其请求 id 非 3）→ 20s 超时；改 `dap.response(dap.seq)` 后通过（测试设计修正，非产品问题）。
- 落盘 `ba8314e`（`dap.rs` +123 左右、`cli.rs` +1/−1、`tests/dap.rs` +125、`tests/cli.rs` +2；4 文件 +248/−4；仅 own 4 文件；base=`2a8f697`）。

## 4. 主线 / CI / 发布（09:49 认证查询）

- **主线 R4 已落**（`122c1c6`+`c747555`；R4 门 1540 @`9f91f29`；最终 1542；诊断码 101）；**R5 WIP 进行中（未提交、无锁）**：`crates/l-codegen-llvm/src/emit.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/l-types/src/lib.rs`、新 `crates/lanc/tests/closure_owned_capture.rs`（**未触碰**；与我的 4 文件无重叠）；无新主线提交。
- **dev-latest 一致**（updated `01:45:31Z`：windows 01:45:27、`SHA256SUMS` 01:45:31、linux 01:40:51）= **355 `a1f93bf` release success**（终核）。
- CI：R4 `c747555` release **cancelled**；357 `cbbe128` release cancelled；358 `4d604d8` release in_progress；359 `ba8314e` CI 触发；`2a8f697`/`23f0756`/`4d604d8`/`9bbb89e`/`c747555`/`9f91f29` CI in_progress（windows runner 慢）→ 下轮核。
- `docs/l7/acceptance-18.8.md` §0.4 追加「09:49 复核」；§1 结论/开放项不变。
- 口径：**Gate-L 未过、无发布**（dev-latest 仅滚动预发布）。

## 5. 计数 / 边界 / 下一步

- **计数**：**当前 1542**（R4 最终；R4 门 1540 @`9f91f29` + 356 `lsp` 1 + 357 `cli` 1）；358 `cli` +1 + 359 `dap` +1 → **下一门预期 1544**（=1542+2；主线 R5 另计）；`dap` **101**、`cli` **29**、`lsp` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- 边界：`setBreakpoints` 仍只支持主源文件行断点（多文件/库源码断点不做；DWARF 解析失败时回退宽松=既有行为）；`--version extra`/`--help extra` 仍宽松；`target add` 仍接受未知 triple 字符串；LSP 未做 definition/completion/documentSymbol/rename/formatting；`stepOut` 显式守护仍未加；§18.8 外部开放项不变。
- 下一步（360）：核 CI/release 与 dev-latest；**取锁**：回填 359+360（含 R5 状态）；继续待修；观察主线 R5 提交/新待修项。

## 6. 更正与回归（2026-12-20 第 364 轮）

- 本轮新增的 4 个辅助函数（`load_compiled_source`/`parse_compiled_source`/`unescape_dwarf`/`same_source`）**漏了 `#[cfg(windows)]`**；`dap.rs` 的 `PathBuf` 只在 `cfg(windows)` 导入 → **Linux 构建失败**（`error[E0425]/[E0433]: cannot find type PathBuf`，dap.rs:3561/3576/3602/3606）。359 当时只在 Windows 本机验证（`cargo test --test dap` 全绿），**release 的 `linux-full` `Build lanc (linux host)` 是最先暴露处**：359 之后 362/363/364a 的 release 均因此 **failure**（360/361 被并发取消）。
- 已由 **364 轮**（`6ad8b2c`）修复：4 个函数加 `#[cfg(windows)]`；用 `cargo check --target x86_64-unknown-linux-musl -p lanc` 复现（修前 4 错 → 修后 0）并复核 `6ad8b2c` release 的 Linux 段成功。**教训**：改到平台相关代码后必须跑 Linux 跨目标 check。
