# 待修专项第 430 轮：`lanc edit --script` 脚本文件带 UTF-8 BOM 时首行命令被污染（`bin` 67→68、`cli` 63→64）（2026-12-20）

> 修复 AI 新窗口（423–462）第 8 轮；项目 **288/320**；goal 轮次头 8/40。
> 来源：待命探针（429 BOM 修复后顺着查脚本文件 BOM；发现型真 bug；旧清单无此项——不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/edit.rs`（+11，含 1 单元测试 + 注释）、`crates/lanc/tests/cli.rs`（+37 端到端）；提交 `c998360`（基于 `f2042af`，R11 WIP 未触碰）。

## 1. 复现（旧代码，真 bug）

脚本文件 `s.txt` = `EF BB BF` + `i X\ngoto 2\ni Y\nsave\n`（Notepad 保存的 BOM 脚本）；`lanc edit --script s.txt e.man` → 旧结果：
`error[E-EDIT-SCRIPT]: 第 1 行：不认识的命令 `\u{feff}i`` → exit 1、e.man 不变（整个脚本不执行）。
根因：`run_script` 直接 `script.lines()` 按行取命令，没剥脚本开头 BOM → 首行命令变成 `\u{feff}i`（BOM 字符 + `i`）。
（`--keys` 文件带 BOM：`parse_keys` 对未知字节宽容、实测 End+`Z`+Ctrl-S 正常生效 → 无需改。）

## 2. 修（`edit.rs`：`run_script` 先剥开头 BOM）

- `let script = script.strip_prefix('\u{feff}').unwrap_or(script);` 再按行解释（只剥开头一个 BOM；行内 BOM 仍按内容处理）；
- 与 428/429（`edit` 的 CRLF/BOM 保留）一致：脚本文件 BOM 不再影响命令解析。

## 3. 测试（`bin` 67→**68**、`cli` 63→**64**）

- 单元 `script_with_utf8_bom_is_accepted`：`run_script("\u{feff}i X\ngoto 2\ni Y\n")` → `Xab\nYcd\n`（旧：Err「第 1 行：不认识的命令」）；
- 端到端 `lanc_edit_script_file_with_bom_is_accepted`：BOM 脚本 `i X/goto 2/i Y/save` → exit 0、stderr 无 `E-EDIT-SCRIPT`、`e.man` = `Xab\nYcd\n`；
- 旧代码实测：端到端 **FAILED**（`E-EDIT-SCRIPT: 第 1 行：不认识的命令 \u{feff}i`，1.18s）→ 新 PASS。

## 4. 验证（快照 `C:\tmp\man-origin-430` = `f2042af` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- 新代码：`bin` **68/68**；全量 `cli` **64/64（15.44s）**；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `c998360`（`edit.rs` +11、`tests/cli.rs` +37；仅 own 2 文件；base=`f2042af`）。

## 5. 待修清单同步

发现型修复不进清单；状态块随后并入 431 轮提交（430=288/320；计数 → 下一门 1630）。
