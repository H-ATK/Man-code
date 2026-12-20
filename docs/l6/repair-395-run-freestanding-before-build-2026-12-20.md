# 待修专项第 395 轮：`lanc run --freestanding` 在构建前拒绝（旧先构建出镜像再报错）（`cli` 48→49）（2026-12-20）

> 修复 AI 新窗口（383–422）第 13 轮；项目 **253/280**；goal 轮次头 12/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/build.rs`（+22/−9）、`crates/lanc/tests/cli.rs`（+1 端到端，+90）；提交 `125ec66`（基于 `89d5505`；R8 `bd72ae6` 已在其上，最终随 R8 收口一并入 origin）。

## 1. 真 bug ⑰：`run --freestanding` 先构建再报错（非法组合有构建副作用）
旧实测（项目 `fsproj`，`run --freestanding`）：
```
启动镜像：…\proj\target\fsproj.exe          # ← 先构建：写产物 + stdout 打印
  内核基址：0x200000 … blob 6 字节
错误：`--freestanding` 的产物是裸机镜像（`fsproj`），宿主机跑不了     # exit 2
```
即：非法组合仍 spawn 编译器、写出 `target/<name>.exe`、打印「启动镜像」；`run --target aarch64` 则在构建前就拒绝（口径不一致）。根因：`build.rs::run()` 的 freestanding 检查放在编译驱动运行**之后**。

## 2. 修（`build.rs::run()`）

- 在交叉目标检查之后、`locate`/构建之前加：`if opts.freestanding { eprintln!("错误：`lanc run --freestanding` 不能在本机跑裸机产物（`--freestanding` 产物要在 QEMU/目标机里跑）；要构建镜像请用 `lanc build --freestanding`，再按 QEMU/目标机方式运行；要本机运行请去掉 `--freestanding`"); return 2; }`；
- 删除构建后的旧 freestanding 分支（不再可达）；`run` 里 `name` 改 `_name`（避免未使用告警）；
- 保持：`run --target <交叉>` 原交叉拒绝文案；`build --freestanding` 正常出镜像；普通 `run` 透传退出码。

## 3. 新增端到端（`cli` 48→**49**）

`lanc_run_freestanding_rejected_before_build`：
1. `run --freestanding` → **exit 2** +「`lanc run --freestanding` 不能在本机跑裸机产物」+「QEMU/目标机」+「lanc build --freestanding」+ **无 stdout** + **不建 `target/`**（旧代码会先打印启动镜像并写出 `target/fsproj.exe`）；
2. `run --target aarch64-unknown-none --freestanding` → 交叉拒绝文案 + 不建 `target/`；
3. `build --freestanding` → exit 0 + 启动镜像 + `target/fsproj.exe`（不受影响）；
4. 普通 `run` → 透传退出码 3。

## 4. 验证（快照 `C:\tmp\man-origin-395` = `89d5505` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧先构建并输出「启动镜像：…」再报旧文案（1.03s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **48→49（5.04s）**；`checks boot` 2/2；`bin` 63/63；fmt/clippy 0（首版漏改 `_name` → clippy `unused variable: name` 101，已修）；`musl` 跨目标 check 0；清测试目录。
- 落盘 `125ec66`（`build.rs` +22/−9、`tests/cli.rs` +90；仅 own 2 文件）。
- **过程教训**：`let (root, name, src, out) = match locate(…)` 在 `build.rs` 出现两次（`build()` 与 `run()`），首次 patch 误插进 `build()` → `build --freestanding` 被误拒、`run` 仍旧行为（测试立刻抓到）；改用 `run()` 函数定位插入后通过。

## 5. 主线 R8 已落/收口（`bd72ae6` + `c491cc5` + `7b6a86e`；11:53 见闻）

- **R8 = `bd72ae6`**（9 文件 +941/−11）：GAP-03 第六刀/GL-04a+GL-10——初始化分析第二刀：if 落空分支交集 + 循环后恢复 before + 循环内首次初始化 owned `E-UNSUPPORTED` + 未初始化读取/方法接收者/字段/下标/match/for-each/drop 拒绝 `E-UNINIT-USE`；**诊断码仍 102**；新 `crates/lanc/tests/init_flow.rs` **2 测试**。
- **收口 `c491cc5`**：HANDOFF/manifest/21 §298/交接/台账/三环/`gap-03-init-flow` 证据/P-65；**precheck 197.4s**；**官方门（11:39:56–11:49:18，开跑 HEAD `d98ecce`）：exit 0 / 1585 passed / 0 failed / 6 ignored / 130 行 / 561.6s / QUALITY GATE PASSED / 门后孤儿 0**；**P-51 392–394**；**最终 1588**。
- **追加 `7b6a86e`**：P-51 追加 **395**（`125ec66`）；最终 HEAD `c491cc5` 先 `cargo build -p lanc` 再复跑：`--bin lanc` 63/63 + `--test cli` **49/49** + `--test test_cmd` 25/25；**最终 1589** = 门 1585 + 392 `cli` 1 + 393 `cli` 1 + 394 `cli` 1 + 395 `cli` 1；P-65（门跑期间/后改测试需 touch 并重跑 P-51）。
- **当前计数（收口后）**：**1589**；`dap` 103、`cli` **49**、`lsp` 8、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、`init_flow` **2**、bin 63；**诊断码 102**（`E-*` 99 + `W-*` 3）；**Gate-L 未过、无发布**；D90 约 60–65%。
- **dev-latest 中间态**（`03:50:04Z`：`SHA256SUMS` 03:50:03、win 03:50:00 已更新；linux 仍 `03:45:29`）；`0362c45` release in_progress、`125ec66` pending；CI 多个 in_progress（`7b6a86e`/`c491cc5`/`125ec66`/`89d5505`/`0362c45`/`508330e`）→ 下轮核终态。
- 待修清单：原地更新状态块（395=253/280；计数 1589；R8 已落/收口；本轮 395 说明）；保持 ~42 KB。
- 下一步（396）：核 dev-latest/CI 终态与 **R9 动向**；继续发现型修复/待修（避开主线 WIP）；修完即删。
