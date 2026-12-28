# B14-R38（B14 第三十八轮；GAP-25 / GL-11j 批 51）——**整数宽度与符号语义 4 O 级**（9 形状：i32 乘法/负数除法取模向零截断、u32 大数除法、u32→u8 截断、i32→i8 负数、u64 大数除法、i32 -1→u32、i32 负数算术右移、i64 大数取模）；`miscompile_probes` 67/67；B14 38/40——2026-12-28

> **状态（B14-R38，2026-12-29 23:5x）**：**B14 第三十八轮**（D413 连续制；goal active）；**B14 非 B13/B12/B11/B10/B9**；**B13 40/40 自停（`5697b1ba`；clean 0/40；终稿门 PASS 仅终稿证据）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；R9–R11、R14、R16–R20、R23–R38）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 51：整数宽度与符号语义 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b14r38/`**（9 `.man` + README）；新测试 `miscompile_probes::b14_r38_int_width_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | W1_i32_mul | 30000i32*20000i32=600000000 → as i64 / 10000000 | **60** |
  | W2_i32_neg_div_mod | -7i32/2=-3、-7%2=-1 → q*10+r=-31 → 低 8 位 | **225** |
  | W3_u32_div | 4000000000u32/1000000=4000 → (4000-3900)&0xFF | **100** |
  | W4_u8_trunc | 300u32 as u8 = 44 | **44** |
  | W5_i8_cast | -100i32 as i8 → -100 → +200 | **100** |
  | W6_u64_div | 123456789012u64/1000000000 | **123** |
  | W7_u32_cast_neg | -1i32 as u32 = 4294967295 → >4000000000 | **8** |
  | W8_i32_sign_shift | (-8i32) >> 1 = -4 → as i64 +10 | **6** |
  | W9_i64_large_mod | 9876543210i64 % 1000 | **210** |
- **记录**：`i64::MIN` 字面量 `-9223372036854775808i64` 被 **E-LIT-RANGE** 拒（`9223372036854775808` 超 i64 范围；记录，未改）；`wrapping_*` 未实现；溢出/除零 panic 路径未测（需 `#[panic_handler]`）；i16/u16/i64 极值未测。
- **矩阵**：JSON `summary.r122` + MD `批 51`；**行数 129 不变**；**`miscompile_probes` 66→67/67**（新测试通过）；tests 1990→**1991**；evidence OK（**129/1995/6/1989/1991**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. 未做 / 边界
- GL-04c M1 未落：真竞争/多核/QEMU 实测（不称多核安全）；OC-5 panic→InProgress；SL-2 一般 borrow（P-384）；`E-STATIC-NOT-SYNC` 专门负例；性能数字；CS 单独负例；Option 其它形态。
- 批 51 边界：`i64::MIN` 字面量写不出（E-LIT-RANGE）；`wrapping_*` 未实现；溢出/除零 panic 路径未测；i16/u16 极值未测。
- 全量门未跑（`ai-write.lock` 句柄被占）→ **B14 不称 clean（clean 0/38）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 3. CI / 门 / 锁（本轮查询）
- **CI 回填**：**R28 `089d5516` → success（新确认）**；B14-R1–R4、R8、R9、**R15–R26 → success**；**R10–R14 → failure（BI 单源漂移，修复前；保留不追溯；R15 修复 4/4 success）**；**R27 `cd032b6d`、R29 `207cfcb8`、R30 `7508f62e`、R31 `9801f676`、R32 `92b7e41c`、R33 `cc310a54`、R34 `a4687450`、R35 `1336f02f`/`19b3afc2`、R36 `c456ccc2` in_progress（Windows runner 慢）**；R38 本轮 push 触发；R5–R7、R22、R37 docs-only skip；B13 终稿产品轮 32/32 success（R9/R35 att2；att1 保留）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依规不回收 → **全量门未跑；B14-R38 不称 clean**。
- **并行 Lead**：task-173 verify（R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b14_r38_int_width_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b14r38/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r122/批51）、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（R35 教训；`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（sha `AADCC60594F1B8FA` 沿用）。
- **下一步（B14-R39+）**：回填 R27–R38 CI；M1 剩余（多核/QEMU 实测尝试、OC-5）；GL-11j 批 52（如 `Option/Result` + match 4 O 或字符串/容器）；锁窗口全量门；B14 R40 收口盘点；交 Lead 独立 verify。
