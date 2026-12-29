# B22-R31 探针（GAP-25/GL-11j 批 315）：**朴素贝叶斯（拉普拉斯平滑/似然/后验/分类）4 O 级**——spam30/ham20；free 25/3；meeting 5/18；|V|=2：平滑分子 26/4、6/19；分母 32/22；后验 75/24；预测 spam=1

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_s_free | P(free\|spam) 分子 25+1 | 26 |
| T2_h_free | P(free\|ham) 分子 3+1 | 4 |
| T3_sdenom | spam 分母 30+2 | 32 |
| T4_hdenom | ham 分母 20+2 | 22 |
| T5_s_meet | P(meeting\|spam) 分子 5+1 | 6 |
| T6_h_meet | P(meeting\|ham) 分子 18+1 | 19 |
| T7_post_spam | 后验×100 截断 75 | 75 |
| T8_post_ham | 后验×100 截断 24 | 24 |
| T9_pred | argmax → spam 1 | 1 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：Laplace 分子 `(count+1)`、分母 `(class_n+|V|)`；`sc_s=spam_n*s_free*s_meet`、`sc_h=ham_n*h_free*h_meet`；`ratio(a,b)=a*100/b`；`guard=sd+hd+sc_s+sc_h` 防 unused（`guard<0` 恒假）；**`return if … {} else {}` 不可（E-PARSE-EXPR）→ 用 `if … { return 1 }` 语句**。
- **注意**：整数截断（后验 75+24=99）；词表 2 词；只测 2 词全文；二分类；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
