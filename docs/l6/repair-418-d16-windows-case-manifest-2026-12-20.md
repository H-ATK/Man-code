# 待修专项第 418 轮：D16 接受 Windows 大小写不同的 manifest 路径（`checks` 381→382）（2026-12-20）

> 修复 AI 新窗口（383–422）第 36 轮；项目 **276/280**；goal 轮次头 35/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/cli.rs`（+13/−1）、`crates/lanc/tests/checks.rs`（+1 端到端，+72）；提交 `01e23d3`（基于 `fb0e2e3`，R10 WIP 未触碰）。

## 1. 真 bug ㊲：Windows 上 manifest 大小写变体 → D16 误报「未列入 manifest 的额外文件」
Windows 文件系统大小写不敏感：便携布局 `bin/lanc.exe` + `README.md` + `sub/data.txt`；手写 manifest 写成 `README.MD` / `Sub\Data.TXT`（sha/bytes 都对）：
- 旧 D16：`root.join(rel)` 照常读到、sha 通过；但 `listed` 存原样大小写（`README.MD`/`Sub/Data.TXT`），额外文件扫描用磁盘实际大小写（`README.md`/`sub/data.txt`）→ 同一文件两边 key 不同 → **既算「已列出」又报「未列入 manifest 的额外文件」**（exit 1）；与 410（反斜杠）同类。
- 副带：`README.md` + `README.MD` 两条（Windows 同一文件）旧代码各自校验通过 → 静默重复；现应报「manifest 条目重复」。

## 2. 修（`cli.rs` `check_portable` + `collect_unlisted_files`）

- `rel_key`（410 已统一 `\`→`/`）在 **`#[cfg(windows)]`** 下再 `to_ascii_lowercase()` 后入 `listed`；
- `collect_unlisted_files` 比较 `listed.contains(&listed_key)`：Windows 用 `rel.to_ascii_lowercase()`，其它平台原样；
- Linux 保持大小写敏感（`README.MD` 在 Linux 上是另一个文件：读不到 → 文件不见了，符合预期）；
- 排除项（`manifest.json`/`exe_rel`/安装器文件/根 `unins*`）仍按磁盘实际大小写比较，不变。

## 3. 新增端到端（`checks` 381→**382** passed；总 383 含 1 ignored）

`doctor_d16_accepts_case_variant_manifest_paths`（`#[cfg(windows)]`）：
1. `README.MD` + `Sub\Data.TXT`（大小写+反斜杠）→ D16 **`[ok]`「校验 2 个文件」**、不报额外（旧代码 FAIL）；
2. `README.md` + `README.MD` 重复 → 「manifest 条目重复」exit 1；
3. 手造 `evil.dll` 未列出 → 仍「evil.dll（未列入 manifest 的额外文件）」exit 1（回归 396）。

## 4. 验证（快照 `C:\tmp\man-origin-418` = `fb0e2e3` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧误报额外文件（1.57s；touch mtime 重编）→ 新代码 PASS。
- `checks doctor` **8→9**；全量 `cli` 60/60（7.32s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `01e23d3`（`cli.rs` +13/−1、`tests/checks.rs` +72；仅 own 2 文件；base=`fb0e2e3`）。

## 5. 主线 / 发布 / 计数（13:32）

- **主线**：**R9 已落+收口**（`eaf0087`+`a46faaa`；官方门 1603/0/6/131 行/758.6s；最终 1608；P-66；诊断码 102）；**R10 WIP 进行中**（`l-borrow/*`、`l-codegen-llvm/emit.rs`、`l-hir/*`、`l-mir/*`、新 `crates/lanc/tests/replace_swap.rs`、`KNOWN_PITFALLS.md`/`docs/l9.5/gap-03-replace-drop`/`mainline-40-rounds`/三环/设计文档 03/10/17 等；**未触碰**；无锁）。
- **发布**：`01e23d3` queued（05:32:59）；`4f5bf75`（417）in_progress；**dev-latest 已追上 `4f5bf75`**（`05:31:46Z`：SHA256SUMS 05:31:46、win 05:31:42、linux 05:27:08）；`2c0a880`/`eaf0087` cancelled → 下轮核 `01e23d3` 终态。
- **计数**：当前 **1608**（R9 收口口径）；416 +2、417 +1、418 +1 → **下一门预期 1612**；`checks` **382/1 ignored**（383 总）、`cli` **60**、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、bin 63、l-frontend 67；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（418=276/280；计数 1612）；保持 ~39 KB。
- 下一步（419）：核 **R10 进展/收口** 与 `01e23d3` release；继续发现型修复/待修；修完即删。
