# B16-R1（B16 首轮；GAP-25 / GL-11j 批 84）——**嵌套数组（2D/3D）4 O 级**（9 形状：2D 下标、trace、2×2 矩阵乘、for-in 行求和、元素赋值、填充+求和、转置、3D 下标、bool 2D 计数；**记录：递归 enum + Box → E-UNSUPPORTED**）；`miscompile_probes` 100/100；tests 2026；**CI 回填：B15-R31 `4269cec7`、B15-R32 `67a57a7b` → success**；B16 1/40——2026-12-29

> **状态（B16-R1，2026-12-29）**：**B16 首轮**（**B15 40/40 收口后 D413 连续制接批**；goal active）；**B15 40/40 收口（`b15-final-2026-12-29.md`；clean 0/40；CI 未 4/4 → M1 未达退出标准）**；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**GL-04c M1：§9-2 ✅ R7；§9-4 ✅ R8；§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 84：嵌套数组 2D/3D 4 O 级）
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b16r1/`**（9 `.man` + README）；新测试 `miscompile_probes::b16_r1_nested_arrays_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | M1_2d_index | m=[[1,2],[3,4]]；m[1][0]=3 | **3** |
  | M2_trace | m[0][0]+m[1][1]=1+4 | **5** |
  | M3_mul | 2×2 矩阵乘 [[1,2],[3,4]]×[[5,6],[7,8]]；c[1][1] | **50** |
  | M4_sum | [[1,2,3],[4,5,6]] for-in 嵌套求和 | **21** |
  | M5_assign | m[0][1]=10；10+4 | **14** |
  | M6_fill_sum | m[i][j]=i*3+j；0..5 和 | **15** |
  | M7_transpose | 2×3 转置 3×2；t[2][1]+t[0][0]=6+1 | **7** |
  | M8_3d | a[1][0][1]=6 | **6** |
  | M9_bool_2d | [[true,false],[false,true]] 计数 | **2** |
- **可用**：嵌套数组类型 `[[i64; 2]; 2]`、`[[i64; 3]; 2]`、`[[[i64; 2]; 2]; 2]`；`m[i][j]` 读/写；`for row in m { for x in row { … } }`；bool 2D 数组；**`fn diag(m: [[i64; 2]; 2]) i64` 传参**（另验 16，未入 9 形）。
- **不支持/限制（记录）**：**递归 enum + Box → `E-UNSUPPORTED`**：`Box<T>` 暂不支持元素 `List`（「元素不能含引用/裸指针/函数指针/切片/闭包/令牌/原子/共享单元（生命周期与别名追踪后续轮）」）——链表/树递归枚举暂不可用（R1 探针实测）。
- **矩阵**：JSON `summary.r155` + MD `批 84`；**行数 129 不变**；**`miscompile_probes` 99→100/100**（新测试通过）；tests 2025→**2026**；evidence OK（**131/2030/6/2024/2026**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。
- **B16 台账**：新 `docs/l9.5/mainline-40-rounds-2026-12-29-b16.md`（B16-R1 起）。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 21:27:46`（Asia/Shanghai）。
- **新确认 success**：**B15-R31 `4269cec7` → success**（run 52299407878）；**B15-R32 `67a57a7b` → success**（run 52299884884）。
- **success 合计（B15 27 轮）**：R2–R5、R7–R9、R11–R21、R23–R26（R25/R26 att2）、**R28–R32**；**failure 保留**：B15-R25/R26/R27 att1（Windows QEMU choco failure；非代码）、历史 R10–R14、R35 主 `1336f02f`；
- **仍 in_progress（正常等待）**：**B15-R27 att2**（52296740147 att=2；21:07 本地起 ~20min）、**B15-R33 `f01cec7e`**、**R34 `ec65837a`**、**R35 `69cf325b`**、**R37 `2ff46224`**、**R38 `5206020b`**；另历史 run R27 `cd032b6d`、R29 `207cfcb8`（非 B15）；**B16-R1 提交后 queued**；R1/R6/R10/R22/R36/R39/R40 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程 → 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 clean 0/40、B16 0/1；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 3. 未做 / 边界
- GL-04c M1：**§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准**；§9-6 Lead 文档同步/复核待；`E-STATIC-NOT-SYNC` 不可达/近似点不变；多核/弱序 M2+。
- 批 84 边界：`i64`/`bool` 2D/3D；字符串二维数组/struct 嵌套数组未测；递归 enum+Box 不支持（记录）。
- 全量门未跑 → **B16 不称 clean（B14 0/40；B15 0/40；B16 0/1）**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b16_r1_nested_arrays_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b16r1/`（9 `.man` + README）、`docs/l9.5/p36-rust-diff-matrix-2026-12-27.{json,md}`（r155/批84）、B16 台账、文档/状态；单次推送（含测试）；D363/D365；D367 public 免费；**BI 未变（CheckOnly PASS）**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA` 沿用）。
- **下一步（B16-R2+）**：回填 CI（**R27 att2；R33–R35、R37–R38**）；**锁窗口全量门**；GL-11j 批 85+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify（§9-7）；23 章/文档同步；D398 等用户项。
