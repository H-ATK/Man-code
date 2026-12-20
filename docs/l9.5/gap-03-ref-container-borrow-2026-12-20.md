# GAP-03 主线新一批 R6（2026-12-20）：引用装进聚合/容器/字段后的借用跟踪（瘦引用/`&mut`/`&str`/`&dyn`，修悬垂）+ 返回含引用聚合拒绝

> 新一批 40 轮（用户 2026-12-20 08:14“继续。每轮结束后自动下一轮。直接开40轮”）**R6/40**；GAP-03 第四刀。前置：R1 enum match move（`f65c10a`）、R2 user_read/write_checked（`58b0e8b`）、R3 GAP-25 十路（`b0cad23`）、R4 引用后移出拒绝（`122c1c6`）、R5 闭包捕获 owned + `&dyn` data 借用跟踪（`043d5fd`）。
>
> 本轮把 R5 第二半（仅胖指针 `&dyn Fn`/`&dyn Trait`）扩到**所有引用**（`&T`/`&mut T`/`&str`/`&dyn`/切片）装进 struct/tuple/array/enum/Option/Vec/Box/闭包 env 后的借用跟踪，并补 `ty_contains_ref` 递归（返回含引用聚合 → `E-BORROW-ESCAPE`）。**仍不做**普通瘦引用局部拷贝 `let q = r`、`for x in &v` 迭代器借用、`&mut` 多持有者、线程/锁/SMP 等；**GAP-03 仍 🟡、Gate-L 未过、无发布**。

## 1. 旧代码实测（R6 前探针；全部 `--check` 0，运行时悬垂/静默错值）

| # | 程序（`s: String = string_from(..)`） | 旧 `--check` | 旧 `--run` | 性质 |
|---|---|---|---|---|
| t1 | `struct R{r:&String}`；`let w=R(&s); drop(s); string_len(*w.r)` | 0 | 0 | 悬垂读（堆已释放；len 来自旧栈槽） |
| t2 | `struct H2{t:&str,k:i64}`；`let h=H2(&s as &str,1); drop(s); str_eq(h.t,"abc")` | 0 | **1（静默错值）** | `&str` data 指向已释放堆 |
| t3 | `Option<&String>`；`Option::Some(&s); drop(s); match` 读 | 0 | 0 | 悬垂读 |
| t4 | `Vec<&String>`；`vec_push(v,&s); drop(s); string_len(*v[0])` | 0 | 0 | 悬垂读 |
| t5 | `fn mk() R { let s=..; return R(&s) }`（struct 含 `&String` 字段） | 0 | 0 | **返回悬垂引用逃逸**（`ty_contains_ref` 漏 Struct） |
| t6 | `struct Rm{r:&mut String}`；`let w=Rm(&mut s); s=string_from("zzzz"); string_len(*w.r)` | 0 | **1（静默错值）** | `&mut` 字段悬垂（旧值被覆盖） |
| t7 | `let w=R(&s,1); let w2=R=w; drop(s); string_len(*w2.r)` | 0 | 0 | 拷贝后悬垂 |
| t8 | `enum E{A(&String),B}`；`let e=E::A(&s); drop(s); match e{E::A(r)=>string_len(*r),..}` | 0 | 0 | enum 载荷悬垂 |

（`t1/t3/t4/t7/t8` `--run` 0 是读旧栈槽 len 凑巧；`t2/t6` 直接错值。全部是 UAF/悬垂家族。）

## 2. 修

### 2.1 `l-borrow/src/check.rs` pass_edges：从胖指针扩到所有引用

- 辅助 `ty_contains_ref(types, ty, depth)` 递归：`Ref`/`Slice` → true；`Array`/`Vec`/`Box` → 元素；`Tuple` → 任一项；`Struct` → 任一字段；`Enum` → 任一变体字段；`Closure{env}` → env；`HashMap` → key/value；深度上限 32。`is_fat_dyn` 仍保留（只用于 `Use` 规则判定普通瘦引用局部拷贝）。
- 传播边（把借用事实从 data/临时引用 → 真正持有引用的局部/根）：
  1. `Aggregate` 目标含引用（`R(&s)`、`H2(&s as &str,..)`、`E::A(&s)`、`Option::Some(&s)`、`[&s,..]`、`(&s,..)`、`Holder(&c as &dyn Op)`、含引用字段 struct 的构造/拷贝）→ 各「类型含引用」的操作数局部 → 目标局部；
  2. `VecPush`/`VecSet`/`VecInsert`：value 含引用 且 容器 `vec` 类型含引用 → `value → vec` 根局部（容器是 `vec` 操作数，赋值目标是返回的 usize/()）；
  3. `BoxNew`：value 含引用且目标含引用 → value → 目标局部；
  4. `Use(p)`：源/目标类型都含引用，且（目标有投影 / 源有投影（`w.r` 字段取出） / 目标不是直接 `Ref`（`let w2 = w`）/ 任一侧胖指针）→ `p → 目标根`；**普通瘦引用局部拷贝 `let q = r`（两侧直接 Ref、无投影、非胖指针）保持旧语义不走**；
  5. `EnumPayload`：源/目标含引用（`E::A(r)`、`Option::Some(r)` 提取）→ 枚举根 → 绑定局部。
- 事实持有者 = 传播链上所有下游局部（`stmt_new` 创建点登记）；`drop(x)`（`check_drop` Mut 探针）/`let g = x`（`Rvalue::Use` owned → Mut）/写（`s = ..`）/调用实参/聚合/`box_new`/`vec_push` 等移动点与活跃事实冲突 → `E-BORROW-CONFLICT`「无法析构/移动/写入 `x`：它正被 `&x`/`&mut x` 借用」。
- **NLL 修正 1（`drop(x)` 不计作对 x 所借用值的使用）**：`stmt_use_def` 的 `Statement::Drop` 不再 `uses.push(local)`——Man drop glue 只释放自有堆/字段，**不读引用**；借用活到持有者的最后一次**真实使用**。否则 `let mut w: Vec<&str> = vec_new(); let s = string_from(..); vec_push(w, &s); return 0` 中 w 持有 `&s`、w 声明在 s 前 → w 的 drop 在 s 之后，Drop 计 use 会让 w 的借用活到 drop(w) → 误报「无法析构 s」。显式 `drop(s)`/写/move 的冲突由探针与 NLL 直接判（不依赖 Drop-as-use）。3 个既有 `Vec` 下标/`vec_set` 测试（`vec_element_args_coerce_string_refs`/`vec_index_read_write_copy_elements_runs`/`vec_index_through_refs_and_rules`）由此恢复（未改测试、未削弱断言）。
- **NLL 修正 2（paths 上永不确定义的 pending 持有者释放）**：pass_edges 预登记的下游持有者事实在其定义语句前为 pending（不能按活跃性释放）；若某路径**永远不会定义**该持有者（如 `let w = R(&s); if .. { return 1 }; let w2 = w` 的提前返回路径：事实已复制给 w2/x，但它们在该路径未定义），pending 会一路留到 `drop(s)` → 误报。新增 `may_def_after[bi]`（本块或可达后继定义过的局部，后向不动点）：pending 持有者若不在 `may_def_after[bi]` → 释放（块入口/语句后/终结符后三处 retain 同步）。`let w2 = w; let x = w.r;` 之后正常使用/提前返回均不再误报。

### 2.2 `l-hir/src/check.rs::ty_contains_ref` 递归补齐（返回含引用聚合拒绝）

- 原仅 `Ref`/`Slice`/`Array`/`Tuple`/`Volatile`/`Mmio`/`Shared`；补 `Vec`/`Box`/`Struct`/`Enum`/`Closure{env}`/`HashMap`（深度 32）→ `fn mk() R { let s=..; return R(&s) }`、`fn wrap(s:&String) R { return R(s) }`、`fn mk() E`、`fn mk() Option<&String>`、`fn mk() Vec<&String>` 全部 `E-BORROW-ESCAPE`。文案更新为「函数不能返回引用（含结构体/枚举/容器/闭包里的引用）：v1 没有生命周期，无法证明引用在调用者那里仍然有效」。
- 与既有「返回 `&T` 一律拒绝（v1 无生命周期）」保守规则一致；参数派生的返回也拒绝（1.x 生命周期支持后再放开）。**未新增诊断码**（仍 101）。

## 3. 测试与证据

- 新测试文件 `crates/lanc/tests/ref_container_borrow.rs`（**2 项**）：
  - **`refs_in_aggregates_keep_source_borrowed`**：**17 负例**——
    - `E-BORROW-CONFLICT`「无法析构 `s`：它正被 `&s` 借用」：struct `&String` 字段、`&str` 字段、`Option<&String>`、`enum E::A(&String)`、`Vec<&String>`、结构体拷贝后 drop、字段取出 `let x = w.r` 后 drop、闭包捕获 `&s` 后 drop；
    - 「无法移动 `s`：它正被 `&s` 借用」：`let g: String = s` 移走来源；
    - 「无法写入 `s`：它正被 `&s` 借用」：`&str` 字段后 `s = ..`；「无法写入 `s`：它正被 `&mut s` 借用」：`&mut` 字段后 `s = ..`；「无法析构 `s`：它正被 `&mut s` 借用」：`&mut` 字段后 `drop(s)`；
    - `E-BORROW-ESCAPE`：返回 struct（局部来源 / 参数来源）、enum、`Option<&String>`、`Vec<&String>`。
  - **`refs_used_before_source_drop_are_allowed`**：正向 `--run` 0——struct（读/拷贝/字段取出）、`&str` 字段、`Option<&String>`、`enum E::A`、`Vec<&String>`、闭包捕获 `&s` 全部先使用后 `drop(s)`；`&mut` 字段在 `if` 块内使用、块末结束借用后 `m = ..` 重赋值。
- 定向：`cargo test -p lanc --test ref_container_borrow` **2/2**（2.05s）；P-51 复跑 `--test checks` **370/1 ignored** + `--test cli` **36** + `--test lsp` **6** + `--bin lanc` 63（在 `17ed65a`）；377 新测试 `target_add_file_error_paths` 在最终 HEAD 单跑 **1 passed**；旧代码 `--check` 0 的 8 组探针 t1–t8（上表；非「旧 FAILED」测试——旧行为是放行）。
- 回归：`checks` **365 passed / 1 ignored**（159.60s；含 R6 修 NLL 后恢复的 3 个 `Vec` 下标/`vec_set` 测试）+ `dyn_storage`/`foreach_ownership`/`closure_owned_capture`（3）/`move_out_of_ref` 全过（合计 376 passed / 0 failed / 1 ignored）。
- **precheck**（2026-12-20 10:24:30–10:28:32，**241.8s**；树 `9722bd8`（含修复 AI 367–370：`dap` 102、`cli` 34、`checks` 366；370 含 `target add --file` 路径穿越修复）+ R6；开跑前 musl check exit 0）：`cargo check -p lanc --target x86_64-unknown-linux-musl` 0；`l-frontend`（含 contract）/`l-types`/`l-hir`/`l-mir`/`l-borrow`/`l-codegen-llvm` 单测、`--bin lanc`（63）、`lanc`（`checks` 366/1 ignored、`enum_drop`、`move_borrow`、`move_out_of_ref`、`closure_owned_capture`、`ref_container_borrow`、`hashmap`、`user_copy`、`user_ptr`、`user_range`、`user_rw_checked`、`audit_cap`、`cap_lifecycle`、`box_heap`、`test_cmd` 24、`cli` 34）全过 → **59 result 行 / 857 passed / 0 failed / 1 ignored**；`clippy` 0；`fmt --check` 0。
- **官方门（2026-12-20 10:28:44–10:38:00，开跑 HEAD `e878a7d`（D90；含修复 AI 371；树含 R6 未提交改动）；默认 target、串行）**：**exit 0 / 1559 passed / 0 failed / 6 ignored / 127 result 行 / 555.2s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1（1.92s）；conformance 14/14（147s，十路）；checks 367 passed/1 ignored、cli 34、dap 102、lsp 5、fmt 7、test_cmd 24；**1559 = 门快照基线 1557（R5 最终 1554 + 修复 AI 367 `dap` 1 + 369 `cli` 1 + 370/371 `checks` 2，按门实测校准）+ R6 `ref_container_borrow` 2**。**P-51**：窗内 372（`09dda89`：toml BOM 容忍 + checks 367→369）、373（`dfce917`：单文件命令多输入 exit 2 + cli 34→35）、374（`843ca8d`：LSP inlayHint 字符边界 + lsp 5→6）、375（`b9a4158`：顶层 help 补单文件选项 + cli 35→36）、376（`17ed65a`：doctor D16 校验 manifest `bytes` + checks 369→370）落盘（372/373/375/376 含产品代码；374 仅测试）→ 门末 HEAD `17ed65a`；窗内增量 checks +3、cli +2、lsp +1 = **+6 → 最终 1565**（= 门 1559 + 6；按门实测口径）。**P-51 定向复跑**：`17ed65a`（376）先 `cargo build -p lanc` 再 touch `tests/checks.rs`/`tests/cli.rs`/`tests/lsp.rs` 跑 `--bin lanc` **63/63** + `--test checks` **370/1 ignored** + `--test cli` **36/36** + `--test lsp` **6/6**（全过，exit 0）；其后 377（`b245b9a`：空/过短 `.tar` 诊断 + `--file` 负路径闭环；`targets.rs` + `tests/checks.rs`，checks 370→371）落盘 → 最终 HEAD `a62abef` 上单跑 377 新测试 `target_add_file_error_paths` **1 passed**（1.39s）。**坑**：P-51 首轮（10:38:35）`lanc_help_documents_single_file_flags` 失败——门构建的 `target\debug\lanc.exe`（10:37:49）早于 375 落盘（10:38:02），`cargo test --bin` 没刷新独立 bin → 旧 help；`cargo build -p lanc` 后复跑通过（**P-51 定向前先 build 独立 bin**）。
- **CI**：R6 推送后触发（写稿时 pending；R7 回填）。**R5 `5347fba` ci success**（id `50569328537`；R5 收口；`043d5fd` 无独立 run）；**R4 `c747555`** ci success（release cancelled）；**367 `31108e3` ci success + release success**（`50569240337`/`50569240336`）；**372 `09dda89` ci success**；**D90 `e878a7d` ci success**；R6 期工件 `conformance-report-windows` **1600B**（run `50570435160`）/1599B（`50570925792`）已见（大小随测试数增长，非失败）；修复 AI 372–377 runs 写稿时多为 in_progress（由修复 AI 跟踪）。
- **提交/孤儿**：**门后孤儿 0**；提交 **`27ffe06`**（9 文件 +624/−66；闭包 R6 全链路：borrow/check.rs + l-hir/check.rs + 测试 + 证据 + 22/17/三环/10/21 §296/P-63）+ 状态提交（HANDOFF/manifest/交接/台账/hash/CI 回填）。
- 测试总数：**门 1559**（= 门快照 `e878a7d` 基线 1557 + `ref_container_borrow` 2；基线按门实测校准 = R5 最终 1554 + 修复 AI 367 `dap` 1 + 369 `cli` 1 + 370/371 `checks` 2；cargo workspace 1557 + 2 显式 ignored）→ **最终 1566**（门 1559 + 窗内 372 `checks` 2 + 373 `cli` 1 + 374 `lsp` 1 + 375 `cli` 1 + 376 `checks` 1 + 377 `checks` 1）；诊断码 **101**。

## 4. 边界（如实）

- **普通瘦引用局部拷贝** `let q = r` 仍保持旧语义（`let r = &s; let q = r; drop(s); string_len(*q)` `--check` 0、`--run` 0）；`let r = &s` 后 r 从未使用则 `drop(s)` 允许（NLL：未使用借用立即结束）。
- `&mut` 事实仍只挂「最靠后非 `tmp` 持有者」；`&mut` 存进多字段/多容器未单测。
- `for x in &v` 迭代器借用、`for x in v`（`Vec<&str>`）元素借用的生命周期跟踪未做（既有 for 语义）。
- 返回含引用聚合**一律拒绝**（含参数派生；保守，与返回 `&T` 一致）；`Result<&String, i64>` 等同样拒绝。
- `Vec<&str>` 按 Rust 式声明序：`let mut w: Vec<&str>` 先于 `s` 声明、`s` 在 w 仍被使用后 drop 仍允许（w 的最后真实使用之后借用结束；drop(w) 不读引用）；显式 `drop(s)` 且 w 之后再用 → `E-BORROW-CONFLICT`。
- 仍缺：FnMut/FnOnce、`Box` 字段部分移动、按 arm 结束 Drop、下标移出/部分 move、`*r` 显式 replace/swap、`&mut` 多持有者、`for` 借用、线程/锁/SMP/litmus、OQ-U-07/08/09；**GAP-03 🟡**。
- **门事件**：R6 门快照 `e878a7d` 含修复 AI 367–371（367 dap 帧选择 101→102、368 DAP 临时目录清理、369 cli 33→34、370 `target add --file` 路径穿越 + checks、371 `target remove` triple 路径穿越 + checks）；`a2164f8`（371 产品修复）在 precheck 之后、门开跑前落盘，进快照未进 precheck。窗内 372–377 已落（见 P-51；含 372 toml BOM、373 单文件多输入 exit 2、375 顶层 help、376 doctor D16 bytes 校验、377 空/过短 `.tar` 诊断等产品改动）→ 门末 `17ed65a` + 377 `b245b9a`；已定向复跑（377 新测试单跑）。**D90（`e878a7d`，2026-12-20；用户 10:34「D90 已批：全部功能不后置」）：1.0/Gate-L 功能完整性裁决——全部功能必须实现、不后置/不省略（OQ-U-05/06/07/08/09、GL-04b、UEFI、GL-11、GL-08/09/10、手册/dogfood/契约/COMMON-01）；完成度约 60–65%**；R6「仍缺」清单均为 1.0 必做项（不再以后续版本边界关闭 GAP-03）。
