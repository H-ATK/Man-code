# B21-R16（B21 第十六轮；GAP-25 / GL-11j 批 260）——**逻辑电路与加法器仿真 4 O 级**（9 形状：半加器、全加器、4 位行波、4:1 多路选择、门网络、ALU 操作码、奇偶、比较器、6 位行波）；`miscompile_probes` 277/277；tests 2203；B21 16/40——2026-12-29

> **状态（B21-R16，2026-12-29）**：**B21 第十六轮**（D459/D460：外部主线 AI 接回唯一 core writer；B21 15/40 → R16 起）；**B20 40/40 收口 `c933bed3`**；**CI：B21 success 14 轮（R1–R14）**；clean 0/16（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；**P-462 FIXED 限定（D434）**。

## 1. 本轮增量（GAP-25/GL-11j 批 260：逻辑电路与加法器仿真）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r16/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r16_logic_circuits_adders_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_half_adder | a=1,b=1；s=a^b，c=a&b；s*10+c | **1** |
  | T2_full_adder | a=1,b=1,cin=1；s=a^b^cin，c=(a&b)\|(cin&(a^b)) | **11** |
  | T3_ripple4 | 4 位行波 9+7 → carry*100+sum | **100** |
  | T4_mux4 | `mux4(2,10,20,30,40)` → 30 | **30** |
  | T5_gate_network | `(a&b)\|((1-a)&c)` 三组输入 | **101** |
  | T6_alu_opcode | x=12,y=5：add+sub+and+or+xor | **50** |
  | T7_parity | parity4(11)*100+parity4(15)*10+parity4(7) | **101** |
  | T8_comparator | cmp(5,3)+cmp(3,3)+cmp(1,2) = 4+2+1 | **7** |
  | T9_ripple6 | 6 位行波 40+20 → 60 | **60** |
- **可用**：`&`/`|`/`^`/`>>`/`<<` 位运算；`(a >> i) & 1i64` 取位；进位链；`(1i64 - a)` 作非门；match 操作码；比较器多分支 `if` + 尾 return；行波循环。
- **注意**：exit code 低 8 位；位宽 ≤6；未测有符号/借位/溢出标志；输入写死。
- **矩阵**：JSON `summary.r331` + MD `批 260`；行数 129 不变；`miscompile_probes` 276→**277/277**；tests 2202→**2203**；evidence OK（见 evidence）；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 12:11–12:15`（Asia/Shanghai）。**本轮无新 CI 查询**（轻量快跑：不逐轮轮询；CI failure 保留不自动 rerun）。
- 已知：**B21 success 14 轮（R1–R14）**；R15 提交 `67c9ac20` 状态待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/16；不称 clean**。
- **下一步**：B21-R17（批 261）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c；锁窗口（由 Lead）全量门。
