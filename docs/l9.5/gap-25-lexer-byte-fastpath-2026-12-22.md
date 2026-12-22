# GAP-25 P0：**lexer ASCII 字节快路径 + token 预分配 + 数字字面量免 String 分配/单次解析**（readall 40k lex 210→**121ms** ≈1.7×；parser 100–103ms 不变）**+ `MAN_PHASE_TIME` 阶段标签修正**（`parse` = 真正 lex+parser；`resolve` 独立；旧证据的 `parse 0.19` 实为 resolve、`check 0.29` 是累计）——readall 40k `--check` 1.50–1.56s → **1.37–1.45s**（≈1.10×；B3 起点 18.95s → **≈13.8×**）、readall 4k 0.22–0.23s、H3 10k-fn 1.23s、100k-lines 1.96s；`l-frontend/tests/lexer.rs` 22→23、`cli.rs` 64→65；测试 1739→1741；H3 仍过

> 台账：**B3** `docs/l9.5/mainline-40-rounds-2026-12-21-b3.md` R19；起点 HEAD `4b9b4451`（B3-R18 收口）。
> 性质：**GAP-25（P0 编译器正确性/性能）**——B3-R18 后 readall 40k 1.48–1.53s。本轮先修**证据口径**并提速前端：
> ① 临时插桩（`MAN_PARSE_PROFILE=1`，已移除）测出 readall 40k（`tokens=520,041`）：**lex 201–213ms + parser 100–103ms**（B3-R18 前）——旧 `MAN_PHASE_TIME` 计时从 resolve 前才开始，真正 lex+parser 落在 `total−phase_end` 里；而打印的 `[phase] parse` 其实是 **resolve 累计**、`[phase] resolve` 行常被 PowerShell 首行前缀吞掉，`[phase] check` 是累计（真实 check 段 ≈0.08–0.09s）。**R19 起计时起点提前到 parse 之前**：`parse`=lex+parser、`resolve`=resolve 累计，并加 `cli` 测试钉住顺序；在证据里同时更正 R1–R18 的读法。
> ② 插桩对照：lexer 每 token ≈400ns：`peek`/`bump` 走 `chars().next()` UTF-8 解码 + 切片边界（≈300 万次）、`tokens` 未预分配（一路 realloc 到 524288）、每个数字字面量 `collect` 一份 `String` + 两次 `from_str_radix`。改：`peek`/`bump`/`peek2` **ASCII 字节快路径**（非 ASCII 回落 `chars()`）、`tokens` 按 `src.len()/4` 预分配、`is_ident_start/continue` ASCII 快路径、数字字面量**免 String 分配 + 单次解析**。
> 诊断码仍 **102**（零新码）；内建名仍 **32 行**；**测试 1739 → 1741（+2：`l-frontend/tests/lexer.rs` 22→23、`crates/lanc/tests/cli.rs` 64→65）**；bins 仍 129；文法仍 69/95/17。

## 1. 背景（R18 后：真正的 parse（lex+parser）≈0.31s 才是最大单段；历史证据把它记成了 "parse 0.19"）

- B3-R18 后 readall 40k 1.48–1.53s；旧 `MAN_PHASE_TIME` 输出：parse 0.195、check 0.287、lower 0.529、verify1 0.706、borrow 0.762、moves 0.915、dce 0.952、verify2 0.954。
- **口径问题**（本轮发现并修正）：
  - `phase_t0` 在 `parse(&src)` **之后**才建立；`phase_mark!("resolve")` 在 `resolve_with_libs` 后；紧接着的 `phase_mark!("parse")` 距 resolve 只隔一个 `report_map` → 打印的 `parse` ≈ resolve 累计；而 `resolve` 行（stderr 首行）经 PowerShell 2>&1 捕获时常带 `lanc.exe : ` 前缀，过滤 `^\[phase\]` 时被丢掉 → 历史表把 `parse 0.19` 当成 "parse"、实际是 **resolve**。
  - `check` 行是**累计**：真实 check 段 = check − parse(累计 resolve) ≈ 0.09s（不是 0.29s）。
  - 真正的 lex+parser 在 `phase_t0` 之前 → 体现在 `total − phase_end` 的"开销"里（R18：1.50 − 0.95 ≈ 0.55s = 启动/读文件/**lex+parser≈0.31**/AST clone/收尾）。
  - lower/verify1/borrow/moves/dce/verify2 各段（相邻累计差）此前算的是正确的。
- 临时插桩（`MAN_PARSE_PROFILE=1`，**已移除**；readall 40k 暖态 3 次）：baseline（旧 lexer）`lex=201–213ms`、`parse=100–103ms`、tokens=520,041。
- lexer 热点（`crates/l-frontend/src/lexer.rs`）：
  - `peek()`/`bump()` 每次 `self.src[self.pos..].chars().next()`（UTF-8 解码 + 边界；readall 约 300 万次）；`peek2()` 同；
  - `tokens: Vec::new()` 无预留（520k token → 多次 realloc 到 524288）；
  - `number()`：每个数字先 `let raw: String = digits.chars().filter('_').collect()`（80k 分配），再 `from_str_radix` **两次**（一次取值、一次判错）；后缀 `to_string()` 保留；
  - `is_ident_start/continue` 用 Unicode `is_alphabetic`/`is_alphanumeric`（逐字符）。

## 2. 实现（B3-R19；`crates/l-frontend/src/lexer.rs` + `crates/lanc/src/main.rs` + 测试）

1. **`lexer.rs`**：
   - `lex()`：`tokens: Vec::with_capacity(src.len() / 4 + 16)`（readall 1.2MB → 300k 容量，余下至多 1 次增长）；
   - `peek()`：读 `src.as_bytes()[pos]`；`< 0x80` → `Some(b as char)`；否则回落 `chars().next()`；
   - `peek2()`：首两字节均 ASCII → 返回第二字节；否则回落 `chars().nth(1)`；
   - `bump()`：ASCII 字节 → `pos += 1`；非 ASCII → `chars().next()` + `len_utf8()`（`#[inline]` 三个）；
   - `is_ident_start/continue`：`is_ascii` 时用 `is_ascii_alphabetic/alphanumeric`，否则原 Unicode 判定；
   - `number()`：`digits = &src[digits_start..pos]`；空 → `E-LEX-NUMBER`（原错误/回退 `Int{0,None}`）；含 `_` → `cleaned` 一次；否则**直接切片解析**；`u64::from_str_radix` **单次**（`match`）——溢出时报原 `E-LEX-NUMBER` 消息（用去下划线后的显示串）并取 0；后缀/浮点路径不变。
2. **`main.rs` 阶段计时**：`phase_t0`/`phase_on`/`phase_mark!` 上移到 `parse(&src)` 之前；`parse` 之后 `phase_mark!("parse")`；删掉 resolve 后那条重复的 `phase_mark!("parse")`；`phase_mark!("resolve")` 保留（现为累计 = parse + resolve）。`MAN_PHASE_TIME` 语义仅 stderr 打印；未设时零行为变化。
3. **测试**：
   - `crates/l-frontend/tests/lexer.rs` 22→**23**：`lexer_fast_paths_cover_ascii_unicode_and_number_errors`——下划线/十六进制/二进制/带后缀数字值；`0x` 缺数字与 u64 溢出 → `E-LEX-NUMBER` + 回退 `Int{0,None}`；中文标识符/字符串/文档注释仍识别且 **span 按字节切出原文**；`//`/嵌套 `/* */`/`///` 的 `peek2` 语义。
   - `crates/lanc/tests/cli.rs` 64→**65**：`phase_time_marks_parse_before_resolve`——`MAN_PHASE_TIME=1` 下 `[phase] parse` 在 `[phase] resolve` 之前（数值 parse ≤ resolve），且 check/lower/verify1 都出现。
4. **未改**：`Token`/`TokenKind` 布局、注释/文档注释/字符串/字符字面量/`punct` 语义、`prev_is_dot` 元组下标规则、BOM 偏移规则（`pos` 起点/span 仍按原始字节）、`TokenKind::Int/Float` 的 `suffix`、parser（100–103ms 未动）、其余阶段。

## 3. 正确性（ASCII 快路径 ≡ `chars()`；数字/阶段语义不变）

- ASCII（`< 0x80`）：`chars().next()` 必为该单字节字符且 `len_utf8()==1` → `peek`/`bump`/`peek2` 快路径与旧逐字符解码等价；任何非 ASCII 字节（UTF-8 首字节 ≥0x80）或 `peek2` 第二字节非 ASCII → 回落 `chars()`，多字节字符/组合符/中文标识符语义不变。
- `is_ident_*`：ASCII 分支与 Unicode 判定在 ASCII 范围等价（`_`、A–Z、a–z；续接 0–9）；非 ASCII 仍走 Unicode。
- 数字：无下划线时 `from_str_radix(切片)` 与旧 `collect` 后解析同值；有下划线时 `cleaned` 与旧 `raw` 同串；单次解析的 `Ok/Err` 与旧"两次解析（取值 + `is_err`）"同判定；错误消息文本、诊断码 `E-LEX-NUMBER`、回退 token `Int{value:0,suffix:None}` 不变；`0x`/`0b`/`0o` 前缀、`prev_is_dot`、浮点、后缀路径逐字未改。
- 阶段计时：仅 `MAN_PHASE_TIME` 时多打 `[phase] parse`/移动标签；默认（未设 env）无输出、无行为差异；`--check/--emit-*/--run` 输出不变。
- 验证：lexer 全 23 项（含新增；旧 22 项覆盖 hex/十进制/下划线/前缀/注释/BOM/非法字符/中文等）；`l-frontend` 全套；`cli` 65 项；回归 71 行/1100 passed/0 failed/1 ignored；H3 通过；全量门含 conformance 15、QEMU boot smoke、H1 fuzz。

## 4. 性能证据（readall；单机 Windows debug；`--check`）

| 场景 | B3 起点 | B3-R14 | B3-R15 | B3-R16 | B3-R17 | B3-R18 | **B3-R19** | 相对 B3 起点 |
|---|---|---|---|---|---|---|---|---|
| readall 4k | 0.62s | 0.32s | 0.28–0.30s | 0.27–0.28s | 0.26–0.27s | 0.22–0.24s | **0.22–0.23s** | ≈2.8× |
| readall 40k | 18.95s | 2.34–2.39s | 2.08–2.23s | 1.90–1.99s | 1.83–1.87s | 1.48–1.53s | **1.37–1.45s**（中位 ≈1.41） | **≈13.8×** |
| lex（40k，插桩） | — | — | — | — | — | 210ms（201–213） | **121ms**（121–128） | ≈1.7× |
| parser（40k，插桩） | — | — | — | — | — | 100–103ms | 100–103ms（未动） | — |

- **同窗口 A/B**（`MAN_PARSE_PROFILE` 插桩版，连续测、同机器负载）：旧 lexer lex=213/201/210ms；新 lexer lex=128/121/121ms（≈1.7×；−80ms）；parser 两边均 100–103ms。**总耗时 A/B（无插桩，各 5 次）**：旧 lexer 40k **1.50/1.56/1.52/1.52/1.51s**；新 lexer 40k **1.39/1.37/1.38/1.37/1.43s**（−0.13s ≈1.10×）；4k 两边均 0.22–0.23s（小文件 lex 占比小）。另一轮（系统负载较高时）新 lexer 40k 1.38–1.45s（1.45/1.39/1.41/1.38/1.41）。
- **阶段（新标签；`MAN_PHASE_TIME=1`，readall 40k 一次）**：**parse 0.239s（真正 lex+parser）**、resolve 累计 0.456（**段 0.217**）、check 累计 0.538（**段 0.082**）、lower 累计 0.772（**段 0.234**）、verify1 累计 0.935（**段 0.163**）、borrow 累计 0.985（段 0.050）、moves 累计 1.140（**段 0.155**）、dce 累计 1.177（段 0.037）、verify2 累计 1.178（段 0.001）；total 1.41 → 未计时部分（启动+读文件+AST clone+收尾）≈0.23s。
- **更正历史读法**（R1–R18 证据里 `[phase] parse` 行实为 **resolve 累计**；`[phase] check` 为累计）：以 R18 为例真实分布 ≈ parse(lex+parser) 0.31–0.33（未计时）、resolve 0.19、check 0.09、lower 0.24、verify1 0.18、borrow 0.06、moves 0.15、dce 0.04、verify2 0.00、启动等 0.25 → 1.50s。本轮 lex −0.08s 后：parse 0.24、resolve 0.22、check 0.08、lower 0.23、verify1 0.16、borrow 0.05、moves 0.16、dce 0.04。
- H3（B3-R19 后）：10k-fn **1.23s**/149.9MB（R18 1.38s/145.4MB）；10k-fields 0.24s/4.7MB；100k-lines **1.96s**/228.8MB（R18 1.98s/258.5MB）；200-deep 0.24s exit1；many-blocks-4k 0.46s/4.7MB（R18 0.44s/42.6MB）；H3 STRESS PASSED。
- 下一步候选（如实）：**parse**（lex 0.12 + parser 0.10；parser 未动；lexer 仍有 80k Ident + 40k suffix String 分配、`punct` 分支未细看）、**lower 段 0.234**（40k let+40k assign 逐语句降级/临时局部/`new_local` 9 表 push/`name.to_string()`；`dynamic_shapes` 8ms；post 24ms）、**resolve 0.22**、**moves 0.155**（有环仍两遍）、**verify1 0.163**（liveness ~131ms + 循环 ~30ms）、**check 0.08**、**dce 0.04**；readall 仍合成最坏例（320k 局部/40k 块）；单机 Windows debug；未 release/Linux/夜间 `-Hours 8`/多机/parser 等价/`entry_alloca` 全槽类。

## 5. 测试 / 门 / 提交（回填）
- 测试数：1739 → **1741**；`l-frontend/tests/lexer.rs` 22→23；`crates/lanc/tests/cli.rs` 64→65；诊断码 **102**；内建名 **32 行**；文法 69/95/17；bins 129。
- H3（B3-R19 后）：10k-fn 1.23s/149.9MB；10k-fields 0.24s/4.7MB；100k-lines 1.96s/228.8MB；200-deep 0.24s exit1；many-blocks-4k 0.46s/4.7MB；H3 STRESS PASSED。
- precheck（D91 P0 轮：1 次通过）——2026-12-22 08:38:43–08:47:00（≈496.4s；开跑 HEAD `4b9b4451`（B3-R18 收口）+B3-R19；`CARGO_INCREMENTAL=0`）：musl 0、crates 0、lanc 定向 0（71 行/**1100** passed/0 failed/1 ignored：`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`dap` 107 等；未含 conformance 15）、clippy 0、fmt 0、evidence-counts 0（`EVIDENCE COUNTS OK`）。
- **官方门尝试 1 通过（稳定树；2026-12-22 08:47:00–08:58:40，≈700.5s；开跑 HEAD `4b9b4451`（B3-R18 收口；树含 B3-R19 未提交改动；D91 门中 → 窗内无提交 `4b9b4451..HEAD` 空）**：**exit 0 / 1741 passed / 0 failed / 6 ignored / 146 行 / 700.5s / `QUALITY GATE PASSED` / 门后孤儿 0**；fmt 0、clippy 0、Linux musl 过；QEMU boot smoke + H1 fuzz；`l-mir/verify` **26**、`l-mir/lower` **19**、`l-frontend/lexer` **23**、`cli` **65**、`move_borrow` **3**、`init_flow` **11**、`method_receiver` 2、`closure_owned_capture` 7、`const_strings` 18、`checks` 384/1 ignored、`box_heap` 7、`box_field_move` 6、`borrow_soundness` 44、`replace_swap` 4、`for_borrow` 4、`array_elem_flags` 14、`array_init` 2、`tuple_syntax` 6、`tuple_struct` 2、`real_bench` 5、`miscompile_probes` 8、`conformance` 15（完整）、`grammar_contract` 5、`nll` 2、`dap` 107 等；`evidence counts` 门内 `EVIDENCE COUNTS OK`。**P-51**：窗内无提交（`4b9b4451..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；**最终 1741 = 门 1741 + 0**（R18 1739 + `l-frontend/lexer` +1 + `cli` +1）。**D91 实测**：precheck 1 次通过 + 门 1 次；无失败/flake；门 700.5s（~11.7min）。
- **P-51**：窗内无提交（`4b9b4451..HEAD` 空）→ 无需 P-51 重跑（门即稳定树）；见上。
- 最终：**1741 = 门 1741 + 0**；**提交**：**`bdecfeeb`**（`crates/l-frontend/src/lexer.rs` ASCII 字节快路径/预分配/数字免分配、`crates/lanc/src/main.rs` 阶段计时修正、`crates/l-frontend/tests/lexer.rs` 22→23、`crates/lanc/tests/cli.rs` 64→65、`evidence-counts.json`（tests 1745）、B3-R19 证据、P-128、21 §361、22 GAP-25、17 编译器正确性行、三环 GL-09 GAP-25 行、B3 台账、B2 台账 `cli` 声明 + 状态提交）；**门后孤儿 0**；**下一轮 B3-R20 自动开始**。

## 6. 边界（如实）与后续
- **本轮范围**：`crates/l-frontend/src/lexer.rs`（ASCII 字节快路径 / token 预分配 / 数字字面量免分配+单次解析 / ident ASCII 快路径）；`crates/lanc/src/main.rs`（`MAN_PHASE_TIME` 计时起点与 `parse`/`resolve` 标签修正）；`l-frontend/tests/lexer.rs` +1；`crates/lanc/tests/cli.rs` +1。
- **未做/边界**：lexer 仍为 `Ident(String)` / `suffix: Option<String>` 每次分配（本轮未改 `TokenKind`）；parser 100ms 未动；`resolve` 0.22、`check` 0.08、`lower` 0.234、`verify1` 0.163、`moves` 0.155 未动；readall 仍合成最坏例；版本/平台边界同上（单机 Windows debug；未 release/Linux/夜间 soak/多机/parser 等价/`entry_alloca` 全槽类；未做形式化）。
- 仍缺（D90 全部 1.0 必做）：GAP-25 余项（readall 继续：parse(lex/parser)、lower body、resolve、verify1、moves（有环）、check、临时槽生命周期、liveness transfer 稀疏/持久；夜间 `stress-h3-soak.ps1 -Hours 8` 实跑归档、Linux 宿主原生全量、多机/RSS、parser 形式等价、`entry_alloca` 全槽类、H2 长期）；GAP-03 余项（FnOnce、方法 auto-mutation 余项、`*r` 引用 T/更广自别名、自定义迭代器、`&mut` match/`if let` 绑定、线程/锁/SMP/litmus、泛型 move/`Vec` 元素级 move、Drop trait、条件分支流敏感、`Shared` 引用 T）；GAP-07 余项（映射/权限/页表校验、`cap_revoke_all(domain)`、`validate`/EFAULT、故障处理、TOCTOU、页表隔离/CR3、CoW/在途 DMA、MMIO 解映射、跨包域检查、syscall 边界自动转换等；注：`user_slice_addr`/重叠检测/32 位上限已由新批 R13/R37/R38 实现，22 行「仍缺」文本陈旧待清理）；GL-11c 余项（HashMap 其他键值/`Entry`/`for`/`try_with_capacity`、`Box<HashMap>` for/Entry、`vec_try_with_capacity`、std/async/TLS/threads、allocator/Region/PlatformSpec）；GAP-28 余项（位域/寄存器布局 OQ-U-05、const 泛型 OQ-U-06、`const fn` 长度位置、枚举内指针/函数指针载荷、闭包/条件函数指针初值、`const fn` 内 const 指针/函数指针调用、`const` 聚合里的指针）；GL-04f/GAP-19 余项（`if let`/`while let`/`let ... else` 等）；GL-11a/b/d/f–k、GL-08/09/10、手册/dogfood/契约、COMMON-01。
- **GAP-25 仍 🟡**（B3-R1/R5/R6/R9/R10/R11/R14/R15/R16/R17/R18/R19 十二刀：readall 40k 18.95→1.37–1.45s ≈13.8×；夜间 soak/Linux 宿主/多机/parser 等价/临时槽生命周期/lower body/resolve 继续仍在）；GAP-03、GL-11c/GAP-30、GAP-07、GAP-28、GAP-19/GL-04f 仍 🟡；Gate-L 未过、无发布；诊断码 **102**；测试 **1741**；bins **129**；文法 69/95/17。
- **落点/经验**：① **先校准计时器再优化**：`[phase] parse` 一直是 resolve 累计（真 parse 在计时器之前）→ 前端实际最大段是 lex+parser≈0.33s 而不是 "lower"；`MAN_PHASE_TIME` 起点已提前到 parse 前、`parse`/`resolve` 分开，并加 cli 测试钉住；**以后证据把旧 R1–R18 的 `parse` 读作 resolve、`check` 读作累计**；② **lexer 的 `peek/bump` 用字节快路径**：`chars().next()` 每次 UTF-8 解码 + 切片边界（readall ≈300 万次）→ ASCII 快路径 + 非 ASCII 回落；lex 210→121ms（≈1.7×）；③ 数字字面量：无下划线直接切片 `from_str_radix`（免 80k String 分配）、单次解析；token 向量按 `len/4` 预分配；ident 判定 ASCII 快路径；④ 用**同窗口 A/B**（`src.len()` 大小文件、旧/新 lexer 各 5 次 + 插桩 lex/parse）而不是跨时测量——桌面负载会让总数漂 ±0.15s；⑤ 新增 lexer 测试钉非 ASCII span/错误码/注释，cli 测试钉阶段顺序；⑥ 下轮候选：parse（parser 0.10 / lex 0.12；lexer `Ident`/`suffix` String 分配）、lower 0.234、resolve 0.22、moves 0.155、verify1 0.163。

## 7. 备注
- 同轮只动 `crates/l-frontend/src/lexer.rs`、`crates/lanc/src/main.rs`（阶段计时）、`crates/l-frontend/tests/lexer.rs`、`crates/lanc/tests/cli.rs`；parser/HIR/check/lower/borrow/codegen/诊断码/内建名零改动；未改 R14–R18 与 R10/R11/R9 的优化。
