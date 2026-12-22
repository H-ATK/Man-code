# GL-11c：`hashmap_entries(m) -> Vec<(i64, i64)>` 键值对快照（B5-R15，2026-12-23 凌晨）

> 性质：**GL-11c（系统服务 std）/GAP-30 主线增量**；B5 批第 15 轮（夜间 20 轮内）。承接 R38 `hashmap_keys`/`hashmap_values`（快照式迭代消费）——补 **键值对快照**：`hashmap_entries(m) -> Vec<(i64, i64)>`，可配 `for (k, v) in hashmap_entries(m)`（元组解构）遍历；顺序未定义（探查序）；只读接收者；分配；owned Vec（作用域末/`vec_free` 释放）；**只含 `state==1` 活项**（空槽 0 / 墓碑 2 跳过）。
> 改动：`crates/l-hir/src/hir.rs`（`HashMapBuiltin::Entries`）；`crates/l-hir/src/resolve.rs`（名字 `hashmap_entries`）；`crates/l-hir/src/check.rs`（`Entries` 臂：返回 `Vec<(i64,i64)>`、`hashmap_receiver(..., false)` 只读、期望类型校验）；`crates/l-mir/src/mir.rs`（`Rvalue::HashMapEntries { map, ret }`）；`crates/l-mir/src/lower.rs`（`Entries` → `Rvalue::HashMapEntries`）；`crates/l-codegen-llvm/src/emit.rs`（`uses_hashmap` 计入；新 helper `@__man_hashmap_entries`（16B 元素：key@0/val@8；len==0 不分配；malloc 失败 panic）；`Rvalue::HashMapEntries` → call helper）；`crates/l-borrow/src/{check,move_check}.rs`（读 `map`）、`crates/l-mir/src/{verify,dce,print}.rs`（类型/操作数/分配效果/打印）；`设计文档/03`（BI-30 内建名加 `hashmap_entries`）；`crates/lanc/tests/checks.rs`（新 `hashmap_entries_snapshot_run`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 393→394）；测试 1761→**1762**（bins 129、ignored 6、cargo-passed 1760、门预期 1762）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`let e: Vec<(i64, i64)> = hashmap_entries(m)`（`m: HashMap<i64,i64>` 或 `r: &HashMap`/`&mut HashMap` 局部——R9 自动解引用接收者）；`for (k, v) in e { ... }`（元组解构；`u32`/`i64` 键值按 i64 Copy）；`vec_len(e)`/`vec_get(e, i)`（元组值可再解构 `let (a, b) = p`）；空表 → `{null,0,0}`（len 0、不分配）；insert 1/2/3 → remove 2 后快照只含 2 项（**跳过墓碑**）；快照为独立 owned Vec（后续表变更不影响）。
- **仍拒绝**：`hashmap_entries(&m)` 直接传 `&m` → E-TYPE-MISMATCH「第一个参数必须是 `HashMap<i64, i64>`，这里是 `&HashMap<i64, i64>`」（先绑 `let r: &HashMap = &m` 再传 `r`，或直接传 `m`）；非 HashMap 实参 → 同文案；元数错 → `E-CALL-ARITY`；结果类型不符（`Vec<i64>`）→ E-TYPE-MISMATCH「`hashmap_entries` 的结果」；HashMap 仍仅 `i64` 键/值；无 `Entry` 枚举/`or_insert_with`/直接 `for (k,v) in m`（快照式消费）。
- 实现：runtime helper `@__man_hashmap_entries(ptr %map) -> {ptr,i64,i64}`：len==0 → `{null,0,0}`；否则 `malloc(len*16)`（失败 `l.panic`）；扫 `0..cap`：`state==1` 时 key→`buf+16*j`、val→`+8`，`j++`；返回 `{buf,len,len}`（cap=len；元素 16B 与 `Vec<(i64,i64)>` 布局一致；元素无 Drop → 释放仅 free 缓冲）。只读：borrow 检查 `check_place_read(shared)`；`#[no_alloc]`/ISR/CS 计入分配（verify 三处：CS 拦截/`alloc_usage`/`check_isr`）。

## 2. 验证
- 新 `hashmap_entries_snapshot_run`（`checks.rs`）：`--run` **242**（498 % 256 = 2+440+55+1+0）——insert 1/2/3 → remove 2 → 快照 n=2、sum=440（`for (k,v)`；墓碑跳过）；`&HashMap` 局部 `r` 接收 sum2=55；`&mut HashMap` 局部 `mr` 接收 n3=1；空表 z=0；负例 4：元数 `E-CALL-ARITY`、非 HashMap 实参、`&m` 直接实参、结果类型不符 → 对应文案。
- 回归：`checks hashmap_*`（含新 test）1/1；`hashmap` 5/5；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1766** / ignored 6 / cargo-passed **1760** / 门预期 **1762**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 03:02:13–03:13:38`（684.7s ≈11.4min；exit 0；**1762 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `fdbc690a`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1762 = 门 1762 + 0**。
- CI/release：R13（`c5af9bd4`）ci/release success；**R14（`fdbc690a`）ci success + release success**（dev-latest=R14 提交；C 仍 b1d569b8 归档）；**R15（`dfb05d06`）ci success + release success**（dev-latest=R15 提交；C 仍 b1d569b8 归档）；R16 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`Entry` 枚举 / `or_insert_with` 闭包；直接 `for (k, v) in m` / `&m` 迭代器协议（当前快照式：`hashmap_entries(m)` + `for` 元组解构）；`HashMap` 非 i64 键/值；快照后表侧 `shrink_to_fit` 释放不影响快照（独立缓冲）；`map.0` 元组字段访问未测（用 `vec_get` + `let (a,b) = p` 解构）。
- 不声称 GL-11c/GAP-30 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1762。
