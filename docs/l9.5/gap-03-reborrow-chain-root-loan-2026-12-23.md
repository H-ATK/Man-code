# GAP-03（P0）缺陷修复：重借用链的根贷款（B5-R26，2026-12-23）

> **状态**：实现/测试/全量门完成（§4；尝试2 通过 19:07:35–19:23:09）；**GAP-03 仍 OPEN**（本项为其中一处缺陷修复，不是关闭）；P0 不 waiver；L2。**范围**：`crates/l-borrow`（借用检查）+ `crates/lanc/tests/borrow_soundness.rs`（+1 测试）+ 测试临时目录 pid 化（test-only；`crates/lanc/tests/*.rs`，§4.1）；无语言/语法/代码生成/运行时改动；无新增诊断码（102 不变）；无新 GAP 编号（GAP-03 既有）。

## 1. 缺陷（R23 边界记录 → R26 修复）
R23（`16ee179d`，`&mut` 引用不能直接复制）的边界探测曾记：**重借用链的根贷款**仍漏——`let a: &mut Vec<i64> = &mut v; let b: &Vec<i64> = &*a; vec_push(v, 2i64); let n = b[0usize]` **旧允许（exit 0）**；同机制还有 `&mut *a`、共享链 `&*a`（从 `&Vec`）、多级链 `&mut *a` → `&*b`、写/移/析构根、以及 `&mut *p` 派生活跃时经源 `*p` 写（旧 `two_mut_derefs` 只在 r 仍被用才冲突）。

**根因**：`l-borrow/src/check.rs` 的借用事实按 `place` 的**根局部**登记。重借用 `b = &*a` / `&mut *a` 的 place 是 `a.*`，事实 root=`a`（holder=`b`），而不是最终被借用根 `v`；`let a = &mut v` 的事实 root=`v`（holder=`a`）在重借用后 NLL 释放（`a` 的最后使用即重借用）→ 之后写/移/析构 `v` 时 state 里只剩 b 的事实（root=`a`），与 root=`v` 的 probe 不匹配 → 放行。`&mut` 事实还会挂到「源」`a` 自身而不区分重借用链。

## 2. 修复（`crates/l-borrow`；仅借用检查）
1. `Borrow` 增 `ancestors: Vec<u32>`（`lib.rs`；重借用链的祖先 ref 局部；空=直接借用/非重借用）。
2. `check.rs` 预扫赋值求 `ref_bases`：每个 ref 局部 → `RefBase { root: 最终被借用根, path: 相对该根的路径, ancestors: [源 ref 局部, ...] }`：
   - `Ref` 赋值：根是 ref 局部且 place 以 `Deref` 开头（`&*a`/`&mut *a`/`&mut *a.f`）→ 解析 `ref_bases[a]`：`root=rb.root`、`path=rb.path + 余下投影`、`ancestors=[a]+rb.ancestors`；直接 `&v`/`&mut v.f` → `root=v`、`path`、`ancestors=[]`；
   - `Use`/`Cast`（mut→shared）/`StrFromString` 等引用传递 → 继承源 ref 局部（`ancestors=[src]+...`）；多次赋值来源不同 → `None`（保守回退旧行为）。
3. 事实创建：对路径以 `Deref` 开头且 root 命中 `ref_bases` 的事实，**改挂到最终根**（`root=v`、`path=rb.path+rest`、`label=根名`）并写 `ancestors`；`killed_by` 随新 root/holder 登记（根 StorageDead 或 holder StorageDead 释放）。
4. 冲突排除：
   - **创建新事实时**跳过「新事实 ancestors 中 ref 局部所持有的事实」（同一条贷款，不自冲突；`let a=&mut v; let b=&mut *a` 合法）；
   - **经派生引用访问**（`map_read_place` 用 `holder_fact` 映射）时 `conflict_with_excluding` 同时排除 `exclude` 事实的 ancestors 持有者事实（`*b` 读/写不与自己祖先的源贷款事实冲突；`*a`/`v` 直接访问仍与 b 的事实冲突）。
5. NLL 保持：写/移/析构根 `v` 与 b（root=`v`）的事实冲突，直到 b 的最后一次使用；b 之后写 `v` 合法；`*rw=2; *pw=3`（rw 最后一次使用之后）仍合法（nll 正例 #13 不变）。

## 3. 行为（修复前/后）
- 反例（修复后 **E-BORROW-CONFLICT**；诊断消息形如 `无法写入 `v`：它正被 `&v` 借用` / `无法析构 `s`…`）：
  1. `let a=&mut v; let b=&Vec=&*a; vec_push(v,2); use b`（旧允许 exit 0，R23 边界；R26 拒绝）
  2. `let a=&mut v; let b=&mut Vec=&mut *a; vec_push(v,2)`（同机制；R26 拒绝）
  3. `let a=&Vec=&v; let b=&Vec=&*a; vec_push(v,2); use b`（共享链）
  4. 三级链 `a=&mut v; b=&mut *a; c=&Vec=&*b; vec_push(v,2)`（R26 拒绝）
  5. `let a=&mut s; let b=&String=&*a; drop(s)`（析构根；R26 拒绝）
  6. `let a=&mut v; let b=&Vec=&*a; let w=v; use b`（移动根；R26 拒绝）
  7. `let p=&mut x; let r=&mut *p; *p=3; *r=4`（源写与派生活跃；已由 `two_mut_derefs_are_rejected` 钉住，R26 仍拒绝）
- 正例（仍允许）：`b=&*a; let n=b[0]; vec_push(v,2)`（b 最后使用后写根）；`b=&mut *a; vec_push(b,2); vec_push(a,3)`（派生写后源使用）；`let y=*a; let z=*b`（共享 b 存活时读源/读派生）；`let y=*b; let z=*a`（`&mut *a` 时读派生/读源）；`*r=2; *p=3`（NLL 交替，nll 正例 #13）；`&mut p`/`&mut *p` 方法接收者与 `replace_swap(&mut *r)` 等既有用例（全量回归）。

## 4. 测试与全量门（B5-R26）
- 新增 `crates/lanc/tests/borrow_soundness.rs::reborrow_chain_keeps_root_loan_live`：**6 冲突 + 5 正例**；`borrow_soundness` 44→**45**；测试总数 **1772**（1776 tests / 6 ignored / cargo-passed 1770 / +2 显式 ignored 重跑=1772）；诊断码 **102** 不变；bins 129。
- 回归：`cargo test -p l-borrow`（15+6 通过）；`borrow_soundness` 45、`nll` 6、`move_borrow` 7、`method_receiver` 7、`box_heap` 4、`for_borrow` 9、`ref_container_borrow` 3、`replace_swap` 4、`closure_owned_capture` 4、`box_field_move` 2 等全部通过；**`checks` 401 passed / 0 failed / 1 ignored（160.13s）**；`evidence-counts -Update` → 129/1776/6/1770/1772；`-CheckOnly` **EVIDENCE COUNTS OK**（31 处；B2 当前逐二进制计数 `borrow_soundness` 44→45 已同步）。
- 全量门：**尝试2 通过：`19:07:35–19:23:09`（934s ≈15.6min；exit 0；1772 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；尝试1（`18:58:53–19:04:27`，334.1s，exit 1）仅 2 个测试受**并发 E4 `checks`（另一 worktree，共享 `%TEMP%` 固定目录）**影响（`install_sh_installs_and_uninstalls`、`doctor_detects_a_tampered_portable_package`）→ 测试临时目录 pid 化（§4.1）后重跑通过；窗口 `ea765098..ee04e6c4`：verify `ee04e6c4`（E4 gate 证据）；**committed crates（除本轮 `crates/l-borrow` + tests）/Cargo/check.ps1/ci.yml 零改动**。
- CI/release：R21–R25 ci+release success（dev-latest=R25）；**R26（`eeb48b4d`）ci success + release success（dev-latest=R26）**；E4（candidate-c3 `9b504a9`）CI success；修复 491（E4 本地重打/归档 `candidate-c3-9b504a93`）与 verify 492（归档检查全过；clean VM 进行中）已提交；C+3/E4 由 Lead/repair/verify；无发布。 C+3/E4（D114–D117）由 Lead/repair/verify 推进（E4=`9b504a93`，含 R25 的 `checks.rs` test-only 夹具移植；B5 产品不入 C+3/E4）；无发布。

## 4.1 测试临时目录 pid 化（R26 附带；门尝试1 失败的根因）
- **门尝试1（`18:58:53–19:04:27`，334.1s，exit 1）**：`checks` 399/2 failed/1 ignored——① `install_sh_installs_and_uninstalls`（`manifest.json has no verifiable files/bytes/sha256 list`）；② `doctor_detects_a_tampered_portable_package`（`拷 lanc: Os { code: 32 ... 另一个程序正在使用此文件 }`）。**非本项借用检查代码所致**：当时另一 worktree（E4 `C:/tmp/e4-tree` @`9b504a93`，D115–D117）正在并发跑 `cargo test -p lanc --test checks`；多个 worktree 共享 `%TEMP%`，但 `checks.rs` 的 `lanc-install-test`/`lanc-portable-check` 等是**固定目录名** → 两个测试进程互相覆盖/占用 `manifest.json`、`bin/lanc.exe`（前一条 `install` 夹具合法；单跑 5/5、`doctor` 1/1 均通过）。
- **修（仅测试；不改断言/计数）**：把 `crates/lanc/tests/*.rs` 中所有固定 `lanc-*` 临时目录改 **pid 唯一**：`std::env::temp_dir().join(format!("lanc-...-{}", std::process::id()))`（含子路径 `lanc-atomics-<pid>/asm_orders.s`）；`checks.rs` 17 处 + 其余 67 个测试文件 92 处；`borrow_soundness.rs` 的 `lanc-borrow-soundness` 同样 pid 化。同一进程内共享目录语义不变（同一 pid → 同名）；断言/测试数/诊断码不变。
- **重测**：`checks install` 5/5、`doctor_detects_a_tampered_portable_package` 1/1、`borrow_soundness` 45；`nll`/`move_borrow`/`method_receiver`/`box_heap`/`for_borrow`/`ref_container_borrow`/`replace_swap`/`closure_owned_capture`/`box_field_move` 全过；**门尝试2**：`19:07:35–19:23:09`（934s ≈15.6min；exit 0；1772/0/6/146；QEMU 8/8；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；孤儿 0）——E4 的 `checks` 并发运行期间主线门仍绿（pid 化后互不干扰）。
- **边界**：已发布的候选/E4 树（`9b504a93` 等）仍是固定目录名（不改候选）；若候选测试与主线门**同时**跑，候选侧仍可能被主线/彼此干扰（主线侧已 pid 唯一、不再被撞）；**建议门/候选测试错峰**（或后续把 pid 化同步进新候选的 test-only 变更）。E4 在 `C:/tmp/e4-tree` 的 `checks` 并发运行期间主线门尝试2 已绿（pid 化后互不干扰）。

## 5. 边界（诚实；GAP-03 仍 OPEN）
- **直接读根**：`let a=&mut v; let b=&*a; let n=v[0]`（`a` 已死、共享 b 存活）仍允许——只读、无内存不安全；Rust NLL 语义更严（可能视为与 `a` 的贷款冲突）；**记 GAP-03 余项**（若后续要求「&mut 排他」严格化，可将共享重借用事实的有效 kind 在源为 `&mut` 时视为 Mut，但会同时影响 `读源 *a` 等既有正例，需单独评估）。
- **参数重借用**：`fn f(a: &mut Vec) { let b=&mut *a; ... }` 无本地最终根（`ref_bases[a]` 未知）→ 事实仍挂 root=`a`（旧行为）；`*a` 与 b 的冲突仍按旧模型。
- **`&mut`→`&` 复制（`let s: &Vec = mu`/Cast）**：无重借用事实（沿用 R5/R6/R23 的传递链），写经共享副本未纳入本项；`ref_bases` 已为后续重借用继承。
- **复杂来源**：经 match/`EnumPayload` 等绑定的 ref 局部未进 `ref_bases`（回退旧行为）；分支/循环中多次不同赋值 → 保守 `None`；`&*a` 中 `a` 来自指针/Box 根不属本项（Box 根 Deref 走既有路径）。
- 非本项：GAP-03 其余路径（索引/切片/循环回边别名、`&mut` 自别名/`mem_replace` 保守不判、跨函数逃逸等）；GAP-02（provenance-lite）；不宣称 GAP-03/Gate-L 完成。
