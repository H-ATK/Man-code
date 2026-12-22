# 主线 B5 夜间 20 轮收口（2026-12-23 凌晨；B5-R1–R20）

> 性质：**夜间自主推进（用户 2026-12-22 22:05 “继续…重开40轮” + 睡前授权）**的收口记录；夜间 20 轮上限 **B5-R1..R20 完成**；R21–R40 留明早/后续。候选 C 仍 **`b1d569b8`**（B5 全程不入 C；C+1 由 Lead 明早定）；Gate-L 未过、无发布、1.0 未完成；诊断码 **102**；测试 **1749→1766（+17）**；全量门 **1766/0/6/146**。

## 1. 各轮增量（均全量门绿；提交见 B5 台账）
| 轮 | 增量（一句话） | 测试 | 提交 |
|---|---|---|---|
| R1 | QEMU examples + `lanc new` 流程入门（GL-05 Stage 2）；CI QEMU step blocking | 1749 | `8e24c6b7` |
| R2 | GAP-03 嵌套引用方法自动解引用（`& &C` / `&mut &mut C`） | 1750 | `8367cf96` |
| R3 | GAP-03 `&mut T` 实参→`&T` 形参共享重借用（`&*` 改写） | 1751 | `bed8fdb6` |
| R4 | GAP-03 `&mut T`→`&T` 重借用补齐 let/赋值/数组（unsized 排除） | 1752 | `5c7dcd92` |
| R5 | GAP-03 `Vec<S>` 非 Copy 元素地点访问（`v[i]` 借/字段/方法） | 1753 | `5528a7b7` |
| R6 | GAP-03 非 Copy 元素切片视图（`&v[a..b]`/`&s[..]`） | 1754 | `e35b22e2` |
| R7 | GAP-03 `Vec<S>` 非 Copy 整体写/字段写 + 旧值 Drop（`v[0]=S(...)`/`v[0].t=new`） | 1755 | `b86368b9` |
| R8 | GAP-25 move/borrow 平凡函数快路径（readall borrow+moves 段 ≈0.17→≈0；−20%） | 1755 | `0efafc14` |
| R9 | GL-11c/GAP-03 `&`/`&mut`/`Box` 链作 Vec/String/HashMap 内建接收者自动解引用 | 1756 | `eca62eae` |
| R10 | GAP-03 `match &e`/`&mut e`/`&x` 引用 scrutinee 自动解一层 | 1757 | `dfca3d84` |
| R11 | GAP-03 引用 match：Copy 载荷绑定按值拷贝 + 任意层引用（≤8） | 1758 | `86afea6e` |
| R12 | GAP-03/GL-11c unsized/重借用强转补齐 let/赋值/match 分支 | 1759 | `7e0e9685` |
| R13 | GL-11c/GAP-03 `&Vec<T>`→`&[T]`/`&mut Vec<T>`→`&mut [T]` 强转（全位置） | 1760 | `c5af9bd4` |
| R14 | GAP-03 unsized 胖指针共享重借用（`&mut [T]`→`&[T]`/`&mut str`→`&str`，Cast bitcast） | 1761 | `fdbc690a` |
| R15 | GL-11c `hashmap_entries(m) -> Vec<(i64,i64)>` 键值对快照（`for (k,v)`） | 1762 | `dfb05d06` |
| R16 | GL-11c `vec_extend(v, &[T])` + 修 R13 切片视图借用根（`&Vec→&[T]` 借用挂 v） | 1764 | `e7a03dd6` |
| R17 | GAP-25 解析器 token 移动 + clone 消除（readall parse 0.174→0.148–0.151） | 1764 | `f4b1949e` |
| R18 | GL-11c `vec_binary_search(v, x) -> i64` 升序二分（与 vec_sort 同序） | 1765 | `44b5b402` |
| R19 | GL-11c `string_replace(s, from, to) -> String` 按字节全量替换 | 1766 | `1a4112eb` |
| R20 | 收口：台账/摘要/状态/证据整理 + 全量门终验（本轮） | 1766 | 本轮提交 |

## 2. 性能（readall 40k，`--emit-mir`，`MAN_PHASE_TIME=1`，同机）
| 阶段 | R7 树（00:41，3 次） | R19 树（04:28，3 次） | 变化 |
|---|---|---|---|
| parse | 0.174（R16 树 0.168） | **0.148–0.151** | −0.023~−0.026（−13~−15%） |
| resolve（累计） | 0.353–0.366 | 0.331–0.335 | ≈−0.02（含 R17 后噪声） |
| check（累计） | 0.405–0.418 | 0.385–0.389 | ≈−0.02 |
| lower（累计） | 0.560–0.581 | 0.544–0.548 | ≈−0.02 |
| verify1（累计） | 0.691–0.712 | 0.675–0.680 | ≈−0.02 |
| borrow（累计） | 0.738–0.755 | 0.677–0.681 | **段 0.042→≈0.001**（R8 快路径） |
| moves（累计） | 0.865–0.883 | 0.678–0.682 | **段 0.128→≈0.002**（R8 快路径） |
| **verify2（总）** | **0.896–0.913** | **0.708–0.712** | **−0.19~−0.20s（≈−21%）** |
- 说明：R8（move/borrow 快路径，−0.17s）与 R17（解析器 token 移动，−0.024s）是两次主要收益；其余阶段本轮未动；readall 为合成最坏例（40k `let`+`+=`）；未做 `-O2` 编译时间/多机/真实负载；H3 连续夜间 soak 未实跑（明早/后续）。

## 3. 验证/门/CI
- 每轮全量门（`scripts/check.cmd`，含 QEMU 8/8 + H1 120 + docs Step + QEMU boot smoke）：R1–R19 各 1–2 次，最终 **1766/0/6/146**（R20 终验见 B5 台账/21 §392）。
- CI/release：R14–R18 推送均触发的 ci/release 均 **success**（R17/R18 含 windows-latest 全绿；dev-latest 随最新 release 覆盖，**候选 C 仍以 `b1d569b8` 归档为准**）；R19/R20 CI 见收口 commit 后回填（推送后观察）。
- **已知 flake**：R16（`e7a03dd6`）windows-latest 的 `manc` audit 测试 `struct_pointer_reads_and_writes_the_same_memory`（`crates/manc/tests/audit.rs:837`）失败一次；R16 未改 manc/codegen；本地全量门（manc 36/36）与 R17/R18 CI（含 windows）全绿 → 记为**一次性 flake/未再现**（继续观察；若再现排查 clang 版本/UB/测试环境）。
- 证据：`evidence-counts` 每轮 `-Update`/`-CheckOnly` OK；B2-R30 `checks` 声明随测试数 384→398 同步；`KNOWN_PITFALLS` P-139..P-157；21 §373..§392。

## 4. 仍未做/明早指针（不声称完成）
- **候选 C=`b1d569b8` 未动**；C+1（纯 C+1 = C + Linux SBOM 修复 `95052050`/`47ae162e` 评估）由 Lead 明早定；B5 提交均 post-C 且不入 C；dev-latest 现为最新 B5 release。
- GAP-03 余项：FnOnce、`Drop` trait、流敏感（`if c { drop(s) } else { s = new }` 混合路径）、循环携带字段级 init/drop flags、`Vec<S>` 元素级 move（`for x in v` 非 Copy）、`&mut` match 载荷 ref 绑定、`*r` 引用 T 细项、线程/锁/SMP、泛型 move、`Shared` 引用 T、自定义迭代器。
- GAP-25 余项：H3 连续夜间 soak（`-Hours 8` 未实跑）、`-O2` 编译时间/多机 RSS、Linux 宿主原生全量、resolve/lower/verify1 进一步优化、lexer。
- GAP-07 余项（页表/CR3/EFAULT/TOCTOU/DMA/`cap_revoke_all`/32 位 hosted 堆等）：硬件/设计边界，未动。
- GL-11c 余项：HashMap 非 i64 键/Entry、`vec_try_with_capacity`、`string_split`/`string_reverse`、`alloc_usage` 纳入 replace、`Vec<bool>` sort、自定义比较器二分等。
- 其它：Windows ISO VM（用户授权下载中/明早）、真机/物理 UEFI/NPU（GAP-32b 延后）、`#` 队列；`schedule` 无待发目标；本夜未申请 UAC/管理员。

## 5. 交接
- 台账：`docs/l9.5/mainline-40-rounds-2026-12-22-b5.md`（R1–R20 行 + 各轮小节；R21–R40 待续）；状态：`status/manifest.json`；`HANDOFF.md`；`规划清单/Man三环Gate清单.md`、`17`、`21`；证据：`docs/l9.5/gl-11c-*`、`gap-03-*`、`gap-25-*`（2026-12-23）。

## 6. 本轮终验（B5-R20，无代码改动）
- **全量门** `2026-12-23 04:25:24–04:36:46`（681.3s ≈11.4min；exit 0；**1766 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）；门期间 HEAD 保持 `1a4112eb`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）；`gl-05-qemu-verify-2026-12-22.json` 由本轮门刷新（`git_head=1a4112eb`；8/8 PASS）；**最终 1766 = 门 1766 + 0**。
- CI/release：**R19（`1a4112eb`）ci success（四 job 全绿）+ release success**；**R20（`f48c7220`）ci success（linux-full/ubuntu/ubuntu-arm/windows-latest 全绿；仅文档改动 → 不触发 release，符合预期）**；候选 C 仍 `b1d569b8` 归档未动。
