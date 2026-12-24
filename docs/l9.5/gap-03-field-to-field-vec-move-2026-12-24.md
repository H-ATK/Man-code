# GAP-03：字段到字段 Vec 移动 `sa.v = sb.v`（含嵌套 `o.i.v = sb.v`）（B6-R18，2026-12-24 上午）

> **状态**：实现/测试完成；全量门/CI 见 §4；**GAP-03 仍 OPEN**；GL-11c 仍 OPEN；P0 不 waiver；L2。**范围**：`crates/l-borrow/src/check.rs`（scan `target_is_vec` 字段源复制；静态重挂 `_11 = _7.v`；字段重赋值旧事实 hp 空前缀兜底）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试 `field_to_field_vec_move_rehomes`）；无诊断码/语法/其它 crates；测试 **1791→1792**；`borrow_soundness` 59→**60**；`checks` 406 不变。

## 1. 缺口（GAP-03 续；字段到字段 Vec 移动）
`sa.v = sb.v` 的 MIR 是 `_11 = _7.v; drop(_3.v); _3.v = _11`（`_7`=sb、`_3`=sa、`_11` Vec 临时）。R18 前：
1. `_11 = _7.v`：`target_is_vec` 只识别 `Use(Vec 局部)`，字段源 `_7.v` → 不复制映射 → `_11` 标歧义；`_3.v = _11` 无 `field_list[_11]`/`field_base[_11]` 可传播 → `sa.v[0]` 无新映射；
2. scan 字段清理把 `(sa,[Field v,#0],a)` 的旧 `field_list` 项删掉 → 创建期旧 a 事实 `holder_path=[]`；运行期字段重赋值按 `hp` 前缀结束旧贷款**漏杀** → 写旧 `a` **误报**「被 &mut a 借用」；
3. 新 b 无映射 → `q=&mut *sa.v[0]` 回退 `holder_base[sa]`=旧 a → 写新 `b` **漏报**；写 b 在 sa 仍使用时也漏。
（Rust：`sa.v = sb.v` 后 sa 持有 &mut b；b 写在 sa 最后使用前应拒；旧 a 可写。）

## 2. 修（`crates/l-borrow/src/check.rs`）
1. **scan `target_is_vec`**：新增 `src_field`——RHS 为纯字段前缀的 Vec（`sb.v`、`o.i.v`）时，从 `(sr, 前缀+...)` 复制元素映射到 `(target, 去掉前缀的尾)`、复制 `field_list` 项、`vec_next[(sr,前缀)]` 计数与 `vec_ambig` 到 `(target, 尾部)`；
2. **静态重挂（post-pass）新增 `_11 = _7.v`**：空目标 Vec ← 纯字段 Vec 源时，把 `sr` 在字段前缀下且 root 在映射根集的 ref 事实改挂 `_11`（`holder_path` 去掉字段前缀、`ancestors+=sr`、重算 `holder_base`）；随后 `_3.v = _11` 的字段移动重挂（R16）把 `_11` 事实改挂 `sa`（`holder_path = 字段前缀 + 旧 hp`）→ 新 b 贷款绑定 sa、活到 sa 最后使用；
3. **运行期字段重赋值结束旧事实**：`hp` 前缀匹配 **或 `hp` 为空**，且 root 不在新根集（R18 前旧 `field_list` 已清 → 旧事实 `hp=[]`；新根来自 RHS 映射/重挂事实）。

## 3. 行为（实测；6 例新测试 + 探针）
- 拒：`sa.v=sb.v; q=&mut *sa.v[0]; b=5; *q`；`sa.v=sb.v; b=5; vec_len(sa.v)`（sa 仍用）；嵌套 `o.i.v=sb.v; q; b=5; *q`。
- 允：`sa.v=sb.v; q; a=5; *q`（旧 a）；`sa.v=sb.v; vec_len(sa.v); b=5`（sa 最后使用之后，Rust 同）；嵌套旧 a。
- 探针：三级链 `a=b; c=a; d=c`：`x=5` 拒、旧 z 允（R17 门控延展有效）；`*r=5`（q 活跃）拒；`r=&mut y` 重赋值后写旧 x 允。
- 回归：`borrow_soundness` **60/60**；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`checks vec_` 38 全过。

## 4. 测试与证据
- `borrow_soundness` 59→**60**（+1 测试 `field_to_field_vec_move_rehomes`：3 拒 + 3 允）；总测试 1791→**1792**（1796 tests / 6 ignored / cargo-passed 1790 / +2 rerun=1792）；`checks` 406 不变；bins 129；诊断码 102。
- `evidence -Update` → 129/1796/6/1790/1792；`-CheckOnly` OK（B2 `borrow_soundness` 60、`checks` 406 同步）；`clippy -p l-borrow --all-targets -- -D warnings` 通过。
- 全量门：**通过：`08:28:56–08:47:51`（1134.3s ≈18.9min；exit 0；1792 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 29 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `15999906..94389805` 含 verify task-24 Windows round2/B04 归因更正、D149/D150、independent P19c（docs/verify，无主线代码冲突，未触碰本线文件）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`（其余 crates/Cargo/check.ps1/ci.yml 零改动）；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；R18 只跑 CI。
- CI：**R18（`681d8c10`）ci success（仅 `ci`：4 job 全绿；release 未触发——D121–D138 发布冻结，`release.yml` 已停 `56b9f52b`；无新 Release/dev-latest）**；IR-39/IR-40 CLOSED（v20；dev-latest 已删；releases=[]/tags=[]；C+3 未上传；无 Release）；C+3 仅内部冻结（D119/D120；IR-35/IR-38 OPEN）；H3 已由 Lead D139–D141 双复核验收（SOAK PASSED；E02 EXECUTED_VERIFY、IR-24 CLOSED_BY_REVIEW、29FI 27/2 已收口；以 19/AGENTS 为准）；F-02/F-03 OPEN、F-04 带限制关闭；无发布；P0 不 waiver；L2。

## 5. 边界（诚实）
- 覆盖：两层字段 `sa.v=sb.v`、嵌套 `o.i.v=sb.v`（目标两层）；旧事实 hp 空兜底；字段源临时 `_11` 重挂链。
- 未逐一覆盖/保守：字段到字段的**数组**移动 `sa.a = sb.a`（非 Vec）；`sa.v = o.i.v` 深度不一致；`S(sb.v)` 字段 Vec 作聚合实参；字段移动链 `t.v = sa.v`（应经 `_tmp` 同类路径，未单测）；`hp` 空兜底在“同根兄弟字段无 hp 事实”时可能多杀（有 hp 的兄弟不受影响）；**GAP-03 仍 OPEN**（FnOnce、`*r` 引用 T 写、自定义迭代器、线程/锁/SMP、跨函数返回/逃逸等）；GL-11c/GAP-07/25 仍 OPEN；候选树不含 B6；不宣称 Gate-L/1.0 完成；无发布；P0 不 waiver；L2。
