# 待修专项第 397 轮：`--emit-ir` / `--emit-mir` 尊重 `-o`（旧静默忽略）（`cli` 49→50）（2026-12-20）

> 修复 AI 新窗口（383–422）第 15 轮；项目 **255/280**；goal 轮次头 14/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+41/−4）、`crates/lanc/src/cli.rs`（+1 help）、`crates/lanc/tests/cli.rs`（+1 端到端，+94）；提交 `bc6a228`（基于 `90798f0`）。

## 1. 真 bug ⑲：`-o` 对 `--emit-ir`/`--emit-mir` 被静默忽略
旧实测（`r7.man` 返回 7）：
| 命令 | 旧行为 |
|---|---|
| `lanc --emit-ir -o out.ll r7.man` | exit 0；**IR 仍打到 stdout**；`out.ll` 不创建（`-o` 被吞） |
| `lanc --emit-mir -o out.mir r7.man` | exit 0；MIR 打 stdout；`out.mir` 不创建 |
| `lanc --emit-ir -o sub/missing/out.ll r7.man` | **exit 0**（不报错、不写文件） |
对照：`--emit-asm -o asmo` 会写 `asmo.s` 并打印路径；usage 是 `[-o 输出]`，help 也把 `-o` 列在 emit 模式同一行 → 静默忽略属同族（384 `-o`+check、394 md+`--out`）。

## 2. 修（`main.rs` emit 分支 + help）

- `--emit-mir`：无 `-o` → `print!` 打 stdout（既有行为不变）；有 `-o` → 写该文件并 `println!("{o}")`；写失败 →「错误：写不了 `{o}`：{e}」exit 1（不把内容打 stdout）；
- `--emit-ir`：同上（`write(o, &ir)`）；
- `cli.rs` help 补一行：「`-o <输出>`：编译产物 / `--emit-ir` / `--emit-mir` / `--emit-asm` 的输出路径（IR/MIR 无 `-o` 打 stdout；`--check`/`--hover`/`--hints` 不能配 `-o`）」；
- 保持：`--emit-asm -o` 既有（写 `.s` + 打印路径）、无 `-o` 的 IR/MIR stdout（conformance/385/396 等回归路径不变）、384 的 `-o` 与 `--check`/`--hover`/`--hints` 冲突拒绝。

## 3. 新增端到端（`cli` 49→**50**）

`lanc_emit_ir_mir_honor_output_path`：
1. `--emit-ir -o out.ll` → exit 0 + stdout 只含路径 + `out.ll` 含 `target triple`/`define`（无 IR 打 stdout）；
2. `--emit-mir -o out.mir` → exit 0 + 只打印路径 + `out.mir` 含 `fn main()`/`const 7i64`；
3. 无 `-o`：`--emit-ir`/`--emit-mir` 仍打 stdout；不建目录；
4. `--emit-ir -o sub/missing/out.ll` → **exit 1** +「写不了」+ 点名 + 无 stdout IR；
5. `--emit-asm -o asmo` → `asmo.s` + 打印路径（既有不变）。

## 4. 验证（快照 `C:\tmp\man-origin-397` = `90798f0` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `--emit-ir -o out.ll` 把 IR 打 stdout（无路径打印，1.07s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **49→50（5.05s）**；`checks help` 2/2；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `bc6a228`（`main.rs` +41/−4、`cli.rs` +1、`tests/cli.rs` +94；仅 own 3 文件；base=`90798f0`）。

## 5. 主线 / 发布 / 计数（11:59）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 进行中**：`crates/l-mir/src/lower.rs` 有未提交改动（**未触碰**；无锁）。
- **dev-latest 仍中间态**（`03:57:12Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:50:03/00`）；`0362c45` release **in_progress**、`d8bc7e0` **pending**、`125ec66`/`c1758f6` cancelled → 下轮核终态（release 队列积压）。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1 → **下一门预期 1591**；`cli` **50**、`checks` 373/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（397=255/280；计数 1591；本轮 397 说明）；保持 ~42 KB。
- 下一步（398）：核 dev-latest 终态与 **R9 动向**；继续发现型修复/待修（避开 R9 WIP）；修完即删。
