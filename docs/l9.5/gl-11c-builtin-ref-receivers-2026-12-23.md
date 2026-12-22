# GL-11c/GAP-03：`&`/`&mut`/`Box` 链作 Vec/String/HashMap 内建接收者自动逐层解引用（B5-R9，2026-12-23 凌晨）

> 性质：**GL-11c（系统服务 std）/GAP-03 主线增量**；B5 批第 9 轮（夜间 20 轮内）。承接 B3-R4（`Box<Vec>`/`Box<String>`/`Box<HashMap>` 接收者自动 `*b`）与 R5/R6（引用链下标/切片）——**`&Vec`/`&mut Vec`/`&mut &mut Vec`/`&mut Box<Vec>` 等作 Vec 内建第一参**，以及 `&String`/`&mut String`、`&HashMap`/`&mut HashMap` 同规则。
> 改动：`crates/l-hir/src/check.rs`（`box_deref_receiver` 泛化为逐层剥 `Box`/`Ref` 链到 Vec/String/HashMap 再包 N 层 `Deref`；3 个内建分派入口调用不变）；`crates/lanc/tests/checks.rs`（新 `builtin_chain_receivers_auto_deref`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 387→388）；测试 1755→**1756**（bins 129、ignored 6、cargo-passed 1754、门预期 1756）；诊断码 102 不变；lowering 未改（与显式 `*r`/`**r` 同形）。

## 1. 语义（新支持/仍拒绝）
- **允许**：VEC：`let mut r: &mut Vec<T> = &mut v; vec_push(r, x)`（多次 push 仍可用）、`vec_len(r)`、`vec_get(r, i)`、`vec_set/insert/remove/...`（任意 mutating 内建经 `&mut Vec`）；`rr: &mut &mut Vec<T>` → `vec_push(*rr, x)`（`*rr` 为 `&mut Vec` 再自动解一层）；`&mut Box<Vec<T>>` → `vec_push(br, x)`（`**br`）；`&Vec<T>` 只读内建 `vec_len(r2)`。
- STRING：`sr: &mut String` → `string_push_str(sr, "cde")`、`string_len(sr)`；`&String` → `string_len(sr2)`；`&mut &mut String` 同规则。
- HASHMAP：`mr: &mut HashMap` → `hashmap_insert(mr, k, v)`、`hashmap_get(mr, k)`、`hashmap_len(mr)`；`&HashMap` → `hashmap_get(r3, k)` 只读。
- **仍拒绝**：经 `&` 写内建接收者 → `E-TYPE-MISMATCH`「要修改这个 Vec/字符串/HashMap，第一参必须是可变地点」（`&Vec`→`vec_push`、`&String`→`string_push_str`、`&HashMap`→`hashmap_insert`）；非 Vec/String/HashMap 目标不自动解（`&mut i64` 等不触发）；显式 `*r`/`**r` 仍可用（同形）。
- 实现：`box_deref_receiver(args)`：对第一个参数（须是 place：Local/Deref/Field/Index）先 `infer`；循环剥 `TyData::Box`/`TyData::Ref`（最多 8 层）直到内层是 Vec/String/HashMap；按剥出层序逐层包 `Unary{Deref}`（`r`→`(*r)`；`rr`→`(**rr)`；`br:&mut Box<Vec>`→`(**br)`）；`&Vec` 写由各内建 `place_mutability` 检查拒绝（与旧 `&v` 写路径一致）。

## 2. 验证
- 新 `builtin_chain_receivers_auto_deref`（`checks.rs`）：`--run` **162** = 3+2+4+5+5+70+70+1+1+1（`&mut Vec` push×3/len/get、`&mut &mut Vec` push、`&mut String` push_str/len、`&String` len、`&mut HashMap` insert/get/len、`&HashMap` get、`&mut Box<Vec>` push + `*br` len、`&Vec` len）；负例 3：经 `&` 写 Vec/String/HashMap → `E-TYPE-MISMATCH`+「要修改…」+「第一参必须是可变地点」。
- 回归：`checks vec_*` 29/29；`checks string_*` 18/18；`hashmap` 5/5；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 = 63/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1760** / ignored 6 / cargo-passed **1754** / 门预期 **1756**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 01:18:40–01:29:57`（677.6s ≈11.3min；exit 0；**1756 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `0efafc14`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1756 = 门 1756 + 0**。
- CI/release：R7（`b86368b9`）ci/release success；**R8（`0efafc14`）ci success + release success**（dev-latest=R8 提交；C 仍 b1d569b8 归档）；**R9（`eca62eae`）ci success + release success**（dev-latest=R9 提交；C 仍 b1d569b8 归档）；R10 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`&mut Vec<T>` 作 **`vec_free`/消费型** 内建（`vec_free(*r)` 显式可；自动解与显式同形，是否允许经引用释放由既有语义决定，未专门测）；`&mut Vec` 的 `vec_retain` 回调等；`&mut` 作为方法接收者（方法调用已有自动解 `r.get()`/`r.bump()`；`r.bump()` 对 `&mut &mut C` R2 已支持）；`&mut` 引用链用于 `Box<&mut Vec>` 等组合未逐测；HashMap 非 i64 键/Entry/for；`vec_try_with_capacity`；GAP-03 其余项（FnOnce、`&mut` match/if-let、`*r` 引用 T、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait、流敏感、`Shared`、unsized 重借用）仍开放；GL-11c 未关闭。
- 不声称 GAP-03/GL-11c 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1756。
