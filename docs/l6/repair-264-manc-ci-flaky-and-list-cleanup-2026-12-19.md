# 待修专项第 264 轮：修复 CI 偶发（旧 `manc` 测试稳健化）+ 待修清单过期条目清理 + 分工记录（2026-12-19）

> **用户 2026-12-19 指示**：“你现在开始只负责修待修清单的内容。主线我交给别的ai去推了。”
> → 本窗口转为**待修清单专项**：只做 §3.2 技术债/已知缺口、KNOWN_PITFALLS、测试稳定性、CI/打包/验收缺口、清单过期条目清理；**主线（编译语言新特性、GL-11/1.0 主线）由另一 AI 推进**；提交前 `git fetch` 核对，不覆盖并行提交。
> 账本：第 264 轮 = 项目 122/130；目标第 22/30 轮；剩 8 轮（265–272）。

## 1. 本轮处理（全部属待修清单/技术债，不碰主线特性）

### 1.1 修复 CI 偶发（KNOWN_PITFALLS P-18）
- **现象**（第 263 轮）：规则提交 `5448aed`（仅 AGENTS.md）CI `50417323006` 失败于 `crates/manc/tests/audit.rs::deref_reads_the_value_behind_the_pointer`（line 552：运行产物 stdout 非 `"42"`）；同代码 `844f3a3`/`bdcf218`/`f2bcbeb`/`0eea0af` 的 CI 均绿、本地通过 → 环境偶发（旧 `manc` crate 的测试，非 `lanc`/Gate-L 测试面；疑似 Defender/进程启动瞬时问题）。
- **修复**：`crates/manc/tests/audit.rs` 与 `crates/manc/tests/cli.rs` 新增 `run_built(&exe)`：
  - 运行产物 `Command::new(exe).output()`；若 **stdout 与 stderr 都为空**（静默结果——可能是进程被瞬时拒绝/未写出输出）则重试，**最多 5 次、间隔 200ms**；返回首个非空输出；
  - 5 次后仍静默也返回最后一次结果（**不把非零退出/崩溃测试改成通过**，仅吸收短时抖动）；
  - 启动失败（spawn Err）同样重试，5 次后带 exe 路径 panic，失败信息含“已重试 5 次”；
  - 替换 **33 处**裸 `Command::new(&exe).output().expect("运行产物失败")`（audit 27 + cli 6）；`audit.rs` 引入 `Output`，`cli.rs` 引入 `Path`；
- **验证**：`cargo test -p manc` → **58 项全过**（bin 单测 3 + audit 36 + cli 19）；`cargo fmt --all`、`clippy` 与全门见 §2。
- **效果**：旧 `manc` 测试不再因偶发静默运行失败随机红 CI（此前会误伤并行 AI 的主线提交与规则/文档提交）；不掩盖真正错误——有输出/仍失败会照旧失败。

### 1.2 清理待修清单过期条目（只改清单，不改语义）
- **`lanc test` 剩余项**：删去**已做**的 `--fail-fast`（第 248 轮；`test_cmd` 19 项含 `--fail-fast` 回归）与 `--shuffle`（第 218 轮）；明确已做：`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--shuffle[=种子]`/`--fail-fast`/自动退出型 `#[panic_handler]`/`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言与失败值打印）；**仍待修**：`String` 值/聚合/枚举/数组/切片断言（OQ-22 聚合 `==` 禁止，需先定设计）、断言宏/格式化消息模板、参数化、跨文件 fixture/import、**`--retry <N>`**（未做）；用户自写 `loop {}` 仅依赖 `--timeout`（已文档化，不是 bug）。
- **`lanc dap` 剩余边界**：测试数 31→**34**；删去已做：链式指针表达式（`(*p + 1)`/`*p + 1 + *q`/`*p + 2 * 3`/`*p + (*pp).x`，第 249 轮）、浮点表达式（254）、char 字面量/变量/解引用/比较（262）、`Vec` 元素自动解引用等；**仍待修**：CFI/多帧回溯、`pause`、跨平台/裸机、词法块隐藏；`Vec` 各层前 8、>32 数组后段、payload 多层/深路径；`*p.f()`、`Vec<*const *const T>`、寄存器、`as`、char 算术/位运算、函数调用；`next` 间接调用识别；切片/闭包元素未验证；payload 类型不可表示只显示变体名。
- 新增 **2026-12-19 待修专项** 记录段（§3.2 说明）与**分工**说明（顶部 + HANDOFF + 滚动清单 + P-18）。

### 1.3 分工与协作纪律（按 `Man语言开发\规划清单\Man语言-待修清单.md` 顶部“双 AI 简化规则”，2026-12-19 用户设置）
- 本窗口 = **修复 AI**：只修待修清单/支线；主线 AI 推 Gate-L 大题；本窗口不碰 P0 设计、GL-11 大题、语义/ABI/安全规则变更。
- **提交纪律**：只 `git add` 自己拥有的文件（禁用 `git add -A`/`git add .`）；**不运行 `scripts\github-sync.ps1`**（其 `add -A` 会带入对方 WIP）、不运行 `sync-workspace.ps1`（会改共享 `workspace/` 镜像）；提交前 `git fetch` + `git log` 核对并行提交；`git diff --cached --name-only` 确认只有自己的文件；push 被拒只处理自己的提交，不 force、不 rebase 别人。
- **共享文件单一写者（主线 AI/Lead；本窗口不改）**：`AGENTS.md`、`KNOWN_PITFALLS.md`、`HANDOFF.md`、`status/manifest.json`、`docs/l9.5/*`、`21-实测记录`、`docs/manual/`、`workspace/` 镜像（`Man语言开发\规划清单\Man语言-待修清单.md` 镜像除外，属修复 AI 自己的文件）、`Man语言开发\规划清单\Man交接清单.md`。→ 本轮曾短暂写过 `HANDOFF.md`/`KNOWN_PITFALLS.md` 的补充行，随后按规则 `git restore` 还原（未提交）；P-18 的“已缓解”说明改记在**待修清单 §3.2 + 本证据文档**，由主线/Lead 折入 `KNOWN_PITFALLS.md`。
- **`Man语言开发\规划清单\Man语言-待修清单.md`**：建议由修复 AI 唯一维护（主线不直接改）；本窗口更新该文件（旧 workspace/planning 镜像已取消）（仅此镜像，不动其它镜像）。
- **测试/构建**：同一时刻只允许一个全量门；本轮全量门 `scripts\check.cmd`（08:44 启动、357.3s、exit 0、1336）在主线 AI 提交 `0695dfe`（GL-11a）之前启动，覆盖本窗口 `manc` 改动；主线提交后以 `cargo test -p manc` 定向（58 项）+ CI 全量为准，不与其并发跑全量门。
- 轮次记录：**本窗口不再覆写 `Man语言开发\规划清单\Man交接清单.md`（用户 2026-12-19：“交接清单你就不用写了”）、不写 `HANDOFF.md`/`status/manifest.json`/`21-实测记录`**；待修专项记录写在本文件 + 待修清单。
- 本轮仅触碰：`crates/manc/tests/{audit,cli}.rs`、`docs/l6/repair-264-*.md`、`Man语言开发\规划清单\Man语言-待修清单.md`（桌面）+ `Man语言开发\规划清单\Man语言-待修清单.md`（镜像）。

## 2. 本轮不碰（避免与并行 AI 的主线工作冲突）
- 编译器新特性/语义（`l-crates`、`lanc` 新内建）、GL-11 主线、P0 收口/真机/性能等主线项——由另一 AI 推进；
- 未改 `crates/l-hir`/`l-mir`/`l-codegen-llvm`/`l-borrow`/`lanc/src` 等主线热点文件；本轮只改 `crates/manc/tests/{audit,cli}.rs` + 待修/HANDOFF/P-18/滚动/21/evidence 文档。

## 3. 本地门 / CI

- 待门完成填入（见 21 §250）。

## 4. 仍待修（下一轮起继续，待修清单 §3.2）
- `lanc test`：`String` 值/聚合断言设计、断言宏、参数化、跨文件 fixture、`--retry <N>`；
- `lanc dap`：上述剩余边界（CFI/多帧、pause、`*p.f()`、`Vec<*const *const T>`、寄存器、`as`、char 算术、`Vec` 各层 >8、>32 数组后段、payload 多层、词法块隐藏等）；
- rpm 打包（本机无 rpmbuild）；CI：arm64 runner、Linux 全量测试、Linux 宿主 release 构建；
- §18.8 的 15 条（需 VM/容器/arm64/安装器/网络隔离）；UEFI 服务表/驱动；性能门（GAP-13/GL-11d）；签名（按 D48 1.0 不做）；
- 其它 KNOWN_PITFALLS/清理：清单中“6006a7c 基线”等历史引用保留为历史；后续按实跑复核删改。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25（主线，另一 AI）；本窗口不据此宣称完成。
