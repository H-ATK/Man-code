# B22-R3 探针（GAP-25/GL-11j 批 287）：**语义化版本比较（semver：major.minor.patch + 预发布 alpha/beta/rc）4 O 级**——cmp+1：1.2.3 vs 2.0.0→0；1.10.0 vs 1.2.0→2；相等→1；0.9.9 vs 1.0.0→0；1.2.10 vs 1.2.9→2；1.0.0-alpha vs 1.0.0→0；alpha vs beta→0；rc vs beta→2；最大者 minor→10

> B22（2026-12-29 起；GL-11j/GAP-25 批 285 起；外部主线 AI 接回唯一 core writer D459/D460；B21 40/40 收口 `a4bbe524` 后不停）；B20 40/40 收口 `c933bed3`；IR-83 保持 OPEN；B15 40/40 收口；B16 6/40（暂停时）；B13 40/40 自停；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| T1_cmp_major | cmp("1.2.3","2.0.0")+1 → −1+1 | 0 |
| T2_cmp_minor_numeric | 1.10.0 > 1.2.0 → +1 | 2 |
| T3_cmp_equal | 相等 → 1 | 1 |
| T4_cmp_zero | 0.9.9 < 1.0.0 → 0 | 0 |
| T5_cmp_patch | 1.2.10 > 1.2.9 → 2 | 2 |
| T6_pre_lt_release | 1.0.0-alpha < 1.0.0 | 0 |
| T7_pre_order | alpha < beta | 0 |
| T8_pre_gt | rc > beta | 2 |
| T9_max_minor | max(["1.2.3","1.10.0","1.9.9"]) 的 minor | 10 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：**`fn parse(s: &str) [i64; 4]` 数组返回可用**（`return parts`）；`fn cmp(a: &str, b: &str) i64`；逐字符解析 major/minor/patch（遇 '.' 切段、累加 `(ch as i64)-48`）、`-` 后收预发布串；`string_eq(pre, string_from("alpha"))` 判等；`pre` 空=4（release）> rc=3 > beta=2 > alpha=1；**Man 函数返回类型不能写 `->`**（`fn f() T {`）。
- **注意**：仅单标识符预发布（alpha/beta/rc/其他=0）；未测 build metadata / 多段 prerelease / 排序稳定性；输入写死；exit code 低 8 位。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
