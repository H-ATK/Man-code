# 待修专项第 382 轮（收口）：新窗口 342–381 总结 + goal 40/40 / 项目 240/240 额度用尽（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 382 轮 = 项目 **240/240（额度用尽）**；goal 轮次头 **40/40**（运行时口径：381=39/40、382=40/40）。
> 范围：收尾文档（证据/索引/验收/待修）；不改源码/测试；不写主线共享文件；R7 WIP 未触碰。

## 1. 目标达成说明（诚实口径）

- **额度**：项目 240/240；本窗口 342–381 = 40 轮（381 时 239/240）；按运行时 goal 轮次头（381=39/40），**第 382 轮为 goal 40/40，补满 240/240**。与上一窗口（300–339，341 轮 199/200 收口）不同，本轮**额度用尽（240/240）**。
- **Gate-L 未过、无发布**；dev-latest 仅滚动预发布；**D90**（`e878a7d`，用户 10:34 已批）：1.0/Gate-L 全部功能必须实现、不后置/不省略；完成度约 60–65%（主线口径）。
- **R4/R5/R6 已落**；**R7 WIP**（预检/门在跑，见 §4）；R7 收口与后续 1.0 工作由主线继续。

## 2. 本窗口（342–382）交付汇总（41 轮 / 41 份证据）

### 2.1 真 bug 修复（旧代码实测 FAILED → 新 PASS；有回归抓取力）
- **364（P0）**：359 新增 4 个 DWARF 主源辅助函数漏 `#[cfg(windows)]` → **Linux 构建失败**（`release linux-full Build lanc` E0425/E0433 `PathBuf`）；362/363/364a release failure；`6ad8b2c` 4 函数加门控；`cargo check --target x86_64-unknown-linux-musl -p lanc` 修前 4 错→修后 0；`6ad8b2c` release Linux 段 success；**后续 dev-latest：358→6ad8b2c→31108e3→0107cd8**。
- **370**：`target add --file` tar 条目路径穿越（`../`、`..\`、`a/../../`、绝对/盘符）可写出 `MAN_HOME/targets/<triple>/` 之外 → 安装前 `target_entry_is_unsafe` 校验 exit 2、不建目录不落文件 + `.tar` 正路径。
- **371**：`target remove ../x` 删 `MAN_HOME/targets/../x`（targets 外任意目录）→ 抽 `triple_has_path_chars` 统一 add/remove/target.toml；exit 2 不删。
- **372**：UTF-8 BOM TOML（记事本/PowerShell 保存）→ `mans.toml` build 失败/`pkg lock` E-PKG-TOML、`mans.lock` verify 误报、`target.toml` add 失败 → 三入口剥行首 BOM；缺 bytes 兼容；真实不一致仍 `E-PKG-LOCK`。
- **373**：单文件命令多输入静默「后者赢」（`--check a b` 只查 b）→ compile/doc/fmt/edit/audit 多输入一律 exit 2；不产生诊断/不写文件。
- **376**：D16 只校 sha256 不校 manifest `bytes` → `bytes` 存在时须为非负整数且等于实际大小；缺 bytes 仅校 sha；bytes 与 sha 可同时报。
- **377**：空/过短 `.tar` 误报「缺 target.toml」→「解析 tar 失败：不是有效 tar」exit 1；补 `--file` 负路径闭环（不存在/非 tar/.tar.gz/缺 target.toml/triple 穿越/重复装/remove 后重装）。
- **351**：doctor 无 `--target` 时 D8 整项消失；**352**：`doctor --target` 缺值静默忽略；**353**：`new`/`env`/`lsp` 吞坏参数；**354**：无效 `variablesReference` 静默回寄存器；**355**：`inlayHint` 忽略 range；**356**：`didClose` 未清诊断；**357/358**：`target`/`pkg` 多余参数、`--file` 重复、错误优先级；**359**：别的文件断点按主源行表验证；**360**：D16 畸形条目/`../` 路径静默跳过；**361**：D16 空 `files` 报完整。

### 2.2 纯补覆盖 / 测试稳健（当前代码通过，诚实标注「不声称 FAILED」）
- 342–350（DAP exceptionInfo / 拒绝不支持断点 / stepIn 间接返回 / stackTrace 分页 / 畸形请求 / stepOut 返回断点 / 运行中 scopes+variables；env/version 契约；LSP 协议 e2e）；
- 362（hover null 路径与新鲜度）、363（doctor warning 契约）、**365（LSP 语法错误诊断映射+恢复；并修 `lsp_sweeps_dead_man_lsp_dirs_on_start` PID 复用 flake）**、366（doctor D12 包内自检正/负）、367（DAP frameId 0/负数/缺省默认语义）、**368（全量 dap 后 `man-dap-*` 目录泄漏 16→0）**、369（`new`→`build`→`run` 端到端）、374（inlayHint 字符级 range 边界）、375（顶层 `--help` 补齐单文件选项）、**378（证据索引 + 引用自检 0 断链）**、379（`pkg lock`/`verify` 路径依赖端到端）、380（LSP 未知方法/畸形帧健壮性）、381（`lanc test` 列表/过滤/无测试边界）。

### 2.3 计数轨迹
- **R4 最终 1542** → **R5 最终 1554**（R5 门 1552 @`6dcdf6f` + 365 lsp 1 + 366 cli 1）→ **R6 最终 1566**（R6 门 1559 + 372–377 7 个）→ 379 `checks` +1、380 `lsp` +1、381 `test_cmd` +1 → **下一门预期 1569**；R7 新增 `crates/lanc/tests/replace_drop.rs` **2 测试**（未收口）→ R7 收口后按主线口径对齐（预计 1571 左右）。
- 组件（381 末/382 收口时）：`dap` **102**、`cli` **36**、`lsp` **7**、`fmt` **7**、`checks` **372/1 ignored**、`test_cmd` **25**、`ref_container_borrow` **2**、`closure_owned_capture` **3**、bin 63、`enum_drop` **3**、audit_cap 2、`user_rw_checked` 2；**诊断码 101**（R7 可能新增）。
- 证据：`docs/l6/repair-342..382-*.md` **41 份**；索引 `docs/l6/repair-index-342-381.md`（本轮更新覆盖 342–382）；待修/验收引用自检 0 断链。

## 3. 主线状态（382 收口时）

- **R4**：`122c1c6`+`c747555`（门 1540 @`9f91f29`；E-MOVE-OUT-OF-REF=101）。
- **R5**：`043d5fd`+`5347fba`（门 1552 @`6dcdf6f`；最终 1554）。
- **R6**：`27ffe06`+`618f8ce`+`68b5866`（GAP-03 第四刀；门 1559/0/6/555.2s @`17ed65a`；最终 1566；坑 P-63：P-51 前先 `cargo build -p lanc`）。
- **R7 WIP（未提交、无锁；预检/门进行中）**：`crates/l-borrow/src/move_check.rs`、`crates/l-frontend/src/diag.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`docs/l2/diagnostics.md`、`设计文档/18-附录：诊断码、属性、关键字、CLI总表.md`、新 `crates/lanc/tests/replace_drop.rs`（2 测试）、新 `docs/l9.5/gap-03-replace-drop-2026-12-20.md`；本 AI **未触碰**。**R7 收口/门结果由主线继续**。
- **D90**：`e878a7d` 已批（全部功能必须实现、不后置/不省略；完成度约 60–65%）；Gate-L 未过、无发布（P0 GAP-03/07/25 仍 🟡）。

## 4. 发布 / CI（11:00 认证查询）

- **dev-latest 中间态**（`02:57:22Z`：linux/`SHA256SUMS-linux` 已更新；`SHA256SUMS`/win 仍 `02:49:47/44`；3/3、5/5 待收敛）= `d665a32`（378 docs）release `50572141831` **in_progress** 上传中；`72bc00f`（381）release `50572994835` **pending**；`4555144`（380）release cancelled；`4400075`（379）release cancelled；`843ca8d`（374）release success；`0107cd8`（370）release success；`b245b9a`/`17ed65a`/`b9a4158` cancelled；362/363/364a failure（历史=359 回归）。**终态收敛**由主线/下一窗口核。
- CI windows runner 严重积压（本轮多次 release 被新推送 supersede/排队）。

## 5. 剩余边界 / 交接（供后续窗口）

- **工具链/打包**：D16 校验 manifest sha256/bytes/路径、缺 bytes 仅校 sha；`target add/remove` triple 与 tar 条目路径校验；TOML 入口去 BOM；`pkg` 依赖解析/锁/校验/漂移已覆盖；**未做**：D16 签名（只证内容未变）、`manifest.json` 额外字段、`target add` 未知 triple 仍接受（既有限制）、`new` 允许数字开头/大写（既有限制）。
- **DAP**：多帧/evaluate/frameId 0/负默认/变量引用/temp-dir 自动清扫（368）；**长期边界**：多线程/CFI/内联/行表回跳、`pause` 竞态、`stepOut` 显式守护、带载荷枚举 payload 值、`Vec/&[T]` 聚合元素值、`FnMut/FnOnce` 等（主线 GAP/GL-11 范围）。
- **LSP**：hover/inlayHint(range 字符级)/didClose/语法错误诊断/未知方法 `-32601`/坏帧；**未做** definition/completion/documentSymbol/rename/formatting（GAP-21）。
- **`lanc test`**：list/filter/exact/jobs/timeout/retry/shuffle/fail-fast/断言内建；边界覆盖已补；仍无参数化/跨文件 fixture/宏（设计边界）。
- **测试稳健**：`man-dap-*` 5s 重试 + 陈旧清扫；`lsp_sweeps_dead_man_lsp_dirs_on_start` 高位空闲 PID；`lanc-cli-help*`/`lanc-targets-*`/`lanc-pkg-*` 清理；**P-51 前先 `cargo build -p lanc`（P-63）**。
- **文档**：`docs/l6/repair-index-342-381.md`（342–382 索引）；`acceptance-18.8` §0.4 逐轮复核至 382；待修 342–382。
- **口径**：Gate-L 未过、无发布（dev-latest 仅滚动预发布）；D90 完成度约 60–65%；R7 未收口。
