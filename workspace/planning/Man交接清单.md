# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-17 第 202 轮已收口**（项目 **60/60**；目标 **10/10**；**60 轮额度用尽**）。
> **⛔ 自动轮次已停止**（60/60 用尽）；**续期后从第 203 轮继续**。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 202 轮**（项目 **60/60**；目标第 **10/10** 轮，收口轮）：**显式切片强转 + 胖引用强转校验 + DAP 结构体字段切片**。
  - `let xs: &[i64] = &a as &[i64]` 此前语义层放行、codegen 走通用 Ref→Ref `bitcast ptr → { i8*, i64 }` → clang 非法 IR；`&x as &[i64]` 等同样进 codegen；加 `SliceFromArray` 后外层 Cast 又有 `bitcast {ptr,i64}→{ptr,i64}`。
  - 修：`check.rs` Cast 先 `coerce_ref_array_to_slice`（`SliceFromArray {ptr,len}`；`&mut` 要求可变借用）；`cast_allowed` 非 trait-object 胖引用只允许同类型，其余 `E-CAST-INVALID`；`emit.rs` 同 LLVM 类型 Cast 透传。
  - DAP：`struct View { xs: &[i64], n: i64 }` 摘要/Locals/`evaluate v.xs`/`v.xs[1]`/`v.n`；`elems: [10, 20, 30]`。
  - 回归：checks +2（`explicit_array_ref_to_slice_cast_runs`、`invalid_fat_ref_casts_are_rejected_before_codegen`）；DAP 17→**18**（`dap_shows_struct_field_slice`）；全仓 1263→**1266**。
  - **门**：首次 clippy `-D warnings` 因 `&mut **inner` 失败→改 `inner`；重跑 **exit 0 / 1266 / 93 行 / 403.7s / 门后孤儿 0**（conformance 54.77s、探针 2.71s、DAP 18 测试 3.10s、test_cmd 10 测试 11.35s、checks 318+1 ignored 159.07s）。
  - **CI/release**：release run `49926632639` **success**（dev-latest Linux full **173,530,075 B**，digest `1cb79d34...` 与 SHA256SUMS-linux 一致）；CI run `49926632636` **success**（Windows 1266 项全过 + Ubuntu 绿）。
- 报告：13 / 52.85s / groups 211/211 / ELF true / 探针 8 / 2.75s / grammar 4 / wall 57.81s / `commit=9b8334d`。
- 证据：`docs/l6/slice-cast-2026-12-17.md`、`docs/l9.5/final-audit-2026-12-17-60.md`、21 §188；代码基线 `9b8334d`。
- **60 轮收口**：项目 60/60、目标 10/10 用尽；**自动轮次停止**；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24 未关闭。

## 二、下一步做什么（需用户续期/新决定）

1. 用户明确“**续期/继续**”并给出新额度后，从**第 203 轮**继续（若延续项目编号；在清单/manifest 上更新）。
2. 优先：P0 GAP-03/07/25；GAP-25 收尾（parser 完整等价性/Linux 全量/真机/独立评审/证据进 CI）；GAP-24 剩余（嵌套 `Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组后段、结构体内枚举 payload 子 ref、指针解引用、CFI/多帧、pause、跨平台）；`lanc test` 断言/参数化/跨文件 fixture/自动 handler；GL-11（a..k）；Windows 资产（full zip/portable/deb 仍 2026-12-12 旧包）/Linux 全量。
3. 开工先读 `HANDOFF.md` → `status/manifest.json` → `AGENTS.md` → 待修清单/三环 Gate；跑 `scripts\check.cmd`（基线 **1266 绿**）；如并行改动先核对。
4. **不要宣称 Gate-L 已过、1.0 已发布或已可用**；对外只能写“开发中/Gate-L 未过/未发布”。
5. 每轮收尾流程同前：核对清单/git → 门 → 更新 manifest/HANDOFF/待修/17/22/21/AGENTS → `sync-workspace` + `同步AI规则` → 提交代码/规则/文档/docs_commit → push → 孤儿清理/镜像 `-Check` → 覆盖本文件。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；DAP/测试证据：`docs/l6/dap-*.md`、`docs/l6/lanc-test-2026-12-16.md`、`docs/l6/slice-cast-2026-12-17.md`；审计：`docs/l9.5/final-audit-2026-12-17-60.md`；历史：`21` 章 §162–§188
- 门：`scripts\check.cmd`（基线 **1266 绿**，约 7–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–202 轮全绿；Rust 固定 1.100.1；`9b8334d`（`49926632636`）**全绿**；`f36db01`（`49922843358`）全绿。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`9b8334d` run `49926632639` **success**（dev-latest 173,530,075 B）；`f36db01` run `49922843350` success（173,528,194 B）；`9a65b02` run `49812932595` success。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond)`、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）；**未做**：参数化、断言宏/`assert_eq`、shuffle、跨文件 fixture、自动 panic handler 注入/断言消息。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针/枚举/结构体/String 元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名 + payload（197 轮）、结构体/数组字段里的枚举（199 轮）、结构体字段切片 `&[i64]`（202 轮）、`evaluate` 整数/bool + 成员/下标路径（含 `m.0`/`m[0]`、`v[0]`、`pts[0]`、`names[1]`、`v.xs[1]`）、`stopOnEntry`；非 ASCII 表达式返回错误不崩溃（199 轮）。
- DAP 未做：嵌套 `Vec<Vec<T>>`、`Vec<Struct>` 元素子 ref、>32 数组第 32+ 字段、结构体内枚举 payload 子 ref、payload 不可表示字段、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`&[T;N] as &[T]`/`&mut [T;N] as &mut [T]` 已支持（`SliceFromArray`）；`&String as &str` 等其它胖引用转换明确 `E-CAST-INVALID`；细引用↔细引用/指针↔整数白名单不变。
- 测试孤儿：第 189 轮根因已修；第 189–202 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 202 轮 / 60 轮）

- 代码：`9b8334d`（`crates/l-hir/src/check.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`crates/lanc/tests/dap.rs`、`docs/l6/slice-cast-2026-12-17.md`）；证据 `docs/l6/slice-cast-2026-12-17.md`、`docs/l9.5/final-audit-2026-12-17-60.md`。
- 本地门：exit 0 / **1266** / 93 result 行 / 诊断码 99 / 全门 403.7s；conformance 13 / 54.77s；探针 8 / 2.71s；DAP 18 / 3.10s；test_cmd 10 / 11.35s；checks 318 + 1 ignored / 159.07s；**门后孤儿 0**。
- 报告：13 / 52.85s / groups 211/211 / ELF equal+smoke true / 探针 8 / 2.75s / grammar 4 / wall 57.81s / commit `9b8334d`。
- CI/release：`9b8334d` CI `49926632636` **success**（Windows 1266 + Ubuntu），release `49926632639` **success**（dev-latest 173,530,075 B）；`f36db01` CI `49922843358`/release `49922843350` success；`9a65b02` CI `49812932784`/release `49812932595` success。
- 60 轮审计：`docs/l9.5/final-audit-2026-12-17-60.md`（193–202 完成项、未做项、问题、续期方式、第 202 轮门/报告/CI）。
- 账本：项目已用 **60/60**；目标 **10/10**；**自动轮次停止**；续期后第 203 轮。
