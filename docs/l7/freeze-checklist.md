# L7e 冻结清单（1.0 gate）—— **1.0 冻结已按 D70 重开（2026-12-13）**\n\n> **D70 重开**：F-4 改为默认全检查；P0-26 代码待实现。以下“曾冻结/带 waiver”记录是历史，不是当前状态；D66 H0–H3 仍需复核。

> 依据：`17-路线图、里程碑与验收.md` §3.6（9 条前置）与 §3.6.1（冻结什么）。
> 这份文档只做**核对与证据索引**，不代表已经冻结；没过的项必须写清楚。
>
> 状态日期：2026-12-12（**934 条测试**，Windows x86_64 本机，LLVM 23.1.7）。

## 1. 九条前置

| # | 条件 | 当前状态 | 证据 / 缺口 |
|---:|---|---|---|
| 1 | 性能门：22 对 -Release 绿（中位 ≥0.95，或逐项 waiver） | ✅ 达标（含 1 项已批准 waiver） | 2026-12-12 第 54 轮：中位 **1.001**、≥1.00 **12–14/22**、唯一 <0.95 是 `shifts` **0.766**（waiver 下限 0.75，用户 2026-12-12 按 OQ-17-01 批准）。`Waivers = @{ shifts = 0.75 }` 已进 `scripts\bench.ps1`，发布说明 `docs/l7/release-notes-1.0.md` §2.1，理由 `docs/l7/waiver-shifts.md`。证据 `docs/l7/bench-2026-12-12-r51.md`。 |
| 2 | 体积 ≤110%；编译 ≤2× rustc（22 对） | ✅ 两项均实测 | 2026-12-12 第 53 轮：22 个 Rust 等价程序（`bench\rust\`）实测 **编译 Man/rustc 中位 0.75×、最差 1.03–1.12×**（ref_axpy）；**体积 Man/Rust 中位 0.901×、最差 0.905×**（Man 比 Rust 小约 10%）。门限（2× / 1.10×）全过 —— `docs/l7/build-time-rustc-2026-12-12.md`；复现 `scripts\compile-bench.ps1`。 |
| 3 | 安装验收：Win/Linux 安装/doctor/run/lsp/卸载/升级 | 🟡 部分 | `docs/l7/acceptance-18.8.md`：#10/#13/#15 PASS、#2/#12/#14 PARTIAL；**deb 已能打并在 Alpine/dpkg 里真装真跑真卸**（`docs/l7/deb-packaging-2026-12-12.md`）；**rpm 未做**（无 rpmbuild）；Inno 未编译；VM/arm64、CI 未实跑；**LICENSE=MIT 已进包**；**签名按 D48 不做** |
| 4 | 无 P0；P1 清零或 waiver | 🟡 | P0 15/15；**P1-02 自引用 struct 已修**；**`extern "C"` 定义/声明/块均已实现**；跨包 `#[internal]`、DAP 局部变量/pause/回溯等 P1 仍在（14 章 §8.1、AGENTS 已知不足）。 |
| 5 | 安全负例全绿；暴力测试按 D66 | 🟡 | 安全负例有回归；H0 确定性 fuzz smoke 3 条（默认 3000/1200/600）与长跑 50k/20k/10k 已绿；**H1 结构 fuzz / H2 差分 / H3 压测未跑**；H4 coverage 列 1.x。计划 `docs/l7/fuzz-stress-plan.md`。 |
| 6 | Tier 1 全过（x86_64 Windows+Linux） | 🟡 | Windows x86_64 ✅；**Linux 已在 QEMU+Alpine 实跑**：`--version`/doctor(D1/D2/D7/D9/D10 LSP/D11)、`new`、`--check`、`--emit-ir`、`fmt`、**`lanc build` + 运行（退出码 0）**、**`install.sh` 安装/卸载往返（EXIT=0，装后 `lanc --version` ok，卸载后文件删除）** 全部通过（`docs/l7/linux-host-smoke-2026-12-12.md`）。**仍未验**：全量 `cargo test`（Windows oracle）。 |
| 7 | 文档/诊断/关键字/语法/CLI 一致 | 🟡 | 诊断码契约绿；关键字 27 个**逐条**锁 KP-01..27；D19 **裁推迟到 impl/L9**；`unchecked` 是上下文关键字，不占 27；18 章 CLI 表已更新、`--help` 有回归；复合赋值 D45 已实现；17/19/21 历史数字仍需逐章复核。 |
| 8 | §17.10 契约全过 | ✅ | verifier CFG / 指针 place / RSP-clobber（D40）/ panic handler / 引导入口 / **复合赋值（D45）** 全过。 |
| 9 | 迁移/edition 说明已写（1.0 = edition 1） | ✅ | `mans.toml` 只接受 `edition = "1"`（缺省 1，其它报错），迁移说明 `docs/l7/edition-1.md`；`lanc migrate` 等 edition 2 再写。 |

## 2. 冻结什么（不变）

- 27 关键字 / 65 token 词法；
- `let`/`fn`/`struct`/`enum`/`match`/`while`/`loop`/`if` 语法形状；
- 标量集与 `layout_of`（repr 字节布局，**static/struct/enum 的 `repr(align)` 已支持**）；
- 诊断码命名规则与既有码含义（含 `W-DEPRECATED` / `W-MUST-USE`）；
- `--emit-ir`/`--emit-mir`/`--check`/`--diag-format json` CLI 契约；
- `mans.toml`/`mans.lock` schema（加字段可以）；
- `lanc lsp` JSON 字段（0 基 + UTF-16）。

## 3. 当前判定

**1.0 曾按 waiver 冻结；D66 追加 H0–H3 暴力测试门，需复核后才能重新声明冻结**。原阻断项处置（OQ-U-01/02/03 已裁决）：

1. **Linux 宿主未验**（Tier 1 缺一半；本轮已修掉 `lanc` 的 Linux 编译问题，见 §4.1）；
2. **H1 结构 fuzz / H2 差分 / H3 压测未跑**；H4 coverage-guided fuzz 按 OQ-U-02 列 1.x（只有 H0 固定种子长跑）；
3. ✅ 安装验收按 **OQ-U-03 提案 A** 收口：1.0 支持面 = Windows 便携包 + Linux `install.sh` + deb（均已真验）；rpm/Inno/VM-arm64/CI 实跑列 1.x（**不写成 PASS**）。

> **剩余项处置建议**：`docs/l7/freeze-gaps-2026-12-12.md`（P1 清点/fuzz 口径/Linux 全量测试 OQ 提案）。

已不再是阻断：bytescan 机制（D44 已裁 A）、`unchecked` 实现、复合赋值、LICENSE（MIT）、
自定义 section（freestanding ELF + 宿主 PE 均已断言）、edition 校验、P0 队列。

## 4. 冻结前要产出的证据（按顺序）

1. ✅ 性能门：**已按 OQ-17-01 批准 shifts waiver**（`Waivers = @{ shifts = 0.75 }`，
   发布说明 §2.1）；复查条件见 `docs/l7/waiver-shifts.md`；
2. Linux x64 宿主（或 CI）跑 `check.cmd` + `doctor` + `new/run/lsp` + 安装/卸载；
3. 按 `docs/l7/fuzz-stress-plan.md` 跑 H1 结构 fuzz/H2 差分/H3 压测一轮并记录；H4 coverage 1.x；
4. 安装线：deb/rpm、Inno 编译、VM/arm64、CI 实跑；
5. 逐条勾 §17.10 契约与 CLI/诊断/关键字表（已有回归，做最终复核）。

> ✅ 已补齐：**22 对 rustc 编译基线**（第 52 轮，中位 0.75×、最差 1.03×，
> `docs/l7/build-time-rustc-2026-12-12.md`）；**体积实测**（第 53 轮 0.901×）。

### 4.1 Linux 宿主的进展（第 54 轮）

- 交叉编译 `x86_64-unknown-linux-musl` 暴露并修掉 3 个**真实的 Linux 可移植性问题**
  （`fix(l7d)` `a0cddf9`）：`dap.rs` 的 `stopped_body` 引用 Windows-only 的 `StopInfo`
  却没门控、Windows-only imports 在非 Windows 变成 unused、非 Windows 的 `RawMode`
  没有 `Drop`（主流程 `drop(raw)` 触发 clippy）。
- `cargo build` + `cargo clippy -- -D warnings` 在 musl 目标**全绿**，产物 2,069,448 B。
- **运行验收（QEMU 9 + Alpine 3.22，TCG）**：`--version`、`doctor`（D1/D2/D7/D9/**D10 LSP 握手**/
  **D11 `--check` 冒烟**）、`new`、`--check`、`--emit-ir`、`fmt --check` 全部通过 ——
  证据 `docs/l7/linux-host-smoke-2026-12-12.md`，驱动脚本 `scripts\linux-smoke.ps1`。
- 仍未验：`build`/`run`（要 guest 里 `apk add clang lld`，TCG 下太慢没跑完）、
  `install.sh`、全量 `cargo test`（Windows oracle）。

## 5. 证据索引（2026-12-12 第 57 轮复核）

| 门 | 证据文件 | 最后核对 |
|---|---|---|
| #1 性能 | `bench-2026-12-12-r51.md` + `waiver-shifts.md` + `release-notes-1.0.md` §2.1 | 第 54 轮 exit 0 |
| #2 体积/编译 | `build-time-rustc-2026-12-12.md` + `scripts\compile-bench.ps1` | 第 53 轮 |
| #3 安装 | `acceptance-18.8.md`（Win）+ `linux-host-smoke-2026-12-12.md`（install.sh）+ `deb-packaging-2026-12-12.md`（deb） | 第 55 轮 |
| #4 P0/P1 | 19 章 §4.1–4.4（P0 15/15）+ `freeze-gaps-2026-12-12.md` §1（P1 waiver 建议） | 第 57 轮 |
| #5 fuzz | `freeze-gaps-2026-12-12.md` §2（口径）+ fuzz 长跑日志 | 第 57 轮 |
| #6 Tier-1 | `linux-host-smoke-2026-12-12.md` + `deb-packaging-2026-12-12.md`；全量测试口径待 OQ-U-01 裁决 | 第 57 轮 |
| CI | `ci-verification-2026-12-12.md`（未实跑，给触发条件） | 第 56 轮 |

> 复核方式：`scripts\check.cmd`（exit 0 / 935）+ 上表文件逐条比对，不新增未验证结论。

## 6. 1.0 冻结结论（2026-12-12）

> **这是带 waiver 的 1.0 冻结，不是所有环境项全绿；且按 D53/P-9 是 slim 包的 developer preview，不是"生产就绪/开箱即用"。** 未做项一律按"未做/列 1.x"记录，不写成 PASS。

| 项 | 结论 |
|---|---|
| 性能门 | ✅ 达标（`shifts` 0.766 按 **OQ-17-01 批准 waiver**，下限 0.75） |
| 编译/体积 | ✅ 22 对 rustc：编译 0.75×、体积 0.901× |
| 测试 | ✅ `scripts\check.cmd` **exit 0 / 935 条**（Windows oracle） |
| Windows 安装面 | ✅ 便携 zip（解压即用，doctor D1–D16） |
| Linux 安装面 | ✅ `install.sh` 安装/卸载往返 + deb（Alpine/dpkg 真装真跑真卸） |
| Linux 全量测试 | **waived（OQ-U-01 提案 A）**：保持 Windows-only；1.x 移植 |
| fuzz | 🟡 H0 确定性 smoke 绿；**H1 结构 fuzz / H2 差分 / H3 压测未跑**；H4 coverage-guided 列 1.x（OQ-U-02）；计划 `docs/l7/fuzz-stress-plan.md` |
| CI | **partial / waived（OQ-U-01）**：`ci.yml` 文本+静态校验；**未实跑，不得写"CI 通过"** |
| 签名 | **不做（D48）**；SHA256/SBOM 不是签名 |
| 1.x 环境项 | Inno/MSI、rpm、VM/arm64、Actions 实跑（触发条件见 OQ-U-03 表） |

**冻结基准**：代码树 `b512603`（跑 `check.cmd` 的代码）；冻结文档提交见 git log "1.0 freeze"。
**证据索引**：§5（6 门 + CI 各自的文件与核对时间）。

## 7. D53 复核（2026-12-12，规划更新后）

- **D53**：安装器默认 full 自包含（私有 LLVM/LLD + std/sysroot/CRT 进 `MAN_HOME/lib/man/llvm`）；
  17 章 **P-9**：只发 slim 时只能标 **developer preview**，full 完成前不得宣称"开箱即用/生产"。
- **仓库现状**：`dist/package.ps1` 仍是 **slim**；`find_tool()` 只查 `PATH`（无 `MAN_LLVM`/`MAN_HOME` 查找顺序）。
- **因此本清单的冻结 = slim + waiver 的 developer preview**；full 自包含安装器（D53）列 1.x 首要任务，
  验收 = 干净 VM（无系统 LLVM/VC runtime）里装完即用 + `doctor` 全绿。
