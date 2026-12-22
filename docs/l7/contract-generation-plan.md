# 契约表生成化计划（GL-07）

> 状态：🟡 **诊断码已生成；属性/关键字/CLI/BI 已有只读对照脚本；CI 未接**（2026-12-22 复核，R-08 对齐）。
> 目标：把 18 章/属性/CLI/BI 从“手写双源”变成“**单一源 + 自动对照/生成 + CI 校验**”。
> 证据：`docs/l9.5/gl-07-contract-diff-2026-12-22.md/.json`（属性/关键字/CLI/诊断码）、`docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`（BI）、`docs/l9.5/gl-07-contract-review-2026-12-22.md`（差异/修复记录）。
> Gate 清单：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md` GL-07。**Gate-L 未过；本计划不宣称 GL-07 已关闭**。

## 0. 当前状态（2026-12-22）

| 契约面 | 单一源 | 校验方式 | 当前结果 | 状态 |
|---|---|---|---|---|
| 诊断码 | `crates/l-frontend/src/diag.rs` `codes::ALL` | `scripts/gen-diag-list.ps1`（生成 §3.0 / `-CheckOnly`） | 102/102 在 18；28 个“18 多出”已分诊入 18 §4.5（前缀/工具级/运行期/占位；不改 `codes::ALL`） | ✅ 生成；extras 已分诊 |
| 属性 | `crates/l-hir/src/resolve.rs` `KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` | `scripts/contract-attrs.ps1`（只读对照 18 §5） | `KNOWN_ATTRS` 27、表 30 行；18 §5 已对齐（R-01，2026-12-22）；**0 fail** | ✅ 只读对照（未生成写入） |
| 关键字 | `crates/l-frontend/src/token.rs` `KEYWORDS` | `scripts/contract-keywords.ps1` + `contract.rs` | 27 / 顺序 / 规划 `self`/`Self` / `dyn`/`unchecked` 三方一致；**0 fail** | ✅ 只读对照 |
| CLI | `lanc --help` + `crates/lanc/src/main.rs`/`cli.rs` | `scripts/contract-cli.ps1` | 15 子命令 / 34 长选项与 18 §8 双向对齐；**0 fail**；`termcheck` 出厂未进 help（warn） | ✅ 只读对照；warn 待 R-03 |
| BI（内建名） | 03 §5 BI-01..32 ↔ 18 §7 ↔ 源码内建表 | `scripts/contract-bi.ps1` | 03 32 行/84 名；18 §7 32 条/78 名；**1 fail**：18 §1 写“内建名索引（25）”vs §7 32；**1 warn**：6 个 `user_*` 未列 18 §7；源码覆盖 75/84（9 个规划/未实现）；3 info（BI-30 缺状态列、源码 only 函数、未找到项） | 🟡 只读对照；**待 Lead 修 18 §1（+可选补 user_*）** |
| 统一 runner | — | `scripts/contract-all.ps1`（诊断码+属性+关键字+CLI；`-CheckOnly`） | **fail=0 / warn=1 / info=5 → exit 0**（2026-12-22 R-01 对齐后）；**未包含 BI**（BI 尚有 1 fail，待 18 §1 修复后再并入/接 CI） | ✅ 本地可跑；CI 未接（R-06） |
| 生成式对照 | 见 22 章 GAP-25 / `tests/conformance.rs` | H2 差分/生成式（Man↔C） | 属 GL-11j/GAP-25 证据（`docs/l9.5/conformance-report.json` 等）；**不是** GL-07 文档生成化替代 | 🟡 另线 |

> `git_head`：`contract-diff` 基线 `711d8f2a`（工作树含 R-01 18 章改动）；`bi-contract` 基线 `7a4fc56e`。重跑脚本会刷新。

## 1. 诊断码表

- **源**：`crates/l-frontend/src/diag.rs` 的 `codes::ALL`（当前 **102** 条：E-* 99 + W-* 3；以源码/`status/manifest.json` 为准）。
- **生成**：`scripts/gen-diag-list.ps1`（已落地；`-CheckOnly` 只对“缺”失败；`-Update` 非本轮）→ 18 §3.0 全量清单（102 条）。
- **extras 分诊（R-02，2026-12-22）**：`-CheckOnly` 报 28 个“18 多出”token；已写入 18 §4.5：10 家族/正则前缀 + 11 工具级/审计/包管理 + 1 运行期 `E-CAP-REVOKED` + 6 规划/占位；结论：**不为消 extras 改 `codes::ALL`**。
- **CI**：仍未在 `scripts/check.ps1`/`.github/workflows` 中跑 `gen-diag-list -CheckOnly`（R-06）。
- 历史：18 §3.1–§3.8 旧表 58 条仅作详细说明；§3.0 为当前全量。

## 2. 属性表

- **源**：`crates/l-hir/src/resolve.rs` `KNOWN_ATTRS`（27）/`UNSUPPORTED_ATTRS`（字面量 11 = repr + packed/align + 8 有效未实现）。
- **对照**：`scripts/contract-attrs.ps1`（只读；不写 18）检查集合、计数声明（30 条/27 项/覆盖 27 名/11/8）、`#[test]` 状态、有效未实现是否标 ⬜。
- **已对齐（R-01，2026-12-22）**：18 §5 标题/计数/AT-30 `#[test]`（✅ 函数级，`lanc test` 可运行）/`UNSUPPORTED_ATTRS` 构成说明；**0 fail**。
- **仍未做**：生成写入模式（18 属 Lead；目前为只读对照 + 手工改 18）；CI 接入；`#[test]` 的边界表述可继续细化（仅 `lanc test`、不参与普通 `--run`）。
- 详情：`docs/l9.5/gl-07-contract-review-2026-12-22.md` §0.0/§1。

## 3. 关键字 / 内建表

- **关键字**：`token.rs` `KEYWORDS`（27）↔ 18 §6 ↔ `contract.rs`；`scripts/contract-keywords.ps1` 三方核对（数量/顺序/KP 编号/`self`/`Self`/`dyn`/`unchecked`）；**0 fail**。
- **内建（BI-01..32）**：
  - 03 §5 是 32 条**概念索引**（类型 + 函数 + 形式）；18 §7 是压缩索引；源码有 **121** 个内建函数名（`resolve.rs` match + `Box::new` + 布局内建），`vec_*`/`string_*`/`str_*`/`atomic_*`/`volatile_*`/`mmio_*` 等不在 BI 32 条内。
  - `scripts/contract-bi.ps1`（只读）抽取 03/18/源码做对照：**当前 1 fail**（18 §1“内建名索引（25）”与 §7“32 条/BI-01..BI-32”不一致；R-01 未涉及 §1 此行）→ **需 Lead 修 18 §1（25→32）**；**1 warn**（03 有 6 个 `user_*` 未列 18 §7；18 为压缩索引，可补或注明）；3 info（BI-30 行缺状态列、9 个规划/未实现项、源码 only 函数清单）。
  - 无单一源生成器：BI 表不是可生成的全量函数清单；如需生成化，需主线提供/确认 BI 单一源（请求 R-04 仍有效）或接受“只读对照 + 人工维护 03/18”。
- 证据：`docs/l9.5/gl-07-bi-contract-2026-12-22.md/.json`。

## 4. CLI 表

- **源**：`lanc --help` + `lanc test --help`（用户面）+ `main.rs` 派发 + `cli.rs` 子命令 help 表。
- **对照**：`scripts/contract-cli.ps1`（需已构建 `lanc`；`-Lanc` 可指定；`binary_stale` 告警）。
- **已对齐（R-01）**：18 §8.1 15 子命令（含 `test`）；§8.2 34 长选项（补 test 8 + `--file/--out/--format`）；`termcheck` 现状如实；未知 flag exit 2 / 未知 target 仍接受 / `--overflow-checks` 两种写法 / `--help` F-4 已修；**0 fail + 1 warn（termcheck）**。
- **未覆盖**：短选项（`-o/-g/-O*`）、各子命令级选项逐项、`--help` 行级解析——后续可扩。
- 详情：`gl-07-contract-review-2026-12-22.md` §0.0/§2。

## 5. 顺序

```text
诊断码（已生成）→ 关键字（已锁）→ 属性/CLI（已对齐 18，只读对照）→ BI（只读对照；待修 18 §1）→ CI 接入
```

## 6. 出口（Gate-L GL-07）

- [x] 生成/对照脚本可重复运行；诊断码表已生成（102 条，`scripts/gen-diag-list.ps1`）；
- [x] 18 章属性/关键字/CLI 与源码/`--help` 对齐（R-01，2026-12-22）；`contract-all -CheckOnly` **0 fail**；
- [x] 18 §4.5 完成 28 extras 分诊；`codes::ALL` 未改；
- [x] 契约测试双向一致（代码 ↔ 文档）：诊断码/关键字（Rust contract + 脚本）；属性/CLI（只读脚本）；
- [ ] **CI `git diff --exit-code`/`-CheckOnly` 步骤**：未接（`scripts/check.ps1`/`.github/workflows` 属共享/CI；提案 `docs/l9.5/ci-integration-proposal-2026-12-22.md`；R-06）；
- [ ] **BI 对照 0 fail**：18 §1 25→32（Lead）；可选补 6 `user_*` 到 18 §7；`contract-bi -CheckOnly` 后转绿；
- [ ] **BI 单一源/生成写入**：未做（BI 是概念索引；生成写入 18 属 Lead 决策；R-04）；
- [ ] 18 §5/§8 的“生成写入 + CI diff”模式：未做（当前只读对照 + 手工对齐；Lead 评审）；
- [ ] 每码正/负例强制：未做（22 章 GAP-08；不属本轮）。
- **结论**：GL-07 **未关闭**；当前为“诊断码生成 + 属性/关键字/CLI 只读对照 0 fail + BI 对照 1 fail 待修 + CI 未接”。

## 7. 复现

```powershell
# 契约总览（诊断码/属性/关键字/CLI；需已构建 lanc；当前应 exit 0）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label gl-07-contract-diff-2026-12-22
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly

# BI 对照（只读 03/18/源码，不需要 lanc；当前因 18 §1 25 vs 32 exit 1）
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -OutDir docs\l9.5 -Label gl-07-bi-contract-2026-12-22
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-bi.ps1 -CheckOnly
```

> 限制（如实）：① 脚本不写 `设计文档/**`（R-01/18 §1 均 Lead 所有/评审）；② CLI 对照依赖已构建 `lanc`（本机 `target/debug/lanc.exe`；跨平台需对应路径与 clang 环境）；③ BI 对照为启发式抽取，不是单一源生成；④ 未接入 CI；⑤ 本文件不含测试/诊断数字的“当前值”承诺——以 `status/manifest.json` + 源码 + 脚本输出为准。
