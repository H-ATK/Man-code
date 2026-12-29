# B21-R40 探针（GAP-25/GL-11j 批 284）：**4 点 DFT（整数/功率谱/Parseval 能量）4 O 级**——[1,2,3,4]：X0=10、|X1|²=8、|X2|²=4、能量和 120；冲激 [1,0,0,0]：X0=1、|X1|²=1；[1,1,1,1]：X0=4、|X2|²=0；[0,1,0,1]：X0=2

> B21（2026-12-29；GL-11j/GAP-25 批 245 起；外部主线 AI 接回唯一 core writer D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_dft0_abcd | X0 = 1+2+3+4 | 10 |
| T2_power1_abcd | |X1|² = (x0−x2)² + (x3−x1)² = 4+4 | 8 |
| T3_power2_abcd | X2² = (x0−x1+x2−x3)² | 4 |
| T4_dft0_impulse | 冲激 [1,0,0,0] X0 | 1 |
| T5_power1_impulse | 冲激 |X1|² | 1 |
| T6_dft0_ones | [1,1,1,1] X0 | 4 |
| T7_power2_ones | [1,1,1,1] X2² | 0 |
| T8_dft0_alt | [0,1,0,1] X0 | 2 |
| T9_energy_abcd | Σ|Xk|² = 100+8+4+8（Parseval 4·30） | 120 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：4 点 DFT 闭式（X0、X1r=x0−x2、X1i=x3−x1、X2=x0−x1+x2−x3、X3r=x0−x2、X3i=x1−x3）；功率 `Re²+Im²`；Parseval 校验；`guard` 读取所有中间变量防 W-UNUSED-VARIABLE（`xk0/p1/p2/p3/...`）。
- **注意**：仅 N=4 整数旋转因子（±1/0，无三角函数）；未测 N=8/浮点/FFT 分治；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
