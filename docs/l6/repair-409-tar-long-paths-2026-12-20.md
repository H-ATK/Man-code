# 待修专项第 409 轮：`.tar` 长路径支持（ustar prefix / GNU LongLink / PAX path）（`checks` 377→378）（2026-12-20）

> 修复 AI 新窗口（383–422）第 27 轮；项目 **267/280**；goal 轮次头 26/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/targets.rs`（+81/−9）、`crates/lanc/tests/checks.rs`（+1 端到端，+102）；提交 `4622b00`（基于 `5ed521c`）。

## 1. 真 bug ㉙：`.tar` 长路径（>100 字节）解析错
旧实测（`tar.exe -cf deep.tar -C . pkg`，含 130 字节路径 `pkg/std/aaa…/bbb…/ccc…/core.mans`）：
- `lanc target add --file deep.tar` → **exit 2**「目标包缺 `target.toml`」（实际根有 `pkg/target.toml`）；
- 根因：`read_tar` 只读 header 前 100 字节 name；`tar.exe`/bsdtar 把长路径拆成 **ustar `prefix` 字段（345..500）+ name** → 被截断/拼错；GNU tar 用 **`././@LongLink`（type 'L'）** 伪条目带全名、PAX 用 **type 'x' 扩展头 `path=`** → 旧把伪条目当普通文件装（实测旧装 **6 个文件**：`@LongLink`/`PaxHeaders` 垃圾 + 截断名）。

## 2. 修（`targets.rs` `read_tar`）

- 读 header 时同时取 `prefix`（345..500）；最终名字优先级：**GNU LongLink（'L' 的数据，NUL 截断）> PAX `path=`（'x' 头 `pax_path_from` 解析 `len key=value\n`）> ustar `prefix/name`**（prefix 非空且 name 非绝对）> 100 字节 name；
- `@LongLink`/`PaxHeaders` 等**伪条目不再落盘**；'K'（长链接名）跳过；'g'（全局 PAX 头）跳过；
- `./` 前缀在拿到最终名字后再 `trim_start_matches("./")`；空名/目录条目照旧忽略；空表仍「不是有效 tar」。

## 3. 新增端到端（`checks` 377→**378** passed；总 379 含 1 ignored）

`target_add_file_tar_supports_long_paths`（手工 ustar 头，三种长名形态）：
1. `target.toml` 根 + **ustar prefix**：`prefix="std/a40/b40"`、`name="c30/u.mans"`（合计 130 字节）；
2. **GNU LongLink**：`././@LongLink`(type 'L') 数据 = `std/…/g.mans`，下一项截断名 + 内容 `// g\n`；
3. **PAX**：`PaxHeaders.X/p`(type 'x') 数据 `path=std/…/p.mans`，下一项截断名 + 内容 `// p\n`；
断言：装 **4 个文件**（target.toml + 3 长路径；旧代码装 6 个）、三条长路径完整落盘、PAX/GNU 内容正确（`// p\n`、`// g\n`）。
**真实包复测**：`C:\tmp\probe409c\deep.tar`（tar.exe 130 字节路径）→ 修后「已安装 target `deep-triple`（2 个文件）」、`std/aaa…/bbb…/ccc…/core.mans` 完整落盘（12 字节）。

## 4. 验证（快照 `C:\tmp\man-origin-409` = `5ed521c` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧装 6 个文件、长路径缺失（0.95s；touch mtime 重编）→ 新代码 PASS。
- `checks target` **16/16**（含 407 单层顶层目录、371 穿越、370/377）；全量 `cli` 56/56（7.30s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `4622b00`（`targets.rs` +81/−9、`tests/checks.rs` +102；仅 own 2 文件；base=`5ed521c`）。
- 测试小坑：手工 tar 条目 size 写了 7 而数据 5 字节 → 读回含 2 个填充 0；按实际长度（5）修正后通过（也验证了读取端不做多余裁剪）。

## 5. 主线 / 发布 / 计数（12:51）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：release `e383965` **success**（404 修复验证，见 408）；`76a8706`（407）release in_progress（04:46:45 起）；dev-latest 一致于 `e383965`（`04:46:29Z`：SHA256SUMS 04:46:29、win 04:46:24、linux 04:41:58）→ 下轮核 `76a8706`/`4622b00`。
- **计数**：当前 **1589**（R8 最终）；396–409 累计 +13（`cli` +6、`checks` +7）→ **下一门预期 1602**；`checks` **378/1 ignored**（379 总）、`cli` 56、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（409=267/280；计数 1602；本轮 409 说明）；保持 ~43 KB。
- 下一步（410）：核 **R9 收口/门**（新码/计数/新待修项）与 release/CI；继续发现型修复/待修；修完即删。
