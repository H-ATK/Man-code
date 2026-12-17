# DAP `Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 元素解引用（2026-12-17，第 220 轮）

> 第 217 轮修好 `Vec<&str>`/`Vec<&[T]>` 的 16 字节矮引用元素；但 `Vec<&String>`/`Vec<&Point>`/`Vec<&Msg>`
> 的元素是 **8 字节指针**（`String *`/`Point *`/`Msg *`），DAP 只显示地址或误读。本轮在元素显示与下标路径上解引用被指聚合/枚举。

## 1. 语义

- `evaluate vs`（`vs: Vec<&String>`）：类型名 `Vec<String *>`，元素解引用后显示字符串内容：`elems: ["hi", "yo"]`；`evaluate vs[0]` → `"hi"`；`vs[0].len` 仍可走字段（String 合成结构体）；
- `evaluate vp`（`vp: Vec<&Point>`）：类型名 `Vec<Point *>`，`elems: [Point { x: 3, y: 4 }]`；`evaluate vp[0]` → `Point { x: 3, y: 4 }`；`vp[0].x` → `3`（解引用后继续字段路径）；
- `evaluate vm`（`vm: Vec<&Msg>`）：类型名 `Vec<Msg *>`，`elems: [Msg::Move(9)]`；`vm[0]` → `Msg::Move(9)`；`vm[0].0` → `9`（枚举 payload 子路径）；
- 空指针元素显示 `0x0000000000000000`；指向标量的指针元素（`Vec<i64 *>`）仍显示地址（不自动解引用）；
- 同一逻辑适用于 `&[&String]` 等切片（`format_vec_elements` 共用）；`evaluate` 仍只读；
- 仅改 DAP 显示/路径求值；不改语言语义、DWARF 类型名或 ABI（`Vec<&String>` 的类型名仍是 `Vec<String *>`，如实反映 8 字节指针元素）。

## 2. 实现（`crates/lanc/src/dap.rs`）

- 新增 `pointee_aggregate_name(ty, aggregates, enums)`：用第 216 轮 `pointee_type_of` 取被指类型名；仅当被指类型在 `aggregates`（结构体/String 等合成类型）或 `enums` 中时返回（`Vec<i64 *>` 返回 None）；**带 `#[cfg(windows)]`**（`BTreeMap` 导入与整个调试后端都是 Windows-only，见 §6）；
- `format_vec_elements`：在枚举元素/聚合元素分支之后、标量分支之前新增“指向聚合/枚举的指针元素”分支：按 8 字节步长读元素指针；`0` → `0x0000000000000000`；否则 `typed_value_at(ptr, base, …)`（`String` 走内容、`Point` 走摘要、`Msg` 走变体/payload）；读取失败返回 None（回退元数据摘要，不显示假值）；
- `eval_path` 的顺序下标分支：若 `pointee_aggregate_name(elem_ty, …)` 命中，读元素指针并解引用格式化，`addr = p`、`ty = base`，使后续 `.x`/`.0`/字段继续可用；
- 文件头支持/边界说明更新（第 220 轮）。

## 3. 回归（dap 24→25；全仓 1284→1285）

- `crates/lanc/tests/dap.rs::dap_shows_vec_of_aggregate_refs`（新，端到端 `-g` + DAP）：
  - 源码：`vs: Vec<&String>`（"hi"/"yo"）、`vp: Vec<&Point>`（Point(3,4)）、`vm: Vec<&Msg>`（Msg::Move(9)）；断点第 31 行 return；
  - `evaluate vs` → `type="Vec<String *>"` 且 `elems: ["hi", "yo"]`；`vs[0]` → `"hi"`；
  - `evaluate vp` → `type="Vec<Point *>"` 且 `elems: [Point { x: 3, y: 4 }]`；`vp[0].x` → `3`；
  - `evaluate vm` → `type="Vec<Msg *>"` 且 `elems: [Msg::Move(9)]`；`vm[0].0` → `9`；
  - Locals：vs/vp/vm 都显示解引用元素；continue → exitCode 1120（2*10+1*100+1*1000）；
- 既有 DAP 24 测试全过；dap 24→**25**、全仓 1284→**1285**；诊断码 99 不变。

## 4. 文档

- 证据 `docs/l6/dap-vec-aggregate-refs-2026-12-17.md`、21 §206；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 220 轮 = 78/80；目标 8/10）。

## 6. CI 红灯与修复（Linux 非 Windows 编译）

- 首次提交 `0805f98` → CI run `50060424284`：**Windows job success（1285 项全过）**，**Ubuntu job failure**（`Build lanc` 2 秒内 exit 101）；release run `50060424199` 同样在 `Build lanc (linux host)` 失败（dev-latest 未被替换，仍是 `9e01709` 的 173,532,120 B）。
- 根因：`dap.rs` 是 **Windows-only 调试后端**——`use std::collections::BTreeMap;` 与整个 `impl Debugger` 都是 `#[cfg(windows)]`，`#![cfg_attr(not(windows), allow(dead_code))]` 只允许死代码、不补类型。新 helper `pointee_aggregate_name` 放在 cfg 外却用了 `BTreeMap`，Windows 编译通过、Linux 报 `E0425: cannot find type BTreeMap in this scope`。
- 定位：`rustup target list --installed` 本机已有 `x86_64-unknown-linux-musl` → `cargo check -p lanc --target x86_64-unknown-linux-musl` 立即复现（同一错误）；修复为给 helper 加 `#[cfg(windows)]`，musl 交叉 `cargo check` 通过。
- 防回归：`scripts/check.ps1` 新增 `cargo check (linux musl target)` 步骤（目标已安装时运行；未安装则打印 SKIP 不阻塞）；这样 DAP 等 cfg(windows) 门控代码的非 Windows 编译错误会在本地质量门暴露。
- 注意：`check.ps1` 含中文注释，**必须保留 UTF-8 BOM**（Windows PowerShell 5.1 按 ANSI 读无 BOM 文件会乱码解析失败，本轮编辑一度丢失 BOM 导致门 0.9s 解析错误，已恢复）；`scripts/check.cmd` 无此问题。
- 修复后重跑见 §7 与 21 §206；CI/release 以修复提交的新 run 为准。

## 7. 修复后验证（`7a2de39`）

- **本地门（重跑）**：exit 0 / **1285** / 93 result 行 / 诊断码 99 / 全门 **508.6s**；`cargo check (linux musl target)` 步骤通过；conformance 13 / 93.01s；探针 8 / 2.98s；DAP 25 / 9.92s；test_cmd 14 / 5.34s；checks 326 + 1 ignored / 170.85s；**门后孤儿 0**。
- **报告（重跑）**：13 / 87.53s / 探针 3.18s / wall 93.26s / commit `7a2de39`；groups 211/211 / ELF true / grammar 4。
- **CI run `50064240752`（`7a2de39`）**：**completed / success**（Windows 1285 项全过 + Ubuntu 绿；修复生效）。
- **release run `50064240779`（`7a2de39`）**：**success**；`dev-latest` Linux full 更新为 **173,533,291 B**（digest `sha256:18363660...`，与 `SHA256SUMS-linux` 一致）；首次失败 run `50060424199` 未更新 `dev-latest`。

## 8. 仍没做（不假装）

- 元素指针指向标量（`Vec<i64 *>`）仍显示地址（不自动解引用）；指向指针的指针（`Vec<String * *>`）不递归；
- 局部变量 `*const Point` 仍因第 177 轮聚合 pointee 的 DWARF 是 `void *` 而 `*pp` 报错（未改 DWARF 指针 baseType；`Vec<&Point>` 元素能解引用是因为元素类型名来自 `debug_type_name` 的 `Point *`）；
- `*p` 复合表达式（`*p+1`/`*p.x`）、`Vec` 各层展开仅前 8 项、payload 仅一层、>32 数组后段、`Vec` 闭包未验证、CFI/多帧、pause、跨平台/裸机；
- `lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
