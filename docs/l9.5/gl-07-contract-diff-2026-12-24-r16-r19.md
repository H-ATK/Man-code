# GL-07 契约差异报告（自动生成：gl-07-contract-diff-2026-12-24-r16-r19）

> 生成时间：2026-12-24T12:18:45.8152928+08:00；基线 git HEAD：`3313171d`（工作树含并行 AI 文件；非发布/Gate 声明）。
> 由 `scripts/contract-all.ps1` 只读生成（脚本本身不写 18）；2026-12-22 二期 R-01 已由 Lead 特批对齐 18 §5/§8/§4.5/§9/§10/§11（见 `gl-07-contract-review-2026-12-22.md` §0.0）；后续差异需 Lead/主线修复或明确 waiver。
> 说明：这是**当前工作树**的快照（含 B4 WIP 构建的 `lanc`），不是 Gate 通过/发布声明；机器可读数据见同名 `.json`。

## 1. 总览

| 契约面 | 结果 | fail | warn | info |
|---|---|---:|---:|---:|
| diagnostics | PASS | 0 | 0 | 1 |
| attrs | PASS | 0 | 0 | 3 |
| keywords | PASS | 0 | 0 | 0 |
| cli | PASS | 0 | 2 | 1 |
| **合计** | **PASS** | **0** | **2** | **5** |

## 2. 差异明细

| 面 | 级别 | id | 说明 |
|---|---|---|---|
| diagnostics | info | `diag_extra_in_doc` | 18 mentions 28 code-like tokens not in codes::ALL (prefix artifacts / tool-level / planned; needs triage): E-ABI-, E-ASM-OPERAND-UNSUPPORTED, E-ATTR-, E-CAP-REVOKED, E-CFG-, E-DOCTOR-, E-DOCTOR-DISK, E-DOCTOR-NET, E-DOCTOR-STD, E-DOCTOR-TARGET-PKG, E-FORMAT, E-LINK-, E-MIR-PATH-SENSITIVE, E-MOD-, E-MOVE-, E-NO-ALLOC, E-PKG-, E-PKG-CYCLE, E-PKG-LOCK, E-PKG-MANIFEST, E-PKG-NAME, E-PKG-TOML, E-REPR-UNKNOWN, E-TARGET-, E-UNSAFE-REASON, E-XXX, W-05, W-XXX |
| attrs | info | `planned_attr_in_doc_only` | doc-only planned attr (expected, not in KNOWN_ATTRS): no_std |
| attrs | info | `unsupported_dead_entries` | UNSUPPORTED_ATTRS entries not in KNOWN_ATTRS (rejected earlier as E-ATTR-UNKNOWN; clarify contract): packed, align |
| attrs | info | `special_cased_attr_in_unsupported` | attr 'repr' is in UNSUPPORTED_ATTRS but handled before that check (repr(C)/packed/align); effective-unsupported excludes it |
| cli | warn | `shipped_not_in_help_termcheck` | termcheck is shipped (main.rs) but absent from --help; 18 section 8.1 already marks it "未写 usage" -- either add to help or keep documented gap |
| cli | info | `subcommand_help_table_gaps` | no cli::subcommand_help entry (may print help elsewhere): termcheck, test |
| cli | warn | `binary_stale` | lanc binary (2026-12-24 11:53:00) is older than newest crate source (2026-12-24 11:54:48); rebuild for an authoritative CLI contract |

## 3. 诊断码（codes::ALL ↔ 18 §3）

- 18 覆盖 codes::ALL：**102** 条（`gen-diag-list.ps1 -CheckOnly` exit=0）。
- `codes::ALL` 存在但 18 没有：无。
- 18 出现但 `codes::ALL` 没有（28 个，需分诊：正则前缀/工具级/规划码）：`E-ABI-`、`E-ASM-OPERAND-UNSUPPORTED`、`E-ATTR-`、`E-CAP-REVOKED`、`E-CFG-`、`E-DOCTOR-`、`E-DOCTOR-DISK`、`E-DOCTOR-NET`、`E-DOCTOR-STD`、`E-DOCTOR-TARGET-PKG`、`E-FORMAT`、`E-LINK-`、`E-MIR-PATH-SENSITIVE`、`E-MOD-`、`E-MOVE-`、`E-NO-ALLOC`、`E-PKG-`、`E-PKG-CYCLE`、`E-PKG-LOCK`、`E-PKG-MANIFEST`、`E-PKG-NAME`、`E-PKG-TOML`、`E-REPR-UNKNOWN`、`E-TARGET-`、`E-UNSAFE-REASON`、`E-XXX`、`W-05`、`W-XXX`。

## 4. 属性（KNOWN_ATTRS/UNSUPPORTED_ATTRS ↔ 18 §5）

- 源码：`KNOWN_ATTRS` **27** 项；`UNSUPPORTED_ATTRS` 字面量 **11** 项；有效未实现 **8** 项（交集扣除特殊处理的 repr）；18 表 **30** 行 / **28** 个唯一名字。
- 源码有而 18 表无：无；18 表有而源码无：no_std。

| 计数声明 | 18 写法 | 源码/表格实际 | 结果 |
|---|---:|---:|---|
| heading "属性总表索引（N 条）" vs AT rows | 30 | 30 | OK |
| heading "已登记 N 项" vs KNOWN_ATTRS count (definition ambiguous; Lead to confirm) | 27 | 27 | OK |
| hard-rule sentence "KNOWN_ATTRS **N** 项" vs source | 27 | 27 | OK |
| counting note "覆盖 KNOWN_ATTRS N 个名字" vs source | 27 | 27 | OK |
| UNSUPPORTED_ATTRS literal count vs source | 11 | 11 | OK |
| effective unsupported count (literal minus repr/packed/align) vs computed | 8 | 8 | OK |

> 差异分析、候选修复、已应用改动与请求见 `docs/l9.5/gl-07-contract-review-2026-12-22.md`（§0.0=R-01 已应用；旧分析保留为历史）。

## 5. 关键字（KEYWORDS ↔ 18 §6 ↔ contract.rs）

- `token.rs` KEYWORDS **27** 个；`contract.rs` 期望 **27** 个；18 §6 KP-01..27 **27** 个；顺序一致：是；规划 KP-28/KP-29 = KP-28=self、KP-29=Self。
- 结果：**PASS**（fail=0, info=0）。

## 6. CLI（`lanc --help` / `main.rs` ↔ 18 §8）

- `lanc`：`C:\Users\20823\Desktop\Man语言开发\target\debug\lanc.exe`（mtime 2026-12-24T11:53:00.5716450+08:00；binary_stale=True）；`--help` exit=0，`test --help` exit=0。
- 源码派发子命令 **15** 个：audit、build、dap、doc、doctor、edit、env、fmt、lsp、new、pkg、run、target、termcheck、test。
- 18 §8.1 表 **15** 个；18 声称「子命令共 15 个」。
- 18 缺：无；18 多：无。
- `--help` 长选项 **34** 个 vs 18 长选项 **34** 个；help 有而 18 无：无；18 有而 help 无：无。

## 7. 复现

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -OutDir docs\l9.5 -Label gl-07-contract-diff-2026-12-24-r16-r19
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\contract-all.ps1 -CheckOnly
```

> 限制（如实）：① 属性/关键字/CLI 差异是**只读对照**，脚本不写 `设计文档/18`；② CLI 需要已构建的 `lanc`（当前 `target/debug/lanc.exe`，B4 WIP 树），版本漂移时 `binary_stale` 告警；③ 短选项（`-o`/`-g`/`-O*`）与子命令级选项未逐项纳入；④ 诊断码「18 多出」28 项已在 18 §4.5 分诊（脚本仍按 info 列出；不改 `codes::ALL`）；⑤ 未接入 CI（`check.ps1`/workflow 未改，属请求 R-06）。
