# B15-R34 探针（GAP-25/GL-11j 批 80）：作用域与遮蔽 4 O 级——if 块内同名局部（22）、while 体内局部（12）、for 体内局部（10）、参数同名重绑（12）、while 内遮蔽 `let i=10`（30）、for 变量遮蔽外层 i（18）、嵌套 if 局部（11）、嵌套 while 块局部（15）、循环体多局部（18）

> B14 40/40 收口后 D413 连续制 → B15（2026-12-29）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 80（错编译检测体系化；作用域/遮蔽 4 O 级）**；IR-83 保持 OPEN；B13 40/40 自停（clean 0/40；非 B9）；B10 28/B11 6/B12 1 停；B9 40/40、clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| S4b_if_local_used | 外层 x=5；if 内 `let x=7` r=7；5+7+10 | 22 |
| S5_while_local | while 每轮 `let t=i*2`：0+2+4+6 | 12 |
| S6_for_local | for 每轮 `let j=i+1`：1+2+3+4 | 10 |
| S7_param_shadow | `fn f(x) { let x = x*2; }` → 12 | 12 |
| S10_while_shadow | while 内 `let i=10` ×3 | 30 |
| S11_for_shadow | for i 遮蔽外层 i：3 + 外层 5 + 10 | 18 |
| S12_nested_if_local | 嵌套 if 局部 y=10；10+1 | 11 |
| S15_nested_local | 嵌套 while 块局部：t=i+j+1 → 1+2+2+3+3+4 | 15 |
| S14_block_local_fn | while 体 `let t=2; let u=t*3` ×3 | 18 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空。
- **可用**：if/while/for 块内局部变量（含与外层同名遮蔽）；for 变量遮蔽外层同名（外层保持）；函数参数同名 `let` 重绑（`fn f(x) { let x = x*2; ... }`；S7=12）；嵌套 while 块局部（S15=15）。
- **未入套件/观测**：闭包内 `let x = x+1` 参数同名重绑（无 hdr `fn f` 时）单独探针通过 4 O（5）；与顶层 `fn f` 并存时测试报 `W-UNUSED-VARIABLE` 警告（疑似命名冲突；未入套件）。
- **不支持/限制（记录；未入套件）**：**同一作用域重复 `let x` → E-RESOLVE-DUPLICATE**（「同一个作用域里重复定义 `x`」；无同层遮蔽）；**裸块 `{ ... }` 语句 → E-PARSE-EXPR**（「这里需要表达式，却看到 `{`」；S3）；循环体内若用内层 `let i` 遮蔽循环变量后再 `i = i + 1` → **E-ASSIGN-IMMUTABLE**（S9）；未读的块内变量 → W-UNUSED-VARIABLE（探针避免）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
