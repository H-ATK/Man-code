# GL-07 契约差异分析与候选修复（只读对照；含 18 章候选改法）

> 日期：2026-12-22｜并行 AI-1 `docs-delivery`
> 证据：`docs/l9.5/gl-07-contract-diff-2026-12-22.md/.json`（基线 `git_head=30b947d8`；`lanc` 为 B4-R1 门后构建）。
> 脚本：`scripts/contract-all.ps1` / `contract-attrs.ps1` / `contract-keywords.ps1` / `contract-cli.ps1`（只读，不写 `设计文档/18`）。
> **边界**：`设计文档/18` 属 Lead，本文件只给“差在哪 + 候选改法 + 建议”，**未修改 18 章**；请 Lead 决定直接修或授权我改（见 `parallel-docs-requests-2026-12-22.md` R-01）。
> **不宣称**：本文件不代表 Gate-L 通过；`-CheckOnly` 目前会因下方 fail 退出 1；差异修完前不应接入“必须绿”的 CI。

## 0. 当次结果（实测）

| 契约面 | 结果 | fail | warn | info | 来源 |
|---|---|---:|---:|---:|---|
| 诊断码（`codes::ALL` ↔ 18 §3） | PASS（102/102 覆盖；28 extras 待分诊） | 0 | 0 | 1 | `gen-diag-list.ps1 -CheckOnly` |
| 属性（`KNOWN_ATTRS`/`UNSUPPORTED_ATTRS` ↔ 18 §5） | **DRIFT** | 5 | 0 | 3 | `contract-attrs.ps1` |
| 关键字（`KEYWORDS` ↔ 18 §6 ↔ `contract.rs`） | PASS | 0 | 0 | 0 | `contract-keywords.ps1` |
| CLI（`lanc --help` + `main.rs`/`cli.rs` ↔ 18 §8） | **DRIFT** | 4 | 1 | 1 | `contract-cli.ps1` |
| **合计** | **DRIFT** | **9** | **1** | **5** | `contract-all.ps1` |

复现（需已构建 `target/debug/lanc`；不跑 cargo）：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label gl-07-contract-diff-2026-12-22
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly   # 当前 exit 1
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
