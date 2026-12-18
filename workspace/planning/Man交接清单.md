# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-18 第 244 轮已收口**（续期 **100→130**；项目 **102/130**；目标第 **2/30** 轮；自动轮次运行中；剩 28 轮：245–272）。
> 100 轮收口审计：`docs/l9.5/final-audit-2026-12-18-100.md`（90 轮：`final-audit-2026-12-18-90.md`；80 轮：`final-audit-2026-12-18-80.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> 并行提交（已保留、未覆盖）：`3917d3a` 平台策略、`63ca2bf` P-O 办公优先、`379b880` P-O 验收矩阵、`34b715a` 产品顺序、**`11e6358` 待修清单独立复核（2026-12-18，实测 dap 31 / test_cmd 17 / checks 定向 / conformance 跨目标；已删已修项、保留/补写未修项；桌面与 workspace 均已同步）**——非 Gate-L 阻塞项。

## 一、当前进行到哪一步

- **第 244 轮**（续期 **100→130**；项目 **102/130**；目标 **2/30**）：**`&str`/`&mut str`/`&&str` 切片 `s[a..b]`（字节偏移 + UTF-8 字符边界检查）**（按待修清单 / 100 轮审计 §6“str 排序比较/切片”；243 已补 Vec/数组/`&[T]` 切片）。
  - `s[a..b]` → **`&str`** 只读子串；`a/b` 须 `usize`；**按字节偏移**；运行期查 `a<=b<=len` **且 a/b 是 UTF-8 字符边界**（不落在续字节 `0b10xxxxxx`；`a==len`/`b==len` 视为边界），否则 panic；空切片合法；结果可用 `.len`、与 `&str` 字面量 `==`/`!=` 内容比较（239）、传 `&str` 形参、再切片（`t[0..1]`）；
  - 基须**可寻址地点**：`let s = "hello"; s[1..4]`、`fn f(s: &str)`、`let rr = &s; rr[2..5]`、`&mut str` 局部/参数均可；**字面量直接切** `"hello"[1..3]` → `E-UNSUPPORTED`“基必须是可寻址地点”（先绑定局部）；`String` 值直接切 → `E-TYPE-MISMATCH`“只支持 `Vec<T>`/`[T; N]`/`&[T]` 基或 `&str`（含引用链）”（先转 `&str`）；
  - **借用（v1 词法）**：切片是读基、root=基 `&str` 局部；`let mut r: &mut str = ...; let t = r[1..3]; r = ...` → `E-BORROW-CONFLICT`（`r` 正被 `&r` 借用）；
  - **不变量**：切出的 `&str` 始终合法 UTF-8；例：`"héllo"`（`é` 2 字节）`s[1..3]` = `"é"` 合法；`s[0..2]` 切在 `é` 中间 → panic；
  - 实现：`mir.rs` `SliceBase::Str`；`check.rs` `Slice` 增 `TyData::Str` 分支（基须地点；结果 `&str`；`str_inner = self.types.str_ty()` 防嵌套借用；文案/help 更新）；`lower.rs` `FnBuilder.u8_ty`（`types.u8()` 注入），`core==Str` → `(SliceBase::Str, refs.len()-1)`、`elem=self.u8_ty`；`emit.rs` 收集 `str_slices`，新增 `@__man_str_slice_<u8id>(ptr %sl, i64 %s, i64 %e) -> {i8*, i64}`：`a<=b<=len` 后按分支查 a/b 是否落续字节（`(byte & 0xC0) == 0x80` → panic；`a==len`/`b==len` 走分支避免越界读数据末尾），返回 `ptr=data+a`、`len=b-a`；`SliceBase::Str` emit 调该 helper；10 章 §3.1、13 章 §13.4、手册 `&str`/Vec 切片规则更新；
  - 回归 `checks.rs::str_slicing_runs_utf8_and_rules`（新）：`let s="hello"`；`a=s[1..4]`（len 3、`=="ell"`→n=1）、`h=s[0..1]`（len 1）、`e=s[5..5]`（len 0）、`&mut m`：`r:&mut str; t=r[1..3]`（len 2）、`rr=&s; t=rr[2..5]`（`=="llo"`→+10）、`f(s)`→4；输出 **`3 1 0 1 12 4`**（exit 0）；UTF-8：`"héllo"`：`ok=s[1..3]`（`=="é"`→1、len 2）、`two=s[0..3]`（len 3）→ **`2 3 1`**；`s[0..2]` → exit 9；trap `s[0..6]`/`s[3..2]` → exit 9；借用 `&mut str` 切片活着时重赋值 `r` → `E-BORROW-CONFLICT`+“`r`”；负例 `String` 基 → `E-TYPE-MISMATCH`+“`Vec<T>`/`[T; N]`/`&[T]` 基或 `&str`”、字面量基 → `E-UNSUPPORTED`+“必须是可寻址地点”；237 `vec_slice_str`→`vec_slice_string`、243 `str_base`→`string_base` 后仍过；`array_and_slice_slicing` 仍过；
  - checks 345→**346**、全仓 1313→**1314**（test_cmd 17、dap 31、conformance 13 不变）；诊断码 99 不变；
  - **本地门**：exit 0 / **1314** / 93 行 / **667.9s**（含 Linux musl 交叉 check）；conformance 13 / 90.65s；探针 8 / 2.51s；DAP 31 / 11.08s；test_cmd 17 / 4.47s；checks 346+1 ignored / 168.36s；**门后孤儿 0**；clippy 0；**一次通过（无首次门失败）**；
  - 报告：首跑（`8d06f07`）13 / 90.5s / 探针 2.51s / wall 95.06s；**收口重跑（`fad0cdc`）13 / 91.72s / 探针 2.76s / wall 97.12s**；groups 226/226 / ELF true / grammar 4；
  - **CI/release**：CI run `50315614630` **success**（Windows 1314 + Ubuntu）；release run `50315614560` **success**（dev-latest 173,557,647 B，digest `588d7f1f...`）。
- 证据：`docs/l6/str-slicing-2026-12-18.md`、21 §230；代码基线 `fad0cdc`。
- **Gate-L 未过、无发布**；P0 = **GAP-03/07/25** 未清零；GAP-24/GAP-25 未关闭。
- 账本：项目已用 **102/130**（剩 28 轮：245–272）；目标 2/30（剩 28 轮）；自动轮次运行中。
- 仍没做（本轮不假装）：`&mut [T]` 可变切片/写穿（切片结果一律 `&[T]`/`&str` 只读）；`String` 直接切片（先 `&str`）；结构体/元组基切片；非 Copy 元素切片（`Vec<&T>`/`&[&T]` 可用）；`str` 排序比较（`<`/`>`）、`Hash`/`match` on `&str`；`&str` 变量的 `@{}` 插值（当前 `@{}` 不接受 `&str` 变量，只接受字面量/`str`）；字符串按字符迭代/`find`/`split`/`trim`；`try_reserve`/`drain`/`retain`/`vec_iter`、`vec_get` owned 设计；`String` 值/聚合断言、断言宏、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时；DAP 剩余（`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层 >8、payload 多层、>32 数组后段、CFI/多帧/pause、跨平台/裸机、`&mut str` 显示）；`String == String`/`&String == &String` 地址比较/`&[T]`/`&dyn` 内容比较（239 已明确报错）；P0；GL-11；Windows 资产/Linux 全量；GAP-25 收尾。

## 二、下一步做什么（第 245 轮起，继续优先待修清单）

1. CI run `50315614630`（`fad0cdc`）已确认 **success**（Windows 1314 + Ubuntu）；release `50315614560` **success**；直接开始第 245 轮。
2. **待修主线（剩 28 轮：245–272，优先待修清单 / 100 轮审计 §6；§3.2 已由 `11e6358` 独立复核清理）**：
   - **Vec/切片**：`&mut [T]` 可变切片/写穿（`&mut a[..]` 或 `s[0]=x` 经 `&mut [T]`）、`try_reserve`/`drain`/`retain`、`vec_iter`、`vec_get` owned 设计、数组/切片基借用消息渲染、特殊元素析构语义；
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
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；审计：`docs/l9.5/final-audit-2026-12-18-100.md`、`-90.md`、`-80.md`、`-70.md`、`-60.md`、`-50.md`；证据：`docs/l6/str-slicing-2026-12-18.md`、`docs/l6/array-slice-re-slice-2026-12-18.md`、`docs/l6/vec-ref-chain-slice-index-2026-12-18.md`、`docs/l6/lanc-test-assert-str-2026-12-18.md`、`docs/l6/str-ref-equality-2026-12-18.md`、`docs/l6/dap-scalar-pointer-vec-elements-2026-12-18.md`、`docs/l6/vec-slice-2026-12-18.md`、`docs/l6/vec-with-capacity-2026-12-18.md`、`docs/l6/dap-pointer-arithmetic-2026-12-18.md`、`docs/l6/vec-capacity-reserve-shrink-2026-12-18.md`、`docs/l6/lanc-test-assert-ne-2026-12-18.md`；历史：`21` 章 §162–§230
- 门：`scripts\check.cmd`（基线 **1314 绿**，约 6–15 分钟；含 Linux musl 交叉 check）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）
- **坑**：`check.ps1` 含中文注释**必须保留 UTF-8 BOM**；DAP helper 需 `#[cfg(windows)]`（P-15）；Defender 误报 `a.out`（P-16）；`TEMP` 不得为中文/含空格路径；`/// + ...` 开头注释会被 clippy 当 markdown 列表（`doc_lazy_continuation`）；**改 EBNF 必须回填 05 §4.1.1**（`grammar_contract`）；**`==` 分胖瘦引用**（`&str` 内容、`&[T]`/`&dyn` 拒绝、薄引用地址）；**`assert_eq`/`assert_ne` 的 `&str` 用 `StrEq`**；**引用链切片/下标 = 逐层 `Projection::Deref` 到 Vec/数组；`&[T]` 基 0 层 Deref**；**切片是“读基”——DCE 用 `mark_place_read`，否则纯数组字面量会被误删**；**`&str` 切片用 `__man_str_slice` 查 UTF-8 边界（`s==len`/`e==len` 走分支，别无条件 load 数据末尾）**；**并行会话可能占用 `target/`/改 workspace 镜像——先核对 git 再同步/提交**。

## 四、当前边界（诚实口径）

- **CI**：矩阵 195–241 全绿；`fad0cdc` CI `50315614630` **全绿**；Rust 固定 1.100.1；Windows 完整 LLVM 23.1.7 + QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：`fad0cdc` run `50315614560` **success**（dev-latest 173,557,647 B）；`b857acf` run `50310753432` success（173,556,086 B）；`6006a7c` run `50302320690` success（173,552,901 B）。Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。
- `lanc test` 已做：`#[test]`、`--list`/`--filter`/`--exact`、`assert`/`assert_eq`/`assert_ne`（含 `&str` 内容断言）、`--jobs`、失败 stdout/stderr、目录发现、`--timeout`、自动注入退出型 `#[panic_handler]`、`--shuffle`；**未做**：`String` 值/聚合/枚举/数组/切片断言、断言宏/格式化消息模板、参数化、跨文件 fixture、`--fail-fast`、用户自写 `loop {}` 仍等超时。
- DAP 已做：标量/指针/结构体/枚举/`String`/`Vec`/切片/数组/嵌套/路径/解引用/复合指针算术/标量指针 Vec 元素自动解引用；非 ASCII 错误不崩溃；**未做**：`Vec<*const *const T>`、`*p.f()`、`(*p + 1)`、`*p + 1 + *q`、`Vec` 各层前 8、payload 多层、>32 数组第 32+、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 编译器：`Vec` 内建齐全 + 切片（`v[a..b]`、`&Vec`/`&&Vec` 引用链、数组/`&[T;N]`/`&[T]`/`&mut [T]`（243）、**`&str`/`&mut str`/`&&str`（244；字节偏移 + UTF-8 边界；`a<=b<=len` 否则 trap）**；均只读）；`&str`/`&mut str` 内容 `==`/`!=`（239）、`assert_eq`/`assert_ne` `&str` 内容（240）；`==`/`!=` 只允许标量/裸指针/薄引用/函数指针（208+239）；`String`/聚合 `==` 禁止（OQ-22）；`&mut [T]` 切片/写穿、`String` 直接切片、`str` 排序/`Hash`/`match`、`try_reserve`/`drain`/`retain`/`vec_iter`、`&String`/`&[u8]` 转换等仍未做/`E-CAST-INVALID`；**元组字面量语法不存在**；`&str` 变量不能 `@{}`。
- 借用：v1 词法借用（无 NLL）；237 起 Vec 内建读写检查 + `<for-iter>`；241 引用链借用落引用局部；243 数组/切片基借用落基地点、切片是读；244 `&str` 切片借用落基 `&str` 局部；切片/`&v` 借用活到作用域结束。
- GAP-25 conformance：226 例（108 正 + 118 负）+ 探针 8 + 语法契约 4（rules 64/decisions 12/samples 26）+ 目标 QEMU 6 次；**GAP-25 未关闭**。
- 测试孤儿：第 189 轮根因已修；第 189–244 轮门后均 0。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24/GAP-25 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 244 轮）

- 代码：`fad0cdc`（`crates/l-mir/src/mir.rs`、`crates/l-hir/src/check.rs`、`crates/l-mir/src/lower.rs`、`crates/l-codegen-llvm/src/emit.rs`、`crates/lanc/tests/checks.rs`、`docs/l6/str-slicing-2026-12-18.md`）；规范：10 章 §3.1、13 章 §13.4、手册 `&str`/Vec 切片规则；证据 `docs/l6/str-slicing-2026-12-18.md`、21 §230。
- 本地门：exit 0 / **1314** / 93 result 行 / 诊断码 99 / 全门 667.9s（含 Linux musl 交叉 check）；conformance 13 / 90.65s；探针 8 / 2.51s；DAP 31 / 11.08s；test_cmd 17 / 4.47s；checks 346 + 1 ignored / 168.36s；**门后孤儿 0**；clippy 0；**一次通过**。
- 报告：首跑 13 / 90.5s / 探针 2.51s / wall 95.06s；收口重跑 13 / 91.72s / 探针 2.76s / wall 97.12s / commit `fad0cdc`；groups 226/226 / ELF true / grammar 4。
- CI/release：`fad0cdc` release `50315614560` **success**（dev-latest 173,557,647 B，digest `588d7f1f...`）；CI `50315614630` **success**（Windows 1314 + Ubuntu）；`8d06f07` CI `50312583593` success；`6425b6d` CI `50311411772` success。
- 账本：项目 **102/130**；目标 **2/30**；自动轮次运行中（剩 28 轮：245–272）；下一轮第 245 轮 = 103/130、目标 3/30。
