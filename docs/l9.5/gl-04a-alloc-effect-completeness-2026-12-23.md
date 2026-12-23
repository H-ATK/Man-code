# GL-04a/GAP-03：`#[no_alloc]`/CS/ISR 分配/副作用效果清单补全（B5-R24，2026-12-23 暂停前最后一轮）

> 性质：**GL-04a（`#[no_alloc]` 效果分析）/GAP-03 安全缺陷修复**；B5 批第 24 轮；**用户 14:05 指示所有 AI 本轮结束后先暂停 → 本轮收口后暂停（不启动 R25）**；**17:35 用户“暂时就先这样。开始动工”：HOLD 解除、清单冻结、主线恢复 B5-R25+**。
> **缺陷**：`l-mir/src/verify.rs` 有两份分配效果清单：
> - `alloc_usage()`（`#[no_alloc]` 用）只列 `Alloc`/`Free`/`BoxNew`/`BoxTake`/`VecTryReserve`/`HashMap*`；**其余分配/释放内建全靠「堆值局部 Drop glue」间接覆盖**。一旦堆值被显式 `unsafe { vec_free(v) }`/`string_free(s)` 接管（移走 → 无 Drop），**隐藏分配全部漏网**：
>   - 实测旧行为 exit 0：`#[no_alloc] fn f() { let v = vec_with_capacity(4usize); unsafe { vec_free(v) } }`、`vec_push`+free、`vec_reserve`+free、`vec_extend`+free、`vec_insert`+free、`vec_shrink_to_fit`+free、`string_from`+free、`string_push_str`+free、`string_push_char`+free、`string_insert`+free、`string_reserve`+free、`string_shrink_to_fit`+free、`string_replace`+free、`string_reverse`+free、`format`+free、`vec_retain`+free、`vec_clear`(Vec<String>)+free；
>   - 反例（正确拒绝）：`alloc`/`free`、`box_new`/`box_take`、`hashmap_insert`、`vec_try_reserve`、以及任何带 Drop 的 Vec/String 局部（走 Drop glue）。
> - ISR/CS（`CriticalSection`/`#[interrupt]` 临界区）的副作用清单（`in_critical` 检查）漏：`string_replace`、`string_reverse`（都分配新 `String`）、`vec_clear`（owned 元素析构 → free）；旧行为在 CS 内放行。
> **修复**（`crates/l-mir/src/verify.rs`）：
> 1. `alloc_usage` 补齐分配/释放 rvalue：`StrToOwned`（`string_from`）、`StringPushStr`、`StringPushChar`、`StringReserve`、`StringTryReserve`、`StringInsert`、`StringShrinkToFit`、`StringFree`、`StrReplace`（`string_replace`）、`StrReverse`（`string_reverse`）、`Format`、`VecPush`、`VecInsert`、`VecReserve`、`VecShrinkToFit`、`VecWithCapacity`、`VecExtend`、`VecFree`、`VecRetain`（回调可能分配/未知效果，保守计入）；`VecClear`/`VecDrain`/`VecTruncate` 按元素 `drop_glue_allocs(elem)` 判定（owned 元素析构 = 释放堆内存）。原有 `Alloc/Free/BoxNew/BoxTake/VecTryReserve/HashMap*` 保留；不动点调用图不变。
> 2. ISR/CS 清单补 `StrReplace`（"`string_replace` 可能分配"）、`StrReverse`（"`string_reverse` 可能分配"）、`VecClear`（owned 元素 → "`vec_clear` 析构元素（释放堆内存）"）；`VecDrain`/`VecTruncate` 既有臂保留（开发中新增臂与既有臂重复触发 `unreachable pattern` → 合并为 VecClear 单臂）。
> 3. 语义不变：`unsafe { .. }` 不豁免 `#[no_alloc]`/CS；`vec_new`/`string_new`/`hashmap_new` 本身不分配（无 drop/free 时允许）；`vec_remove`/`vec_pop` 返回 owned 元素（析构责任在接收者）；`print`/`kprint` 是 I/O（CS/ISR 阻塞规则管；no_alloc 不禁止 I/O）；间接函数指针调用仍走既有 no_alloc 间接调用规则。
> 改动/验证：`crates/l-mir/src/verify.rs`；`crates/lanc/tests/checks.rs` 新 `alloc_effects_cover_new_builtins_no_alloc_and_cs`（17 个 no_alloc 负例：vec_with_capacity/push/reserve/extend/insert/shrink、string_from/push_str/push_char/insert/reserve/shrink、string_replace/string_reverse、format、vec_retain、vec_clear(owned)；1 正例：纯计算 + `str_eq` 允许；3 个 CS 负例：`string_replace`/`string_reverse`/`vec_clear`(owned) → `E-CS-EFFECT` + 对应内建名）；测试 1770→**1771**（bins 129、ignored 6、cargo-passed 1769、门预期 1771）；`checks` **401 passed / 1 ignored**；`l-mir` 54 tests 全过（0/1/21/6/26/0）；B2-R30 `checks` 400→401；诊断码 102 不变。

## 1. 开发中的坑（都踩到并修）
- 首跑新测试 `na_vec_retain` 失败（exit 0）：测试模板把 `#[no_alloc]` 放在 `{body}` 前，而该 case body 以 `fn cb` 开头 → 属性落在 cb 而非 f；调整 case 顺序（`fn f` 在 `#[no_alloc]` 后、`fn cb` 放后面，前向引用可行）后通过。**教训**：测试里属性与函数对齐要在同一段模板；新增 case 注意首行。
- 新增 ISR 臂 `VecClear|VecDrain|VecTruncate` 与既有 `VecTruncate|VecDrain` 臂重复 → `warning: unreachable pattern`（clippy `-D warnings` 会挂门）；合并为 `VecClear` 单臂（VecDrain/VecTruncate 保留既有臂）→ build 0 warning。
- `alloc_usage` 是**每函数 bool + 直接调用不动点**；`vec_retain` 回调不追目标函数（未知效果保守算分配）；`format` 是独立 `Rvalue::Format`（不在 String*/Str* 里）需单独列。

## 2. 边界/后续（如实）
- `vec_retain(v, 纯回调)` 在 `#[no_alloc]` 里也被保守拒绝（无回调目标效果分析；`pure` 回调可后续加白名单/属性）。
- 未覆盖：`HashMapClear`（当前仅 i64 键值，无析构）、`VecRemove/VecPop` 返回 owned（析构在接收者）、`vec_swap_remove` 不析构、`print/kprint` I/O（no_alloc 不禁止）、间接函数指针/dyn/闭包调用（既有 no_alloc 间接规则管，不做效果分析）、`extern` 声明（既有 no_alloc 间接/未知规则）、`format` 内部写调用、`#[no_alloc]` 之外的 `#[blocking]` 传播等；`drop(cs)` 后分配允许（既有 CS 正例）；CS/ISR 清单仍是逐语句效果（不追被调函数体内的分配？——`Callee::Fn` 用 `alloc_uses` 不动点，已追）。
- GAP-03 其他仍开放：重借用链根贷款（`let a=&mut v; let b=&*a; vec_push(v)` 旧允许）、match 引用载荷绑定、FnOnce/Drop trait、字段级循环 flags、流敏感、线程锁/SMP、泛型 move；GAP-07（32 位堆/HashMap OOM/tombstone、页表/CR3/EFAULT/TOCTOU/DMA/`cap_revoke_all`）；GAP-25；GL-11c 余项。

## 3. 门/CI（回填）
- **全量门（含 QEMU 8/8）**：`2026-12-23 14:10:07–14:29:30`（1163.8s ≈19.4min；exit 0；**1771 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；孤儿 0；**尝试1 即通过**）；窗口（`24cfcc93..` 至收集）：Lead 暂停相关 docs 提交（`d53a4c79` 用户 14:05 所有 AI 本轮结束后暂停；`c67acac3` verify F-04 RHEL/Rocky clean VM；`f16ab235` verify Rocky 轮收尾；**`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动**）；R24 自身仅 `crates/l-mir/src/verify.rs` + `crates/lanc/tests/checks.rs`；门耗时偏长（19.4min）因并发 verify/Lead 任务；`gl-05-qemu-verify-2026-12-22.json` 由本轮门刷新；**最终 1771 = 门 1771 + 0**；CI/release：**R21（dc73f6c2）ci+release success；R22（cb484e32）ci+release success；R23（16ee179d）ci success + release success（dev-latest=R23）**；**R24（`c5f02341`）ci success + release success**（dev-latest=R24）；候选 C=`b1d569b8` / C+1 E=`6881e9a3` / C+2 E2=`be292d70`（源 F2b=`dee27428`）由 Lead 冻结/归档（B5 不入；C+2 由 Lead/用户定）。
- **暂停**：**⏸ 用户 14:05 指示所有 AI 本轮结束后先暂停**：R24 收口（门绿+提交+推送）后主线暂停；**不启动 B5-R25/后续轮/H3 8h/29 FI/F-04 最终关闭/F-02 新任务；不部署 H3 定时任务**；**17:35 用户“暂时就先这样。开始动工”：HOLD 解除、清单冻结、主线恢复 B5-R25+**。
