# 19. 完整清单（源码对照，生成页）

> 状态：🟡 **生成页（2027-01-01；GL-05 未关闭）**。本页由 `scripts/manual-index.ps1 -Sync` 从设计 18/03、源码表与教程附录提取生成；**不要手改本页**，改模板/源后用脚本重生成；`-CheckOnly` 校验漂移。定位：GL-05 判据 2/5 的“完整清单”入口；**不是规范正文**，权威 = 真实行为/实测 > 规范 > 20/21；**不称 clean / Gate 通过 / 1.0 完成**；不把 ⬜/planned 写成可用。
>
> 计数：{{COUNTS}}

## 0. 来源链与“不手写第二份”

| 内容 | 单一源（权威） | 本页如何得到 | 上游只读契约（GL-07；本页不改 03/18/源码） |
|---|---|---|---|
| 27 关键字 | `crates/l-frontend/src/token.rs::KEYWORDS` | 源码顺序 + 18 §6 类别 + 教程附录 A 解释 | `scripts/contract-keywords.ps1`（源码/18/契约测试） |
| 属性 | `crates/l-hir/src/resolve.rs::KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` | 18 §5 属性总表索引 | `scripts/contract-attrs.ps1` |
| 内建名 BI-01..32 | `设计文档/03` §5（BI 表） | 18 §7 BI-INDEX 生成块（原样抽取） | `scripts/contract-bi.ps1`（单源/漂移/分类） |
| 工具命令 | `lanc --help` + `crates/lanc/src/main.rs` | 18 §8.1/§8.2 表 | `scripts/contract-cli.ps1` |
| 诊断码 104 | `crates/l-frontend/src/diag.rs::codes::ALL` | 18 §3.0 生成表；脚本再把 `codes::ALL` 与表逐码双向对照 | `scripts/gen-diag-list.ps1` + `contract-all.ps1` diagnostics |
| 概念/术语 | 教程 00 附录 D（概念索引）/附录 G（术语表） | 附录 D 表原样抽取；术语表见教程附录 G | 教程片段不变量（`manual-fragments-check.ps1`） |

> 本页只做“可核对索引”：关键字/属性/BI/CLI/诊断码的**数量/名称/顺序/状态**以源与设计 18 为准；触发规则与完整语义看 18 章与各规范章。脚本在每次生成/校验时核对：关键字 27、属性表 30 行（`KNOWN_ATTRS` 27 + `UNSUPPORTED_ATTRS` 字面量 11）、BI 32 条、诊断码 104 且与 `codes::ALL` 集合一致；任何不符直接失败（不写半份清单）。

## 1. 27 关键字（1.0 = 27；源码 `KEYWORDS` 顺序）

> 解释取教程附录 A；类别取 18 §6；“教程/示例位置”只是导航（`00` = 零基础教程；`examples/` = 可运行示例集；`ref` = 参考手册章节）。上下文词 `dyn`/`unchecked` 不在 27；`self`/`Self` 当前是普通标识符（L9 目标，非 1.0 关键字）。`mod` 目前整体未实现（保留关键字）——表中仍列，但示例为 ⬜ 规划，不可当可运行代码。

{{KEYWORDS_TABLE}}

## 2. 属性（18 §5 属性总表索引）

> 硬规则：未知属性 → `E-ATTR-UNKNOWN`；认得出但未实现 → `E-ATTR-UNSUPPORTED`（禁止“接受但无效果”）。`#[test]` 已实现（`lanc test` 收集，AT-30）；`#![no_std]` 为规划/未实现（不在 `KNOWN_ATTRS`）；`#[repr(C)]`/`#[repr(packed)]`/`#[repr(align(N))]` 共用 `repr`。

{{ATTR_TABLE}}

## 3. 内建名 BI-01..BI-32（18 §7 生成块；BI 是概念索引，不是全量函数清单）

> `contract-bi` 口径：03 §5 是 BI 单一源；BI 是 **32 项概念索引**（类型+函数+形式），不是源码内建函数全量清单（2027-01-01 只读对照：源码内建函数 131 个、内建类型 33 个；`Once`、`SpinLock` 为 source-only types，BI 表未列，contract-bi 记 WARN；本页不扩展 BI、不改 03/18）。9 个 source-missing 名保持 planned/未实现，**不写成已支持**。

{{BI_TABLE}}

{{BI_PLANNED_NOTE}}

**使用边界**：BI 表未逐条列出的内建函数，不等于不存在（以源码 `crates/l-hir/src/resolve.rs`、`crates/l-frontend/src/parser.rs` 与 `lanc --check` 为准）；反之，BI 表里出现的 planned 名称不等于可用。未实现/受限的常见项：`log`、`fmt::write`、`c"..."`、`Rc`/`Arc`/`Cell`/`RefCell`/`MaybeUninit`/`CStr`。

## 4. 工具命令（18 §8；以 `lanc --help` 为运行时真相）

### 4.1 已实现子命令（15 个）与全局入口

{{CLI_TABLE}}

> 子命令共 **15 个**：`test`、`lsp`、`termcheck`、`audit unsafe`、`edit`、`pkg`、`fmt`、`env`、`doctor`、`new`、`target`、`build`、`run`、`doc`、`dap`。`R-03` 已由 B10-R13 修复：`termcheck` 已进 `lanc --help` 与 `termcheck --help`；18 §8.1 表内“未写 usage”为历史记录，以本节注与 `--help` 为准。计划命令（未实现 ⬜）：`lanc component install`、`lanc migrate`、`lanc toolchain`/`lancup`。

### 4.2 已实现编译选项

{{CLI_OPTIONS}}

> 说明：`--diag-format human|json` 默认 human；`--overflow-checks=on|off` 默认所有 `-O` 级别检查溢出（D70）；未知 flag 报错 exit 2；`--param-attrs=on|off` 默认 off（GAP-02 实验性）；`lanc test --help` 给测试选项（`--list`/`--filter`/`--exact`/`--jobs`/`--timeout`/`--retry`/`--shuffle`/`--fail-fast`）。退出码与诊断格式细节见 18 §8.4；以当前 `lanc --help` 为准。

## 5. 诊断码（104；源码 `crates/l-frontend/src/diag.rs::codes::ALL`）

### 5.1 分类计数（按码前缀）

{{DIAG_SUMMARY}}

### 5.2 全量（18 §3.0 生成表，原样抽取）

{{DIAG_TABLE}}

> 边界：本表是**已注册码** `codes::ALL`；已注册但从未发出（如 `E-ITEM-INTERNAL`）、已使用但未注册（工具/审计级）、建议/规划码，见 18 §4（含 18 §4.1–§4.4 的逐项说明）。`contract-all` 2027-01-01 只读复核：`104 codes, 27 extras, 0 missing`。新增码（如 `E-MONO-BUDGET`）由源码 + `gen-diag-list.ps1` + 18 §3.0 同步；本页不追加第二份码表。

## 6. 概念索引（教程附录 D）与术语表

{{CONCEPTS_TABLE}}

> 术语表（给完全零基础）见教程 00 附录 G；每章“概念→例子→预期/错误→常见坑”见教程 §1–§11，以及参考手册 `01`–`13`（`docs/manual/01-*.md` … `13-*.md`）。

## 7. 近期特性状态快照（2027-01-01；手工摘要，非源码枚举；随 B8 同步）

> 本节是**状态快照**（不是源码生成的枚举表；不替代 03/05/06/18/22 与实测）。非枚举部分仍是上文生成表；本节同步截至 2027-01-01（快照 HEAD `2725a829d`，14:36）的 GL-04b S6、OQ-U-06、OQ-U-05 S1–S6、B10–B13 状态；**不写收口/不称 clean**。GL-04b S1–S5 已落地、S6 规范回填 `1042ce592` 已提交（是否收口由 Lead/验收决定）；OQ-U-05 位域 **S1–S6 已落、未收口**（S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests）；**GAP-28/GL-11a 仍开、GL-05 未关闭、不要把位域写成全部完成**。

| 特性 | 状态（截至 2027-01-01） | 边界/证据 |
|---|---|---|
| GL-04b 用户泛型 | S1–S5 已落地（`af11c4165`→`6bc60d69d`）；S6 规范回填 `1042ce592` 已提交；**是否收口由 Lead/验收决定（本页不写关闭）** | 06 §3.4.5；22 GAP-05 **仍 OPEN**；未落：隐式推断、方法级泛型、泛型 trait 声明、用户 trait bound/coherence、`Vec`/`Map` 级 dogfood、未实例化泛型体检查、LSP 泛型签名展示 |
| OQ-U-06 const 泛型 v1 | **已落地**（`aaae9bd36`） | `const N: usize`（**仅 usize**）；显式实参（整数/顶层 const/当前 `N`/`+ - * / %` 与括号）；`Buffer<const N>`/`Arr<const N>`/`zeros`/`impl<const N>`；`N` 参与类型身份、`N=0` 合法；mangling `k<值>`；`E-MONO-BUDGET`；限制/诊断见教程 §8.4.1、参考手册 09 §9.5.1、GL-04b 计划 §8 |
| OQ-U-05 位域 | **S1–S6 已落、未收口**（S1 `516ed13f8`；S2 `d26385267`；S3/S4 `7919f8d69`；S5 `b06e31aaa`；S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests；S5 顺带修 `Volatile`/`Mmio` LLVM 类型 ISS-20270101-07，`volatile_field` 2 tests） | 已可用：`field: u8 : N`（基类型仅 u8/u16/u32/u64；宽度 1..=bits、顶层 `const`/算术常量表达式/const 泛型参数 `N`·`8 - N`·`N + 5` 随实例化替换）；同基类型连续 LSB 打包进同一存储单元（换基类型/普通字段/剩余位不足开新单元）、`size_of`/`align_of`、`#[repr(packed)]`/align、泛型 struct/impl（含泛型 impl）、const 泛型位宽实例；构造打包、读 `(U>>off)&mask`、写 RMW 保兄弟位域、截断、复合赋值、方法/嵌套/数组/`&mut` 引用/`&Reg`/`Box`/模式读取。显式拒绝：`offset_of`、`&s.f`/`&mut s.f`、未初始化直接写（`E-UNINIT-USE`）、`const`/`static`/`const fn` 构造、`Volatile`/`Mmio`/`Cap<Mmio>` 含位域（`E-UNSUPPORTED`）。未做/未收口：C 布局交叉验证、真实 MMIO 回归、`const fn` 位域读写、`const`/`static` 位域初始化（v1 显式拒绝）、最终验证/独立复核；**GAP-28/GL-11a 仍开；GL-05 未关闭；不要写成全部位域已完成/已收口**；计划 `docs/l9.5/oq-u-05-bitfields-plan-2027-01-01.md` |
| B10–B13 | 非 B9；B10 **28/40 停**、B11 **6/40 停**、B12 **1/40 停**、B13 **40/40 收口自停**；clean：B10–B12 未 clean、B13 **0/40**；**不称 clean** | 逐轮语义/边界见教程 §12B 与 `15` §15.8；本页未重跑；IR-83 OPEN；GL-04a/04c 未完成；B14+ 不在本页 |
| GL-05 | **未关闭**（GL-05/06/07=1/3，仅 GL-07 CLOSED F1） | 本页为 GL-05 生成对照页；Gate-L NOT_PASSED；1.0 未完成；P0 不 waiver；不称 clean |

> 注：`E-MONO-BUDGET`、`E-TRAIT-BOUND` 均已在 §5 的 104 条 `codes::ALL` 全量表中；GL-04b S5 使码表 103→104。`Once`/`SpinLock` source-only types 仍为 `contract-bi` WARN（见 open-issues ISS-20270101-04；本页不改 03/18）。

## 8. 复现与证据

- 生成（只写本页与证据 JSON）：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-index.ps1 -Sync`
- 校验（只读；文件漂移或计数不符 exit 1）：`powershell -NoProfile -ExecutionPolicy Bypass -File scripts\manual-index.ps1 -CheckOnly`
- 证据：`docs/l9.5/gl-05-manual-index-2027-01-01.json`（md SHA256、各类计数、源 commit、检查结果）。
- 上游契约（只读；GL-07 状态，不由本页关闭/改写）：`scripts\contract-all.ps1 -CheckOnly`、`scripts\contract-bi.ps1 -CheckOnly`。
- 本页是 GL-05 用户文档的**生成对照页**；不构成 GL-05 关闭、Gate-L 通过、1.0 完成、clean 或已发布声明；P0 不 waiver。
