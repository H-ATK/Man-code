# B21-R32（B21 第三十二轮；GAP-25 / GL-11j 批 276）——**图像处理基础 4 O 级**（9 形状：阈值/均值/众数/均值模糊/拉普拉斯/水平翻转/顺时针旋转/反色/极差）；`miscompile_probes` 293/293；tests 2219；B21 32/40——2026-12-29

> **状态（B21-R32，2026-12-29）**：**B21 第三十二轮**（外部主线 AI 接回唯一 core writer，D459/D460）；B20 40/40 收口 `c933bed3`；**CI：B21 success 14 轮（R1–R14）**；clean 0/32（锁 busy、全量门未跑）；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## 1. 本轮增量（GAP-25/GL-11j 批 276：图像处理基础）
- 新探针 `docs/l9.5/p36-rust-diff-probes/b21r32/`（9 `.man` + README）；新测试 `miscompile_probes::b21_r32_image_ops_opt_levels`（9 形×4 O 级，stderr 空，exit code=返回值低 8 位）；3×3 单通道 [10..90]：
  | 用例 | 说明 | run |
  |---|---|---|
  | T1_threshold | ≥50 的像素数 | **5** |
  | T2_mean | 450/9 | **50** |
  | T3_mode | 众数 | **3** |
  | T4_blur_center | 3×3 均值模糊中心 | **50** |
  | T5_laplace_center | 4·60−20−80−40−60 | **40** |
  | T6_flip_h | 水平翻转 out[0]=g[2] | **30** |
  | T7_rotate90 | 顺时针 out[0]=g[6] | **70** |
  | T8_invert | 255−g[0] | **245** |
  | T9_max_minus_min | 90−10 | **80** |
- **可用**：`[i64; 9]` 3×3 像素（`r*3+c`）；阈值计数；均值整除；众数（候选值循环+计数）；`out[r*3+c]=g[r*3+(2-c)]` 水平翻转；`out[r*3+c]=g[(2-c)*3+r]` 顺时针旋转；反色；极差；**数组字面量不要多套一层 `[`**（`[[i64; 9]; 1]` → E-TYPE-MISMATCH）。
- **注意**：3×3 单通道、整数像素；未测 2D 卷积核/边界填充/彩色；输入写死；exit code 低 8 位。
- **矩阵**：JSON `summary.r347` + MD `批 276`；行数 129 不变；`miscompile_probes` 292→**293/293**；tests 2218→**2219**；clippy 0；contract-bi PASS；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁
- **读数**：`local 13:04`（Asia/Shanghai）。轻量快跑：不逐轮轮询 CI；CI failure 保留不自动 rerun。
- 已知：**B21 success 14 轮（R1–R14）**；R15–R31 待回填；B20 39 success + R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿。
- **锁/全量门**：`ai-write.lock` 旧句柄被占（D407 不回收）→ **全量门未跑；B21 clean 0/32；不称 clean**。
- **下一步**：B21-R33（批 277）起继续；B21 40/40 后不停、自动开 B22 40 轮；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
