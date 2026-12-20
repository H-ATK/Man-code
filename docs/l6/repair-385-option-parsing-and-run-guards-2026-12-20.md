# 待修专项第 385 轮：单文件选项解析缺口（未知选项/缺值/错码）+ `--run` 只跑宿主非裸机产物（`cli` 38→40）（2026-12-20）

> 修复 AI 新窗口（383–422）第 3 轮；项目 **243/280**；goal 轮次头 2/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+61/−4）、`crates/lanc/src/cli.rs`（+1 help）、`crates/lanc/tests/cli.rs`（+2 端到端，+147）；提交 `ecadc15`（基于 `6c7b6a4`）。

## 1. 真 bug ③：未知选项被当成输入文件名
旧实测（`r7.man` 返回 7）：
- `--bogus r7.man` → 「错误：`lanc` 只接受一个输入文件（多给了 `r7.man`；已有 `--bogus`）」；
- `--bogus`（仅）→ 「错误：读不到 `--bogus`」；`-x r7.man`、`-O9 r7.man`、`-O r7.man` 同样被当文件名。
**修**：`-O*` 非法 → 「`{other}` 不是合法优化级别（只支持 `-O0`/`-O1`/`-O2`/`-O3`/`-Os`）」；其它 `-…` → 「不认识的参数 `{other}`（`lanc --help` 查看可用选项；选项要放在输入文件前面）」；exit 2。

## 2. 真 bug ④：`-o` / `--target` 缺值被静默忽略；`--loop-vec-width` 错码
旧实测：`lanc r7.man -o` → exit 0（照常编到临时目录，`-o` 被吞）；`lanc r7.man --target` → exit 0（照常宿主编译）；`lanc --target --check r7.man` → 把 `--check` 当成 target 值、`--check` 被吞；`lanc --loop-vec-width r7.man` → 报错但 exit **1**（其余选项错误 exit 2）。
**修**：`-o` 缺值/空 → 「`-o` 需要一个输出路径」exit 2；`--target` 缺值/空/以 `-` 开头 → 「`--target` 需要一个目标三元组（如 `x86_64-unknown-none` / `aarch64-unknown-none`）」exit 2；`--loop-vec-width` 错值/缺值 → exit 2。

## 3. 真 bug ⑤：`--run` 与交叉目标/裸机
旧实测：
- `--run --target aarch64-unknown-none r7.man` → **exit 7**：非 freestanding 路径 clang 不传 `-target`，实际按宿主编译并运行（`--target` 被静默忽略，`--run` 跑出宿主结果）；
- `--run --freestanding --target aarch64-unknown-none r7.man` → **exit 0**：freestanding 链接完成后直接 `return SUCCESS`，`--run` 静默未跑；
- `--run --freestanding`（x86_64，可启动镜像）→ 既有明确拒绝 ✓。
**修**（保留 x86 可启动镜像既有报错文案）：
- `--run` + `--freestanding`（含 `--kernel-only`/非 x86）→ 「`--run` 不能跑裸机产物（`--freestanding`/`--kernel-only` 产物要在 QEMU/目标机里跑）；要本机运行请去掉 `--freestanding`」exit 2；
- `--run` + `--target` ≠ 宿主 → 「`--run` 只能跑宿主目标 `{host}` 的产物；`--target {t}` 是交叉目标，不能在本机执行（交叉产物请用 QEMU/目标机）」exit 2；
- 无 `--target`、显式宿主 `--target` 仍正常透传退出码；`--check --target aarch64-unknown-none` 交叉只诊断仍允许；
- help 补：`--run 只跑宿主目标；--freestanding/--kernel-only 与 --target 交叉目标不能 --run（请在 QEMU/目标机跑）`。

## 4. 新增端到端（`cli` 38→**40**）
- `lanc_unknown_and_incomplete_options_are_rejected`：10 组（`--bogus r7.man`/`--bogus`/`-x`/`-O9`/`-O`/`r7.man --target`/`--target --check`/`r7.man -o`/`-o ""`/`--loop-vec-width r7.man`）→ 均 **exit 2** + 点名 + 无 stdout/无产物；正常对照：`-O2 -o ok.exe` exit 0 且写出、`--check --target aarch64-unknown-none` exit 0。
- `lanc_run_with_cross_target_or_freestanding_is_rejected`：交叉 target + run → exit 2（宿主/交叉说明）；freestanding aarch64 + run → exit 2（裸机说明）；x86 freestanding + run → 保留「不能和可启动镜像一起用」；无 target / 显式宿主 target → 透传 7。

## 5. 验证（快照 `C:\tmp\man-origin-385` = `6c7b6a4` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 2/2 FAILED**（须 touch mtime 触发重编；首次未 touch 时旧代码也过——已修正重测）：opts（`--bogus r7.man` 旧错文，1.23s）；runx（`--run --target aarch64` 旧 exit 7，1.56s）→ 新代码 **2/2 PASS**。
- 全量 `cli` **38→40（6.12s）**；`bin` 63/63；`checks help` 2/2；fmt/clippy 0；`musl` 跨目标 check 0；清理测试目录。
- 落盘 `ecadc15`（`main.rs` +61/−4、`cli.rs` +1、`tests/cli.rs` +147；仅 own 3 文件；base=`6c7b6a4`）。
- **坑**：旧代码对照前必须 `(Get-Item main.rs).LastWriteTime = Get-Date`（或 `touch`），否则 Copy-Item 保留旧 mtime → cargo 不重编，旧代码"通过"是假象（384 已 touch，385 首次漏做→已补）。

## 6. 主线 / 发布 / 计数（11:19）

- **主线 R6 已落/收口**（门 1559/最终 1566）；**R7 WIP 进行中**（预检/门在跑；`replace_drop.rs` 2 测试；`field_moves.rs`/`box_heap.rs`/`KNOWN_PITFALLS.md` 等改动；可能新增诊断码；未触碰；收口由主线）。Lead 复核 `5e615ae`：342–382 已修项 **612 passed / 1 ignored / 0 failed**；`df7637a` 复核 383 删除无开放项误删。
- **dev-latest 一致**（`03:12:26Z`）= `72bc00f`（381）release `50572994835` success（03:12:31）；`d665a32` success。
- **计数**：当前 **1566**；379 `checks`+1、380 `lsp`+1、381 `test_cmd`+1、384 `cli`+2、385 `cli`+2 → **下一门预期 1573**（R7 +2 未收口，预计 ~1575）；`cli` **40**、`lsp` 7、`dap` 102、`fmt` 7、`checks` 372/1 ignored、`test_cmd` 25；诊断码 101（R7 可能新增）；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（385=243/280；计数 1573；本轮 385 说明）；保持 ~42 KB（未追加历史）。
- 下一步（386）：核 R7 收口/门与 dev-latest；继续发现型修复/待修项；修完即删。
