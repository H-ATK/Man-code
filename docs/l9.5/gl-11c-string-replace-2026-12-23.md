# GL-11c：`string_replace(s, from, to) -> String` 按字节全量替换（B5-R19，2026-12-23 凌晨）

> 性质：**GL-11c（std）主线增量**；B5 批第 19 轮（夜间 20 轮内）。补齐 String 无 `replace` 的残项：`string_replace(s, from, to) -> String`——按字节把 `s` 中**所有**非重叠 `from` 替换为 `to`；不修改 `s`；分配新 `String`（长度 = `slen - count*fromlen + count*tolen`；空结果 `{null,0,0}`；malloc 失败 panic）；空 `from` → 原样拷贝 `s`；`from`/`to` 为合法 UTF-8 时结果仍是合法 UTF-8（合法 UTF-8 序列不会从续字节起匹配；字节级替换语义文档写明）；三参 `&str`/`&mut str`/`&String`/`&mut String`（后两者隐式转 `&str`）；`s` 可任意 `&str`（字面量/切片/`&String`）。
> 改动：`crates/l-hir/src/hir.rs`（`StringBuiltin::Replace`）；`crates/l-hir/src/resolve.rs`（`string_replace`）；`crates/l-hir/src/check.rs`（三参 `&str` 校验/强转；返回 `String`）；`crates/l-mir/src/mir.rs`（`Rvalue::StrReplace { s, from, to, ret }`）；`crates/l-mir/src/lower.rs`（降级）；`crates/l-codegen-llvm/src/emit.rs`（`need_str_replace`；helpers `@__man_str_find_from`（从 `start` 起找子串）与 `@__man_str_replace`（先计数算输出长度→`malloc`→二次扫描构建：`memmove` 段 + `to`；`from` 空→`memcpy`；`memmove` 声明条件加 `need_str_replace`）；Rvalue arm）；`crates/l-borrow/src/{check,move_check}.rs`（读三操作数）；`crates/l-mir/src/{verify,dce,print}.rs`；`crates/lanc/tests/checks.rs`（新 `string_replace_alloc_run`）；`docs/l9.5/mainline-40-rounds-2026-12-20-b2.md`（B2-R30 `checks` 397→398）；测试 1765→**1766**（bins 129、ignored 6、cargo-passed 1764、门预期 1766）；诊断码 102 不变。

## 1. 语义（新支持/仍拒绝）
- **允许**：`string_replace(&s, "-", "+")`（"a-b-c"→"a+b+c"）、`string_replace(&s, "", "x")`（空 from → 原样拷贝）、`string_replace(&s, "b", "")`（删除 → "a--c"）、`string_replace("banana", "na", "NA")`（"baNANA"，多个非重叠匹配）、`string_replace("aaa", "a", "aa")`（增长 → len 6）、`string_replace("aaaa", "aa", "X")`（"XX" 非重叠）、`&String`/`&mut String` 作 from/to（隐式 `&str`）；无匹配原样；空源 → len 0；返回 `String`（Drop 释放）。
- **仍拒绝**：`s`/`from`/`to` 非 `&str`-类（`string_replace(s, ...)` 直接传 `String` 值 → `E-TYPE-MISMATCH`「string_replace 的 s 参数需要 `&str`」；先 `&s`）；元数（`E-CALL-ARITY`）；返回类型不符（`let x: i64 = string_replace(...)` → `E-TYPE-MISMATCH`「却得到 `String`」）；不检查/不处理非法 UTF-8（`&str` 必为合法 UTF-8；字节替换保合法）；重叠匹配按非重叠贪心（`"aaaa"` 的 `"aa"`→`"X"` 得 `"XX"`）。
- 实现：`@__man_str_find_from(a, alen, b, blen, start)`：空 needle 返回 start；`lim=alen-blen`；`i=start..=lim` 逐位比 `a[i+k] == b[k]`（k=0..blen）；命中返回 i，否则 -1。`@__man_str_replace`：`from` 空 → `outlen=slen`；否则第一遍用 find_from 计数 `cc` → `outlen=slen-cc*flen+cc*tlen`；`outlen==0` → `{null,0,0}`；`malloc(outlen)` 失败 panic；第二遍：`find_from(bi)` 命中则 `memmove` `s[bi..bpos]` 到输出、`memmove` `to`、`bi=bpos+flen, bo+=seg+tlen`；未命中把 `s[bi..]` 余段 `memmove`；返回 `{buf, outlen, outlen}`（String `{ptr,len,cap}`）。
- 内存：返回 owned String；`string_replace` 计入分配效果？——**未加入 `alloc_usage`**（与 `string_from`/`string_push_str` 等一致：verify 现有列表只覆盖部分；`#[no_alloc]` 对 replace 未专门拦；边界如实记录）。
- 借用：三操作数只读（`out.push` + `collect_operand_refs`）；不产生借用事实；`s`/from/to 视图借用与写原 String 冲突由既有 loan 规则处理（`let v=&s; string_push_str(s,..)` 等）。

## 2. 验证
- 新 `string_replace_alloc_run`（`checks.rs`）：`--run` **10**（10 场景各 1：basic/len5/空 from/删除/多匹配/增长 len6/非重叠/`&String` 参数/无匹配/空源）；负例 5：元数、s/from/to 类型、返回类型 → 对应诊断。
- 回归：`checks string_*` 19/19；`checks str_*` 11/11；`borrow_soundness` 44 + `method_receiver` 9 + `box_heap` 7 + `move_borrow` 3 + `closure_owned_capture` 2 = 65/0；`l-hir`/`l-mir`/`l-borrow` 过（gate）。
- `evidence-counts -Update` → bins 129 / tests **1770** / ignored 6 / cargo-passed **1764** / 门预期 **1766**；`-CheckOnly` OK（31 处声明；含 B2-R30 更新）。
- **全量门（含 QEMU 8/8）`2026-12-23 04:12:01–04:23:28`（687.6s ≈11.5min；exit 0；**1766 passed / 0 failed / 6 ignored / 146 行**；`manual QEMU examples + lanc new flow (GL-05)` → **8/8 PASS**；`QUALITY GATE PASSED`；`EVIDENCE COUNTS OK`；docs Step PASS：contract-all fail=0 warn=1 info=5、manual-verify 26/26；QEMU boot smoke + H1 120；门后孤儿 0）**。门期间 HEAD 保持 `44b5b402`（无提交；`crates`/`Cargo.toml`/`Cargo.lock`/`check.ps1`/`ci.yml` 零改动）→ 门所测代码/测试树 = 本提交树；P-51 无需；**最终 1766 = 门 1766 + 0**。
- CI/release：R17（`f4b1949e`）ci/release success；**R18（`44b5b402`）ci success（含 windows-latest 全绿）+ release success**（dev-latest=R18 提交；C 仍 b1d569b8 归档）；R19 推送后待回填；候选 C 仍 `b1d569b8`（B5 不入 C）。

## 3. 边界/后续
- 未做：`replace` 加入 `alloc_usage`（`#[no_alloc]`/ISR/CS 对 replace 的静态拦截——与 `string_from`/`string_push_str` 现状一致，未扩；边界）；`string_split`/`string_find`（`str_find` 可对 `&s` 用）；`string_trim`（`str_trim` 可对 `&s` 用）；`string_reverse`（字符级）；正则/大小写/Unicode 规范化；空 `to` 完全删除生效；重叠语义（非重叠贪心）；大串 O(n*m) 最坏（find_from 朴素）；GAP-03/GL-11c 其余项（非 Copy extend、自定义迭代器、线程/锁/SMP、泛型 move、Drop trait）仍开放；GL-11c 未关闭。
- **踩坑**：`@__man_str_find_from` 的字节比较必须 `a[i+k]`（初版误写 `a[i]` → 多字符 needle 恒不匹配、结果原样返回；单字符 needle/全同字符偶合通过——探针用 "banana"/"na" 抓到）；`llvm.memmove` 声明须并进 `need_str_replace`。
- 不声称 GL-11c/GAP-03 关闭/Gate-L 过/1.0 完成；诊断码 102；测试 1766。
