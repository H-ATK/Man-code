# 自引用/互递归结构体指针真实 DIE + DAP `*<路径>` 解引用（2026-12-18，第 222 轮）

> 第 221 轮让聚合 pointee 指针发真实 baseType，但**自引用/互递归**结构体（`struct Node { next: *const Node }`）
> 的指针字段仍回退 `void *`；`evaluate *p` 也只能解引用**局部名**（`*pp`），不能 `*h.p`/`*node.next`。
> 本轮两件一起补：结构体先预留 DIE id（LLVM metadata 允许前向引用）→ `next` 是 `Node *`；
> DAP `*<路径>` 先求路径再解引用。

## 1. 语义

- 自引用：`struct Node { val: i64, next: *const Node }` 的字段 `next` 类型名 **`Node *`**（不再 `void *`）；`evaluate node.next` → `Node *` + 地址；`evaluate *node.next` → `Node { val: 1, next: 0x… }`；
- 互递归（A→B→A 指针）：两边都发真实指针 DIE（前向引用预留 id）；`*a.b.next` 等路径可解引用；
- `evaluate *<路径>`：`*pp`（指针局部，原有）、`*h.p`（结构体指针字段）、`*node.next`（自引用字段）都先求目标值（局部或成员/下标路径）再解引用；
- 非指针目标明确报错：`*pt`（Point 值）→ “`pt` 不是指针（类型 `Point`），不能解引用”；`void *` → “没有具体被指类型”；
- `Vec<&T>` 下标 `v[0]` 已自动解引用显示被指值，不再额外 `*v[0]`（会报“不是指针（类型 `T`）”）；
- **partially representable 结构体**（某字段类型无法用 DWARF 表达）：改为保留已成功字段发部分 DIE（不再整个跳过），因为字段里可能已有指针引用了预留的结构体 id；不假装缺失字段；
- `-g` 可复现性保持（metadata 分配顺序确定；前向引用仅 id 指向后续定义）。

## 2. 实现

- `crates/l-codegen-llvm/src/emit.rs`（结构体 DIE 分支）：
  - 查 `struct_ids` 命中直接返回（含预留 id）；否则**先分配并登记** `cid`（`struct_ids.insert(name, cid)`），再逐字段发成员 DIE（成员定义先收集到 `member_defs`，成功后再一并推入 `dbg_meta`）；
  - 字段里的 `*const Node`/互递归指针走第 221 轮指针分支 → `debug_type_id(Node)` 命中预留 `cid` → `Node *` baseType `!cid`；
  - 某字段 `debug_type_id` 失败：`break`，用已成功字段发 partial 结构体（仍推 `!{cid}` 定义，前向引用有效）；
  - 成员/列表/结构体定义推入顺序：成员 → `!{list}` → `!{cid}`（指针 DIE 可先于 `!{cid}` 出现；`llvm-as` 验证前向 metadata 引用合法）；
  - 第 221 轮的 0 哨兵不再需要（保留枚举查表的 0 视为不可用防御）。
- `crates/lanc/src/dap.rs`（`evaluate`）：
  - 把“解引用”抽成闭包 `deref_value((val,ty), label)`：非指针/`void *`/解析失败报错，否则 `typed_value_at(addr, pointee)`；
  - `expr` 以 `*` 开头：`rest` 无空白 → 先查局部名；否则 `eval_path(rest)` 求路径值（`h.p`/`node.next`），再 `deref_value`；`path` 不再对带 `*` 的整串求值；
  - 非 `*` 表达式保持原 `eval_path(&expr)` 行为；`*x`（非指针局部）仍报“不是指针”。

## 3. 回归（dap 26→27；checks 327；全仓 1287→1288）

- `crates/lanc/tests/dap.rs::dap_derefs_aggregate_pointers`（第 221 轮测试更新）：`node.next` 断言从 `void *` 改为 **`Node *`**；新增 `*node.next` → `Node { val: 1, next: 0x… }`（Node 类型）；其余 `*pp`/`*mp`/`*sp` 保持；
- `crates/lanc/tests/dap.rs::dap_derefs_pointer_paths`（新，端到端 `-g`+DAP）：`Holder { p: *const Point, tag: i64 }`；`h.p` → `Point *`；`*h.p` → `Point { x: 5, y: 6 }`；`*pt` → 报“不是指针”；`h` 摘要 `Holder { p: 0x…, tag: 7 }`；exitCode 6；
- `crates/lanc/tests/checks.rs::debug_info_emits_aggregate_pointer_types`（更新）：断言自引用 Node 的 `next` 为 **`Node *`**（不再要求 `void *`），其余 `Point *`/`Msg *`/`show` 按需 DIE 保持；
- 既有 DAP 27 / checks 327 全过；dap 26→**27**、checks 327、全仓 1287→**1288**；诊断码 99 不变。

## 4. 本地门 / 报告 / Defender 误报

- **本地门**（最终）：exit 0 / **1288** / 93 result 行 / 诊断码 99 / 全门 **405.6s**（含 Linux musl 交叉 check 通过）；conformance 13 / 79.84s；探针 8 / 6.26s；DAP 27 / 3.22s；test_cmd 14 / 10.70s；checks 327 + 1 ignored / 159.24s；**门后孤儿 0**。
- **报告**：首跑（`7adedbb`）13 / 57.6s / 探针 3.96s / wall 65.02s；**收口重跑（`81d2163`）13 / 57.39s / 探针 2.67s / wall 63.04s**；groups 211/211 / ELF true / grammar 4。
- **CI/release**：`81d2163` → CI run `50185171224` **success**（Windows 1288 项全过 + Ubuntu 绿）、release run `50185171245` **success**（`dev-latest` Linux full **173,536,889 B**，digest `sha256:a179ab8d...` 与 `SHA256SUMS-linux` 一致）。
- **Defender 误报（诚实记录）**：本机 Windows Defender 把 `lanc --run` 生成的部分 `%TEMP%\lanc-<pid>\a.out` 判为 `Trojan:Win64/OfferLoader.DA!MTB`（ThreatID `2147980041`，同签名 2026-12-10 也误报过 `target\bench\bytecopy.man.exe`），阻止运行报 `os error 225`；第 222 轮门因此先后失败两次（第一次 clippy 另有 `type_complexity`；第二次 `checks::builtin_str_args_coerce_string_refs` 1 项失败）。用户确认后在 Defender 允许该检测，恢复。期间尝试把门禁 `TEMP` 指到 `Desktop\Man本地文件\temp` 以配合排除，但 **QEMU boot 测试在中文 TEMP 路径下读不到串口** → 已回退默认 TEMP，记录于 `KNOWN_PITFALLS.md` P-16 与 `check.ps1` 注释。见 80 轮审计 §4。

## 5. 仍没做（不假装）

- `**pp`（指针的指针）仍回退 `void *`；`*p + 1`/`(*pp).x`/`*h.p.x` 复合表达式；`Vec<*const T>` 元素自动解引用；`Vec` 各层前 8 项、payload 仅一层、>32 数组后段；函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机；
- `lanc test` 参数化/跨文件 fixture/自定义消息；`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；**Gate-L 未过、无发布**。
