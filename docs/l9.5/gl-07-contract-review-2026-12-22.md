# GL-07 契约差异分析与候选修复（只读对照；含 18 章候选改法）

> 日期：2026-12-22｜并行 AI-1 `docs-delivery`
> 证据：`docs/l9.5/gl-07-contract-diff-2026-12-22.md/.json`（基线 `git_head=30b947d8`；`lanc` 为 B4-R1 门后构建）。
> 脚本：`scripts/contract-all.ps1` / `contract-attrs.ps1` / `contract-keywords.ps1` / `contract-cli.ps1`（只读，不写 `设计文档/18`）。
> **边界**：`设计文档/18` 属 Lead，本文件只给“差在哪 + 候选改法 + 建议”，**未修改 18 章**；请 Lead 决定直接修或授权我改（见 `parallel-docs-requests-2026-12-22.md` R-01）。
> **不宣称**：本文件不代表 Gate-L 通过；`-CheckOnly` 目前会因下方 fail 退出 1；差异修完前不应接入“必须绿”的 CI。

## 0.0 R-01 已应用（二期，2026-12-22；Lead 特批，仅改 18 章）

> **结果：`contract-all -CheckOnly` fail 9 → 0**（warn=1 `termcheck`、info=5 保留且已说明）；证据已重新生成 `gl-07-contract-diff-2026-12-22.md/.json`（`git_head=711d8f2a`；`-CheckOnly` exit 0）。
> 改动仅 `设计文档/18-附录：诊断码、属性、关键字、CLI总表.md`（+57/−31 行），**未改核心/CLI 源码**；Lead 评审 diff 后合并。
> 下方 §1–§5 保留“修复前”分析与候选改法作为历史；实际应用如下：

| 项 | 18 章改动（已应用） |
|---|---|
| A1–A4 属性计数 | §5 标题改“30 条：AT-01..AT-27 + AT-30..AT-32；已登记 27 项 = `KNOWN_ATTRS`，另有规划 `no_std` 1 项”；硬规则 `KNOWN_ATTRS` **27**；计数口径 30 行 / 覆盖 `KNOWN_ATTRS` 27 个名字；补 `UNSUPPORTED_ATTRS` 字面量 11 = repr + packed/align + 8 有效未实现的构成说明 |
| A5 `#[test]` | AT-30 由“⛔ v1 不做”改为“✅ 函数级：`lanc test` 收集并运行（`test_runner.rs:86`；`16-tests.man` 实测）；普通编译/`--run` 不执行测试入口”；计数口径注明 AT-30 已实现、AT-31 `no_std` 规划不计入 27 |
| C1–C4 CLI | §8.1 标题 15 个、新增 `lanc test` 行、计数句 15 个并补 `test`；`doctor`/`doc`/`target` 行补选项；§8.2 增 11 个长选项（test 8 + `--file`/`--out`/`--format`）与 `--version/--help`；新增“`lanc --help` + `lanc test --help` 共 34 长选项”对照说明 |
| CLI 事实 | §8.2 改 2026-12-22 复核：未知 flag 现报错 exit 2（实测 `--bogus`、`--emit=ir`）；未知 `--target` 仍接受；`--overflow-checks` 空格/= 两种写法实测均可；`--help` 旧 F-4 语义已修；§8.4 GAP-16 同步；`termcheck` 未进 help 如实保留（warn） |
| R-02 extras | 新增 §4.5：28 个“18 多出”分诊（10 前缀 / 11 工具级 / 1 运行期 `E-CAP-REVOKED` / 6 规划·占位）；结论=不需改 `codes::ALL`；修正 §4.2 口径 100→102（E 99 + W 3）、§4.4“仍 100”→102 |
| §9/§10/§11 | §9 增属性/CLI/关键字只读对照、`manual-verify`、文档-代码双向 diff 行；§10 诊断码 100→102（E-* 97→99）、CLI/target 契约、生成化 🟡、手册示例行；§11 加 2026-12-22 更新说明 |

**保留的 warn/info（非 fail，已如实）**：
- warn：`termcheck` 出厂但不在 `--help`（18 已标“未写 usage”；是否补 help 见 requests R-03，需主线/Lead 决定）。
- info：28 extras（已分诊入 18 §4.5）；`no_std` 规划；`packed`/`align`/`repr` 在 `UNSUPPORTED_ATTRS` 的特殊构成；`termcheck`/`test` 不在 `cli::subcommand_help` 表（`test` 由 `test_runner` 自己打印 help）。

## 0.1 2026-12-24 复核（十一期；B6-R15 后；不改 18/核心）

> 触发：D142/task-26；只读复跑（`-CheckOnly` + 证据落 `docs/l9.5`）；**未改 `设计文档/18`、`设计文档/03`、核心**；证据：`gl-07-contract-diff-2026-12-24.{md,json}`、`gl-07-bi-contract-2026-12-24.{md,json}`；`lanc` 用现有 `target/debug/lanc.exe`（mtime 2026-12-24 07:19:09；未重建）。

| 契约面 | 2026-12-22（历史） | **2026-12-24（当前）** | 说明 |
|---|---|---|---|
| `contract-all -CheckOnly` | 0 fail / 1 warn / 5 info | **0 fail / 2 warn / 5 info（PASS；exit 0）** | areas：diagnostics 102 codes/28 extras/0 missing PASS；attrs PASS；keywords PASS；cli PASS |
| `contract-bi -CheckOnly` | 0 fail / 0 warn / 3 info | **0 fail / 1 warn / 3 info（PASS；exit 0）** | 规模：03 rows=32 names=85；18 §7 ids=32 names=84；source funcs=126/types=31/forms=3；03↔18 计数一致（32/32） |

**当前 warn（不阻断 -CheckOnly；未改 18/核心）**：
- `contract-all` → `cli`: **`shipped_not_in_help_termcheck`**：`termcheck` 出厂但不在 `--help`（18 §8.1 已标“未写 usage”）→ 既有 **R-03**（主线/Lead 二选一）。
- `contract-all` → `cli`: **`binary_stale`**：`lanc`（07:19:09）早于最新 crate 源（07:20:27；R16 在途）→ **瞬态/环境性**，非契约漂移/非文档偏差；R16 重建/CI 后重跑应自动消失（本线未重建 lanc）。
- `contract-bi` → **`names_only_in_03`**：**`hashmap_entries`** 在 03 BI 表但不在 18 §7（2026-12-22 曾 0 warn；后 03 增 `hashmap_entries` 未同步 18 §7）→ **新请求 R-11**（Lead/设计 owner：18 §7 补一行或 03 调整；本线不改 18/03）。
- info（非 fail，已说明）：28 extras；`no_std` 规划；`packed`/`align`/`repr` 特殊构成；`termcheck`/`test` 不在 `subcommand_help` 表；BI-30 行 4 格；9 个 03 名未在解析源码集（`Arc,Cell,CStr,c-str,fmt::write,log,MaybeUninit,Rc,RefCell`）；source-only 78 函数（BI 为 32 项概念索引，非全函数表）。

**结论**：文档↔源码无 fail 级漂移；**R-03/R-11 待 Lead/设计 owner 决定**；`binary_stale` 待 R16 重建后复跑确认；**不宣称 0 warn**；契约状态以本次证据为准（14 章/计划旧“0 fail / 0 warn”已更新）。**不改 18/03/核心；不宣称 Gate-L 通过/发布**。

## 0.2 2026-12-24 12:1x 复核（十二期；R19 完成 / R20 已提交；不改 18/核心）

> 触发：D154/task-33；只读复跑（`-CheckOnly` + 证据落 `docs/l9.5`）；**未改 18/03/核心**；证据：`gl-07-contract-diff-2026-12-24-r16-r19.{md,json}`、`gl-07-bi-contract-2026-12-24-r16-r19.{md,json}`；`lanc` 用现有 `target/debug/lanc.exe`（mtime 2026-12-24 11:53:00；未重建）。

| 契约面 | 2026-12-24 07:38（十一期） | **2026-12-24 12:18（十二期）** | 说明 |
|---|---|---|---|
| `contract-all -CheckOnly` | 0 fail / 2 warn / 5 info | **0 fail / 2 warn / 5 info（PASS；exit 0）** | areas：diagnostics 102 codes/28 extras/0 missing PASS；attrs PASS；keywords PASS；cli PASS |
| `contract-bi -CheckOnly` | 0 fail / 1 warn / 3 info | **0 fail / 1 warn / 3 info（PASS；exit 0）** | warn=`hashmap_entries`（03↔18 §7）→ R-11；info 同前 |

**当前 warn**：①`termcheck` 不在 `--help`（R-03，仍在）；②`binary_stale`：本次 `lanc`（11:53:00）早于最新 crate 源（11:54:48，R20 收尾）→ 瞬态，待重建/CI 后重跑应消失（本线未重建）；③bi `hashmap_entries` 仅在 03 不在 18 §7（R-11，仍在）。**结论**：无 fail 级漂移；**不宣称 0 warn**；R-03/R-11 待 Lead/设计 owner；R20 不属本次契约/手册范围。**后续（task-40/IR-42）**：R20 因 IR-42 [P0] 回归 → **CI/回填 HOLD**、R21 `4c6c80c2`（门 805.9s/1795；CI success+回填 `dd410ec0`）；契约复核结果仍以本次（lanc 11:53:00，12:18）为准；R-03/R-11 未变；binary_stale 语境为 R21 重建后复跑；不改 18/03/核心。

## 0. 结果对照（修复前 → 修复后）

| 契约面 | 修复前 fail | 修复后 fail | 修复后 warn | info | 来源 |
|---|---:|---:|---:|---:|---|
| 诊断码（`codes::ALL` ↔ 18 §3） | 0 | 0 | 0 | 1 | `gen-diag-list.ps1 -CheckOnly`（102/102；28 extras 已分诊） |
| 属性（`KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` ↔ 18 §5） | 5 | **0** | 0 | 3 | `contract-attrs.ps1` |
| 关键字（`KEYWORDS` ↔ 18 §6 ↔ `contract.rs`） | 0 | 0 | 0 | 0 | `contract-keywords.ps1` |
| CLI（`lanc --help` + `main.rs`/`cli.rs` ↔ 18 §8） | 4 | **0** | 1 | 1 | `contract-cli.ps1` |
| **合计** | **9** | **0** | **1** | **5** | `contract-all.ps1 -CheckOnly` → **exit 0 / PASS** |

复现（需已构建 `target/debug/lanc`；不跑 cargo）：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label gl-07-contract-diff-2026-12-22
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly   # 修复后 exit 0
```

## 1. 属性契约（18 §5）

### 1.1 源码事实（单一源）

- `KNOWN_ATTRS`（`crates/l-hir/src/resolve.rs`）：**27** 项 = `repr, entry, interrupt, naked, domain, link_section, no_mangle, no_alloc, alloc, opaque, internal, override, unsafe, panic_handler, global_allocator, used, inline, cold, blocking, must_use, deprecated, cfg, derive, driver, task, fault_handler, test`。
- `UNSUPPORTED_ATTRS` 字面量：**11** 项 = `repr, packed, align, alloc, opaque, global_allocator, derive, cfg, driver, task, fault_handler`。
- 有效未实现 = `KNOWN ∩ UNSUPPORTED` 扣除特殊处理的 `repr` = **8** 项：`alloc, opaque, global_allocator, derive, cfg, driver, task, fault_handler`（均被 18 表标 ⬜，脚本已逐项核对通过）。
- 说明：`packed`/`align` 不在 `KNOWN_ATTRS`，作为顶层属性会先报 `E-ATTR-UNKNOWN`（它们是 `repr(...)` 参数）；`repr` 在 `check_attrs` 里先于 `UNSUPPORTED_ATTRS` 检查被特殊处理（允许 `repr(C)`/`repr(packed)`/`repr(align(N))`）。这两点是 `UNSUPPORTED_ATTRS` 的“字面量 11 vs 有效 8”来源。
- 18 §5 表：**30** 行（AT-01..AT-27、AT-30..AT-32）覆盖 **28** 个唯一名字（`repr` 占 3 行；`no_std` 为规划、不在 `KNOWN_ATTRS`）。

### 1.2 5 个 fail（逐条 + 候选改法）

| # | 漂移 | 证据 | 候选改法（建议 Lead 应用到 18 §5） |
|---|---|---|---|
| A1 | 标题“属性总表索引（**31** 条…）”：表实际 30 行 | `contract-attrs.ps1`：`rows=30` | 改为“**30** 条：AT-01..AT-27 + AT-30..AT-32（其中 `repr` 占 3 行；`no_std` 为规划）”；或补足第 31 行并说明是什么 |
| A2 | “已登记 **26** 项”：`KNOWN_ATTRS` 实际 27 | 同脚本 `known_count=27` | 建议明确口径：若“已登记”指 `KNOWN_ATTRS` → 写 **27**；若指“表内已实现（✅/🟡）行” → 按表重算并写清定义（当前表内 ✅/🟡 行数与 26 也不一致） |
| A3 | “`KNOWN_ATTRS` **25** 项” | 源码 27 | 改为 **27** |
| A4 | “覆盖 `KNOWN_ATTRS` **26** 个名字” | 源码 27 | 改为 **27** |
| A5 | `#[test]`（AT-30）状态写“⛔ v1 不做”，但实际可用：`test` 在 `KNOWN_ATTRS`；函数上被接受；`crates/lanc/src/test_runner.rs:86` 依 `#[test]` 收集；`lanc test docs/manual/examples/16-tests.man` 实测 **2 passed** | 源码 + 实测（`gl-05-manual-verify-2026-12-22.json`） | 改为“✅ 函数级；`lanc test` 收集/运行；仅测试入口，不是运行时特性”；如仍有边界（仅 `lanc test`、不参与普通 `--run`）请写清 |

**Info（非 fail，建议一并澄清）**：
- `UNSUPPORTED_ATTRS` 字面量 11 / 有效 8 的构成：建议在 18 §5 的“属性契约”句后补一句：`字面量 11 = repr（特殊处理）+ packed/align（repr 参数，非顶层属性）+ 8 个有效未实现`；
- `no_std`（AT-31）为规划/未实现，不在 `KNOWN_ATTRS`：当前表已标 ⬜/⚠️，建议在计数口径里注明“不计入 27”；
- `generic` 未引入；`#[used]`/`#[must_use]` 等已实现项无需改。

### 1.3 建议的“属性表生成”路径（GL-07 出口）

- 18 章属 Lead；本轮只能做**只读 diff**。修完 A1–A5 后，`contract-attrs.ps1 -CheckOnly` 应为 0 fail（脚本已能识别计数/状态/集合/有效未实现）。
- 若要“生成写入 18”：建议由 Lead 授权把 18 §5 改为“自动生成区块 + 人工说明区”两段（类似 §3.0 诊断码表），脚本写 `scripts/contract-attrs.ps1 -Write`（本轮不实现写模式，避免越界）。
- 建议 CI：`contract-all -CheckOnly`（在 A1–A5 修完后）进 `check.ps1`；当前若直接接会红。

## 2. CLI 契约（18 §8）

### 2.1 源码/帮助事实

- `main.rs` 派发子命令 **15** 个：`audit, build, dap, doc, doctor, edit, env, fmt, lsp, new, pkg, run, target, termcheck, test`（另有 `--version`/`--help`/`help` 等全局入口）。
- `lanc --help`（实测 exit 0）列出工具/包/发布线；`lanc test --help`（exit 0）列出测试选项。
- 18 §8.1 表：**14** 个；计数句“子命令共 **14** 个”与列表均**缺 `test`**。
- 长选项：`--help`（主 + test）并集 **34** 个；18 §8 提到 **23** 个；help 有而 18 无 **11** 个：`--exact, --fail-fast, --file, --filter, --format, --jobs, --list, --out, --retry, --shuffle, --timeout`；18 有而 help 无：0 个。
- `termcheck` 出厂但**不在 `--help`**（18 已写“未写 usage”）→ warn，不是文档漂移，是 CLI 自身的既有缺口。

### 2.2 4 个 fail + 1 个 warn（候选改法）

| # | 漂移 | 候选改法 |
|---|---|---|
| C1 | 18 §8.1 缺 `test` 行 | 新增一行：`| `lanc test ...` | 跑 `#[test]` 函数（`--list/--filter/--exact/--jobs/--timeout/--retry/--shuffle/--fail-fast`；断言 `assert/assert_eq/assert_ne`） | ✅ | `crates/lanc/tests/test_cmd.rs` |`；并把“子命令共 14 个”改 **15 个**、列表补 `test` |
| C2 | 计数句 14 vs 15 | 同上；建议改成“子命令共 **15** 个（其中 `termcheck` 为内部探针、未写 usage；`test` 走 `test_runner` 自身 help）”，避免再漏 |
| C3 | 长选项缺 11 个 | §8.2 补 test 选项（`--list/--filter/--exact/--jobs/--timeout/--retry/--shuffle/--fail-fast`）与 `target add --file`、`doc --out/--format`；或新增“§8.2a test 子命令选项”小节 |
| C4 | 同 C3（脚本按“help 有而 18 无”计 1 条 fail，实际 11 个选项） | 同上；补完后脚本应 0 fail |
| W1 | `termcheck` 出厂但不在 `--help` | 两选一：① 主线把它加进 `usage_text()`（改核心，请求 R-03）；② 在 18/契约里明确“内部探针，不进 help/不进契约”，脚本加白名单（需 Lead 确认口径） |

**其他观察（info / 后续）**：
- 18 §8.2 写 `--overflow-checks on|off`，`--help` 写 `--overflow-checks=on|off`。本轮脚本按“选项名”对齐（均归一为 `--overflow-checks`），未判 fail；建议 18 按 `--help` 的 `=` 写法统一，或说明两种写法都接受（需实测 `main.rs` 解析）；
- 脚本**未覆盖**：短选项（`-o`/`-g`/`-O0..-O3/-Os`/`-V`/`-h`）、各子命令级选项（`pkg lock/verify`、`target add/remove`、`audit unsafe`、`edit --script/--keys` 等）与 `lanc test --help` 全文；如需全量，可扩脚本（第二阶段）；
- `--help` 里存在少量“用法示例/错误提示”文本（如 `--run -o` 说明），按 `--[a-z]` 提取可能带出非独立选项；当前 34 个里已人工核对关键项，后续如扩 CI 建议改为“按选项行解析”。

## 3. 诊断码分诊建议（28 个“18 多出”）

`gen-diag-list.ps1 -CheckOnly` 报告 18 提到但 `codes::ALL` 没有的 28 个 token；按来源分三类（建议 Lead/主线在 18 §4 或脚本白名单中明确；`-CheckOnly` 只对“缺”失败）：

| 类别 | 数量 | 项 |
|---|---:|---|
| 正则前缀/截断（文档里是通配/家族写法，不是独立码） | 10 | `E-ABI-`、`E-ATTR-`、`E-CFG-`、`E-DOCTOR-`、`E-FORMAT`、`E-LINK-`、`E-MOD-`、`E-MOVE-`、`E-PKG-`、`E-TARGET-` |
| 工具级/审计级/包管理码（不在 `codes::ALL`；18 §4.2 已部分登记） | 11 | `E-ASM-OPERAND-UNSUPPORTED`、`E-DOCTOR-DISK`、`E-DOCTOR-NET`、`E-DOCTOR-STD`、`E-DOCTOR-TARGET-PKG`、`E-PKG-CYCLE`、`E-PKG-LOCK`、`E-PKG-MANIFEST`、`E-PKG-NAME`、`E-PKG-TOML`、`E-UNSAFE-REASON` |
| 运行期/规划/占位（需逐项确认） | 7 | `E-CAP-REVOKED`（运行期，R34 已登记、不入 `codes::ALL`）、`E-MIR-PATH-SENSITIVE`（需主线确认是否仍规划）、`E-NO-ALLOC`（18 §4.4 明确“不存在”）、`E-REPR-UNKNOWN`（同）、`E-XXX`、`W-05`、`W-XXX`（占位/示例） |

建议：
1. 18 §4.2/§4.4 把“工具级码”“运行期码”“不存在的码”“占位符”分类写清；
2. 若 `gen-diag-list.ps1` 要升级为“双向一致”检查，可加白名单/忽略正则（只读脚本改动属 `scripts/`，但既有脚本属共享；本轮未改，见 R-02/R-06）；
3. 不要为了消 extras 而把它们塞进 `codes::ALL`（会改编译器契约；需主线/Lead 决策）。

## 4. 关键证据摘录

- 属性：`KNOWN_ATTRS=27`、`UNSUPPORTED_ATTRS=11`、`effective=8`、18 表 30 行/28 名；18 计数 31/26/25/26。
- CLI：dispatched=15；18 §8.1=14；help 长选项 34 vs 18 长选项 23；`lanc --help` exit 0；`lanc test --help` exit 0；`binary_stale=False`（当次 lanc 12:41:09，最新 crate 源更早）。
- 关键字：`KEYWORDS=27`；`contract.rs` 期望 27；18 KP-01..27=27；顺序一致；规划 KP-28/29=`self`/`Self`；`dyn`/`unchecked` 不在 `KEYWORDS`。
- 诊断码：`codes::ALL=102`；18 覆盖 102/102；extras=28。

## 5. 下一步（GL-07 出口）

1. Lead 应用 §1.2/§2.2 候选修改（或授权我改 18 并评审）；A5 需确认 `#[test]` 的准确边界表述。
2. `contract-all -CheckOnly` → 0 fail；`gen-diag-list -CheckOnly` 保持 0（extras 分诊记录）。
3. 接入 `scripts/check.ps1` + CI（R-06）；之后任何新属性/新子命令/新选项漂移会被自动抓出。
4. 可选：`-Write` 生成模式、短选项/子命令选项覆盖、`--help` 行级解析（第二阶段）。

## 0.3 2026-12-24 13:2x 状态注（task-42；契约未重跑）

- 契约复核结果仍以 §0.2（12:18；lanc 11:53:00）为准：contract-all 0 fail/2 warn/5 info（R-03 termcheck；binary_stale 瞬态）、contract-bi 0 fail/1 warn/3 info（R-11）；**未重跑**（本轮只作文档归因更正）。
- **IR-42 归因（P21 `60cdf009`）**：非 R20 回归（R5 `c318feaa`+R1 `4eec1911` 既有；R18 引入依赖；R18/R19/R20 受影响；R21 `4c6c80c2` 修复已验证；IR-42 已 CLOSED_BY_REVIEW（P21b `0693c4c3`）；R20 CI success 仍 HOLD/不 backfill/不 clean）；**v26** 42/CLOSED 27/OPEN 7（P0 4）。R-03/R-11 未变；R21 重建后 binary_stale 复跑；不改 18/03/核心。

## 0.4 2026-12-24 13:27 复核（P21b 后；只读，不改 18/核心）

- `contract-all -CheckOnly` → **0 fail / 2 warn / 5 info（PASS；areas 全 PASS）**：warn=①`termcheck` 不在 `--help`（**R-03** 仍在）②`binary_stale`（lanc 12:29:00 < 最新 crate 源 13:07:25；瞬态，R22/R23 重建后复跑）；证据 `gl-07-contract-diff-2026-12-24-p21b.{md,json}`。
- `contract-bi -CheckOnly` → **0 fail / 1 warn / 3 info（PASS）**：warn=`hashmap_entries` 仅在 03 不在 18 §7（**R-11** 仍在）；证据 `gl-07-bi-contract-2026-12-24-p21b.{md,json}`。
- 状态：**IR-42 → CLOSED_BY_REVIEW（P0）**；IR-41 → CLOSED_BY_REVIEW（P1）；B04 fixed-build EXECUTED_VERIFY（限定；非 C+3）；29FI 28/1；v26 42/CLOSED 27/OPEN 7（P0 3）；R22 `a62031e6`（CI 待回填）；R20 HOLD；C+3 冻结/C+4 未定；**GL-07 未关闭**；R-03/R-11 待 Lead/设计 owner；不改 18/03/核心；不宣称 0 warn；不发布；P0 不 waiver；L2。

## 0.5 2026-12-24 17:19 复核（task-50；C+4/D171/D174 同步；只读，不改 18/核心）

- `contract-all -CheckOnly` → **0 fail / 2 warn / 5 info（PASS；areas 全 PASS）**：warn=①`termcheck` 不在 `--help`（**R-03** 仍在）②`binary_stale`（lanc 12:29:00 < 最新 crate 源 13:07:25；瞬态，待重建后复跑）；证据 `gl-07-contract-diff-2026-12-24-c4.{md,json}`。
- `contract-bi -CheckOnly` → **0 fail / 1 warn / 3 info（PASS）**：warn=`hashmap_entries` 仅在 03 不在 18 §7（**R-11** 仍在）；证据 `gl-07-bi-contract-2026-12-24-c4.{md,json}`。
- 状态：**C+4 内部候选**（pinned `7539ff37`；Windows clean VM P20b+图标 4/4；audit 24/24；29FI 28/1；readiness 4/24；**Linux clean VM/final pending**；未完成验收/非 release-ready/未发布）；**D171** BOMB-01=1.0 全清单（A）；**D174** 优化线删除/停止、不优化、默认/兼容性不变；**R-03/R-11 延后/不纳入 C+4**、待 Lead/设计 owner；binary_stale 待重建；不改 18/03/核心；不宣称 0 warn；**GL-07 未关闭**；不发布；P0 不 waiver；L2。

## 0.6 D176 状态注（task-54；契约未重跑；GL-07 未关闭；**D177 更新见 §0.7**）

- **IR-43 [P0] OPEN**（条件分支多候选 `vec_push` + 重借用 → unsound FN；R22/C+4 代码含；未修；R23 修复轮、不进 C+4）；**C+4 受影响 → 不可验收/非 release-ready/不关闭；C+4 final DEFERRED；不重打/不发布；P0 不 waiver**；**IR-44 [P2] → CLOSED_BY_REVIEW（P22b `23045dbe`；残留 2 项非阻断）**（Lead 修设计侧；docs 修 manual/README/HTML；不改 18/03/核心）；**v29** 44/CLOSED 27/OPEN 8（P0 4：IR-01/02/03/43；P1 0；P2 4：IR-28/29/35/38）；D175 恢复；R23 未启动；R20 HOLD；C+3 冻结/C+2 未动。
- 契约现状（17:19 `gl-07-*-2026-12-24-c4.*`；D176 未改代码，未重跑）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；binary_stale 待重建后复跑；**GL-07 未关闭**；不宣称 0 warn；不发布；P0 不 waiver；L2。

## 0.7 D177/v30 状态注（task-55；契约未重跑；GL-07 未关闭）

- **R23 `304ff0ab` 收口**；**IR-43 → CLOSED_BY_REVIEW（P0；P22c `7086ab0e`）**；**C+4 仍含旧 IR-43 → 冻结/不可验收/不关闭/final DEFERRED；C+5 待用户（未定）**；verify `f84899ee`：Linux clean VM **43/0/1**（rpm/E03 NOTE）+ IR-43 复现；**R24 `eb2fd0d2` 扩展回归门过/CI 待回填**（不进 C+4）；**v30 44/CLOSED 28/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；D175/D176；L1 修正（正确保守拒，非 FP；C1–C3 FN 且 R23 已修）；GAP 01..33；R20 HOLD；C+3 冻结/C+2 未动。
- 契约现状（17:19 `gl-07-*-2026-12-24-c4.*`；D177 未改契约相关代码，未重跑）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale=lanc 12:29:00 < crate 源 13:07:25，瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；binary_stale 待重建后复跑；**GL-07 未关闭**；不宣称 0 warn；不发布；P0 不 waiver；L2。

## 0.8 D178/v32 状态注（task-59；契约未重跑；GL-07 未关闭）

- **R25/R26/IR-45 收口**：IR-45 → **CLOSED_BY_REVIEW（P0；P24 `ba71e6aa`；fix=R25 `57e69437`+R26 `f646277b`；verify `cb409986`）**；R24 基线 FN 7 类（A c3/G3 g 已拒）；R26 clean（B6 26/40）；**v32 45/CLOSED 29/OPEN 7（P0 3：IR-01/02/03；P1 0；P2 4：IR-28/29/35/38）**；GAP-03/GL-11c/GAP-07/25 OPEN；R27/IR-46 已收口（D182/v34）；R20 HOLD；C+3 冻结/C+2 未动。
- **D178/C+4**：用户选 A **暂不做 C+5**；**C+4 冻结留档（含旧 IR-43/IR-45；不验收/不重打/不发布/final DEFERRED）**；R23–R26 不进 C+4；下一内部候选等 B6 40/40 或 Gate-L；C+3/C+2 不动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D178 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn；不发布。

## 0.9 D179/D180 状态注（task-61；契约未重跑；GL-07 未关闭）

- **D179**：当前范围=语言设计清单+编辑器开发清单；**Pure 保留 1.0/BOMB、慢速开发（D183）**（设计/1.0 保留；BOMB/1.0 全清单暂不修改；恢复需用户明确）；Gate-L→Gate-E 不变；编辑器纳入范围但 Gate-L 未过不写实现；C+4 冻结留档/不发布/final DEFERRED；D178 暂不做 C+5；R27/IR-46 已收口（D182/v34）；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- **D180**：更新安装统一“先卸载旧版，再安装新版”；**GAP-35 待实现/OPEN；当前安装器未改造；不写更新已实现/已支持/已验收**。
- 契约现状（未重跑；D179/D180 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.10 D182/v34 状态注（task-65；契约未重跑；GL-07 未关闭）

- **R27/IR-46**：R27 `a45b1880` 收口；**IR-46 → CLOSED_BY_REVIEW（P0；P25 `4147f146`；fix=R27；verify `9c0c12e6`+`6f808132`）**；R26 基线 FN 5 类→R27 5/5 拒（Rust E0506）；**R27 测试更正 6 拒+5 允（非 9+4；M1c 不在测试内/保守拒；q-live R26/R27 拒、Rust 允）**；**v34 46/CLOSED 30/OPEN 7（P0 8：IR-01/02/03/63/64/65/66/67；P2 4）**；**R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）**；R27 遗留 Gate/17/21 WIP 由 Lead 同步；R20 HOLD；C+3 冻结/C+2 未动。
- **C+4/D179/D180**：C+4 冻结留档/不发布/final DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；D179/D180/GAP-35 不变；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D182 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.11 D183/D184r 状态注（task-66；契约未重跑；GL-07 未关闭）

- **D183**：Pure **不永久移除**、**保留 1.0/BOMB、慢速开发**（低优先级；Gate-S 前不写实现）；当前主攻=语言+编辑器；其他线暂缓；**D184/D184r**：条件性白帽/安全测试转向（未实施；扫描/渗透/CTF/逆向应做；仅不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务；不改变当前通用 Pure/1.0/BOMB；需用户批准）；**不写已支持白帽/已纳入 1.0/不做扫描渗透/已计划攻击工具**；不写攻击工具操作细节/教程。
- **C+4/R28**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）；R27 clean（B6 27/40）；R27 遗留 Gate/17/21 WIP 由 Lead 同步；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D183/D184r 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.12 D185/D186 状态注（task-67；契约未重跑；GL-07 未关闭）

- **D185**：白帽/安全工具并入 Pure 统一系统、作为可选组件（默认不装；安装时可选；可后加/可卸；不做独立白帽 OS；不进入 TCB/默认启动/默认网络）；默认=日常/办公/通用桌面；扫描/渗透/CTF/逆向等未来应做；仅不做 DDoS/CC/DoS 直接拒绝服务攻击工具/服务；合法授权/隔离/合规；**D186 用户选 A**：可选白帽组件不列入 1.0/BOMB、不阻塞；BOMB/1.0 全清单不变；白帽工具待 Pure 系统开发阶段再写；当前未设计/未实施/未排期；**D186 动机（Kali/不是另一个 Kali/日常可用性优先）**；不写“1.0/BOMB 已含白帽/已排期/已实现/已支持白帽/不做扫描渗透/已计划攻击工具”；不写攻击工具操作细节/教程；**B7 批次重启（用户 2026-12-24 21:5x）：B6 中止于 R28/40（clean 收口 `110b9d2b` + 回填 `2876e8a7`；B6 R29–R40 不再继续；历史保留）；新批 B7 R1–R40（现 20/40=50%；R19 WIP） 启动（active/armed；B7-R1 = round 1/40；goal rounds 29–68）；****R19 收口（`aa2cdc55`；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success+回填 `6ae72c4c`；IR-63 OPEN/P0；**P28 `92502d10` 已复核：R19 部分修复；IR-63 保持 OPEN（YD 残留 FN）；v42 不变、不给 v42；verify task-75 待**；不写 R19 已复核/已关闭）；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）****；**暂停（21:4x）已由 B7 重启替代**；另行同步（不写 B7/R28/IR-47 结论）**。
- **C+4/R28**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；R28/IR-47 已收口（D188/v36；IR-47 CLOSED_BY_REVIEW；R28 clean；P26 更正）；R27 clean；R27 遗留 Gate/17/21 WIP 由 Lead 同步；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D185/D186 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.13 D188/v36 状态注（task-70；契约未重跑；GL-07 未关闭）

- **R28/IR-47**：R28 clean；IR-47 → CLOSED_BY_REVIEW（P0；fix=R28 `110b9d2b`；P26 `80d14220`；**verify task-69 最终 `cbe92808`+措辞补充 `bc8be7b6`（D188 `08779060` 对齐）**）；R27 FN 8 例（+2 额外）→ **R28 8/8+2/2 拒**（Rust 8/8 E0506）；R28 测试 7+3；`borrow_soundness` 70/70；总 1802；门 834.9s/1802/0/6/146+QEMU 8/8；CI `51592276033` success+回填 `2876e8a7`；**P26 更正**：R1 旧 z（带 q）R27 拒/R28 允/Rust 带 q 拒（无 q 三者允；不能断言 R27 旧 z 为 rustc FP）；Q5b/条件元素旧 z 三者均拒；Q4b else y 补测 0→1（不在测试内）；**v36 47/CLOSED 46/OPEN 7（P0 3）**；**B6 中止 R28/40 → B7 R1–R18 已完成（20/40=50%；R19 WIP）（B7-R1=1/40；R19 收口（`aa2cdc55`；CI `51700005618` success+回填 `6ae72c4c`；IR-63 OPEN/P0；未独立复核；P28 已复核（R19 部分修复；IR-63 保持 OPEN；YD 残留 FN；v42 不变、不给 v42）；verify task-75 待）；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+），不写 B7 R19+ 结果）**。
- **C+4/D185/D186/D179/D180**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28；D178 C+5=A）；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞；D179/D180/GAP-35 保留；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D188 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.14 D189→D190/P27/v42 状态注（task-73；契约未重跑；GL-07 未关闭）

- **B7 R1–R18**：已提交/门/CI/回填（P27 已复核通过；verify task-72 待）；20/40=50%；R5/R6/R9 无新 P0；15 轮 P0 候选 **IR-48..62 CLOSED_BY_REVIEW（P0；P27 `b4dd78e5`）**（P27 已复核关闭；verify task-72 待；均未复核/未关闭）；**v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4）**；R18 `9cc3add2`/门 786.7s/1820/0/6/146+QEMU 8/8/CI `51694150486` success+回填 `79509520`/`borrow_soundness` 88/88；**B6 中止 R28/40；B7 R1–R18 收口 20/40=50%；R19 收口（`aa2cdc55`；CI `51700005618` success+回填 `6ae72c4c`；IR-63 OPEN/P0；未独立复核；P28 已复核（R19 部分修复；IR-63 保持 OPEN；YD 残留 FN；v42 不变、不给 v42）；verify task-75 待）；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）（不写 B7 R19+）；余 18 轮；P27 已复核关闭；verify task-72 待**；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **C+4/D185–D186/D179–D180**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R19；D178 C+5=A）；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞；D183/D184r、D179/D180/GAP-35 保留；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D189 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.15 D191/D197 状态注（task-76；契约未重跑；GL-07 未关闭）

- **R19 收口**：`aa2cdc55`；门 1144.4s/1821/0/6/146+QEMU 8/8；CI `51700005618` success+回填 `6ae72c4c`；`borrow_soundness` 89/89；总 1821；**IR-63 OPEN/P0**（动态下标 `&mut *vec_get(v, i)` 重借用未挂容器事实；未关闭；**P28 `92502d10` 已复核：R19 部分修复；**IR-63 保持 OPEN（YD 残留 FN）**；v42 不变、不给 v42；verify task-75 待**）；**v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）**；**B7 23/40=57.5%；R20 WIP 未审（`check.rs`+`borrow_soundness.rs`；必做 YD；不写 R20+）；D197 恢复 R20–R40**；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **D193–D198**：设计口径/未实现/未冻结；双启动双模式；Ethernet/WiFi/蓝牙 1.0 Must（有限 HCL）；2D/软件基线必做、GPU U4 可选；设计 26/27 v0.1；D197 清单审计/其他 AI 恢复；不宣称已支持/已实现/已冻结。
- **C+4/D185–D186/D179–D180**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R19；D178 C+5=A）；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞；D183/D184r、D179/D180/GAP-35 保留；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D191/D197 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.16 D199 状态注（task-79；契约未重跑；GL-07 未关闭）

- **R20 收口**：`e59bfca9`；门 991.7s/1822/0/6/146+QEMU 8/8；R20 CI **`51723172241` success（12:28）**；R20 backfill `cfa85843` 已落；IR-64 复核通过（P29）；R20 未 clean/未复核关闭；**IR-64 OPEN/P0**（`&mut` 容器参数元素借用漏挂容器事实；未关闭）；**IR-63 保持 OPEN**（R19 部分修复；R20 补 YD；R19/IR-64 复核通过（P29）；R20 未 clean/未复核关闭；P29 复核通过（IR-64 未关闭）；R20 backfill `cfa85843` 已落；R21–R24 待）；**v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）**；B7 **20/40=50%**；R21–R24 待（未到齐；不写 R21+）；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **D180/task-62 `1f793719`**：语言侧安装器更新流程（Inno/tar/deb-rpm；GAP-35 OPEN；clean VM 未跑；便携 zip 未改；语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布）；**D193–D198 保留**（设计 26/27 v0.1 未实现/未冻结）。
- **C+4/D185–D186/D179–D180**：C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186 白帽可选组件不列入 1.0/BOMB、不阻塞；D183/D184r、D179/D180 保留；R20 HOLD；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2。
- 契约现状（未重跑；D199 未改契约相关代码）：contract-all **0 fail/2 warn/5 info**（R-03 termcheck；binary_stale 瞬态）；contract-bi **0 fail/1 warn/3 info**（R-11）；R-03/R-11 延后；**GL-07 未关闭**；不宣称 0 warn。

## 0.17 D200/P29 状态注（task-80；契约未重跑；GL-07 未关闭）

- R20 测试 **10 拒+5 允**（非 9+5；含 G5+YD×3；G7 补测拒、不在测试）；**G5 回归非新 FN**；**IR-64 真新 FN=F1/F3/F4/G4/G6/G7/G8**；YD 属 IR-63；IR-64 复核通过（P29；未关闭）；**IR-63/IR-64/IR-65/IR-66/IR-67 保持 OPEN；不预判 v42**；**R20 CI `51723172241` success**；**R20 backfill `cfa85843` 已落；R21–R24 待**；R20 未 clean/未复核关闭；v42 不变；R21–R24 未到齐（不写 R21+）；C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180 保留；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.18 D201 状态注（task-81；契约未重跑；GL-07 未关闭）

- **R21 `52274c2c`/IR-65 OPEN/P0**；**R22 `f5dea3b0`/IR-66 OPEN/P0**（Q2g/Q2k R21=0→R22=1；Q2b/Q2o 保持拒；4 允；测试 4+4；R22 报告 Q2g/Q2j/Q2k 口径细化；Q2j or-pattern Man 解析不支持（`|` E-PARSE-TOKEN）；不新开 IR）；P29 R21/R22 复核通过（未 commit；等 R23–R24）；**v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）**；**IR-63/64/65/66 保持 OPEN；不预判 v42**；**B7 23/40=57.5%**；**R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）**；**GAP-03/GL-11c/GAP-07/25 仍 OPEN；B7 轮次≠GAP-03/Gate-L 完成**。
- **保留**：D200（R20 10+5/G5 回归/G7 补测/IR-64 真新 FN 7/R20 CI `51723172241`+回填 `cfa85843`/R20 未 clean/未复核收口）；D199/task-62（D180 `1f793719`；GAP-35 OPEN）；D193–D198/设计 26/27；C+4 冻结/DEFERRED（含旧 IR-43/IR-45/IR-46/IR-47；不含 R23–R28/B7 R1–R20；D178 C+5=A）；D185/D186、D183/D184r、D179/D180；C+3 冻结/C+2 未动；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.19 D202 / verify `e7b5dd40` 追加（task-81 WIP；2026-12-25 14:0x；仍不提交）

- R21/IR-65 真新 FN 4=N3/M1/M4/M3；N6/N7 亦修；N5 R18/R19 允→R20/R21 拒；M5/M7/M10/M11 允；Rust 9 拒+3 允；M5 Rust E0502 更正；R22/IR-66 Q2g/Q2k 新；Q2b/Q2o 回归；Q2j or-pattern Man 解析不支持（E-PARSE-TOKEN）；Rust 4 拒+4 允；Q2o Rust E0506 更正；矩阵 225/225；R-12 11/11；B7 54/54；P29 R21/R22 复核通过（未 commit）；IR-63/64/65/66 保持 OPEN；v42；R22 CI `51735550568` R22 CI attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 CI/回填完成；R22 未 clean/未独立复核；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；不预判 v42；不写关闭/R23+；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.20 D206 状态注（task-81；契约未重跑；GL-07 未关闭）

- D205 解除；全部 AI 恢复；R22 CI/回填完成：attempt1 `51735550568` P-18 偶发 failure；重跑 `78ec2668` run `51736958315` success（4/4；linux-full 绿）；回填 `97328c74`；R22 未 clean/未独立复核；R21 回填 `78ec2668`；IR-63/64/65/66/67 OPEN；v42；B7 23/40=57.5%；R23 收口（IR-67 OPEN；未 clean/未复核）；R24 待（不写 R24+）；不预判 v42；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.21 D208/D209 状态注（task-81 后续批；2026-12-25 18:0x；契约未重跑；GL-07 未关闭）

- R23 `2f5aae87`/IR-67 OPEN/P0（枚举 payload 聚合含 `&mut` 经 `match` 取出后别名事实丢失；R1f/R2c/R2d R22=0→R23=1；R2b 保持拒；R1b/R2e/R2f/R7 允；测试 4+4；borrow 93/1825；门 969.2s/1825/0/6/146+QEMU 8/8；CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`/回填 `1866879a` 已完成；R23 未 clean/未独立复核；P29 复核通过未 commit）；v42 67/CLOSED 46/OPEN 12（P0 8：IR-01/02/03/63/64/65/66/67；P2 4；P0 29/21 闭）；IR-63/64/65/66/67 保持 OPEN；不预判 v43；B7 23/40=57.5%；R24 待（不写 R24+）；D208/D209：task-63 `202c1efe`/`db5c04d3` 干净树六套 PASS（Inno 104P/0F、inno-smoke 36/0、interrupt 31/0、tar 57/0、upgrade 91/0、deb/rpm 53/0；自复验非独立）；clean-env ENV_BLOCKED；D180 语言侧 `1f793719` 已实现（D209）；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布；D208/D207/D206/D202/D201/D200/D199/task-62、D193–D198、C+4/C+5、D185/D186 保留；不发布/P0 不 waiver/L2。 GL-07 未关闭。

## 0.22 D210 / verify `ab50b797` 追加（task-81 后续批 WIP；2026-12-25 18:3x）

- R23 真新 FN 3=R1f/R2c/R2d；R2b 回归；R9/R10 保持拒（R10 Rust rc0 隐式重借用，Man 保守）；R1b/R2e/R2f/R7 允；Rust 5 拒+5 允；矩阵 55×R18–R23=330/330；R-12 11/11；R23–R28 回归；B7 54/54；R23 CI `51768314744` success（4/4；仅 ci）；回填 `1866879a`；R23 CI/回填完成；R24 待；IR-63/64/65/66/67 OPEN/v42；不预判 v43；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.23 D212/D213/D214 状态注（task-84；2026-12-25 18:4x；契约未重跑；GL-07 未关闭）

- **P29 `bfd6d234` 已落库；independent_commit=P29；task-77 完成**；**IR-63/64/65/66/67 → CLOSED_BY_REVIEW**；**v43 67/OPEN 7（P0 3；P2 4）；closed 52（51+CWL 1）；FIXED 4/PARTIAL 4；P0 29/26 闭**；B7 23/40=57.5%；R23 未 clean/未独立复核；不预判 v44；R24–R28 另派 P30（R24 仅 check.rs+borrow_soundness WIP）；不发布/P0 不 waiver/L2；GL-07 未关闭。

## 0.24 D215/P30 状态注（task-84；2026-12-26 16:0x；契约未重跑；GL-07 未关闭）

- P30（B7 R24–R29）并行启动（D215）：R24 `b5a4e039`/IR-68 候选、R25 `d8245cf9`/IR-69 候选、R26 `f2c2bc48`/IR-70 候选、R27 `3ac30fc1`/IR-71 候选、R28 `16162997`/IR-72 候选（P0 候选；待 Lead 登记/P30 复核；未关闭）；R29 `8275d8d7` 为 R27/IR-71 近似修正（FP；不新增 IR；R30 残留 R1/P16；R30–R40 未跑）；测试各 4+4；borrow 94→99/总 1826→1831；门 982.7/819.1/865.8/974.5/939.2/906.3s；CI `51773760666`/`51778422827`/`51782728167`/`51788558705`/`51794124338`/`51799130362` success；回填 `ecf36a01`/`d3a95651`、`599c05a4`、`7a6c7436`、`ca367533`、`5e81e9d2`、`2acacf4b`；**B7 归档 29/40=72.5%（R30–R40 未跑）**；R24–R29 未 clean/未独立复核；**v43 不变（67/OPEN 7；P0 3；P2 4；closed 52；P0 29/26 闭）；不预判 v44**；P30 independent task-82/verify task-83 进行中；**B8 主线并行（R20 WIP 未审；不碰；B8 结果/候选不属本批）**；D208–D215、task-63、D180（语言侧 `1f793719` 已实现；clean VM/编辑器/独立复核未完成；便携 zip 代码已实现（task-88 `0a999265`+`58256df1`；本机 fixture 157/0、25/0、19/0；旧 F2P 58/99；独立 verify task-89 通过（`d89db2aa`）；真实 zip/clean VM/编辑器未验）；GAP-35 OPEN；不写已验收/已支持/已发布）、D207/D206/D202/D201/D200/D199/task-62、D193–D198、C+4/C+5、D185/D186 保留；不发布/P0 不 waiver/L2。 GL-07 未关闭。

## 0.25 D219/D220 P30 收口/v44 + B8/P31 状态注（task-87；2026-12-26 17:0x；契约未重跑；GL-07 未关闭）

- task-87：D219/D220 恢复；P30 收口（IR-68..72 → CLOSED_BY_REVIEW；v44 72/OPEN 7（P0 3；P2 4）；closed 57（56+CWL 1）；P0 34/31 闭；B7 归档 29/40）；B8 22/40=55%（R22 收口；P31 时点 21/40）（R1–R21 收口；R21 `0215873d`/回填 `e53004f3`/门 859.8s/1852/CI `51921479878` success/borrow 120；R22–R40 恢复）；P31 = B8 R1–R21 复核/verify（独立 `39d51f37`/verify `8af31022` 复核通过；IR-73..77 候选 P0 待 Lead 登记/收口；v44 不变；R22+ 不入批；不预判 v45）；教程 v0.3.2（Lead `76e09be5`；`@` 仅 3.2–3.3/FAQ/附录；普通示例无 `#[panic_handler]` 开头；附录 H；旧 v0.3.0/v0.3.1 作废）；HTML 254,082/`6f814e0a…`@16:32:30；归档 27；`-v032`：示例 34/34、完整块 11/11、片段清单 39（模板 28/28）；D180 语言侧 `1f793719` 已实现（GAP-35 OPEN；不写已验收/已支持/已发布）；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.26 D221 P31 收口/v45 状态注（task-87；2026-12-26 17:5x；契约未重跑；GL-07 未关闭）

- D221 P31 收口：B8 R1–R21；IR-73..77 → CLOSED_BY_REVIEW（P0；fix R1–R5）；v45 77/OPEN 7（P0 3；P2 4）；closed 62（61+CWL 1）；P0 39/36 闭；independent `39d51f37`/verify `8af31022`（3762/3762；R-12 11/11×21；borrow 100–120；Rust 54=29 拒+25 允；21/21 CI success；R8 rerun `51887151721`）；R21 S6→R22 `0b2b508c`（不入 P31；R22 回填 `0cc293a6`；P32 继续）；B7 归档 29/40；B8 22/40=55%（R22 收口；P31 时点 21/40）；P32=B8 R22–R31（另批；不预判 v46）；证据 `p31-closure-b8-r1-r21-v45-2026-12-26.md`；教程 v0.3.2（Lead `76e09be5`；HTML 254,082/`6f814e0a…`@16:32:30；归档 27；本批不改教程/桌面 HTML）；D180 语言侧 `1f793719` 已实现（GAP-35 OPEN；不写已验收/已支持/已发布）；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.27 D223/D224 状态注（task-87 后续；2026-12-26 18:4x；契约未重跑；GL-07 未关闭）

- D223/D224：IR-78 [P0] OPEN（R24 发现：`v: Vec<&mut T>` 元素字段接收者 `v[0].r.bump(p.b)` X1–X7 R21–R24 允 vs Rust 拒；R21 lowering 自动重借用对 Vec 元素字段未解析到元素根；P31 未覆盖 Vec 元素接收者（覆盖缺口记录；P31/v45 结论不变）；R25 预期修；不预判 v47）；v46 78/OPEN 8（P0 4：IR-01/02/03/78；P2 4；closed 62（61+CWL 1）；P0 40/36 闭）；R23 收口（`57fa1a0d`/回填 `14d14073`；门 884.0s/1854；CI `51931952350` success；borrow 122；B8 23/40=57.5%）；R24 WIP `61d953a9`（Vec 元素字段读后读根 FP；发现 IR-78；R25 残留；borrow 123/1855；门运行中；不写结果）；R25 WIP 预期修 IR-78+W1/W2/B4/D5；P32=B8 R22–R31（R22/R23 已复核；R24 复核中）；task-89 独立 verify 通过（`d89db2aa`：157/0、25/0、19/0；旧 F2P 58/99；manual 5/5）；GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/`6f814e0a…`/归档 27/27 MATCH；D180 语言侧 `1f793719` 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.28 D225–D227 状态注（task-87 后续；2026-12-26 19:3x；契约未重跑；GL-07 未关闭）

- D225–D227：R24 收口（61d953a9/d66a1d90；门 975.6s/1855；CI 51935210961 success；borrow 123；B8 24/40=60%；Vec 元素字段读后读根 FP；发现 IR-78）+ D226 更正（W1/W2/B4 Rust E0503 拒；R25 不改允）；R25 收口（bfcb0c29/回填 78a162c4；门 1059.0s/1856；CI 51937899340 success；borrow 124；l-mir/lower.rs+borrow；B8 25/40=62.5%）；IR-78 → CLOSED_BY_REVIEW [P0]（D227；X1–X7 改拒；X8 保持；Z11 保守；Z3/Z4 保守 FP→R26+；W1/W2/B4/D5 保持拒；无新 FN；verify 55b2040d 125/125；P32c 80b1e129；P31 覆盖缺口记录/P31/v45 不变）；v47 78/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 63；P0 40/37 闭）；R26 WIP（不写结果）；R27–R31 待；P32=B8 R22–R31（R22–R25 已复核/verify）；不预判 v48；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.29 D228 状态注（task-87 后续；2026-12-26 19:5x；契约未重跑；GL-07 未关闭）

- D228：IR-79 [P0] OPEN（R26 发现数组元素接收者 FN：a[0].r.bump(p.b) X1/X2/X5/X6/X7 R25 允→R26 保守收口改拒；X3/X4 Rust 允但 R26 拒（保守 FP）；Z3/Z4 仍保守 FP→R27+；R27+ 根解析；R26 无其它新 P0；不预判 v49）；v48 79/OPEN 8（P0 4：IR-01/02/03/79；P2 4；closed 63；P0 41/37 闭）；R26 WIP 31282152（门运行中；不写结果；B8 25/40；R27–R31 待）；R25 收口 bfcb0c29/回填 78a162c4（门 1059.0s/1856；CI 51937899340 success；borrow 124；B8 25/40=62.5%）；R24 收口 61d953a9/回填 d66a1d90（门 975.6s/1855；CI 51935210961 success；borrow 123；B8 24/40）；IR-78 → CLOSED_BY_REVIEW [P0]（D227；verify 55b2040d；P32c 80b1e129；Z3/Z4 保守 FP→R26+；P31 覆盖缺口）；v47 78/OPEN 7（D227 时点）；P32=B8 R22–R31（R22–R25 已复核/verify；R26 复核待；R27–R31 待）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.30 D229/D230 状态注（task-87 后续；2026-12-26 20:0x；契约未重跑；GL-07 未关闭）

- D229/D230：R26 收口（31282152/回填 1976aece；门 1010.6s/1858；CI 51941099709 success；borrow 126；B8 26/40=65%；数组元素字段引用读 FP 修复 A1–A4/A10b；发现 IR-79 并保守收口；R26 无其它新 P0）；IR-79 → CLOSED_BY_REVIEW [P0]（D230；X1/X2/X5/X6/X7 R25 允→R26 拒；X8/Z6 保持拒；Z1/Z2/Z5 允；结构体保持；X3/X4/Z3/Z4 保守 FP→R27+；verify 28220d81（50/50；R-12 11/11；borrow 126/126；Rust 25=9 拒+16 允）；independent P32d 4bafb40d；P31/v45、P32c/v47 不变）；A10 更正（A10 if 形态 R25/R26 均允（0→0）；实际变化=A1–A4+array_plain_field（A10b）；A8/A9/A11 保持拒；R26 报告已加 Lead correction）；v49 79/OPEN 7（P0 3：IR-01/02/03；P2 4；closed 64（63+CWL 1）；P0 41/38 闭）；R27 WIP（不写结果）；R28–R31 待；P32=B8 R22–R31（R22–R26 已复核/verify）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.31 D231/D232 状态注（task-87 后续；2026-12-26 20:5x；契约未重跑；GL-07 未关闭）

- D231/D232：R27 收口（eae13d3c/回填 cccdeabd；门 1110.5s/1859；CI 51944234368 success；borrow 127；B8 27/40=67.5%；结构体/元组字段 Vec 元素字段读 FP 修复；R27 无新 IR；P32e b86b0f0f/verify ac7b6276）；X3/X4 区分（Vec X3/X4 拒且 Rust E0502/E0499 拒，一致非 FP；array X3/X4 才保守 FP；Z3/Z4 保守 FP→R28+；IR-79 不重开）；R28 收口（298aac98/回填 ba536795；门 941.6s/1860；CI 51947287062 success；borrow 128；元素接收者+纯标量/字面量实参 Z3/Z4 FP 收口；VZ1–VZ7/AZ1–AZ3 R27 拒→R28 允；X1/X2/X5/X6/X7 保持拒；array X3/X4 保守 FP→R29+；零实参/结构体保持；R28 无新 IR；P32f 8a39e30a；R28 verify 完成 `32a30c62`（54/54；Rust 27=14 拒+13 允；borrow 128/128；B8 171/B7 175 0 diff）；B8 28/40=70%）；R29 WIP（不写结果）；R30–R31 待；P32=B8 R22–R31（R22–R28 已复核）；v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38 闭）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.32 D233–D235 状态注（task-94；2026-12-26 22:0x；契约未重跑；GL-07 未关闭）

- D233–D235：D233 暂停（用户 21:0x；B8 在 R29 收口后暂停）；D234 重启 40 轮（用户 21:1x；scheduled tasks 0；旧 B8 goal paused；B8 归档 29/40；新批 B9 R1–R40；台账 mainline-40-rounds-2026-12-26-b9.md）；D235 恢复（用户 21:55；新 goal active/armed 自动续跑 B9 R1–R40）；R29 收口 78d71113/回填 00fd1cdf（门 928.0s/1861；CI 51950369896 success；borrow 129；重借用局部 r=&mut *w.r 后二元/调用/聚合读根 FP；R1/R5/R6/Q7 允；R2/R3/R4/R7 拒；array X3/X4 FP→R30+；Vec X3/X4 非 FP；Z3/Z4 已允；R29 无新 IR；P32g 3fc06e4c）；P32 归档：R22–R29 已复核（P32a–P32g）；R29 verify 完成（`f1df908c`）；R30–R31 未跑；**P32 终稿/归档完成（independent `91d2d834`/verify `f1df908c`；R22–R29 归档复核通过；task-90/91 完成）**；R30–R31 未跑；独立 P32 暂停注记 0b2e94d0；B9-R1 收口 f2b1c0c0/回填 ed41b771（门 943.3s/1862；CI 51953235872 success；borrow 130；重借用局部跨根祖先事实 FP：S4/S5/S6 允；T1–T5 拒；S1/S2/S3/S8/S9 允；S7 嵌套重借用+array X3/X4 仍 FP→B9-R2+；无新 IR；B9 1/40）；B9-R2 WIP（不写结果）；B9-R3–R40 待；P33=B9 R1–R10（independent task-92；verify task-93）；v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38 闭）；不预判 v50；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.33 D237 状态注（task-95；2026-12-26 23:0x；契约未重跑；GL-07 未关闭）

- D237：B9-R2 收口（7fa90759/回填 e958ce17；门 827.5s/1863；CI 51961728155 success；borrow 131；嵌套重借用 r2=&mut *r（B7-R3 字段续借豁免）FP 修复：S7/S7b/S7c/S7e/S7f 允；S7d/S7g 拒；B7-R3 容器整体借用保持拒；array X3/X4 FP→B9-R3+；Vec X3/X4 非 FP；无新 IR；S7 已收口；B9 2/40=5%）；P33b 36116c04（B9-R2 复核通过；S7e/S7f 更正；无新 IR）；P33：R1 复核/verify（P33a b0933123/verify 680605c7；44/44）；R2 复核（P33b）；R2 verify 待（按实际；task-93）；R3–R10 待；B9-R3 收口；B9-R4 WIP（不写结果）；R5–R40 待；v49 不变（79/OPEN 7；P0 3；P2 4；closed 64；P0 41/38 闭）；不预判 v50；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.34 D238 状态注（task-95；2026-12-26 23:1x；契约未重跑；GL-07 未关闭）

- D238：IR-80 [P0] OPEN（B9-R3 发现循环回边字段引用读+根 FN；M4/N4/N8/P1/P2/P3/P4 B9-R2 允→R3 拒；Rust E0503；loop_uses_any 可达表保守收口；R4+ 根解析；R3 无其它新 P0；未关闭；不预判 v51）；v50 80/OPEN 8（P0 4：IR-01/02/03/80；P2 4；closed 64（63+CWL 1）；P0 42/38 闭）；B9-R3 收口 b127669d/回填 1c54e2e1（门 862.9s/1864；CI 51964280244 success；borrow 132；M4/N4/N8/P1/P2/P3/P4 旧允→拒；N2/N7/M3/N9/P5/M1 保持允；N3/N5/N6 保持拒；array X3/X4 仍 FP→B9-R4+；Vec X3/X4 非 FP；S7 已收口；B9 3/40=7.5%）；B9-R4 WIP（不写结果）；R5–R40 待；P33：R1 复核/verify（P33a b0933123/verify 680605c7；44/44）；R2 复核（P33b 36116c04）；R3 复核/verify 进行中；R4–R10 待；不预判 v51；B9-R2 收口保留（7fa90759/回填 e958ce17；门 827.5s/1863；CI 51961728155 success；borrow 131）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.35 D239 状态注（task-95；2026-12-26 23:3x；契约未重跑；GL-07 未关闭）

- D239：IR-80 → CLOSED_BY_REVIEW [P0]（B9-R3 b127669d/回填 1c54e2e1；verify 6c31c0c9；independent P33c b1ff8601；M4/N4/N8/P1/P2/P3/P4 改拒；N2/N7/M3/N9/P5/M1 保持允；N3/N5/N6 保持拒；loop_uses_any 保守收口；IR-78/IR-79 保持 CLOSED；array X3/X4 仍 FP→B9-R5+；Vec X3/X4 非 FP；R3 无其它新 P0）；v51 80/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 64；CWL 1；closed 65（64+CWL 1）；P0 42/39 闭；计数更正 6a9bebe5）；B9-R3 收口 b127669d/回填 1c54e2e1（门 862.9s/1864；CI 51964280244 success；borrow 132；B9 3/40=7.5%）；B9-R4 WIP 22bf0702（经 &mut 引用字段赋值 w.r.a=9/+= 不再要求 let mut w；R21 S4 更正；门/CI 待回填；不写 R4 结果）；R5–R40 待；P33：R1 复核/verify（P33a b0933123/verify 680605c7；44/44）；R2 复核/verify（P33b 36116c04；verify 6c31c0c9：32/32）；R3 复核/verify（P33c b1ff8601；verify 6c31c0c9：38/38）；R4–R10 待；不预判 v52；B8 归档 29/40/P32 归档完成（R22–R29；R29 verify f1df908c）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.36 D240/D241 状态注（task-96；2026-12-27 00:0x；契约未重跑；GL-07 未关闭）

- D240/D241：B9-R4 收口 4/40（22bf0702/回填 14d14947；门 825.4s/1865；CI 51967012510 success；borrow 133；经 &mut 引用字段赋值 w.r.a=9/+= 不再要求 let mut w（FP；R21 S4 报告更正；l-hir check.rs behind_shared+Field/Index mutability）；A1–A6/B3/B5/B6/B8/B10 允；B1/B2/C2 拒；R4 无其它新 P0；无新 IR；array X3/X4 仍 FP→B9-R5+；Vec X3/X4 非 FP）；P33d f2c34043/verify 67f53b0e（B9-R4 复核/verify 通过；38/38；A1–A4/B5/B8 6 FP 修；B3/B6 R3 已允（R4 报告行过宽；verify 观察）；B10/A5/S7 允；B1/B2/C2/E1 拒（E-ASSIGN-IMMUTABLE；Rust E0594/E0384）；M4 拒（IR-80）；Rust 19=6 拒+13 允（Vec X4 未重编；R3 Rust E0499）；R3/R2/R1 探针、B8 171、B7 175 0 diff；B9-R4 无新 IR；P33d 23:32 通过）；B9-R5 WIP（不写结果）；R6–R40 待；v51 保持（80/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 64；CWL 1；closed 65（64+CWL 1）；P0 42/39 闭；IR-78/IR-79/IR-80 CLOSED）；P33 R1–R4 复核/verify；R5–R10 待；不预判 v52；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

- D241 补：P33d 诚实边界——独立全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify 67f53b0e 覆盖；B9-R4 复核/verify 通过（P33d f2c34043/verify 67f53b0e；38/38；A1–A4/B5/B8 6 FP 修；B3/B6 R3 已允（R4 报告行过宽）；B1/B2/C2/E1 拒（E-ASSIGN-IMMUTABLE）；array X3/X4→B9-R5+；Vec X3/X4 非 FP；M4 拒（IR-80）；Rust 19=6 拒+13 允；无新 IR）；B9 4/40；B9-R5 WIP；v51 保持；不预判 v52；教程/HTML 不变；GAP-35 OPEN。

## 0.37 D242 状态注（task-96；2026-12-27 00:0x；契约未重跑；GL-07 未关闭）

- D242：IR-81 [P0] OPEN（B9-R5 发现经共享引用调 &mut self/写 &mut 字段 FN；D1/E1/E3b/F1/F6/E2/E3 B9-R4 允→R5 拒；Rust E0596/E0594；behind_shared_ref/vec_index_immutable 保守收口；R6+ 根解析；R5 无其它新 P0；未关闭；不预判 v53）；v52 81/OPEN 8（P0 4：IR-01/02/03/81；P2 4；CLOSED_BY_REVIEW 64；CWL 1；closed 65（64+CWL 1）；P0 43/39 闭）；B9-R5 WIP 8275f102（门运行中；未收口/未复核；B9 4/40→收口后 5/40 按实际；不写 R5 结果）；R6–R40 待；array X3/X4 仍 FP→B9-R6+；Vec X3/X4 非 FP；P33：R1 复核/verify（P33a b0933123/verify 680605c7；44/44）；R2 复核/verify（P33b 36116c04；verify 6c31c0c9：32/32）；R3 复核/verify（P33c b1ff8601；verify 6c31c0c9：38/38）；R4 复核/verify（P33d f2c34043/verify 67f53b0e：38/38；P33d 诚实边界：独立全量 B8/B9 gate 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify 覆盖）；R5 待（P33e）；R6–R10 待；不预判 v53；B9-R4 收口/复核/verify 保留（22bf0702/回填 14d14947；门 825.4s/1865；CI 51967012510 success；borrow 133；R21 S4 更正；P33d/verify 67f53b0e；38/38；A1–A4/B5/B8 6 FP 修；B3/B6 R3 已允（R4 报告行过宽；已更正）；B1/B2/C2/E1 拒（E-ASSIGN-IMMUTABLE）；M4 拒（IR-80）；Rust 19=6 拒+13 允；无新 IR）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.38 D243 状态注（task-96；2026-12-27 00:0x；契约未重跑；GL-07 未关闭）

- D243：IR-81 → CLOSED_BY_REVIEW [P0]（B9-R5 8275f102/回填 33bed442；verify 33b3cd11；independent P33e a9aada7b；D1/E1/E3b/F6/F1/E2/E3 改拒；D2/D3/D4/E4/E5/E6/E7/E8/F3/F4/F5 保持允；B1/B2/C2/E11 保持拒；Rust E0596/E0594；behind_shared_ref/vec_index_immutable 保守收口；IR-78/IR-79/IR-80 保持 CLOSED；array X3/X4 仍 FP→B9-R6+；Vec X3/X4 非 FP；R5 无其它新 P0）；v53 81/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 65；CWL 1；FIXED 4；PARTIAL 4；closed 66（65+CWL 1）；P0 43/40 闭）；B9-R5 收口 8275f102/回填 33bed442（门 791.0s/1866；CI 51969817624 success；borrow 134；B9 5/40=12.5%）；B9-R6 WIP（不写结果）；R7–R40 待；P33：R1–R5 复核/verify（P33e a9aada7b/verify 33b3cd11；0 diff=verify；independent 全量重扫未完成，不作 0 diff 声明）；R6–R10 待；不预判 v54；B9-R4 收口/复核/verify 保留（22bf0702/回填 14d14947；门 825.4s/1865；CI 51967012510 success；borrow 133；P33d f2c34043/verify 67f53b0e；38/38；B3/B6 R3 已允（R4 报告行过宽；已更正）；无新 IR）；B8 归档 29/40/P32 归档完成（R22–R29；R29 verify f1df908c）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.39 D244 状态注（task-96；2026-12-27 00:1x；契约未重跑；GL-07 未关闭）

- D244：IR-82 [P0] OPEN（B9-R6 发现经共享引用字段显式 &mut *s.r/*s.r=… FN；H1/H2/H3/H5/H11/I6 B9-R5 允→R6 拒；Rust E0596/E0594；I2 R5 已拒更正；deref_behind_shared 保守收口；R7+ 根解析；R6 无其它新 P0；未关闭；不预判 v55）；v54 82/OPEN 8（P0 4：IR-01/02/03/82；P2 4；CLOSED_BY_REVIEW 65；CWL 1；closed 66（65+CWL 1）；P0 44/40 闭）；B9-R6 WIP 0ca19b69（门运行中；未收口/未复核；B9 5/40→收口后 6/40 按实际；不写 R6 结果）；R7–R40 待；array X3/X4 仍 FP→B9-R7+；Vec X3/X4 非 FP；P33：R1 复核/verify（P33a b0933123/verify 680605c7；44/44）；R2 复核/verify（P33b 36116c04；verify 6c31c0c9：32/32）；R3 复核/verify（P33c b1ff8601；verify 6c31c0c9：38/38）；R4 复核/verify（P33d f2c34043/verify 67f53b0e：38/38；B3/B6 R3 已允（R4 报告行过宽；已更正））；R5 复核/verify（P33e a9aada7b/verify 33b3cd11；P33e 诚实边界：independent 全量 B8/B9 探针重扫未完成（不作 0 diff 声明）；0 diff 由 verify 覆盖）；R6 待（P33f）；R7–R10 待；不预判 v55；B9-R5 收口保留（8275f102/回填 33bed442；门 791.0s/1866；CI 51969817624 success；borrow 134；IR-81 → CLOSED_BY_REVIEW；v53 保持 81/OPEN 7；closed 66；P0 43/40）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.40 D246 状态注（task-96；2026-12-27 00:2x；契约未重跑；GL-07 未关闭）

- D246：IR-82 → CLOSED_BY_REVIEW [P0]（B9-R6 0ca19b69/回填 25e428a3；verify bdf438a5；independent P33f 9376e426；H1/H2/H3/H5/H11/I6 改拒；I2 R5 已拒更正；deref_behind_shared 保守收口；B7 66 一个 reject→reject 诊断变化（E-BORROW-CONFLICT→E-ASSIGN-IMMUTABLE；分类不变）；array X3/X4 仍 FP→B9-R7+；Vec X3/X4 非 FP；R6 无其它新 P0；P33f 诚实边界：独立全量 B8/B9 探测重扫未完成（不作 0 diff 声明）；0 diff 由 verify bdf438a5 覆盖）；v55 82/OPEN 7（P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；FIXED 4；PARTIAL 4；closed 67（66+CWL 1）；P0 44/41 闭）；B9-R6 收口 6/40（0ca19b69/回填 25e428a3；门 810.9s/1867；CI 51972248274 success；borrow 135；B9 6/40=15%）；B9-R7 WIP（不写结果）；R8–R40 待；P33：R1–R6 复核/verify 完成（P33f 9376e426；诚实边界）；R7–R10 待；不预判 v56；B9-R5 收口保留（8275f102/回填 33bed442；门 791.0s/1866；CI 51969817624 success；borrow 134；IR-81 → CLOSED_BY_REVIEW；v53 保持 81/OPEN 7；closed 66；P0 43/40）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.41 D248 状态注（task-97；2026-12-27 00:4x；契约未重跑；GL-07 未关闭）

- D248：B9-R7 收口 7/40（91b62647/回填 4f240ea0；门 786.4s/1868；CI 51975097287 success；borrow 136；verify 44316d4b 40/40；P33g 7b114354；array X3/X4 FP 收口：X3/X4/AR4/AR5/AR9/AR10/AR16 允；AR3/AR15/RB1/RB2/X1/X2/X5/X6/X7/Vec X3/X4 拒；空/动态下标 RB4 仍 FP→B9-R8+；l-mir lower.rs；无新 IR；R1–R6 各 2 diff 预期（array X3/X4 拒→允；共 12）；B8 171、B7 old55/54/66 全 0 diff；B7 66 R7 0 diff；P33g 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify 44316d4b 覆盖；B9 7/40=17.5%）；B9-R8 WIP（不写结果）；R9–R40 待；RB4 动态下标仍 FP→B9-R8+；Vec X3/X4 仍拒（非 FP）；array X3/X4 已收口（R7；不再 FP）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33 R1–R7 复核/verify；R8–R10 待；不预判 v56；B9-R6 收口保留（0ca19b69/回填 25e428a3；门 810.9s/1867；CI 51972248274 success；borrow 135；IR-82 → CLOSED_BY_REVIEW）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.42 D249 状态注（task-97；2026-12-27 01:0x；契约未重跑；GL-07 未关闭）

- D249：B9-R8 收口 8/40（7910c7d4/回填 e14aa219；门 773.0s/1869；CI 51977521469 success；borrow 137；verify 1711b54c 38/38；P33h a3b1eb37；动态下标数组元素实参允许：D1/D2/D3/D4/D6/D8/D9/D12 允；D5/D10/D11 拒；D13 字段读下标仍拒 FP→B9-R9+；字段下标/调用仍 FP→B9-R9+；l-mir lower.rs；无新 IR；R7 RB4 探针更正（R7 切片参数探针无效；实际 RB4=D1，R7 拒→R8 允）；R1–R7/B8/B7 全 0 diff；P33h 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify 1711b54c 覆盖；B9 8/40=20%）；B9-R9 WIP（不写结果）；R10–R40 待；D13 字段读下标仍 FP→B9-R9+；array X3/X4 已收口（R7）；RB4 动态下标已收口（R8）；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33 R1–R8 复核/verify；R9–R10 待；不预判 v56；B9-R7 收口保留（91b62647/回填 4f240ea0；门 786.4s/1868；CI 51975097287 success；borrow 136；array X3/X4 FP 收口）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.43 D251 状态注（task-98；2026-12-27 01:4x；契约未重跑；GL-07 未关闭）

- D251：B9-R9 收口 9/40（034556fa/回填 9c3a72df；门 781.0s/1870；CI 51981052868 success；borrow 138；verify 85e8d379 44/44；P33i 099a12b6；字段读下标无关根 G2/G3/G6 放行；D13 更正非 FP=E0503 对齐；G7 R8 已允；无关根实参 G1/G4/G5/G8b/G9b FP→B9-R10+；R9 放宽实参新 FN 已回退（P-261；X1/X2/X5/X6/X7 保持拒）；l-mir lower.rs；无新 IR；R1–R8/B8/B7 全 0 diff；P33i 诚实边界：独立全量重扫未完成（不作 0 diff 声明）；0 diff 由 verify 85e8d379 覆盖；B9 9/40=22.5%）；B9-R10 WIP（不写结果）；R11–R40 待；G1/G4/G5/G8b/G9b 仍 FP→B9-R10+；Vec X3/X4 仍拒（非 FP）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33 R1–R9 复核/verify；R10 + 终稿待；不预判 v56；B9-R8 收口保留（7910c7d4/回填 e14aa219；门 773.0s/1869；CI 51977521469 success；borrow 137；RB4 动态下标 FP 收口）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.44 D252 状态注（task-98；2026-12-27 02:0x；契约未重跑；GL-07 未关闭）

- D252：B9-R10 收口 10/40（9131995e/回填 50c6e1aa；门 799.3s/1872；CI 51984219172 success；borrow 140；verify 6a0d9dcd R10 44/44；P33 终稿 10/10 PASS；无关根实参 G1/G4/G5/G8b/G9b/G10/G11 放行（FP 收口；函数级借用根扫描）；NLL 死亡借用根仍拒 FP→B9-R11+；X1/X2/X5/X6/X7/混用/Vec X1/Vec X5/AR3/D13 保持拒；l-mir lower.rs；R10 无新 IR/无新 FN；R9 5 diff 预期（G1/G4/G5/G8b/G9b）；R8–R1/B8/B7 全 0 diff；B9 10/40=25%）；P33 终稿：B9 R1–R10 10/10 PASS（verify 6a0d9dcd；IR-80/81/82 发现/登记/CLOSED；array X3/X4（R7）/RB4（R8）/G2/G3/G6（R9）/G1/G4/G5/G8b/G9b/G10/G11（R10）收口；残留 NLL 死亡根 FP→R11+）；P33j 待（终稿独立复核）；B9-R11 WIP（不写结果）；R12–R40 待；NLL 死亡借用根仍 FP→B9-R11+；array X3/X4 已收口（R7）；RB4 动态下标已收口（R8）；字段读下标无关根已放行（R9）；D13 非 FP；G1/G4/G5/G8b/G9b/G10/G11 已收口（R10）；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33 R1–R9 复核/verify + R10/终稿 verify 6a0d9dcd；不预判 v56；B9-R9 收口保留（034556fa/回填 9c3a72df；门 781.0s/1870；CI 51981052868 success；borrow 138）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.45 D253 状态注（task-101；2026-12-27 02:0x；契约未重跑；GL-07 未关闭）

- D253：P33（B9 R1–R10）收口归档 10/10 PASS（D253 1b93fa2d；verify 6a0d9dcd；independent P33j/终稿 965e2fb8；R1–R10 全部通过；IR-80/IR-81/IR-82 均 CLOSED_BY_REVIEW [P0]；无 B9 遗留 OPEN P0；R1–R10 门 10/10 尝试1 通过；CI 10/10 success 4/4；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）FP 收口；残留 NLL 死亡借用根 FP→B9-R11+；P33j 诚实边界：independent 全量 B8/B9 gate 探针重扫在 P33 期间未完成（不作 0 diff 声明）；0 diff 由 verify 逐轮覆盖；task-92/93 完成；B9 10/40）；B9-R11 WIP（不写结果）；R12–R40 待；P34=B9 R11–R20 启动（task-99/100/101；P34a 待）；NLL 死亡借用根 R11 已修；活跃共享借用 FP→R12+（按实际；收口后写门/CI/回填）；array X3/X4（R7）/RB4（R8）/G2/G3/G6（R9）/G1/G4/G5/G8b/G9b/G10/G11（R10）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33 收口归档；P34=B9 R11–R20 进行中；R21–R40 待；不预判 v56；B9-R10 收口保留（9131995e/回填 50c6e1aa；门 799.3s/1872；CI 51984219172 success；borrow 140）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.46 D254–D255 状态注（task-101；2026-12-27 02:4x；契约未重跑；GL-07 未关闭）

- D254–D255：B9-R11 收口 11/40（25d6e991/回填 59f09965；门约 807s/1873；CI 51987157446 success；borrow 141；verify 930e2388 38/38；死亡持有者借用 F_FN2/F_FN3/dead shared/dead method 放行（NLL 近似活跃性；PersistScan/borrow_persistent/plain_ok）；活跃共享借用仍拒 FP→B9-R12+；owner alive（E0503）/loop（o 循环后仍活 E0503）/活跃共享借用/X1/X5/mix/AR3/D13/Vec X3 保持拒；G1/G8b/R9 G2/R7 X3/A1/loop 无关根 允；l-mir lower.rs；无新 IR/无新 FN；B9 11/40=27.5%）；P34a 987e8848 已入库（复核通过；无新 IR；活跃共享借用→R12+；探针更正）；探针更正（初版 loop（o 死亡）Rust/R11 均允非拒，改为 o 循环后仍活复现拒；X1/X5/mix/D13 需 p 被 a 借用）；R10 2 diff 预期（F_FN2/dead shared）；R9–R1/B8/B7 全 0 diff；P34i 待（按 verify 标注）；B9-R12 WIP（不写结果）；R13–R40 待；活跃共享借用仍 FP→B9-R12+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（P34a 入库；R12–R20 待）；R21–R40 待；不预判 v56；B9-R10 收口保留（9131995e/回填 50c6e1aa；门 799.3s/1872；CI 51984219172 success；borrow 140）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.47 D256–D257 状态注（task-101；2026-12-27 03:0x；契约未重跑；GL-07 未关闭）

- D256–D257：B9-R12 收口 12/40（f0b5d74c/回填 05202acf；门 825.2s/1874；CI 51991914221 success；borrow 142；verify ded1f5f6 40/40；活跃共享借用+只读访问放行（let x=&o; a[0].r.bump(o.i); let y=x.i 等）；活跃可变/共享+&mut 仍拒；Vec 共享+读/循环持有者 FP→B9-R13+；PersistScan 借用种类/plain_ok(x,need_mut)/arg_same_element/vec_plain_arg；l-mir lower.rs；无新 IR/无新 FN；B9 12/40=30%）；P34b ff611084 已入库（复核通过；无新 IR；Vec 共享+读/循环持有者→R13+；P34b 诚实边界：全量重扫边界（不作 0 diff 声明）；0 diff=verify）；R11 1 diff 预期（active shared holder 拒→允）；R10–R1/B8/B7 全 0 diff；Rust base 更正 p3/q3；P34i 待（按 verify 标注）；B9-R13 WIP（不写结果）；R14–R40 待；Vec 共享+读/循环持有者仍 FP→B9-R13+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（P34a/P34b 入库；R13–R20 待）；R21–R40 待；不预判 v56；B9-R11 收口保留（25d6e991/回填 59f09965；门约 807s/1873；CI 51987157446 success；borrow 141）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.48 B9-R13 状态注（task-101；2026-12-27 03:2x；契约未重跑；GL-07 未关闭）

- B9-R13 收口（回填 `7e1d62b9`；CI attempt1 `51994532518` Windows DAP 偶发→重跑待；B9 13/40；Vec 共享借用+只读访问放行（`let x=&o; v[0].r.bump(o.i); let y=x.i` 等）；可变借用仍 R10 上界；Vec 死亡可变持有者/循环可变持有者 FP→B9-R14+；borrow_all_mut_counts/Vec 分支/borrow_all_counts 移除；l-mir lower.rs；无新 IR；B9-R14 WIP（不写结果）；R15–R40 待；Vec 死亡可变持有者/循环可变持有者仍 FP→B9-R14+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R13 收口；P34a/P34b 入库；P34c 待；R14–R20 待）；R21–R40 待；不预判 v56；B9-R12 收口保留（f0b5d74c/回填 05202acf；门 825.2s/1874；CI 51991914221 success；borrow 142；P34b ff611084 入库）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.49 D261 状态注（task-102；2026-12-27 03:4x；契约未重跑；GL-07 未关闭）

- B9-R13 clean（D261：门尝试1 通过 808.3s/1875；CI attempt1 `51994532518` failure 仅 windows-latest DAP 偶发（linux success；本地 dap 107/107；非 R13 回归）→ 重跑 `51996376635` success 4/4（head `7e1d62b9`；11m22s）；回填 `e512e303`/台账 `b0ab2876`；verify `9b46b21c` 44/44；P34c `f15168af`/1A `983b508e` 入库；R13 clean；borrow 143；Vec 共享借用+只读访问放行；Vec 死亡可变持有者/循环可变持有者 FP→B9-R14+；无新 IR/FN；B9 13/40）；B9-R14 WIP（不写结果）；R15–R40 待；Vec 死亡可变持有者/循环可变持有者仍 FP→B9-R14+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R13 收口；P34a/P34b/P34c 入库；R14–R20 待）；R21–R40 待；不预判 v56；B9-R12 收口保留（f0b5d74c/回填 05202acf；门 825.2s/1874；CI 51991914221 success；borrow 142；P34b ff611084 入库）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.50 D262–D263 状态注（task-102；2026-12-27 04:0x；契约未重跑；GL-07 未关闭）

- B9-R14 收口（D262：6d6c3e4a/回填 e8efee58；门尝试1 通过 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；结构兄弟字段互斥借用放行（sa.arr[0].r 与 sa.w.r）；同元素/借根仍拒；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者 FP→B9-R15+；place_segments/arg_same_element sibling/recv_first；l-mir lower.rs；无新 IR/FN；R13 22/R12..R1/B8/B7 全 0 diff；探针 vbase 修正；B9 14/40）；P34d 812c0ce1 已入库（D263 1467738c；复核通过；无新 IR；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者→R15+；全量重扫边界；0 diff=verify）；B9-R15 WIP（不写结果）；R16–R40 待；w→arr/arr→arr2 &mut、Vec 死亡/循环可变持有者仍 FP→B9-R15+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R14 收口；P34a–P34d 入库；R15–R20 待）；R21–R40 待；不预判 v56；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e；R13 clean）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.51 D264–D266 状态注（task-102；2026-12-27 04:2x；契约未重跑；GL-07 未关闭）

- B9-R15 收口（D264：f2757418/回填 fce62e43；门尝试1 通过 809.0s/1877；CI 52001846488 success 4/4；borrow 145；verify 2f67a01a 44/44；同字段名跨数组字段互斥借用放行（sa.arr[0].r 与 sa.arr2[0].r）；同元素/跨索引同字段/借根仍拒；w→arr &mut、Vec 死亡/循环可变持有者 FP→B9-R16+；recv_prefix/same_place 前缀；l-mir lower.rs；无新 IR/FN；R14 1 diff 预期；R13–R1/B8/B7 全 0 diff；探针更正 arr→arr2[0].s R14 已允；B9 15/40；R15 收口（门/CI/verify 齐；D266 记 R15 clean 确认））；P34e 9ad29c0b/2A 639981b8 已入库（D265 d2b98c19/D266 e8fbafd3；复核通过；无新 IR；w→arr &mut、Vec 死亡/循环可变持有者→R16+；全量重扫边界；0 diff=verify）；B9-R16 WIP（不写结果）；R17–R40 待；w→arr &mut、Vec 死亡/循环可变持有者仍 FP→B9-R16+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）/同字段名跨数组字段（R15）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R15 收口；P34a–P34e+2A 入库；R16–R20 待）；R21–R40 待；不预判 v56；B9-R14 收口保留（6d6c3e4a/回填 e8efee58；门 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；P34d 812c0ce1 入库）；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e；R13 clean）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.52 D267 状态注（task-103；2026-12-27 04:4x；契约未重跑；GL-07 未关闭）

- B9-R16 收口（D267 c1a872e9：8abe93ea/回填 d7e364e7；门尝试1 通过 779.8s/1878；CI 52004571143 success 4/4；borrow 146；Vec 死亡可变持有者放行（o=W(&mut p,…) 未用后 v[0].r.bump(p.b)/add_mut(&mut p) 等）；逃逸/被借/后续使用/容器别名仍拒；w→arr &mut FP→B9-R17+；PersistScan.escaped/ps_expr in_place；数组/Vec 统一持久持有者活跃性；新测试（5 允+7 拒）；l-mir lower.rs；无新 IR/FN；P34f 4e0f1542 已入库（复核通过；无新 IR；Vec 死亡可变持有者→R17+；全量重扫边界；0 diff=verify）；verify R16 待（不写已 verify）；B9 16/40）；B9-R17 WIP（l-borrow/src/check.rs；不写结果）；R18–R40 待；w→arr &mut 仍 FP→B9-R17+；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）/同字段名跨数组字段（R15）/Vec 死亡可变持有者（R16）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R16 收口；P34a–P34f 入库；R17–R20 待）；R21–R40 待；不预判 v56；B9-R15 收口保留（f2757418/回填 fce62e43；门 809.0s/1877；CI 52001846488 success 4/4；borrow 145；verify 2f67a01a 44/44；P34e 9ad29c0b/2A 639981b8；R15 收口（门/CI/verify 齐；D266 记 clean 确认））；B9-R14 收口保留（6d6c3e4a/回填 e8efee58；门 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；P34d 812c0ce1）；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e；R13 clean）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.53 D267–D268 状态注（task-103；2026-12-27 05:1x；契约未重跑；GL-07 未关闭）

- B9-R17 收口（D268 3a3a2e4e：7b9c9458/回填 525485c7；门尝试1 通过 771.4s/1879；CI 52007057496 success 4/4；borrow 147；字段引用链兄弟区 &mut 放行（sa.w.r.add_mut(&mut *sa.arr[0].r) 与反向/w.s/arr[0].s）；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；Borrow.origin + B7-R3 origin_disjoint；新测试（9 允+6 拒）；l-borrow lib/check；无新 IR/FN；contract-all warn=2（0 fail；非 R17 代码）；P34g 5a9f3712 已入库（复核通过；无新 IR；字段引用链兄弟区 &mut→R18+；全量重扫边界；0 diff=verify）；verify R16/R17 待（不写已 verify）；B9 17/40）；B9-R18 WIP（deep sibling；不写结果）；R19–R40 待；R16 收口保留（8abe93ea/回填 d7e364e7；门 779.8s/1878；CI 52004571143 success 4/4；borrow 146；P34f 4e0f1542 入库；Vec 死亡可变持有者放行；w→arr &mut→R17+；verify R16 待）；R15 clean（D266）/R13 clean（D261）保持；R15 收口保留（f2757418/回填 fce62e43；门 809.0s/1877；CI 52001846488 success 4/4；borrow 145；verify 2f67a01a 44/44；P34e 9ad29c0b/2A 639981b8）；R14 收口保留（6d6c3e4a/回填 e8efee58；门 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；P34d 812c0ce1）；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）/同字段名跨数组字段（R15）/Vec 死亡可变持有者（R16）/字段引用链兄弟区 &mut（R17）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R17 收口；P34a–P34g 入库；R18–R20 待）；R21–R40 待；不预判 v56；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.54 D269 状态注（task-104；2026-12-27 05:3x；契约未重跑；GL-07 未关闭）

- B9-R18 收口（D269 56c2a290：a4a37aea/回填 ae57ff22；门尝试1 通过 800.9s/1880；CI 52009625686 success 4/4；borrow 148；嵌套结构兄弟字段放行（sa.inner.arr[0].r 与 sa.inner.w.r 读写/&mut）；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；recv_segs/sibling 逐段 + origin_disjoint 逐段；新测试（7 允+5 拒）；l-mir lower.rs/l-borrow check.rs；无新 IR/FN；contract-all warn=2（0 fail；非 R18 代码）；Rust 对照探针初版 p3 复用致 E0499 已更正；P34h a220f38e 已入库（复核通过；无新 IR；嵌套结构兄弟字段→R19+；全量重扫边界；0 diff=verify）；verify R16/R17/R18 待（不写已 verify）；B9 18/40）；B9-R19 WIP（post-index sibling；不写结果）；R20–R40 待；R17 收口保留（7b9c9458/回填 525485c7；门 771.4s/1879；CI 52007057496 success 4/4；borrow 147；字段引用链兄弟区 &mut 放行；本轮未发现新 FP；P34g 5a9f3712 入库；verify R17 待）；R16 收口保留（8abe93ea/回填 d7e364e7；门 779.8s/1878；CI 52004571143 success 4/4；borrow 146；P34f 4e0f1542 入库；Vec 死亡可变持有者放行；w→arr &mut→R17+；verify R16 待）；R15 clean（D266）/R13 clean（D261）保持；R15 收口保留（f2757418/回填 fce62e43；门 809.0s/1877；CI 52001846488 success 4/4；borrow 145；verify 2f67a01a 44/44；P34e 9ad29c0b/2A 639981b8）；R14 收口保留（6d6c3e4a/回填 e8efee58；门 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；P34d 812c0ce1）；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）/同字段名跨数组字段（R15）/Vec 死亡可变持有者（R16）/字段引用链兄弟区 &mut（R17）/嵌套结构兄弟字段（R18）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R18 收口；P34a–P34h 入库；R19–R20 待）；R21–R40 待；不预判 v56；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.55 D270 状态注（task-104；2026-12-27 05:5x；契约未重跑；GL-07 未关闭）

- B9-R19 收口（D270 9dbe404f：3686ad55/回填 838578dc；门尝试1 通过 789.4s/1881；CI 52012068123 success 4/4；borrow 149；下标后嵌套兄弟字段 &mut 放行（sa.arr[0].inner.r 与 sa.arr[0].inner.s/sa.arr[1].inner.s 等）；同叶/跨索引同叶/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP；recv_post 完整下标后字段序列逐段；新测试（7 允+5 拒）；l-mir lower.rs；无新 IR/FN；contract-all warn=2（0 fail；非 R19 代码）；P34i ba16b2ed 已入库（复核通过；无新 IR；下标后嵌套兄弟字段→R20+；全量重扫边界；0 diff=verify）；verify R16–R19 待（不写已 verify）；B9 19/40）；B9-R20 WIP（write sibling；不写结果）；R21–R40 待；R18 收口保留（a4a37aea/回填 ae57ff22；门 800.9s/1880；CI 52009625686 success 4/4；borrow 148；P34h a220f38e 入库；嵌套结构兄弟字段放行；本轮未发现新 FP；Rust 探针初版 p3 复用致 E0499 已更正；verify R18 待）；R17 收口保留（7b9c9458/回填 525485c7；门 771.4s/1879；CI 52007057496 success 4/4；borrow 147；字段引用链兄弟区 &mut 放行；本轮未发现新 FP；P34g 5a9f3712 入库；verify R17 待）；R16 收口保留（8abe93ea/回填 d7e364e7；门 779.8s/1878；CI 52004571143 success 4/4；borrow 146；P34f 4e0f1542 入库；Vec 死亡可变持有者放行；w→arr &mut→R17+；verify R16 待）；R15 clean（D266）/R13 clean（D261）保持；R15 收口保留（f2757418/回填 fce62e43；门 809.0s/1877；CI 52001846488 success 4/4；borrow 145；verify 2f67a01a 44/44；P34e 9ad29c0b/2A 639981b8）；R14 收口保留（6d6c3e4a/回填 e8efee58；门 828.0s/1876；CI 51999215688 success 4/4；borrow 144；verify 5aac0be2 48/48；P34d 812c0ce1）；array X3/X4（R7）/RB4（R8）/字段读下标（R9）/无关根实参（R10）/死亡持有者借用（R11）/活跃共享借用（R12）/Vec 共享+读（R13）/结构兄弟字段（R14）/同字段名跨数组字段（R15）/Vec 死亡可变持有者（R16）/字段引用链兄弟区 &mut（R17）/嵌套结构兄弟字段（R18）/下标后嵌套兄弟字段 &mut（R19）已收口；D13 非 FP；Vec X3/X4 非 FP（仍拒）；v55 保持（82/OPEN 7；P0 3：IR-01/02/03；P2 4；CLOSED_BY_REVIEW 66；CWL 1；closed 67（66+CWL 1）；P0 44/41 闭）；P33=B9 R1–R10 收口归档；P34=B9 R11–R20 进行中（R11–R19 收口；P34a–P34i 入库；R20 进行中；P34 终稿待 R20+verify）；R21–R40 待；不预判 v56；B9-R13 收口/clean 保留（af95bbff/回填 7e1d62b9；门 808.3s/1875；CI 重跑 51996376635 success 4/4；回填 e512e303/台账 b0ab2876；verify 9b46b21c；P34c f15168af/1A 983b508e）；B8 归档 29/40；P32 归档完成（R22–R29；R29 verify f1df908c；task-90/91 完成）；task-89 独立 verify 通过（d89db2aa）/GAP-35 仍 OPEN（真实 zip 未重打/clean-env ENV_BLOCKED/编辑器未验；不写已支持/已验收/已关闭）；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.56 D271–D275 状态注（task-105；2026-12-27 06:3x；契约未重跑；GL-07 未关闭）

- D271–D275：verify R16–R19 `3bb9b12a`（R16 26/26、R17 26/26、R18 26/26、R19 24/24；borrow 146–149；R-12 11/11；无新 IR/FN；R18/R19 Rust 探针 p3 改独立根）；**R17 过宽更正**（arr→w/w→w.s/arr→arr.s R16 实测已允；R17 实际仅 w→arr/w→arr.s；其余 R17 &mut 兄弟区放行不变；同字段/同元素/跨索引/借根仍拒；B7-R3 容器整体借用保持；本轮未发现新 FP）；P34 interim `b0f8b535`/2A `10f41ab7`（D273/D275 43ce5bec；9/10；非终稿/非 P34 收口；含 verify 与 R17 更正；终稿等 R20+verify 10/10）；R20 停顿（自 05:53:43 后无 fix/报告/回填/门产物；lock 05:51:37 无进程；R20 未收口；B9 保持 19/40；不写结果）；R13 clean（D261）/R15 clean（D266）保持；R11–R19 收口 11–19/40；P34a–P34i 入库；P33 收口归档保持；B8 归档 29/40/P32 归档完成；task-89 独立 verify 通过/GAP-35 仍 OPEN；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；v55 保持（82/OPEN 7；P0 3；P2 4；closed 67；P0 44/41）；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.57 D280 状态注（task-105；2026-12-27 07:5x；契约未重跑；GL-07 未关闭）

- B9-R20 收口 20/40（D280 3d4b2699：76c4cb33/回填 ee41d1e5；AGENTS fix 0d66d3e2；门尝试1 通过 814.9s/1882/0/6/146+QEMU 8/8 PASS；CI 52026559901 success 4/4 attempt1；borrow 150；测试 1882；仅测试/无代码改动：nested_sibling_probe_bank_r20（+85 行）17 允+2 拒；深层兄弟/写兄弟矩阵锁定；同叶/跨元素同叶写仍拒；无新 FP/FN/IR；R20 曾停顿后恢复；R20 未 clean/未独立复核；P34j/verify R20 待；B9 20/40）；P34 R11–R20 全 20 轮收口（P34a–P34i 入库；P34 interim b0f8b535/2A 10f41ab7 9/10 非终稿；P34 终稿 10/10 待 verify R20；未出）；B9-R21 WIP（不写结果）；R22–R40 待；R13 clean（D261）/R15 clean（D266）保持；R11–R20 收口 11–20/40；P33 收口归档保持；B8 归档 29/40/P32 归档完成；task-89 独立 verify 通过/GAP-35 仍 OPEN；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；v55 保持（82/OPEN 7；P0 3；P2 4；closed 67；P0 44/41）；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。

## 0.58 D281 状态注（task-105；2026-12-27 08:0x；契约未重跑；GL-07 未关闭）

- P34 收口（D281 8e0b9fb1；B9 R11–R20 10/10）：P34 终稿 c2c632e2（R11–R20 全 20 轮复核通过 + verify R11–R20 10/10；354 checks；R16–R19 3bb9b12a、R20 28b211a5；P34a–P34j 入库；R17 过宽更正保持；无新 IR/FN）；R20 clean 由 Lead 记（门 814.9s/1882；CI 52026559901 success 4/4 attempt1；回填 ee41d1e5；P34j 04cba34e（R20 复核通过；仅测试/无代码改动；17 允+2 拒；无新 FP/FN/IR）；verify R20 28b211a5（borrow 150/150；19 探针 38/38；Rust 17 允+2 E0506；回归 0 diff））；P33 10/10 + P34 10/10 收口归档；task-99/100 完成；B9 20/40；B9-R21 WIP（crates/l-borrow/src/check.rs；lock 07:57:25；不写结果）；P35=B9 R21–R30（task-106/107）；R22–R40 待；R13 clean（D261）/R15 clean（D266）保持；R11–R20 收口 11–20/40；B8 归档 29/40/P32 归档完成；task-89 独立 verify 通过/GAP-35 仍 OPEN；教程 v0.3.2/HTML 254,082/6f814e0a/归档 27/27 MATCH；v55 保持（82/OPEN 7；P0 3；P2 4；closed 67；P0 44/41）；D180 语言侧 1f793719 保留；C+4 冻结/C+5=A；不发布/P0 不 waiver/L2；不代签。 GL-07 未关闭。
