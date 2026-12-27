# B10-R17（B10 第十七轮；GAP-25/GL-11j 错编译检测体系化·批 4）——drop/字段/混合路径/enum 允许形状 7 形状 × 4 O 级运行值探针；B10 17/40——2026-12-27

> **状态（B10-R17，2026-12-27 20:0x）**：B10 第十七轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；**Lead D372：A57 判 FN → B10-R14 已收紧修复**；用户选 C → **Gate-L 其他关键块**；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 本轮增量（GAP-25/GL-11j 错编译检测体系化·批 4；所有权/析构侧；R57）
- **背景**：B10-R16 批 3 覆盖闭包 FP 收窄（R48–R55）允许形状；本轮补**所有权/析构侧**允许形状的多 O 级运行值（B10-R6 `drop` 自有字段、B2-R4 混合路径 drop 标志、R31 owned enum match 绑定；防「编译放行但析构/值错」）。
- **新探针**（`crates/lanc/tests/miscompile_probes.rs::b10_ownership_probes_batch4_across_opt_levels`）：7 形状 × `-O0/-O2/-O3/-Os`：
  - drop_field：`P { s: String, a: i64 }; drop(p.s); return p.a` → **7**（B10-R6）；
  - drop_tuple：`(String, i64)`；`drop(t.0); return t.1` → **9**（B10-R6）；
  - drop_nested：`O { p: P, x: i64 }`；`drop(o.p.s); return o.x + o.p.a` → **12**（B10-R6）；
  - mixed_path：`let mut s: String; if c { s=aa; drop(s) } else { s=bbb };` f(true)+f(false)+3 → **3**（B2-R4）；
  - enum_match_move：`Msg::Text` match 绑定 move + `string_len` → **2**（R31）；
  - enum_num：`Msg::Num(5)` match → **5**（R31）；
  - string_len：`string_from("abcd")` → **4**。
  - 结果：**7 形状 × 4 O 级全部相符**；`miscompile_probes` 11→**12/12**。
- **边界（拒；probes `b10r17/`）**：`drop(p.s)` 后再 `drop(p)` → `E-USE-AFTER-MOVE`（部分移出后整根 drop 保守拒）；字面条件混合路径 + 之后读 → `E-USE-AFTER-MOVE`（须运行期条件/形参，同 B2-R4 测试形状）。

## 2. 验证（B10-R17 构建；binary sha `D7332DD52F5E0894` 不变）
- `cargo test -p lanc --test miscompile_probes` → **12/12 passed**（b10 批 4 1/1）。
- `clippy --all-targets -- -D warnings` 0；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；borrow 178 不变；总测试 1914→**1915**；evidence OK（129/1919/6/1913/1915；B2 178/checks 406）。
- **CI 回填**：B10-R14 `38de4f6b`、R15 `f6c58dfa`、R16 `eedf3010` 状态见回填（本轮前：R14/R15 in_progress、R16 queued）；R1/R3–R13 4/4（R2 hash-fix windows audit flake 如实）；R17 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10
- 矩阵行数不变（119）：`CLOSED 91 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`；探针 `p36-rust-diff-probes/b10r17/`（11 文件 + README）；`summary.r57` 记录批 4。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A17 FIXED B10-R11+R15；A57 FIXED B10-R14；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；A58 CLOSED B10-R15；R-03 resolved B10-R13；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R17**：只增运行探针（不改编译器语义）；**不写成“已验证/无错编译保证”**（样本 7 形状 × 4 O 级，非穷尽）；**B9 clean 36/40 不变**；**B10 17/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R18+）**：按 D364：GAP-03（B6 值传递 `Vec` `extend` 移动语义评估；B13 `&mut *vec_get` 引用语义；B14；A17 经函数改捕获值）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j（错编译检测批 5）；GL-04a 续；18 §8.1/§8.2/§10 文字待 docs/Lead 同步（R-03）；每轮单次推送+CI。
