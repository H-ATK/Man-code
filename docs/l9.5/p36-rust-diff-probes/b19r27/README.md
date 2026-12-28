# B19-R27 探针（GAP-25/GL-11j 批 193）：**trait 对象与多态组合（Vec<&dyn>/&dyn 参数/双 trait 对象/切片聚合/String 返回/enum 实现 trait/match 选 dyn/数组 dyn/&mut dyn 累加） 4 O 级**

> B19 R1–R40（2026-12-29；Lead D441 派 `b19-mainline` 接 B18 40/40 进度）；Man `lanc --check/--run`；**GAP-25/GL-11j 批 193（错编译检测体系化；trait 对象与多态组合（Vec<&dyn>/&dyn 参数/双 trait 对象/切片聚合/String 返回/enum 实现 trait/match 选 dyn/数组 dyn/&mut dyn 累加） 4 O 级）**；IR-83 保持 OPEN；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口（clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口（clean 0/40）；B13 40/40 自停；B9 clean 36/40 不变。**需 `#[panic_handler]`（统一模板）**。

## 允（4 O 级运行值；stderr 空；exit code=返回值低 8 位）
| 用例 | 说明 | run |
|---|---|---|
| W1_vec_dyn | Vec<&dyn Op>：A(1)+10=11、B(2)*10=20、C(3) 10−3=7 → 38 | 38 |
| W2_dyn_param | &dyn 参数直接分派：A(5+10)=15、B(5*2)=10 → 25 | 25 |
| W3_pair_holder | struct Pair 双 &dyn Op：x=A(5)+1=6、y=B(4)*2=8 → 68 | 68 |
| W4_two_traits | 同一 struct 实现两 trait：P(5)=10、Q(5)=15 → 25 | 25 |
| W5_slice_agg | trait 切片聚合：sum([3,7,2,9])=21、max=9 → 30 | 30 |
| W6_string_trait | trait 返回 String："alpha"(5)+"beta"(4)=9、2 个 → 92 | 92 |
| W7_enum_impl_trait | enum 实现 trait：Rect(3,4)=12、Sq(5)=25 → 37 | 37 |
| W8_dyn_two_layers | &dyn 经两层函数分派并 +1：A(8) outer(3)=12、B(2) outer(4)=9 → 21 | 21 |
| W9_dyn_array_mut | 数组 [&dyn Op;2] → A(1)+2=3、B(3)*2=6 和 9；&mut dyn Acc 累加 10+6=16 → 9+16=25 | 25 |

## 记录
- 9 形 × 4 O 级（`-O0/-O2/-O3/-Os`）运行值一致（上表）；stderr 空；exit code=返回值低 8 位。
- **可用**：`trait Op { fn run(&self, x: i64) i64 }` + `impl Op for A`；`&a as &dyn Op`；`Vec<&dyn Op>` for-in；函数不能返回引用（E-BORROW-ESCAPE：`fn f(...) &dyn Op` 拒绝；改为参数传入）；`struct Pair { x: &dyn Op, y: &dyn Op }`；同一 struct 实现两个 trait（`&dyn P` + `&dyn Q`）；trait 方法收 `&[i64]` 切片；trait 方法返回 `String`；enum 实现 trait 后 `&s as &dyn Area`；`[&dyn Op; 2]` 数组；`&mut dyn Acc` 累加
- **注意**：无默认方法/关联类型/泛型 trait/超 trait；trait 对象仅 `&dyn`（无 Box<dyn>）；未测生命周期显式标注；String 返回仅长度比较（`string_len` 是 u64，需 `as i64`）；impl 数 2–3；未测 trait 对象嵌套 trait
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
