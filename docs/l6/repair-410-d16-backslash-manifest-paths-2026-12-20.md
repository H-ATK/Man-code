# 待修专项第 410 轮：D16 接受 Windows 反斜杠 manifest 路径（`checks` 378→379）（2026-12-20）

> 修复 AI 新窗口（383–422）第 28 轮；项目 **268/280**；goal 轮次头 27/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/cli.rs`（+7/−1）、`crates/lanc/tests/checks.rs`（+1 端到端，+65）；提交 `d81735e`（基于 `e40ee0c`）。

## 1. 真 bug ㉚：manifest 路径用 Windows 反斜杠 → D16 误报「未列入 manifest 的额外文件」
旧实测（便携布局 `bin/lanc.exe` + `README.md` + `sub/data.txt`；manifest 列 `README.md` 与 `sub\data.txt`（JSON `sub\\data.txt`），sha/bytes 都对）：
- D16 读文件与 sha 都通过，却报 **`[FAIL] E-DOCTOR-MANIFEST`「未列入 manifest 的额外文件：sub/data.txt」**（exit 1）；
- 根因：`listed` 存的是 manifest 原样 `sub\data.txt`，而额外文件扫描把磁盘相对路径统一成 `/`（`sub/data.txt`）→ 同一文件两边 key 不同 → 既算「已列出」（sha 校验过）又算「多出」。
（另外把 `..\outside.txt` 放前面，`..` 检查仍会先拒 ✓。）

## 2. 修（`cli.rs` `check_portable`）

`let rel_key = rel.replace('\\', "/");` 后入 `listed`（重复条目判断也用 `rel_key`）；**读文件仍用原始 `rel`**（Windows 上 `root.join("sub\\data.txt")` 照常工作）；`..`/rooted/`has_root` 等非法检查仍在前面（`..\x` 先被拒）。既有正常清单（`/` 路径）、396 额外文件、398 rooted、404 安装器文件排除均不变。

## 3. 新增端到端（`checks` 378→**379** passed；总 380 含 1 ignored）

`doctor_d16_accepts_backslash_manifest_paths`（`#[cfg(windows)]`）：
1. `README.md` + `sub\data.txt`（sha/bytes 都对）→ D16 **`[ok]`「校验 2 个文件」**、不报额外文件（旧代码 FAIL）；
2. 反斜杠重复条目（`sub\data.txt` 两次）→ 仍「manifest 条目重复」exit 1；
3. `..\outside.txt` → 仍「条目非法」exit 1（`..` 检查优先）。

## 4. 验证（快照 `C:\tmp\man-origin-410` = `e40ee0c` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧误报「未列入 manifest 的额外文件」（1.67s；touch mtime 重编）→ 新代码 PASS。
- `checks doctor` **8/8**（396 塞文件/重复、398 rooted、404 安装器文件、376 bytes、2031 篡改、360/361 兼容）；全量 `cli` 56/56（8.08s）；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `d81735e`（`cli.rs` +7/−1、`tests/checks.rs` +65；仅 own 2 文件；base=`e40ee0c`）。
- 探针插曲：`--image-base 0xabc` 失效并非报错缺陷（PS 显示截断）；实际 stderr 有完整 `ld.lld: error: 镜像的 .text 必须从基址开始…`，原因为基址未按 `.text` 对齐（ASSERT 生效）——不修。
- 另核实（均无缺陷）：`test` 选项缺值/空值/非法值均明确报错；`doctor`/`env`/`target`/`fmt`/`doc`/`audit` 参数校验完整；build/run 从子目录向上找 `mans.toml` 正常；`edit --script` 错误 exit 1 且不改文件；run 退出码低 8 位（-1→255、300→44）。

## 5. 主线 / 发布 / 计数（12:57）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`dap.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit）。
- **发布**：`e383965` success；`76a8706`（407）in_progress（linux-full success；windows-full 在 Build+package，04:53 起）；`4622b00` pending；dev-latest `04:52:54Z`（linux 已更新；SHA256SUMS/win 仍 04:46:29/24）→ 下轮核。
- **计数**：当前 **1589**（R8 最终）；396–410 累计 +14（`cli` +6、`checks` +8）→ **下一门预期 1603**；`checks` **379/1 ignored**（380 总）、`cli` 56、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（410=268/280；计数 1603；本轮 410 说明）；保持 ~44 KB。
- 下一步（411）：核 **R9 收口/门** 与 release（`76a8706`/`4622b00`/`d81735e`）；继续发现型修复/待修；修完即删。
