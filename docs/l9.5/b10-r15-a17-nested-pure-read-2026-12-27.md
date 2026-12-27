# B10-R15（B10 第十五轮；GAP-03 FP 收窄）——A17 嵌套间接闭包（`f=|| { let g=|| rd_sa(&sa); g() }`）纯只读体递归；B10 15/40——2026-12-27

> **状态（B10-R15，2026-12-27 20:0x）**：B10 第十五轮（用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”）；**B10 非 B9**；基线：**B9 40/40 收口、clean 36/40（D355）**；**P36a/P36c clean、P36b/P36 不 clean**；**IR-83 [P0] OPEN**；用户选 C → **Gate-L 其他关键块**；**D364**：R15 GAP-03（A17 嵌套/间接）；**D363/D365**：每轮**单次推送**；**D366/D367**：不欠 $300（net $0）；public 免费；**可能计费动作先报用户**（本轮无计费动作）；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

## 1. 修复：A17 嵌套间接闭包（R52–R54 保守 FP；Rust 允）
- **旧**：`let f = || { let g = || rd_sa(&sa); g() + 1 };`（嵌套 + 间接调用；R52–R54 时 `closure_body_is_pure_read` 遇内层闭包构造/调用/`Statement::Panic` 即 false）→ 捕获路径整根 → 闭包存活期外部读 `sa.arr[0].inner.r.a` 被拒（A17 嵌套 FP；Rust 允）。
- **修（B10-R15；`crates/l-borrow/src/check.rs`）**：
  1. `closure_body_is_pure_read(body, fns, types, depth)` 递归扩展：允许内层闭包构造（`Aggregate` closure；内层体纯只读递归）与只读 env 复制（字段为常量/只读派生）；`Statement::Panic`（检查失败中止，不读写捕获值）视为纯只读；`allow_call_arg` 允许 `ro` 局部（含投影如 `_5.code`/`_5.env`）作为调用实参；
  2. 移出判定改用 `closure_capture_moves_deep`（喂内层 env 的复制不计；内层真正移出才计）；
  3. 嵌套只读闭包 → 归类纯只读 → 外部标量读放行（A13 守卫复用）；外部写/移出仍拒。
- **效果**：C1 嵌套间接 + 外部读 → 允；C2 写捕获路径/C3 移 `sa.w` → 仍拒；直接 A17（A17a–e）与 A57 收紧（A18d/A18h）等全部不回归。

## 2. 验证（B10-R15 构建；binary sha `D7332DD52F5E0894`）
- **允（Rust 允；`--run` 运行值）**：C1 嵌套间接 + 外部读 `sa.arr[0].inner.r.a` → **23**；C4 直接 `rd_sa(&sa)` + 外部读 `sa.w.inner.r.a` → **42**。
- **拒（Rust 拒）**：C2 嵌套只读闭包存活期外部写 `sa.arr[0].inner.r.a`（Rust E0506）；C3 闭包存活期移出 `sa.w`（Rust E0505）。
- **Rust 对照**（rustc 1.100.1）：C1 允；C2 E0506；C3 E0505 → Man 对齐。
- **A57 兄弟边界（B1–B6；均拒）**：FnMut 写 arr + 外部 `&mut p5`（B1）/写 `sa.w…`（B2）/读 `p5.a`（B4）；FnMut 写 w + 外部 `&mut p5`（B3）/写 `p5.a`（B5）；FnMut 写 arr + 移 `sa.w` 后写 w（B6）——保守/对齐（Rust E0506/E0505/视别名）；无新增 Man-允/Rust-拒 缺口。
- **回归保持**：A17a–e 允/拒；A18d/A18h 拒、A18b/A18j/A18f 允；R1 拒、R2→30、R4→23；N1–N3→23；Q1–Q3 拒；A15_1–4 允、A15_5–7 拒。
- **测试/计数**：新 `borrow_soundness::nested_indirect_env_b10r15`（**2 允+2 拒**）；`borrow_soundness` 177→**178**；总测试 1912→**1913**；R-12 **11/11**（sha `D7332DD52F5E0894`）；示例 19 正确；`closure_owned_capture`/`drop_frontend`/`field_moves`/`init_flow`/`real_bench`/`miscompile_probes`（10/10）/`checks`/`cli` 无失败；`clippy --all-targets -- -D warnings` 0；`evidence -Update`（129/1917/6/1911/1913）OK（B2 178/checks 406）。
- **CI 回填**：B10-R13 `d145d184` 状态见回填（本轮前 in_progress）；R14 `38de4f6b` 待回填；R1/R3–R12 4/4（R2 hash-fix windows audit flake 如实）；R15 本轮单次 push 触发（下轮回填）。

## 3. 矩阵/B10（`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{md,json}`）
- 119 行：`CLOSED 91 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`；**A17=FIXED B10-R11 + B10-R15（直接+嵌套）**；**A58=CLOSED B10-R15**（A17 嵌套边界 + A57 兄弟 B1–B6）；探针 `p36-rust-diff-probes/b10r15/`（C1–C4/B1–B6 + README）。
- 未变：A40 族 FIXED B10-R1；A47 FIXED B10-R2；A16/D10 FIXED B10-R3；A13 FIXED B10-R4；A14 FIXED B10-R8；A57 FIXED B10-R14；A15 CLOSED B10-R9；B7 CLOSED B10-R10；A18 CLOSED B10-R12；A53 drop(field) CLOSED B10-R6；R-03 resolved B10-R13；B6/B13/B14/A55 冻结 FP→B10+；C23/C23b/A32 FN-DIFF；GAP-03 E5/E6；HashMap B18/B19=N/A；IR-83 OPEN。

## 4. 边界（诚实）
- **B10-R15**：A17 嵌套 FP 修复（非 FN/P0 族；不新开 IR）；闭包体经函数**改**捕获值不视为纯只读；经函数读非标量/聚合路径外部使用仍保守；**B9 clean 36/40 不变**；**B10 15/40；非 B9**；不预判 v57；不关闭 IR-83；不发布/P0 不 waiver/L2；Gate-L NOT PASSED；1.0 未完成。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；下轮回填本轮哈希与 CI。
- **后续（B10-R16+）**：按 D364：GAP-03（B6 值传递 `Vec` `extend` 移动语义评估；B13 `&mut *vec_get` 引用语义；A17 经函数改捕获值/可变方法）→ GAP-07/GL-04d（ENV/GL-08 边界；语言层可行项）→ GL-04c（`Once`/`SpinLock`/23 章静态契约）→ GL-11j；GL-04a 续；18 §8.1/§8.2/§10 文字待 docs/Lead 同步（R-03）；每轮单次推送+CI。
