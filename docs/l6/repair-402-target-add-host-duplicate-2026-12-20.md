# 待修专项第 402 轮：`target add <host>` 不再建重复副本 + 旧残留 host 副本可删（`checks` 374→375）（2026-12-20）

> 修复 AI 新窗口（383–422）第 20 轮；项目 **260/280**；goal 轮次头 19/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/targets.rs`（+27）、`crates/lanc/tests/checks.rs`（+1 端到端，+115）；提交 `aecd26f`（基于 `b35e2bb`）。

## 1. 真 bug ㉔：`target add <host>` 建重复副本 + 副本永远删不掉
旧实测（fresh `MAN_HOME`）：
- `lanc target add x86_64-pc-windows-msvc`（host 的 triple）→ **exit 0**「已登记 target `x86_64-pc-windows-msvc`（64 位）」，并新建 `targets/x86_64-pc-windows-msvc/`；
- `lanc target list` 从此出现**两行同 triple**：`builtin`（编译器自身）+ `installed`（刚装的副本）；
- `lanc target remove x86_64-pc-windows-msvc` → **exit 2**「`x86_64-pc-windows-msvc` 是 host，不能删——…（它是 builtin，**本来也不在 targets/ 里**）」——但副本就在 `targets/` 里，且没有任何命令能删它（`remove` 是唯一入口）。
根因：`add` 没有 `is_host` 检查；`remove` 的 host 检查没有考虑「旧 bug 留下的已装副本」。

## 2. 修（`targets.rs`）

- `add` 直接 `<triple>`：`is_host(&triple)` → 「`{triple}` 是宿主目标（builtin，`target list` 第一行），不用登记（什么都没做）」**exit 0**、不建目录（与「已装过 → 幂等」同风格）；
- `add --file`：manifest 的 `triple == host` → 「目标包里的 `{triple}` 是宿主目标（builtin），不用安装」**exit 2**、不建目录；
- `remove <host>`：若 `targets/<host>` 存在（旧 bug 残留）→ 删该副本并输出「已移除 host `{triple}` 的已装副本（builtin 仍在，`target list` 第一行）」exit 0；无副本才维持原「是 host，不能删」exit 2；
- 其它 triple 的 add/list/remove、路径穿越校验（371）不变。

## 3. 新增端到端（`checks` 374→**375** passed；总 376 含 1 ignored）

`target_add_host_is_noop_and_stale_copy_removable`（host 从 `target list` 第一数据行取，不写死平台）：
1. `target add <host>` → exit 0 +「宿主目标」「不用登记」+ **不建 `targets/<host>`** + list 里 host 只出现 1 次（旧代码输出「已登记 target `x86_64-pc-windows-msvc`（64 位）」并建目录）；
2. 手造旧残留 `targets/<host>/target.toml` → list 出现 2 次（记录旧状态）；`remove <host>` → exit 0 +「已移除」「builtin 仍在」+ 目录删除 + list 回 1 次；再 `remove` → exit 2「是 host，不能删」；
3. `--file` 且包 triple == host → exit 2 +「宿主目标」「不用安装」+ 不建目录；
4. 普通 `riscv32-unknown-elf` 仍可登记（回归）。

## 4. 验证（快照 `C:\tmp\man-origin-402` = `b35e2bb` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `add host` 输出「已登记 target `x86_64-pc-windows-msvc`（64 位）」并建目录（1.19s；touch mtime 重编）→ 新代码 PASS。
- `checks target` **14/14**；全量 `cli` 53/53（6.88s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清 `lanc-targets-*`。
- 落盘 `aecd26f`（`targets.rs` +27、`tests/checks.rs` +115；仅 own 2 文件；base=`b35e2bb`）。

## 5. 主线 / 发布 / 计数（12:15）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备/预检中**：`crates/l-mir/src/lower.rs`、`crates/lanc/tests/replace_drop.rs`、新 `crates/lanc/tests/partial_init.rs`、新 `docs/l9.5/gap-03-partial-init-2026-12-20.md`、`KNOWN_PITFALLS.md`/三环/设计文档 10/17/22（未提交；**未触碰**；无锁/无 R9 commit）。
- **dev-latest 仍中间态**（`04:09:19Z`：linux 已更新；`SHA256SUMS`/win 仍 `04:02:30/26`）；`e51843e` release in_progress（已 >10 分钟）、`9398316` pending（release 队列积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1、398 `checks` +1、399 `cli` +1、400 `cli` +1、401 `cli` +1、402 `checks` +1 → **下一门预期 1596**；`checks` **375/1 ignored**（376 总）、`cli` 53、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（402=260/280；计数 1596；本轮 402 说明）；保持 ~42 KB。
- 下一步（403）：核 **R9 收口/门**与 dev-latest/CI 终态；继续发现型修复/待修（避开 R9 WIP）；修完即删。
