# 待修专项第 412 轮：`target add` 拒绝含空白/结尾点的 triple + 写失败回滚（`checks` 379→380）（2026-12-20）

> 修复 AI 新窗口（383–422）第 30 轮；项目 **270/280**；goal 轮次头 29/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/pkg.rs`（+8/−1）、`crates/lanc/src/targets.rs`（+25）、`crates/lanc/tests/checks.rs`（+1 端到端，+81）；提交 `7e0a9c9`（基于 `c1ef511`）。

## 1. 真 bug ㉜：Win32 裁结尾空格/点 → triple 名与目录对不上；写失败留损坏空目录
旧实测（fresh `MAN_HOME`）：
| 命令 | 旧行为 |
|---|---|
| `target add "con "` | 建出 `targets/con`（Win32 裁空格 → 保留设备名）→ 写 target.toml 失败「系统找不到指定的路径。 (os error 3)」，**留下损坏空目录**；之后 `target list` 警告「已装 target `con` 的 target.toml 缺失或损坏」 |
| `target add "demo "` | 同：`targets/demo` 空目录残留 + 写失败 OS 错误 |
| `target add "a b"` | **exit 0「已登记 target `a b`」**（带空格的 triple 被接受，建 `targets/a b`） |
| `target add "trail."` | 建 `targets/trail`（Win32 裁点），但 `target list` 显示 `trail.`（名字/目录对不上） |
| `target add "con."` | 405 已拒（保留名） |

## 2. 修

- `pkg.rs` `is_windows_reserved_device_name`：基准名先 `trim()` 再判 → `con `、`con .` 也算保留（`con.` 已有）；
- `targets.rs` 新 `triple_has_blank_or_trailing_dot(t)`（含空白/控制字符，或以 `.` 结尾）；`add` 与 `add --file` 均：exit 2「triple `{t}` 含空白/控制字符或以 `.` 结尾（Windows 会裁掉结尾空格/点，名字对不上），拒绝」，**不建目录**；
- `add` 写 `target.toml` 失败时 `remove_dir_all(&dir)` **回滚**（不再留空目录）；
- `target remove` 保持只查路径分隔符/保留名 → 旧 bug 残留的 `targets/con/` 仍可 `target remove con` 清理（测试覆盖）。

## 3. 新增端到端（`checks` 379→**380** passed；总 381 含 1 ignored）

`target_add_rejects_blank_triples_and_rolls_back`：
1. `a b` / `trail.` / `demo ` / `con ` / `tab\tx` / `line\nx` → exit 2 +「含空白/控制字符或以 `.` 结尾」+ 不落到「写 target.toml 失败」+ `targets/` 无残留 + list 无损坏告警；
2. `con ` → 空白或保留名（双保险）；
3. 正常 `x86_64-unknown-none` → exit 0 可登记；
4. 手造旧残留 `targets/con/`（无 target.toml）→ `target remove con` → exit 0、目录删（可清理旧 bug 残留）；
5. `--file` 包 triple `"demo "` → exit 2、不安装。

## 4. 验证（快照 `C:\tmp\man-origin-412` = `c1ef511` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `target add "a b"` exit 0（1.62s；touch mtime 重编）→ 新代码 PASS。
- `checks target` **17/17**；全量 `cli` 57/57（10.43s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `7e0a9c9`（`pkg.rs` +8/−1、`targets.rs` +25、`tests/checks.rs` +81；仅 own 3 文件；base=`c1ef511`）。

## 5. 主线 / 发布 / 计数（13:05）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`dap.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`e383965` success → `76a8706` success；`d81735e`（410）in_progress（linux 已上传：dev-latest `05:04:47Z` linux 更新；windows-full 在跑；SHA256SUMS/win 仍 `04:57:37/34`）；`70895eb` pending → 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–412 累计 +16（`cli` +7、`checks` +9）→ **下一门预期 1605**；`checks` **380/1 ignored**（381 总）、`cli` 57、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（412=270/280；计数 1605；本轮 412 说明）；保持 ~44 KB。
- 下一步（413）：核 **R9 收口/门** 与 release；继续发现型修复/待修；修完即删。
