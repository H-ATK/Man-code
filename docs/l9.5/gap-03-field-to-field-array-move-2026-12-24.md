# GAP-03：字段到字段数组/聚合移动 `sa.a = sb.a`（含嵌套 `o.i.a = sb.a`）（B6-R19，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §4；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**恢复说明**：用户 2026-12-24 11:0x 恢复（goal active → R19 续跑；D151 暂停解除）。**范围**：`crates/l-borrow/src/check.rs`（字段目标 RHS 字段地点复制/rehome/new_roots；聚合临时扩展）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `field_to_field_array_move_rehomes`）；无诊断码/语法/其它 crates；测试 **1792→1793**；`borrow_soundness` 60→**61**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；字段到字段数组/聚合移动）
与 Vec（`sa.v = sb.v` lowering 带 `drop`/临时 `_11`）不同，`sa.a = sb.a`（`[&mut i64; 2]` 字段）是**单条** MIR `_5.a = _9.a`——RHS 是字段地点 `Use(p)` 非空投影 `[Field a]`，没有临时。R19 前字段目标分支只处理 RHS 空投影（局部/临时）：
- 字段源 `sb.a` 的 `field_base`/`field_list` 不复制 → `sa.a[0]` 无新映射；
- 运行期字段杀 `new_roots` 为空 → 旧 `x1/x2` 事实（`hp=[]`，scан 清过 `field_list`）按 hp 空兜底结束（正确），新 `y1/y2` 事实 holder 仍是 `sb`，`sb` move 后 NLL 结束 → `q=&mut *sa.a[0]` 回退 `holder_base[sa]`=旧 x1 → 写新 `y1` **漏报**；写旧 `x1` 允许（碰巧正确）。
（Rust：`sa.a = sb.a` 后 sa 持有 &mut y1/y2；写 y1/y2（q 活跃或 sa 仍用）应拒；旧 x1/x2 可写。）

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **scan 字段目标**：RHS 为纯字段地点（`Use(p)` 非空纯 Field 前缀：源 `sr`、前缀 `sp`）时，复制 `field_base`/`field_list` 中 `(sr, sp+尾部)` 项到 `(root, 前缀+尾部)`，`vec_next`/`vec_ambig` 同前缀键复制；
2. **静态重挂（post-pass）字段目标**：RHS 字段地点 → `map_roots` 取 `(sr, sp+...)` 映射根；把 `holder==sr` 且 `hp` 以 `sp` 开头（且 root 在映射根集）的事实改挂 `root`、`holder_path = 目标字段前缀 + hp[sp.len()..]`、`ancestors+=sr`；
3. **运行期字段杀 `new_roots`**：RHS 字段地点 → 源字段前缀下 `field_base` 根 + 重挂事实（`holder==def && ancestors 含 sr`）根；旧 x1/x2（根不在新根）结束、新 y1/y2（根在新根）保留；
4. 另：空目标聚合/数组临时 `_11 = _7.a` 的复制与重挂也做了通用扩展（数组走直接语句；临时路径保留给可能的多步 lower）。

## 3. 行为（实测；6 例新测试 + 探针）
- 拒：`sa.a=sb.a; q=&mut *sa.a[0]; y1=5; *q`；`q=&mut *sa.a[1]; y2=5; *q`；嵌套 `o.i.a=sb.a; q; y1=5; *q`。
- 允：`sa.a=sb.a; q; x1=5; *q`（旧 x1）；`sa.a=sb.a; q a[0]; y2=5; *q`（兄弟下标）；嵌套旧 x1。
- 回归探针：R18 `sa.v=sb.v`（b 拒/旧 a 允/嵌套）、R16 `v=w`/`s.v=w`/`s=s2`/`h=h2`、R15 重置/字段数组重赋值 全部保持。
- 回归套件：`borrow_soundness` **61/61**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`checks vec_` 38 全过。

## 4. 测试与证据
- `borrow_soundness` 60→**61**（+1 测试 `field_to_field_array_move_rehomes`：3 拒 + 3 允）；总测试 1792→**1793**（1797 tests / 6 ignored / cargo-passed 1791 / +2 rerun=1793）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1797/6/1791/1793；`-CheckOnly` OK（B2 `borrow_soundness` 61、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 全量门：**通过：`11:12:27–11:27:55`（927.9s ≈15.5min；exit 0；1793 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 29 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `cd50d5ec..HEAD`（无他人提交；用户 11:0x 恢复后仅本线改动）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R19 只跑 CI。
- CI：**R19（`94fd5592`）ci success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 Release/dev-latest）**；IR-39/IR-40 CLOSED（v20；dev-latest 已删；releases=[]/tags=[]；C+3 未上传；无 Release）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；H3 已由 Lead D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 27/2 已收口；以 19/AGENTS 为准）；F-02/F-03 OPEN、F-04 带限制关闭；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 覆盖：字段到字段数组移动 `sa.a=sb.a`、嵌套 `o.i.a=sb.a`；子下标（a[0]/a[1]）；旧值结束/新值保持；R18 Vec 路径保持。
- 未逐一覆盖/保守：字段到字段**结构体含引用**移动 `o.i=o2.i`（应走同一字段 RHS 路径，未单测）；`sa.v = o.i.v` 深度不一致；字段到字段移动链；更深嵌套数组；`*r` 双重引用链（`&mut **r` 写 x 仍漏，R19 探针 m1）；**GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T 双重引用、自定义迭代器、线程/锁/SMP、跨函数逃逸等——引用返回已被 `E-BORROW-ESCAPE` 保守拒绝）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
