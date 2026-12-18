# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 245 轮已收口**（续期 **100→130**；项目 **103/130**；目标第 **3/30** 轮；自动轮次运行中；剩 27 轮：246–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 245 轮**（续期 **100→130**；项目 **103/130**；目标 **3/30**）：**`vec_try_reserve(v, additional) -> bool`（尝试扩容，失败返回 false 不 panic）**（按待修清单 / 100 轮审计 §6“Vec：`try_reserve`/`drain`/`retain`/`vec_iter`”；234 轮 `vec_reserve` 的可恢复对偶）。
  - **语义**：`vec_try_reserve(v, additional) -> bool`；成功保证 `cap >= len + additional`（按 `max(cap*2, len+additional, 4)` 增长；够用不分配）返回 **`true`**；**失败不 panic、Vec 内容与容量不变**返回 **`false`**——`len+additional` 溢出 `usize` / 容量倍增溢出 / `newcap*size` 字节溢出 / `malloc` 返回 null；`v` 须可变地点（`let mut`；不可变 → `E-TYPE-MISMATCH`“要修改 Vec，第一参必须是可变地点”）；第一参须 `Vec<T>`（`E-TYPE-MISMATCH`“第一个参数必须是 `Vec<T>`”）；`additional` 须 `usize`（`E-TYPE-MISMATCH`“vec_try_reserve 的附加容量”）；arity=2（否则 `E-CALL-ARITY`）；
  - 借用：等价写 Vec（`let s = &v; …; vec_try_reserve(v, 10)` → `E-BORROW-CONFLICT`“无法写入 `v`：它正被 `&v` 借用”）；**CS 内** `E-CS-EFFECT`（“`vec_try_reserve` 可能分配”）；**`#[no_alloc]`/ISR 视为分配**；`vec_reserve` 行为不变（仍 panic）；
  - 实现：`hir.rs` `VecBuiltin::TryReserve`；`resolve.rs` 映射；`check.rs` Vec 臂预取 `bool_ty` + TryReserve 臂；`mir.rs` `Rvalue::VecTryReserve`；`lower.rs` 同 VecReserve 降级；`emit.rs` 收集 `try_reserves`，新增 `@__man_vec_try_reserve_<elem>(ptr %v, i64 %add) -> i1`：`len+add` 溢出→false；`cap>=need`→true；`newcap=max(need, cap*2 未溢出, 4)`；`newcap > usize::MAX/size`→false；`malloc` null→false；成功 memcpy/free/写回→true；失败不改 `v` 的 ptr/len/cap；`Rvalue::VecTryReserve` emit 返回 `i1`；`print.rs`、`verify.rs`（ret/收集/CS 效果/`alloc_usage`）、`dce.rs`（写 v+读 additional、非纯）、`move_check.rs`、`l-borrow/check.rs`（读写/操作数/refs 同 VecReserve 臂）；13 章 §13.4、手册内建列表+说明更新；
  - 回归 `checks.rs::vec_try_reserve_runs_and_checks`（新）：`v=[1,2]`（cap 4）→`c0=4`；`add: usize=100`；`ok1=vec_try_reserve(v,add)`→true、`c1=102`；`ok2=vec_try_reserve(v,0usize)`→true；`huge=18446744073709551615`；`ok3=vec_try_reserve(v,huge)`→**false**、`c2=102`（不变）；再 `vec_push(v,3)`→`len=3`、sum=6；输出 **`4 102 102 3 6 1 1 0`**（exit 0）；负例：不可变 Vec → `E-TYPE-MISMATCH`+“可变地点”；借用 → `E-BORROW-CONFLICT`+“`v`”；CS → `E-CS-EFFECT`+“vec_try_reserve”；arity → `E-CALL-ARITY`+“vec_try_reserve”；非 Vec → `E-TYPE-MISMATCH`+“第一个参数必须是 `Vec<T>`”；`additional` 给 i64 → `E-TYPE-MISMATCH`+“vec_try_reserve 的附加容量”；`#[no_alloc]` 本地 Vec → `E-UNSUPPORTED`+“no_alloc”；
  - checks 346→**347**、全仓 1314→**1315**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1315** / 93 行 / **430.0s**（含 Linux musl 交叉 check）；conformance 13 / 57.07s；探针 8 / 2.51s；DAP 31 / 4.57s；test_cmd 17 / 6.02s；checks 347+1 ignored / 162.10s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`a6d8eec`）13 / 55.58s / 探针 2.51s / wall 60.81s；**收口重跑（`897a2d4`）13 / 57.45s / 探针 2.51s / wall 62.88s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50320494035` **success**（Windows 1315 + Ubuntu）；release run `50320493698` **success**（`dev-latest` Linux full **173,559,965 B**，digest `778d1983...`）。
- 证据：`docs/l6/vec-try-reserve-2026-12-18.md`、21 §231；代码基线 `897a2d4`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **103/130**（剩 27 轮：246–272）；目标 3/30（剩 27 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：**`vec_reserve` 仍 panic**（try 为新增，不替换）；**真实 OOM 的 `malloc→null` 失败路径未被测试强制触发**（测试只覆盖 `len+add` 溢出；倍增/字节溢出逻辑在 helper 里未逐条注入）；无 allocator 注入；`&mut Vec<T>` 作为第一参仍不收（与既有 Vec 内建一致：第一参须 `Vec<T>` 地点）；`drain`/`retain`/`vec_iter`/`try_with_capacity`；`String` 的 reserve/try_reserve；`&mut [T]` 可变切片/写穿；`String` 直接切片（先 `&str`）；结构体/元组基切片；非 Copy 元素切片（`Vec<&T>`/`&[&T]` 可用）；`str` 排序比较、`Hash`/`match` on `&str`、`&str` 变量 `@{}`、字符串按字符迭代/`find`/`split`/`trim`；`lanc test` 的 `String`/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 246 轮起，继续优先待修清单）

1. CI run `50320494035`（`897a2d4`）已确认 **success**（Windows 1315 + Ubuntu）；release `50320493698` **success**；直接开始第 246 轮。
2. **待修主线（剩 27 轮：246–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片**：`drain`/`retain`/`vec_iter`/`try_with_capacity`、`&mut [T]` 可变切片/写穿、`try_reserve` 的 OOM 注入/allocator 注入、`vec_reserve` 仍 panic、`&mut Vec` 第一参、数组/切片基借用消息渲染、特殊元素析构语义；
   - **str**：`String` 直接切片（先 `&str`）；`str` 排序比较（`<`/`>`）、`Hash`/`match` on `&str`；`&str` 变量 `@{}`；字符串按字符迭代/`find`/`split`/`trim`；`&mut str` 写穿；
   - **lanc test**：`String` 值/聚合/枚举/数组/切片断言（聚合 `==` OQ-22 禁止；可用 `assert(cond)`/逐字段或设计 `assert_eq` 内容比较）、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`；
   - **DAP 剩余**：`Vec<*const *const T>`、`(*p + 1)`、`*p + 1 + *q`、`*p.f()`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧、pause、词法块隐藏、跨平台/裸机、`&mut str` 显示；
   - **P0**：GAP-03/07/25 收口（真实硬件/多核、地址空间/syscall/UserPtr、parser 等价性/Linux 全量/独立评审）；
   - **GL-11**：编译期/静态/位域/const 泛型、NLL、`Box`/`HashMap`/async、真机/性能/独立验证、SMP/Cap/FFI/Drop 收口；
   - **资产/平台**：Windows full/portable/deb 更新、Linux 全量（OQ-U-01）、真机、独立评审、rpm（无 rpmbuild）、§18.8 剩余、CI arm64/Linux 全量。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. **并行会话注意**：本机有其它 DSH 窗口/并行 AI 在同一仓库工作（此前：`11e6358` 独立复核、并行 `dap` 测试占用 `target/` 导致 243 首次门 LNK1104）。提交前先 `git fetch`/`git log` 核对，**不要覆盖/回滚**；`sync-workspace.ps1` 是 Desktop→workspace 单向覆盖，若并行会话改了 workspace 镜像，先核对 Desktop 是否已含其内容再同步；`cargo test` 若遇 LNK1104 先查是否并行测试占用，等待后重跑。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/vec-try-reserve-2026-12-18.md`、`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§231
- 门：`scripts\check.cmd`（基线 **1315 绿**，约 7–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**`vec_try_reserve` 返回 i1（bool 约定），失败路径不得改 ptr/len/cap；`verify::alloc_usage` 里视为分配**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`897a2d4` CI `50320494035` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`897a2d4` run `50320493698` **success**（dev-latest 173,559,965 B）；`fad0cdc` run `50315614560` success（173,557,647 B）；`b857acf` run `50310753432` success（173,556,086 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + `vec_try_reserve`（245；尝试扩容不 panic）+ 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、`&str`/`&mut str`/`&&str`（244；字节偏移 + UTF-8 边界；`a<=b<=len` 否则 trap）；均只读）；`&str`/`&mut str` 内容 `==`/`!=`（239）、`assert_eq`/`assert_ne` `&str` 内容（240）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`String`/聚合 `==` 禁止（OQ-22）；`&mut [T]` 切片/写穿、`String` 直接切片、`str` 排序/`Hash`/`match`、`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**；`&str` 变量不能 `@{}`。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；245 `vec_try_reserve` 等价写 Vec；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–245 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 245 轮）

- 代码：`897a2d4`（`crates/l-hir/src/hir.rs`/`resolve.rs`/`check.rs`、`crates/l-mir/src/mir.rs`/`lower.rs`/`print.rs`/`verify.rs`/`dce.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/l-borrow/src/check.rs`/`move_check.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-try-reserve-2026-12-18.md`）；规范：13 章 §13.4、手册；证据 `docs/l6/vec-try-reserve-2026-12-18.md`、21 §231。
- 本地门：exit 0 / **1315** / 93 result 行 / 诊断码 99 / 全门 430.0s（含 Linux musl 交叉 check）；conformance 13 / 57.07s；探针 8 / 2.51s；DAP 31 / 4.57s；test_cmd 17 / 6.02s；checks 347 + 1 ignored / 162.10s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 55.58s / 探针 2.51s / wall 60.81s；收口重跑 13 / 57.45s / 探针 2.51s / wall 62.88s / commit `897a2d4`；groups 226/226 / ELF true / grammar 4。
- CI/release：`897a2d4` release `50320493698` **success**（dev-latest 173,559,965 B，digest `778d1983...`）；CI `50320494035` **success**（Windows 1315 + Ubuntu）；`a6d8eec` 文档 CI `50318291513` success；`3acc9e8` CI `50316159507` success。
- 账本：项目 **103/130**；目标 **3/30**；自动轮次运行中（剩 27 轮：246–272）；下一轮第 246 轮 = 104/130、目标 4/30。
