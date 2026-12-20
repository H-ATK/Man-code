# 待修专项第 419 轮：`lanc build --freestanding`（无 `--target`）产物应为 `.elf` 而非 `.exe`（`cli` 60→61、`bin` 63→64）（2026-12-20）

> 修复 AI 新窗口（383–422）第 37 轮；项目 **277/280**；goal 轮次头 36/40。
> 来源：新窗口自查（发现型真 bug；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/build.rs`（+60/−19 含注释/单测）、`crates/lanc/src/cli.rs`（+1/−1 help）、`crates/lanc/tests/cli.rs`（+1 端到端 & 修正 395 旧断言，+96/−?）；提交 `eec0085`（基于 `0158b1f`，R10 WIP 未触碰）。

## 1. 真 bug ㊳：`build --freestanding` 无 `--target` 时把可启动 ELF 命名成 `.exe`
旧实测（项目 `p`，`lanc build --freestanding`）：
- 输出「启动镜像：…\target\**p.exe** … 已构建 `p` → …\target\p.exe」——实际是 9,024 B 的**可启动 ELF 镜像**（x86_64 裸机），不是 Windows exe；用户会当 exe 双击/上传错地方；
- 对照：`build --target x86_64-unknown-none` / `aarch64-unknown-none` → `target/p.elf`（`artifact_extension` 注释明确「交叉目标不能冒充 `.exe`」）；`--freestanding` 无 `--target` 时子编译驱动按 `x86_64-unknown-none` 编，但 `build`/`run` 把 `opts.target`（None）直接传给 `locate` → 按 host 命名 `.exe`。

## 2. 修（`build.rs` `effective_target` + `locate` 调用 + help）

- 新 `effective_target(target, freestanding)`：`None + freestanding ⇒ Some("x86_64-unknown-none")`；显式 `--target` 不覆盖；非 freestanding 仍是 host（`None`）；
- `build`/`run` 的 `locate(...)` 改用 `effective_target(opts.target.as_deref(), opts.freestanding)`；
- 结果：`build --freestanding` → `target/<name>.elf`（ELF 魔数 `7F 45 4C 46`；子进程「启动镜像」路径随之 `.elf`），与显式 `--target x86_64-unknown-none` 一致；`run --freestanding` 仍构建前拒绝（不产产物）；宿主默认仍平台后缀；`cli.rs` build `--help` 补后缀规则；`build.rs` 头注释同步。

## 3. 测试（`cli` 60→**61**；`bin` 63→**64**）

- build.rs 单测 `effective_target_treats_freestanding_as_none_target`：`(None,false)→None`、`(None,true)→x86_64-unknown-none`、显式 target 不覆盖、非 freestanding 保留显式 target；
- 端到端 `lanc_build_freestanding_artifact_is_elf`：
  1. `build --freestanding` → exit 0、输出含 `p.elf`、`target/p.elf` 存在且 ELF 魔数、**无 `target/p.exe`**（旧代码输出 `p.exe` → FAILED）；
  2. `build --freestanding --target x86_64-unknown-none` → `.elf`、无 `.exe`；
  3. `run --freestanding` → exit 2「不能在本机跑裸机产物」且不建 `target/`；
  4. 宿主默认 `build` → 仍 `.exe`（Windows）/无扩展名（其它平台）；
- **修正 395 旧测试** `lanc_run_freestanding_rejected_before_build`：其 ③ 曾断言 `target/fsproj.exe`（把旧 bug 当契约）→ 改为 `fsproj.elf` + 断言无 `.exe`（旧代码 FAILED，1.31s）。

## 4. 验证（快照 `C:\tmp\man-origin-419` = `0158b1f` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：新测试（旧输出 `target\p.exe`，1.18s）与 395 测试（缺 `fsproj.elf`，1.31s）均失败 → 新代码 PASS。
- 全量 `cli` **60→61（6.75s）**；`bin` **63→64**；`checks build` 7/7；fmt/clippy 0（修 `needless_lifetimes`）；`musl` 跨目标 check 0；清测试目录。
- 落盘 `eec0085`（`build.rs` +60/−19、`cli.rs` +1/−1、`tests/cli.rs` +96；仅 own 3 文件；base=`0158b1f`）。

## 5. 主线 / 发布 / 计数（13:38）

- **主线**：**R9 已落+收口**（`eaf0087`+`a46faaa`；门 1603/0/6/131 行/758.6s；最终 1608；P-66；诊断码 102）；**R10 WIP 进行中**（`l-borrow/*`、`l-codegen-llvm/emit.rs`、`l-hir/*`、`l-mir/*`、新 `tests/replace_swap.rs`、KNOWN_PITFALLS/docs/l9.5/三环/设计文档 03/10/17/18/21 等；**未触碰**；无锁）。
- **发布**：`01e23d3`（418）in_progress（05:32:59 起）；`4f5bf75`（417）in_progress → dev-latest 中间态（`05:38:47Z`：linux 已更新；`SHA256SUMS`/win 仍 `05:31:46/42`）；`2c0a880`/`eaf0087` cancelled；`eec0085` queued → 下轮核。
- **计数**：当前 **1608**（R9 收口口径）；416 +2、417 +1、418 +1、419 +2 → **下一门预期 1614**；`cli` **61**、`bin` **64**、`checks` 382/1 ignored（383 总）、`dap` 103、`lsp` 8、`fmt` 7、`test_cmd` 25、`partial_init` 2、`field_moves` 3、`const_static_repair` 5、`init_flow` 2、`replace_drop` 2、l-frontend 67；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（419=277/280；计数 1614）；保持 ~39 KB。
- 下一步（420）：核 **R10 进展/收口** 与 `01e23d3`/`eec0085` release；继续发现型修复/待修；修完即删。
