# 待修专项第 408 轮（验证轮）：release `e383965` **success**——404 的 D16 安装器文件回归修复在真实 CI 验收通过（Inno 转绿；`dev-latest` 一致）（2026-12-20）

> 修复 AI 新窗口（383–422）第 26 轮；项目 **266/280**；goal 轮次头 25/40。
> 本轮**无新代码**（验证轮）：核对 404 回归修复在 release/CI 的真实结果；不新增/删除待修项。
> 关联：`docs/l6/repair-404-d16-installer-files-regression-2026-12-20.md`（修复）；release `50581078850` = `e383965`。

## 1. 回归前（证据）

| release | commit | 结果 |
|---|---|---|
| `50579445673` | `9398316`（401） | **failure**：windows-full「FULL Inno installer acceptance」失败——`FAIL: clean PATH: doctor not clean: … [FAIL] D16 (E-DOCTOR-MANIFEST) 便携包内容与 manifest 不一致：install-manifest.json（未列入 manifest 的额外文件）、manifest-helper.log、manifest-helper.ps1、unins000.dat、unins000.exe`（396 的额外文件扫描未排除安装器文件）；linux-full success |
| `50580457023` | `f0f8713`（403） | **failure**（含 396 回归；同一 Inno 环节） |
| `50580779868` | `fc7d530`（404 修复） | cancelled（被后续推送取代） |

## 2. 修复后验证（本轮核对：`e383965` = 404 修复 + 405）

**release `50581078850`（`e383965`）：`success`**（linux-full **success** + windows-full **success**；`04:35:43–04:46:34`）。
windows-full job（156077245832）逐步结论：Build + package Windows full = success；Inno Setup = success；**FULL Inno installer acceptance = success**；Sanity: Windows full clean PATH = success；Upload = success。日志证据（`C:\tmp\winlog.txt` 抓取）：
- `PASS: clean PATH: new/check/build/run hello exit 0`；
- `PASS: clean PATH: --version shows bundled LLVM 23.1.7`；
- **`[ok]   D16 便携包完整（校验 448 个文件）`**；
- `PASS: uninstaller exit 0`、`PASS: HKCU uninstall entry removed`、**`ALL PASS`**；
- Sanity：`SANITY OK: Windows full clean PATH; doctor 0 errors/0 warnings; commit; hello build+run`。
→ 404 的 D16 安装器文件排除（`install-manifest.json`/`manifest-helper.ps1`/`.log`/包根 `unins*`）在真实 Inno 安装目录生效：`doctor` 0 errors/0 warnings、D16 `[ok]`（448 文件）；同时 398/396 的「真正塞文件」检测仍由单测覆盖（`bin/evil.dll`、重复条目、rooted 路径）。

## 3. dev-latest / CI 状态（12:48）

- **dev-latest 一致于 `e383965`**：`updated=04:46:29Z`、`SHA256SUMS=04:46:29`、win-full `04:46:24`、linux `04:41:58`（`e383965` 03:35 构建；`76a8706`（407）release **in_progress**，04:46:45 起；完成后将进一步前进）。
- release 链：`9398316` failure（396 回归）→ `f0f8713` failure → `fc7d530`/`aecd26f`/`993f38d`/`f15c2d4` cancelled（频繁推送被取代）→ **`e383965` success（Inno 转绿）** → `76a8706` in_progress。
- CI：`9398316`、`aecd26f`、`09adf88`、`b35e2bb` 等 ci 均 success；`c52a0f5`/`f0f8713`/`fc7d530`/`55782ab`/`e383965`/`f15c2d4`/`3519cb0`/`7ba0cad` 等近期 ci 在跑/已绿（无失败）。
- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 收口准备中**（`lower.rs`、`replace_drop.rs`、新 `partial_init.rs`、新 `gap-03-partial-init` 证据、`gap-03-replace-drop`、`KNOWN_PITFALLS.md`/三环/`Man交接清单.md`/设计文档 10/17/21/22 未提交；**未触碰**；无锁/无 R9 commit；预检/门进行中）。
- **计数**：当前 **1589**（R8 最终）；396–407 累计 +12（`cli` +6、`checks` +6）→ **下一门预期 1601**；`cli` 56、`checks` 377/1 ignored（378 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（408=266/280；计数 1601；本轮「验证轮」说明 + dev-latest 一致于 `e383965`）；保持 ~43 KB。
- 下一步（409）：核 `76a8706` release 与 **R9 收口/门**（新码/计数/新待修项）；继续发现型修复/待修；修完即删。
