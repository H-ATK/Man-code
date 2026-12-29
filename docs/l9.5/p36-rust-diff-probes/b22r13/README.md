# B22-R13 探针（GAP-25/GL-11j 批 297）：**BWT 与逆 BWT（旋转排序/L 列/LF 映射/复原）4 O 级**——"banana"：n 6；原串排序行 3；L="nnbaaa"（L0 110、L2 98、L5 97、和%256 97）；逆变换复原首/中/尾 98/110/97

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_bwt_len | "banana" 长 6 | 6 |
| T2_bwt_start | 原串旋转在排序中的行 | 3 |
| T3_bwt_L0 | L[0]='n' | 110 |
| T4_bwt_L2 | L[2]='b' | 98 |
| T5_bwt_L5 | L[5]='a' | 97 |
| T6_inv_first | 逆 BWT 第 0 字符 'b' | 98 |
| T7_inv_last | 第 5 字符 'a' | 97 |
| T8_inv_mid | 第 2 字符 'n' | 110 |
| T9_bwt_sum | L 字符码和 609%256 | 97 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：`cmp_rot(c,n,a,b)` 比较两旋转（`(a+k)%n`）；`bwt(s) [i64; 16]` 返回 `[n, 原串行, L[0..n]]`（选择排序 order 数组）；`inverse_at(res,pos)`：F=排序 L、`LF[i]=less+occ`（扫描计数）、`row=start; ans=F[row]; row=LF[row]` 复原；`break` 退出 while。
- **注意**：无哨兵 `$`（原串行由排序确定，仅供测试）；选择排序 O(n²)；不处理相同旋转的歧义；输入 "banana" 写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
