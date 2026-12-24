# B7-R2（新发现 P0 候选，IR 编号待 Lead/independent 登记，暂记 **IR-49 候选**）：Vec 变更与元素借用互斥（重分配/搬移 → 元素引用悬垂）（2026-12-25 凌晨）

> **状态**：实现/测试完成；全量门/CI 见 §5（回填）；**新 P0（IR-49 候选）修复待 Lead/independent 登记与独立复核（不自行定号/不自行关闭；P0 不 waiver）**；**IR-48 候选待 Lead/independent 登记与复核（B7-R1 `9fd186bf`）**；**IR-47 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；GAP-03/GL-11c 仍 OPEN；**D178**：C+4 冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED；暂不做 C+5）；**R23–R28/B7-R1/R2 不进 C+4**；**D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变；更新安装=先卸载再安装；GAP-35 OPEN）；L2。**范围**：`crates/l-borrow/src/check.rs` + `crates/lanc/tests/borrow_soundness.rs`；无诊断码/语法/其它 crates；测试 **1803→1804**；`borrow_soundness` 71→**72**；`checks` 406 不变。

## 1. 新缺陷（P0 unsound FN；B7-R2 边界探测；R1 `9fd186bf` 代码；rustc 1.100.1 拒 E0499）
```man
struct SV { v: Vec<&mut i64> }
let mut z1 = 3; let mut z2 = 4
let mut sv = SV(vec_new()); vec_push(sv.v, &mut z1)
let q: &mut i64 = &mut *sv.v[0]
vec_push(sv.v, &mut z2)   // R1 exit 0（FN；push 可能重分配 → q 悬垂/UAF；rustc E0499）
*q = 6
```
- **L10/L12** 字段 Vec：`q = &mut *sv.v[0]` 后 `vec_push(sv.v, &mut z2)`（不管是否再用 q）→ 旧 exit 0；
- **L15** `vec_clear(sv.v)`、**P1** `vec_pop(sv.v)` 等变更容器 → 旧 exit 0；
- **L16** 裸 Vec `v`：`q=&mut *v[0]` 后 `vec_push(v, &mut z2)` → 旧 exit 0；
- **P2** 共享 `q=&*sv.v[0]` 后 push → 旧 exit 0；
- 根因：写 `sv.v` 的 probe root=`sv`，不匹配 q 事实（root=`z1`、ancestors=`[sv]`）；`conflict_with_excluding` 的祖先冲突（R20）只覆盖 probe 路径以 `Deref` 开头（`**r`），字段 Vec 写不触发。

## 2. 修（`crates/l-borrow/src/check.rs`）
- 新增 `vec_mut_conflict_diag` + `check_vec_mut`：Vec 变更操作（VecPush/VecExtend/VecPop/VecClear/VecShrinkToFit/VecReverse/VecTruncate/VecDrain/VecSet/VecInsert/VecRemove/VecSwapRemove/VecRetain/VecSort/VecReserve/VecTryReserve 及 `&mut v[a..b]`）在普通 `check_write_place` 未命中时，补**祖先冲突**：
  - 命中条件：`holder` 为**引用类型局部**（`q: &/&mut ...`）、`fd.root != 容器根`、`fd.ancestors.first() == Some(容器根)`（即 `&mut *sv.v[i]` 直接经容器元素重借用）；
  - 排除：`let r = v[0]` 复制引用值（holder=r、ancestors 首项为来源链非容器）；R18 字段移动重挂事实（holder 结构体/临时）；其它 Vec 的 push（`push(sw.v,..)`）不受影响。
- 诊断：`无法写入 `sv.v`：它正被 `&mut z1` 借用`（rustc E0499 对应；help 提示借用结束后再变更）。
**不改**：写兄弟元素根（R1）；`*q` 写；读兄弟/length；q 死后 push+写旧根；R18 `sa.v = sb.v`；dyn Trait `Vec<&dyn Op>` 元素方法/复制（`let r = v[0]`）。

## 3. 行为（实测；rustc 1.100.1 对照）
| 用例 | R1 | B7-R2 |
|---|---|---|
| L10/L12 字段 Vec push while q live | exit 0（FN） | **拒** |
| L15 clear / P1 pop while q live | exit 0（FN） | **拒** |
| L16 裸 Vec push while q live | exit 0（FN） | **拒** |
| P2 共享 q 时 push | exit 0（FN） | **拒** |
| L11/L17 q 死后 push 再写旧根 | 允 | **允** |
| L18 读兄弟元素 / 读 len | 允 | **允** |
| P3 向别的 Vec push（q 仍活跃） | 允 | **允** |
| R18 `sa.v = sb.v` 字段移动 | 允 | **允**（ref-holder + ancestors.first 过滤） |
| dyn_storage `Vec<&dyn Op>` 元素方法/复制 `let r=v[0]` | 允 | **允**（复制引用值不算容器借用） |
| R-12 对照 11 用例 | 11/11 | **11/11**（`r12-b7r2.json`；binary sha `39CF29BC…`） |
| 示例 19 | 正确 | 正确（`r16=6,5 r17=6,5,7 r18=7,5,1 r19=6,5,4 r19b=5,1`） |
| B7-R1/R23–R28 回归 | 通过 | **通过**（borrow 72/72；dyn_storage 3/3；全部套件绿） |

## 4. 测试
- 新增 `vec_mutation_while_element_borrowed`（**5 拒 + 2 允**）：字段 Vec push / clear / pop / 共享 q push / 裸 Vec push → 拒；q 死后 push+写旧根、向别的 Vec push → 允。
- `borrow_soundness` 71→**72**；总测试 1803→**1804**（1808 tests / 6 ignored / 1802 cargo-passed / +2 rerun）；`checks` 406 不变；bins 129；诊断码 102。
- 回归：`borrow_soundness` 72/72；`dyn_storage` 3、`closure_owned_capture` 7、`ref_container_borrow` 2、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`method_receiver` 9、`box_heap` 7、`move_borrow` 3、`nll` 2、`nll_driver` 3、`field_moves` 3、`init_flow` 11、`box_field_move` 6、`checks vec_` 38 全过；`clippy --all-targets -- -D warnings` 通过。
- `evidence -Update` → 129/1808/6/1802/1804；`-CheckOnly` OK（B2 72、`checks` 406 同步）；`manifest.tests=1804`。

## 5. 全量门/CI（回填）
- 全量门：**尝试1 失败（环境瞬时：`closure_owned_capture::fnmut_closure_method_calls_auto_mutate_captures` 的 `--run` 链接 `lld-link: error: failed to write output ...\lanc-29416\a.out: permission denied`（clang/lld-link 写输出被拒；该测试单独重跑 7/7 通过、此前独立跑亦通过，非代码问题））**；**尝试2 通过：`22:53:00–23:05:54`（774.3s ≈12.9min；exit 0；1804 passed / 0 failed / 6 ignored / 146 行；QEMU 8/8 PASS；TOTAL 34 passed / 0 failed；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS；孤儿 0）**；窗口 `4834f474`（含 Lead/其他线更新）；committed crates 仅 `crates/l-borrow`+`tests/borrow_soundness.rs`；发布冻结 D121–D138：`release.yml` 已停（`56b9f52b`）；B7-R2 只跑 CI。
- CI：**`152baa88` CI run 51611141598 = completed/success（仅 `ci`；4 job 全绿：linux-full、windows-latest、ubuntu-24.04-arm、ubuntu-latest；release 未触发——D121–D138 发布冻结）**；无发布；P0 不 waiver；L2。
- **IR-49 候选（B7-R2）与 IR-48 候选（B7-R1）待 Lead/independent 登记与独立复核（未登记前不自行定号/不自行关闭；P0 不 waiver）**；**IR-47 已 CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）**；P0 不 waiver。
- **IR-48 候选**（B7-R1；元素借用保活整个聚合——兄弟元素根写拒）：待 Lead/independent 登记与复核。
- **IR-47**：CLOSED_BY_REVIEW（P26 `80d14220`；v36 47/CLOSED 31/OPEN 7；P0 3：IR-01/02/03；P2 4）；IR-46 CLOSED（P25/D182）；IR-43/44/45 CLOSED（D177/v32）。
- **C+4（D178）**：冻结留档（pinned `7539ff37`；不验收/不重打/不发布/final DEFERRED）；暂不做 C+5；**R23–R28/B7-R1/R2 不进 C+4**；C+3/C+2 未动；R20 HOLD；无发布；L2。
- **D179/D180**：范围=语言设计清单+编辑器开发清单（Pure 系统暂缓/慢速保留；BOMB/1.0 全清单暂不修改；Gate-L→Gate-E 不变）；更新安装=先卸载再安装（GAP-35 OPEN）。

## 6. 边界（诚实）
- 覆盖：字段 Vec/裸 Vec 的 push/clear/pop/set/insert/remove/truncate/drain/retain/sort/reverse/shrink/reserve 等变更 + `&mut v[a..b]` 与元素借用互斥（直接经容器重借用）；共享 q；其它容器不受影响；复制引用值/字段移动/dyn Trait 元素方法保持允。
- 保守/未覆盖：元素借用经**动态下标** `&mut *sv.v[idx]`（多候选祖先链首项可能非容器根）与 Vec 变更的互斥未穷举；`&mut *o.i.v[0]` 嵌套字段若祖先链首项为 o 则覆盖；数组元素借用与数组整体重赋值/长度变更（若存在）；HashMap 变更与元素借用；`vec_extend` 自扩展（已有 B5-R16）；`vec_len` 等只读不受影响；外部调用逃逸未建模。
- 回归保护：`dyn_storage` 的 `let r = v[0]`（复制 `&dyn Op` 出来）不计容器借用——靠 holder 引用 + `ancestors.first()==容器根` 过滤；R18 字段移动靠 holder 非引用过滤。
- **GAP-03 仍 OPEN**（FnOnce、自定义迭代器、线程/锁/SMP 等）；GL-11c/GAP-07/25 仍 OPEN；**Gate-L NOT PASSED；1.0 未完成**；候选树不含 B7；无发布；P0 不 waiver；L2。
