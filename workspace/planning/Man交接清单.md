# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 241 轮已收口**（项目 **99/100**；目标第 **9/10** 轮；自动轮次运行中；剩 1 轮：**242 = 100 轮收口审计**）。
> 100 轮收口审计待第 242 轮（`docs/l9.5/final-audit-2026-12-18-100.md`）；90 轮审计：`docs/l9.5/final-audit-2026-12-18-90.md`（80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 另：2026-12-18 并行新增 `docs/strategy/man-language-family-platform-plan.md`（`3917d3a`）、`63ca2bf` 办公优先路线（P-O）、`379b880` P-O 办公预览首批验收矩阵（20 项）——**均非 Gate-L 阻塞项**，不覆盖、不回滚。

## 一、当前进行到哪一步

- **第 241 轮**（项目 **99/100**；目标 **9/10**）：**`&Vec`/`&mut Vec`/`&&Vec` 引用链切片 + `&&Vec` 引用链下标**（补 237 缺口与待修“`&&Vec<T>` 下标”）。
  - **切片基**：`Vec<T>` 或任意层指向 `Vec` 的引用链——`let r=&v; let s=r[a..b]`、`let rm=&mut v; let s=rm[a..b]`、`let rr=&r; let s=rr[a..b]`；结果仍 `&[T]` **只读视图**（`&mut Vec` 切片也只读；写元素仍 `E-ASSIGN-IMMUTABLE`）；仅 Copy 元素、`a/b` 须 `usize`、`a<=b<=len` 否则 trap；基仍须地点；**数组/`&[T]` 再切片仍未做**（`E-TYPE-MISMATCH`“只支持 `Vec<T>` 基（含 `&Vec`/`&mut Vec`/多层引用）”/`E-UNSUPPORTED`）；
  - **下标**：`&&Vec<T>` 等引用链下标读/写可用（与 223/224 同规则；经 `&mut Vec` 链可写，`&Vec`/`&&Vec` 链写 `E-ASSIGN-IMMUTABLE`）；
  - **借用（v1 词法）**：切片借用落在基的引用局部（root=r；holder=s）；`r` 的借用仍保护 `v` → `let r=&v; let s=r[0..1]; vec_push(v,2)` `E-BORROW-CONFLICT`；`let rm=&mut v; let s=rm[0..1]; rm[0]=9` `E-BORROW-CONFLICT`（切片作用域内不能经 `rm` 写；需内层块）；`let r=&v; let rr=&r; rr[1]; vec_push(v,2)` `E-BORROW-CONFLICT`；块结束释放；
  - 实现：`l-hir/check.rs`：`Slice` 基剥引用链到 `core`；`Index` 的 `Ref` 臂泛化为剥到终点（`Vec`+Copy；非 Copy 仍拒；终点非 Vec 报原错）；`l-mir/lower.rs`：`Slice` 在 `lower_place(base)` 后逐层 `Projection::Deref`；`Index` 读路径与 `try_place` 两处 `(seq, vec_deref)` → `(seq, vec_derefs)`，len/元素地点按序推入全部 Deref；`&[T]` 保持切片路径；`Rvalue::VecSlice.vec` 可为带 `Deref` 投影 Place（codegen 不变）；10 章 §3.1、13 章 §13.4（224/237）、手册更新；
  - 回归 `checks.rs::vec_ref_chain_slice_and_index`（新）：`v=[10..50]`；`if` 块 `r=&v; s=r[1..4]` → 20+40+120+20+0=**200**；`rm=&mut v; s2=rm[1..3]` → 20+30+30=**80**；单独块 `rm[4]=55`；`rr=&r; s3=rr[1..3]` → +20+30+20=**150**；块结束 push 60 → len 6；输出 `200 150 6`（exit 0）；借用三例（`&Vec` 切片+push、`&mut Vec` 切片+`rm[0]=9`、`&&Vec` 下标+push）→ `E-BORROW-CONFLICT`；`Vec<String>` 的 `&Vec` 切片/`&&Vec` 下标 → `E-UNSUPPORTED`+“不是 Copy”；237 原 `&Vec` 负例改为 `&[T]` 再切片负例后仍过；
  - checks 343→**344**、全仓 1311→**1312**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1312** / 93 行 / **707.6s**（含 Linux musl 交叉 check）；conformance 13 / 97.54s；探针 8 / 2.89s；DAP 31 / 10.34s；test_cmd 17 / 5.71s；checks 344+1 ignored / 188.46s；**门后孤儿 0**；clippy 0；无门失败；
  - **CI/release**：CI run `50302320600` **success**（Windows 1312 + Ubuntu），release run `50302320690` **success**（dev-latest 173,552,901 B，digest `0a602823...` 与 SHA256SUMS-linux 一致）。
- 报告：首跑（`9bb0ec2`）13 / 73.66s / 探针 3.18s / wall 80.41s；**收口重跑（`6006a7c`）13 / 149.82s / 探针 6.35s / wall 158.89s**；groups 226/226 / ELF true / grammar 4。
- 证据：`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、21 §227；代码基线 `6006a7c`。
- **Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **99/100**（剩 1 轮：242 = 100 轮收口审计）；目标 9/10（剩 1 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：数组 `[T;N]` 切片（数组版 helper）、`&[T]`/`&mut [T]` 再切片（胖指针版 helper）、`&mut [T]` 可变切片/写穿、非 Copy 元素切片（`Vec<&T>` 可用）；`&mut Vec` 切片冲突消息 `rm.*.ptr.*[…]` 渲染不够友好；v1 词法边界（切片作用域内不能 `rm[i]=x`）；`try_reserve`/`drain`/`retain`/`iter`、`vec_get` owned 设计；`String` 值/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；`str` 排序比较/切片、`Hash`/`match` on `&str`；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 242 轮 = 100 轮收口审计轮）

1. CI run `50302320600`（`6006a7c`）已确认 **success**（Windows 1312 + Ubuntu）；release `50302320690` **success**；直接开始第 242 轮（100 轮收口审计）。
2. **第 242 轮（项目 100/100；目标 10/10；自动轮次运行中最后一轮）应做 100 轮收口审计**：
   - 写 `docs/l9.5/final-audit-2026-12-18-100.md`（参考 `final-audit-2026-12-18-90.md` 结构：本轮/90 轮以来交付、测试/门/CI/release 证据、待修清单剩余、P0/GAP/GL-11 真实状态、Gate-L 未过/无发布、额度用尽后停止自动轮次、需用户续期）；
   - 更新 `HANDOFF.md`、`Man语言-待修清单.md`、`status/manifest.json`（auto_round_status：第 242 轮收口、100/100 用尽、自动轮次停止、需用户续期）、`21` 章 §228、`AGENTS.md`、滚动交接清单；
   - 若时间允许可再带一个小代码改动（如 DAP `Vec<*const *const T>` 或数组切片），但**审计与收口优先**；`scripts\check.cmd` 需绿（若只改文档则沿用 1312 基线；若改代码需重跑门+CI）；
   - **100/100 额度用尽后自动轮次停止，需用户续期**（不得进入第 243 轮）。
3. 每轮收尾仍按既有纪律：`scripts\check.cmd` 绿（含 Linux musl 交叉 check；**不要覆盖成非 ASCII 的 TEMP/TMP**；`check.ps1` 保 UTF-8 BOM）→ 更新 manifest/HANDOFF/待修/`17`/`22`/`21`/`AGENTS.md` → `sync-workspace.ps1` → `同步AI规则.ps1` → 代码/规则/文档/`docs_commit` 提交 → push → 验证 `HEAD==origin/main`、镜像 `-Check`、门后孤儿 0 → 覆盖本文件。
4. 并行 AI 提醒：同步前先核对 `git log`/`git status`，不要覆盖/回滚；桌面与镜像一致。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-90.md`（100 轮待 242）、`final-audit-2026-12-18-80.md`、`final-audit-2026-12-17-70.md`、`-60.md`、`final-audit-2026-12-16-50.md`；DAP/测试/编译器证据：`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`、`docs/l6/mut-str-target-2026-12-18.md`、`docs/l6/dap-compound-pointer-2026-12-18.md`、`docs/l6/lanc-test-assert-messages-2026-12-18.md`、`docs/l6/conformance-expansion-2026-12-18.md`、`docs/l6/dap-pointer-to-pointer-2026-12-18.md`、`docs/l6/vec-insert-remove-2026-12-18.md`、`docs/l6/vec-clear-free-owned-2026-12-18.md`、`docs/l6/vec-owned-elements-2026-12-18.md`、`docs/l6/vec-index-refs-2026-12-18.md`、`docs/l6/vec-index-2026-12-18.md`、`docs/l6/dap-*.md`、`docs/l6/lanc-test-*.md`、`docs/l6/*-2026-12-17.md`；历史：`21` 章 §162–§227
- 门：`scripts\check.cmd`（基线 **1312 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15；新增 DAP 辅助函数也要加，否则 Linux musl 交叉 check 失败）；Defender 误报 Man 生成的 `a.out` 见 P-16；`TEMP` 不得为中文/含空格路径（QEMU boot 串口为空）；测试/源码注释以 `/// + ...` 开头会被 clippy 当 markdown 列表续行（`doc_lazy_continuation`）；**改 EBNF 必须同步回填 05 §4.1.1 副本**（`grammar_contract` 测试校验）；**`==` 允许范围要分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 也不能落到 `Binary`**（用 `StrEq`）；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec**（`&[T]`/数组不进引用链路径）。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–240 轮全绿（220 首次红→修复后绿）；`6006a7c` CI `50302320600` **全绿**；Rust 固定 1.100.1。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`6006a7c` run `50302320690` **success**（dev-latest 173,552,901 B）；`d76a69a` run `50297512508` success（173,553,678 B）；`bc6ae4d` run `50293108032` success（173,550,017 B）；`0805f98` run `50060424199` failure（未替换）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert(cond[, msg])`（BI-26）、`assert_eq(a, b[, msg])`（BI-27；240 起含 `&str`/`&mut str` 内容与 `&String` 隐式）、`assert_ne(a, b[, msg])`（BI-28；233/240）、`--jobs` 并行、失败 stdout/stderr、多文件/目录发现、返回码归一、`--timeout`（默认 60s/0=不限/超时 kill+wait）、自动注入退出型 `#[panic_handler]`（211）、`--shuffle[=<种子>]`（218）；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针地址、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 元素（前 8；238 起标量指针元素自动解引用）、嵌套 `Vec<Vec<T>>`/`Vec<Struct>`、固定数组（≤32 全字段；>32 前 32；`a[≥32]` 报错）、枚举变体+payload、`evaluate` 成员/下标路径、`evaluate *p`（221 标量+聚合/枚举/String/Vec；222 路径目标；228 连续 `*` 前缀逐层 `**pp`；231 括号解引用接成员 `(*pp).x`、路径指针自动解一层 `p.x`/`h.p.x`/`*h.p.x`、`*p + 1` 标量组合；235 复合指针算术 `(*pp).x + 1`/`(*pp).x * 2 + 1`/`(*pp).x + *q`、`*p + *q`/`*p * *q`/`*p == *q`）、`Vec<&str>`/`Vec<&[T]>`（217）、`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>`（220）、自引用结构体指针真实 DIE（222）、指针链真实 DIE（228）；非 ASCII 错误不崩溃。
- DAP 未做：`Vec<*const *const T>` 自动解引用、`*p.f()`/方法调用、`(*p + 1)` 括号内表达式、`*p + 1 + *q`、`*p + 2 * 3`、`*p + (*pp).x`、`Vec` 各层前 8 项、payload 仅一层、>32 数组第 32+ 字段、`Vec` 闭包未验证、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全（`new/with_capacity/len/push/pop/get/set/clear/free/insert/remove/capacity/reserve/shrink_to_fit`）+ **`v[a..b]` 切片**（237；241 起 `&Vec`/`&mut Vec`/`&&Vec` 引用链基也可切；仅 Copy 元素、`&[T]` 视图、`a<=b<=len` 否则 trap；数组/`&[T]` 再切片未做）；下标（223 值、224 `&Vec`/`&mut Vec`、241 引用链；仅 Copy 元素、`usize`、越界 trap）；owned 元素（225/226/227/234/236）；显式 `&[T;N] as &[T]`（202）、显式 `&String`/`&mut String as &str`（207）、`&mut String as &mut str`（232）、实参隐式 `&String`/`&mut String`→`&str`（210）、构造器字段隐式（212）、内建 `&str` 形参隐式（213）、数组字面量按期望类型（214）、`Vec` 元素实参隐式（215）、`&mut str` 形参实参（232）；**`&str`/`&mut str` 内容 `==`/`!=`（239）；`&[T]`/`&dyn` 胖引用 `==` 拒绝（239）；`assert_eq`/`assert_ne` `&str` 内容断言（240）**；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`&mut [T]` 切片/写穿、数组/`&[T]` 切片、`vec_iter`/`try_reserve`、`String`/聚合 `==`、`str` 排序/切片、`&String`/`&[u8]` 等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `for` 迭代器 `<for-iter>`；241 引用链切片借用落在引用局部（root=r；r 的借用保护 v）；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4 + 目标 QEMU 6 次；语法契约 rules 64 / decisions 12 / samples 26；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–241 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 241 轮）

- 代码：`6006a7c`（`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`）；规范：10 章 §3.1、13 章 §13.4、手册 `Vec` 切片规则；证据 `docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、21 §227。
- 本地门：exit 0 / **1312** / 93 result 行 / 诊断码 99 / 全门 707.6s（含 Linux musl 交叉 check）；conformance 13 / 97.54s；探针 8 / 2.89s；DAP 31 / 10.34s；test_cmd 17 / 5.71s；checks 344 + 1 ignored / 188.46s；**门后孤儿 0**；clippy 0。
- 报告：首跑 13 / 73.66s / 探针 3.18s / wall 80.41s；收口重跑 13 / 149.82s / 探针 6.35s / wall 158.89s / commit `6006a7c`；groups 226/226 / ELF true / grammar 4。
- CI/release：`6006a7c` CI `50302320600` **success**（Windows 1312 + Ubuntu）、release `50302320690` **success**（dev-latest 173,552,901 B，digest `0a602823...`）。
- 账本：项目 **99/100**；目标 9/10；自动轮次运行中（剩 1 轮：**242 = 100 轮收口审计**）；下一轮第 242 轮 = 100/100、目标 10/10。
