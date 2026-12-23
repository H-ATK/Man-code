# GL-11c：`string_reverse(s) -> String` 按 UTF-8 码位反转（B5-R22，2026-12-23 白天续）

> 性质：**GL-11c（std）主线增量**；B5 批第 22 轮（白天续）。补齐 String 无 `reverse` 的残项：`string_reverse(s) -> String`——按 **UTF-8 码位**反转（多字节字符不拆散；ASCII 走同一路径，无特殊分支）；不修改 `s`；分配新 String（字节长度与 `s` 相同；空串 `{null,0,0}`；malloc 失败 panic）；`&str`/`&mut str`/`&String`/`&mut String`（后两者隐式转 `&str`）；`&String`/`&mut String` 实参支持。
> 改动：`crates/l-hir/src/hir.rs`（`StringBuiltin::Reverse`）；`crates/l-hir/src/resolve.rs`（`string_reverse`）；`crates/l-hir/src/check.rs`（一参 `&str` 校验/强转；返回 `String`；mismatch「string_reverse 的参数」）；`crates/l-mir/src/mir.rs`（`Rvalue::StrReverse { s, ret }`）；`crates/l-mir/src/lower.rs`（降级）；`crates/l-codegen-llvm/src/emit.rs`（`need_str_reverse`；helper `@__man_str_reverse(ptr %s, i64 %slen)`：从尾回扫、`(b & 0xC0)==0x80` 跳过续字节定码位首字节、整段 `memcpy` 到输出；空串 `{null,0,0}`；malloc 失败 panic；Rvalue arm）；`crates/l-borrow/src/{check,move_check}.rs`（单操作数读）；`crates/l-mir/src/{verify,dce,print}.rs`；`crates/lanc/tests/checks.rs`（新 `string_reverse_utf8_run`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 398→399）；测试 1768→**1769**（bins 129、ignored 6、cargo-passed 1767、门预期 1769）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`string_reverse("abc")` → `"cba"`；`string_reverse("aé中")`（1+2+3 字节）→ `"中éa"` 且 len 6；`string_reverse("x🙂y")`（4 字节 emoji）→ `"y🙂x"` 且 len 6；回文 `"abba"` 不变；空串 → `{null,0,0}` len 0；`string_from("hello")` → `"olleh"`；`&String`/`&mut String` 实参（隐式 `&str`）；返回 `String`（Drop 释放）。
- **仍拒绝**：非 `&str`-类实参（`string_reverse(1i64)` → `E-TYPE-MISMATCH`「string_reverse 的参数需要 `&str`」；直接传 `String` 值 → 先 `&s`）；元数（`E-CALL-ARITY`「`string_reverse` 需要 1 个参数」）；返回类型不符（`let x: i64 = string_reverse("a")` → `E-TYPE-MISMATCH`「却得到 `String`」）。
- 实现：从 `end=slen` 回扫：`p=end-1` 起，若 `(s[p] & 0xC0)==0x80`（续字节）且 `p>0` 则继续左移，直到首字节/0；`clen=end-p`；`memcpy(buf+out, s+p, clen)`；`end=p; out+=clen`；`end==0` 结束。合法 UTF-8 下：尾字节必为码位末字节，续字节数=码位长-1 → 每轮整码位搬移；长度守恒（输出字节数 = 输入）；不修改 `s`。
- 边界：`&str` 必为合法 UTF-8（不处理非法字节；孤立续字节按“扫到 0 或首字节”容错搬运）；`alloc_usage` 未纳入（与 `string_from`/`string_replace` 等现状一致，边界）；无 `-O2` 特化（helper 为普通循环）；大串 O(n) 单遍；未做 `string_split`/`string_trim`（`str_trim` 可对 `&s` 用）/`string_find`（`str_find` 可对 `&s` 用）。
- 借用：单操作数只读（`out.push(s)` + `collect_operand_refs`）；不产生新借用事实；返回 owned String。

## 2. 验证
- 新 `string_reverse_utf8_run`（`checks.rs`）：`--run` **8**（8 场景各 1：ASCII/中é混排/emoji/回文/空串 len0/` &String` 参数/两处字节长 6）；负例 3：元数/参数类型/返回类型 → 对应诊断。
- 回归：`checks string_*` 20/20；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1773** / ignored 6 / cargo-passed **1767** / 门预期 **1769**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）** `2026-12-23 08:48:05–09:09:51`（1305.6s ≈21.8min；exit 0；**1769 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=2 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）；窗口（`08:48:05–09:09:51`）：Lead 2 个 docs 提交 `fa71a1f4`（用户 dispatch C+1 release）/`263fd885`（用户 09:00 暂停指示；AGENTS.md+HANDOFF.md）；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动；Lead/verify WIP（`scripts/verify-evidence-regen-plan.ps1`、`verify-candidate-c1-*.json`、`scripts/verify-c1-readiness.ps1`）不在门步骤、未参与门；门耗时偏长（21.8min）因并行 Windows VM/verify/release 占 CPU；`gl-05-qemu-verify-2026-12-22.json` 由本轮门刷新；**最终 1769 = 门 1769 + 0**。
- CI/release：**R21（`dc73f6c2`）ci success + release success**（dev-latest=R21）；**R22（`cb484e32`）ci success + release success**（dev-latest=R22；release 排在 C+1 之后完成）；候选 C=`b1d569b8` 归档未动；C+1 分支 `candidate-c1`（Lead；F=1f0e715c/E=6881e9a3）不含 B5；C+1 release `51212950776` 用户已 dispatch（in_progress/pending）。
- CI/release：**R21（`dc73f6c2`）ci+release success；R22（`cb484e32`）ci+release success**（dev-latest=R22）；候选 C=`b1d569b8` 归档未动；C+1 分支 `candidate-c1`（Lead；F=1f0e715c/E=6881e9a3）不含 B5；C+1 release 待用户 dispatch。

## 3. 边界/后续
- 未做：Unicode 规范化/字素簇（grapheme）反转（组合字符/ZWJ emoji 会按码位拆开——按码位语义，文档写明）；`alloc_usage` 纳入；`string_split`/`string_reverse` 以外的 String 残项；大串 O(n) 已单遍；GAP-03/07/25 余项仍开放（match 引用绑定、字段级循环 flags、FnOnce/Drop trait、线程/锁/SMP、H3 soak、32 位 hosted 堆等）。
- **踩坑**：① `unsafe` 是语句块非表达式（`let x = unsafe { ... }` 报 `E-PARSE-EXPR`）；② 多字节反转别按字节反转（会破 UTF-8）——按码位回扫续字节；③ 测试里 `string_len(b)` 会 move `String`（先 `str_eq(&b,..)` 再 `string_len(b)`）。
- 不声称 GL-11c/GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1769。
