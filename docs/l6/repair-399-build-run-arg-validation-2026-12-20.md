# 待修专项第 399 轮：`build`/`run` 解析层校验 `--target` 值与 `--overflow-checks`（旧透传子进程、exit 1）（`cli` 50→51）（2026-12-20）

> 修复 AI 新窗口（383–422）第 17 轮；项目 **257/280**；goal 轮次头 16/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/build.rs`（+26/−5）、`crates/lanc/tests/cli.rs`（+1 端到端，+118）；提交 `0cebc4f`（基于 `d8634cc`）。

## 1. 真 bug ㉑：项目模式 `--target` 非法值 / `--overflow-checks` 非法值透传子进程（exit 1）
旧实测（项目 `proj`）：
| 命令 | 旧行为 |
|---|---|
| `build --target -O2` / `--target --check` | 把 `-O2`/`--check` 当 triple 传子 `lanc` → 子报「`--target` 需要一个目标三元组」但 build **exit 1** |
| `run --target -O2` | 被当交叉目标 →「`lanc run --target -O2` 不能在本机执行」（误分类，exit 2） |
| `build --overflow-checks=bogus` / `--overflow-checks bogus` | 透传子 `lanc` → 子报「`--overflow-checks` 只接受 `on` 或 `off`」但 build **exit 1**；`run` 同 |
对照：`build -O9`（387 已修）→ 解析层 exit 2；`lanc --target -O2`（385 已修）→ exit 2。项目模式漏了同口径校验。

## 2. 修（`build.rs` `parse_build_args`，build/run 共用）

- `--target`：值必须非空且**不以 `-` 开头** → 否则 Err「`--target` 需要一个 triple（如 `x86_64-unknown-none` / `aarch64-unknown-none`）」→ build/run exit 2；
- `--overflow-checks`（空格与 `=` 两种写法）：值必须 `on|off|true|false|yes|no` → 否则 Err「`--overflow-checks` 只接受 `on` 或 `off`」→ exit 2；
- 均在 **spawn 子进程之前**拒绝（不建 `target/`、不编译）；合法值原样透传（`--overflow-checks=off` / 空格 `on`）。

## 3. 新增端到端（`cli` 50→**51**）

`lanc_build_and_run_validate_target_and_overflow_checks`：
1. `build`/`run` × `--target -O2` / `--target --check`（4 组）→ **exit 2** +「`--target` 需要一个 triple」+ 不误报「不能在本机执行」+ 不建 `target/`；
2. `build`/`run` × `--overflow-checks=bogus` / `--overflow-checks bogus`（4 组）→ **exit 2** +「`--overflow-checks` 只接受 `on` 或 `off`」+ 不建 `target/`；
3. 合法：`build --overflow-checks=off` → 0 + 产物；`build --overflow-checks on` → 0；`run --overflow-checks=off` → 0；`build --target aarch64-unknown-none --freestanding` → 0 + `bopt2.elf`；普通 `run` → 0。

## 4. 验证（快照 `C:\tmp\man-origin-399` = `d8634cc` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `build --target -O2` 子进程报错但 exit 1（0.88s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **50→51（5.54s）**；`checks boot` 2/2；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `0cebc4f`（`build.rs` +26/−5、`tests/cli.rs` +118；仅 own 2 文件；base=`d8634cc`）。

## 5. 主线 / 发布 / 计数（12:05）

- **主线**：R4–R8 已落/收口（R8 门 1585/最终 1589；诊断码 102）；**R9 WIP 进行中**：`crates/l-mir/src/lower.rs` 未提交；R9 预检/门在跑（`cargo`×2 + qemu；**未触碰**、无锁）。
- **dev-latest 仍中间态**（最近 `03:57:12Z`：linux 已更新；`SHA256SUMS`/win `03:50:03/00`）；`0362c45` release in_progress、`d8bc7e0` pending（release 队列积压）→ 下轮核终态。
- **计数**：当前 **1589**（R8 最终）；396 `checks` +1、397 `cli` +1、398 `checks` +1、399 `cli` +1 → **下一门预期 1593**；`cli` **51**、`checks` 374/1 ignored、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`replace_drop` 2、`init_flow` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（399=257/280；计数 1593；本轮 399 说明）；保持 ~42 KB。
- 下一步（400）：核 **R9 收口/门**与 dev-latest/CI 终态；继续发现型修复/待修（避开 R9 WIP）；修完即删。
