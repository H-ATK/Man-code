# B19-R26 探针（GAP-25/GL-11j 批 192）：**enum 模式匹配进阶（载荷面积/多载荷消息/自定义错误 Result/嵌套 enum 两层 match/enum 方法/vec Option/单位变体编码/分类返回 enum/Token 折叠） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 192（错编译检测体系化；enum 模式匹配进阶（载荷面积/多载荷消息/自定义错误 Result/嵌套 enum 两层 match/enum 方法/vec Option/单位变体编码/分类返回 enum/Token 折叠） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| V1_shape_area | enum Shape 面积（Circle(2)=4、Rect(3,4)=12、Square(5)=25）→ 41 | 41 |
| V2_messages | 多载荷消息（Move(2,3)=5、Color(1,2,3)=6、Quit=0、Write("hi")=2）→ 13 | 13 |
| V3_custom_error | 自定义 Err（parse(5)=5、parse(0)→NotFound=99、parse(−3)→Invalid→3）→ 107 | 107 |
| V4_nested_enums | 嵌套 enum：One(A3)=3、One(B4)=8、Two(A2,5)=7、Two(B3,4)=12 → 30 | 30 |
| V5_enum_method_chain | enum 方法链：x=2 → Add(3)=5 → Mul(2)=10 → Sub(4)=6；3 步 → 63 | 63 |
| V6_vec_option | Vec<Option<i64>>（[Some(1), None, Some(4), Some(9)]）→ Some 和 14、None 1 → 141 | 141 |
| V7_unit_variants | 单位变体编码 [Red, Blue, Blue, Green] → 1+3+3+2=9、4 个 → 94 | 94 |
| V8_classify_returns_enum | 分类返回 enum（[-3,0,5,0,-1,7] → 负 2、零 2、正 2）→ 222 | 222 |
| V9_token_fold | Token 折叠 [Num3, Plus, Num4, Minus, Num2] → 3+4−2=5、5 token → 55 | 55 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：enum 元组载荷（多字段 `Rect(i64,i64)`）与 String 载荷；`match` 嵌套（`Outer::O(i) => match i { Inner::I(x) => ... }`）；`Result<i64, Fail>` + 自定义 `Fail::NotFound`/`Fail::Invalid(i64)`；`impl E { fn val(&self) i64 { match self {...} } }`；`Vec<Option<i64>>` + for-in match；单位变体 `Color::Red`；`match` 臂作返回表达式；Token 折叠累加器
- **注意**：枚举种类/载荷字段 1–3；未测枚举递归载荷/Box/泛型 enum；未测 match 守卫/绑定 @/or 模式（嵌套模式见 B18 限制）；未测跨模块 enum；Option 嵌套需显式类型
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
