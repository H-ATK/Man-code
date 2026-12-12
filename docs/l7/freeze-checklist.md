# L7e 冻结清单（1.0 gate）—— 当前**不能冻结**

> 依据：`17-路线图、里程碑与验收.md` §3.6（9 条前置）与 §3.6.1（冻结什么）。
> 这份文档只做**核对与证据索引**，不代表已经冻结；没过的项必须写清楚。
>
> 状态日期：2026-12-12（**934 条测试**，Windows x86_64 本机，LLVM 23.1.7）。

## 1. 九条前置

| # | 条件 | 当前状态 | 证据 / 缺口 |
|---:|---|---|---|
| 1 | 性能门：22 对 -Release 绿（中位 ≥0.95，或逐项 waiver） | 🔴 未全绿 | 2026-12-12 第 51 轮（达标门含边缘项复测）：中位 **1.004**、≥1.00 **14/22**、**<0.95 仅 1 项：shifts 0.771**（复测仍 0.77，真实差距）。bytescan/call_heavy 的「红」已查明为出口宽度不对称（bench 改 i32 后 1.005/0.991）。证据 `docs/l7/bench-2026-12-12-r51.md`。 |
| 2 | 体积 ≤110%；编译 ≤2× rustc（22 对） | ✅ 两项均实测 | 2026-12-12 第 53 轮：22 个 Rust 等价程序（`bench\rust\`）实测 **编译 Man/rustc 中位 0.75×、最差 1.03–1.12×**（ref_axpy）；**体积 Man/Rust 中位 0.901×、最差 0.905×**（Man 比 Rust 小约 10%）。门限（2× / 1.10×）全过 —— `docs/l7/build-time-rustc-2026-12-12.md`；复现 `scripts\compile-bench.ps1`。 |
| 3 | 安装验收：Win/Linux 安装/doctor/run/lsp/卸载/升级 | 🔴 部分 | `docs/l7/acceptance-18.8.md`：#10/#13/#15 PASS、#2/#12/#14 PARTIAL，其余 SKIP；**LICENSE = MIT 已加并进包**；**签名按 D48 不做**（发布说明写明）；deb/rpm/VM/arm64 未跑；Inno 未编译。 |
| 4 | 无 P0；P1 清零或 waiver | 🟡 | P0 15/15；**P1-02 自引用 struct 已修**；**`extern "C"` 定义/声明/块均已实现**；跨包 `#[internal]`、DAP 局部变量/pause/回溯等 P1 仍在（14 章 §8.1、AGENTS 已知不足）。 |
| 5 | 安全负例全绿；fuzz 无 panic | 🟡 | 安全负例有回归；确定性 fuzz smoke 3 条（默认 3000/1200/600）已绿；**长跑 `scripts/fuzz-long.ps1` 50,000/20,000/10,000 例全绿**（固定种子，**非 coverage-guided/真 fuzz**）。 |
| 6 | Tier 1 全过（x86_64 Windows+Linux） | 🟡 | Windows x86_64 ✅；**Linux 宿主未验**（本机无 WSL/容器/ISO）。aarch64/riscv64 交叉 QEMU ✅（非 Tier 1 宿主）。 |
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

**不能冻结。** 阻断项（按优先级）：

1. **L7c 性能门 1 项 <0.95**：shifts 0.771（真差距；**waiver 提案已写** `docs/l7/waiver-shifts.md`，
   待用户批准后加进 `bench.ps1` 的 `$Waivers`）；
2. **Linux 宿主未验**（Tier 1 缺一半）；
3. **coverage-guided fuzz 未做**（只有固定种子长跑）；
4. **安装验收仍有 PARTIAL/SKIP**（deb/rpm、Inno、VM/arm64、CI 实跑）。

已不再是阻断：bytescan 机制（D44 已裁 A）、`unchecked` 实现、复合赋值、LICENSE（MIT）、
自定义 section（freestanding ELF + 宿主 PE 均已断言）、edition 校验、P0 队列。

## 4. 冻结前要产出的证据（按顺序）

1. 性能门：把最后 1 项（shifts）压到 ≥0.95，或批准 `docs/l7/waiver-shifts.md` 后加进允许列表；
2. Linux x64 宿主（或 CI）跑 `check.cmd` + `doctor` + `new/run/lsp` + 安装/卸载；
3. coverage-guided fuzz（lexer/parser/MIR verifier）跑一轮并记录语料/崩溃；
4. 安装线：deb/rpm、Inno 编译、VM/arm64、CI 实跑；
5. 逐条勾 §17.10 契约与 CLI/诊断/关键字表（已有回归，做最终复核）。

> ✅ 已补齐：**22 对 rustc 编译基线**（第 52 轮，中位 0.75×、最差 1.03×，
> `docs/l7/build-time-rustc-2026-12-12.md`）。
