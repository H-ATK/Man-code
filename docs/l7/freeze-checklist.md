# L7e 冻结清单（1.0 gate）—— 当前**不能冻结**

> 依据：`17-路线图、里程碑与验收.md` §3.6（9 条前置）与 §3.6.1（冻结什么）。
> 这份文档只做**核对与证据索引**，不代表已经冻结；没过的项必须写清楚。
>
> 状态日期：2026-12-12（910 条测试，Windows x86_64 本机）。

## 1. 九条前置

| # | 条件 | 当前状态 | 证据 / 缺口 |
|---:|---|---|---|
| 1 | 性能门：22 对 -Release 绿（中位 ≥0.95，或逐项 waiver） | 🔴 未全绿 | 2026-12-12 两次实测：中位 1.00/0.99、≥1.00 项 11/6，<0.95 项 **5/7**（bytescan 0.57/0.58、call_heavy 0.59、matvec 0.87/0.88、shifts 0.76/0.78；iter_fib/arr2d/ptrchase 在 0.94 波动）。**bytescan 已裁 A（`unchecked {}`）并修了 -O2 不生效的 bug**（`1700d69`），但 IR 有 `add nsw` 仍不被向量化（C 被 if-convert 成 select）。 |
| 2 | 体积 ≤110%；编译 ≤2× rustc（22 对） | 🟡 代理通过 | 2026-12-12：22 对体积最大 **100.5% C**（ref_axpy，其余相同/100%）；编译 **0.96–1.60× C，中位 1.05×**（ref_axpy 1.60 最大）。**没有 rustc 基线**，用 C 作代理，不能写成"≤2× rustc 已实测"，见 `docs/l7/build-metrics-2026-12-12.md`。 |
| 3 | 安装验收：Win/Linux 安装/doctor/run/lsp/卸载/升级 | 🔴 部分 | `docs/l7/acceptance-18.8.md`：#10/#13/#15 PASS、#2/#12/#14 PARTIAL，其余 SKIP；**LICENSE = MIT 已加**；**签名按 D48 不做**（发布说明写明）；VM/容器/arm64 未跑。 |
| 4 | 无 P0；P1 清零或 waiver | 🟡 | P0 15/15；**P1-02 自引用 struct 已修**（`b4ad702`）；跨包 `#[internal]` 等 P1 仍在（14 章 §8.1）。 |
| 5 | 安全负例全绿；fuzz 无 panic | 🟡 | 安全负例有回归；确定性 fuzz smoke 3 条（默认 3000/1200/600）已绿；**长跑 `scripts/fuzz-long.ps1` 50,000/20,000/10,000 例全绿**（固定种子，非 coverage-guided/真 fuzz）。 |
| 6 | Tier 1 全过（x86_64 Windows+Linux） | 🟡 | Windows x86_64 ✅；**Linux 宿主未验**（本机无 WSL/容器）。aarch64/riscv64 交叉 QEMU ✅（非 Tier 1 宿主）。 |
| 7 | 文档/诊断/关键字/语法/CLI 一致 | 🟡 | 诊断码契约绿；关键字 27 个**逐条**锁 KP-01..27；D19 **裁推迟到 impl/L9**（29 口径是计划，未落地）；`unchecked` 是上下文关键字，不占 27；18 章 CLI 表已更新、`--help` 有回归（900 条）；17/19/21 历史数字仍需逐章复核。 |
| 8 | §17.10 契约全过 | ✅ | verifier CFG / 指针 place / RSP-clobber（D40）/ panic handler / 引导入口 / **复合赋值（D45，913 条）** 全过。 |
| 9 | 迁移/edition 说明已写（1.0 = edition 1） | ✅ | `mans.toml` 只接受 `edition = "1"`（缺省 1，其它报错），迁移说明 `docs/l7/edition-1.md`；`lanc migrate` 等 edition 2 再写。 |

## 2. 冻结什么（不变）

- 27 关键字 / 65 token 词法；
- `let`/`fn`/`struct`/`enum`/`match`/`while`/`loop`/`if` 语法形状；
- 标量集与 `layout_of`（repr 字节布局）；
- 诊断码命名规则与既有码含义；
- `--emit-ir`/`--emit-mir`/`--check`/`--diag-format json` CLI 契约；
- `mans.toml`/`mans.lock` schema（加字段可以）；
- `lanc lsp` JSON 字段（0 基 + UTF-16）。

## 3. 当前判定

**不能冻结。** 阻断项（按优先级）：

1. **L7c bytescan 机制未裁决**（`unchecked {}` / `#[no_overflow]` / `--assume-no-overflow` 三选一）；
2. **安装验收未全绿**：签名/LICENSE、Linux/arm64 VM、deb/rpm、CI 实跑；
3. **Linux 宿主未验**（Tier 1 缺一半）；
4. **fuzz 未跑**；
5. **edition 未校验、迁移说明未写**；
6. 文档历史数字与 CLI 表仍需逐项复核。

## 4. 冻结前要产出的证据（按顺序）

1. 用户裁决 bytescan，实现并重跑 22 对基准，出全量报表；
2. 全量/slim 包 + 签名 + LICENSE（LICENSE 需用户决定）+ deb/rpm；
3. Linux x64 宿主（或 CI）跑 `check.cmd` + `doctor` + `new/run/lsp` + 安装/卸载；
4. fuzz（至少 lexer/parser/MIR verifier）跑一轮并记录；
5. 逐条勾 §17.10 契约与 CLI/诊断/关键字表；
6. `edition` 校验 + 1.0 迁移说明。
