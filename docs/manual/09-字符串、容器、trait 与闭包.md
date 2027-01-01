# 09. 字符串、容器、`Option`/`Result`、trait、闭包与用户泛型

> 状态：🟡 **参考手册草稿 v0.1（2027-01-01；GL-05 未关闭）**。✅/🟡/⬜ 同 `01` 章。教程：§2.3、§3、§6.3–§6.6、§8；示例：`examples/07`–`14`；§12A/`14` §14.9/`15` §15.6 给借用/移动边界。
> 这一章全是**当前子集**：`String`/`Vec`/`Box`/`HashMap` 是编译器内建子集（不是完整 std）；trait/闭包/泛型有明确边界（见 §9.6–§9.7）。

## 9.1 字符串：`String` / `str` / `&str`

- 三种东西：`"hello"` 字符串字面量；`String` 拥有堆内存、可增长；`str`/`&str` 只读借用（不拥有）。**`string` 小写不是类型名**；`String` 与 `str` 不同。
- `String` 常用内建：`string_new()`、`string_from("...")`、`string_push_str(s, "...")`、`string_len(s)`（u64）、`string_eq`/`string_eq_str`、`string_pop`/`insert`/`remove`/`push_char`/`truncate`/`clear`/`capacity`/`reserve`/`try_reserve`/`shrink_to_fit`、`string_replace`/`string_reverse`（后两者见源码/BI）；完整接口以 03 §5/源码为准。
- `&str` 只读接口：`str_trim`、`str_contains`、`str_starts_with`、`str_ends_with`、`str_find`、`str_rfind`、`str_eq`；按字节，不分配；`&str` 可直接 `==`/`!=` 比较内容、`<` 等按字节字典序；`&str` 与 `&mut str` 混用 → `E-TYPE-MISMATCH`。
- 切片：`s[0..5]` 按字节偏移（半开）；越界/逆序/切在 UTF-8 字符中间 → panic（有定义失败）；切片是只读借用，借用活着时改原串会冲突（`E-BORROW-CONFLICT`）。2027-01-01 起支持开区间 `s[i..]`/`s[..j]`/`s[..]`（缺省端取 0/字符串字节长度；`String`/`&String` 同；数组/Vec/`&[T]` 也支持，缺省 end 取元素个数/`Vec` 长度）；`&mut a[1..]`/`&mut a[..]` 可变切片同样可用。
- 互操作：`string_free(s)` 是**过渡接口**（需 `unsafe`，消费 `s`；不手动释放则作用域末自动清理；不要重复释放/双 free）；`String`/`char` 值可直接 `@` 插值（2027-01-01 起；`String` 不消费，`char` 按 UTF-8 输出；宽度/对齐/填充按 UTF-8 字节）；`&String` 仍 `E-FORMAT-TYPE`；完整 `Display` 未完成。
- 规划：`String` 的完整 `str`/`Hash`/字符迭代/`split`、`str` 完整 API、`c"..."`/`CStr` 等未完成（`12` 章）。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

fn main() i64 {
    let mut s: String = string_new()
    string_push_str(s, "hello")
    string_push_str(s, " world")
    let n = string_len(s)
    let t = s[0..5]
    let eq: bool = str_eq(t, "hello")
    let contains: bool = str_contains(&s, "world")
    let f: String = format("t=@{t} n=@{n} eq=@{eq} contains=@{contains}")
    let fn_len = string_len(f)
    print("t=@{t} n=@n eq=@eq contains=@contains formatted_len=@fn_len\n")
    return 0
}
```

**预期输出**：`t=hello n=11 eq=true contains=true formatted_len=34`（与 `examples/09-string-format.man` 的 `examples.json` 期望一致；`format` 返回 `String`，插值 `&str`/整数/`bool` 可用；该示例文件头注释旧写 `20` 已改）。

- `format("...@x...")` 返回 `String`（显式分配）；`format_into(buf, "...@x...")` 写入缓冲（无堆，适合 `#[no_alloc]`/ISR 周边；`buf` 类型/签名以 03 §5/源码为准）；`print`/`kprint` 接受 `Format`；**格式串必须含 `@`**（否则 `E-FORMAT-MISUSE`）；`@` 只能在字符串里；`@name` 取局部/参数/顶层 `const`（字段用 `@{p.x}`）；`@{}` 里不能放赋值/语句/尾随 token（教程 §3.2.1）。
- 插值类型：整数/浮点/`bool`/`str`/`&str`/`&mut str`/`String`/`char`/裸指针（变量/切片/表达式；`String` 值直接插值、不消费；`char` UTF-8 输出；裸指针 `0x` 小写十六进制、纯 `@p`）；`&String`、`&[T]`、`&&str`、其他安全引用 `&T`/`&mut T` 拒绝（`E-FORMAT-TYPE`）。
- **整数格式说明符（2027-01-01）**：进制 `@{expr:x}`/`:X`/`:b`（按类型位宽位模式，负数补码）；宽度/对齐/零填充/居中/自定义填充 `@{expr:8}` 右对齐空格填充、`@{expr:<8}` 左对齐、`@{expr:^8}` 居中、`@{expr:08}` 零填充（仅右对齐，十进制负数符号在零前）、`@{expr:*<8}`/`@{expr:_>6}`/`@{expr:0>5}` 自定义单 ASCII 填充字符（`*^8` 居中；填充 `'0'` 非符号感知，区别于 `:05`；自定义填充不能与零填充同时使用），可与进制组合 `@{expr:8x}`/`@{expr:<8x}`/`@{expr:08x}`/`@{expr:*<8x}`（宽度 1..=64）；`v=0` → `0`；`print`/`kprint`/`format_into`/`format` 四入口一致；浮点格式说明符 `@{expr:8.2}` 右对齐空格填充、`@{expr:<8.2}` 左对齐、`@{expr:^8.2}` 居中、`@{expr:*<8.2}` 自定义填充、`@{expr:08.2}` 零填充（符号感知，`-3.14159` → `-0003.14`；`inf`/`NaN` 回退空格并整串前置空格）、`@{expr:.N}` 精度（N 0..=9；固定 N 位小数、half-up 舍入、保留尾随零；`NaN`/`inf`/`-inf` 拼写不变；`|x| >= 2^64` 指数形式尾数同精度）；浮点不支持进制（→ `E-FORMAT-TYPE`）；整数用 `.N` → `E-FORMAT-MISUSE`；`bool`/`str`/`&str` 宽度/对齐/居中/自定义填充（`str` 宽度按 UTF-8 字节计；零填充/精度/进制不支持）；`Display` 未做。

**格式说明符 / `String` / `char` 插值示例（2027-01-01）**

```man
#[panic_handler]
fn on_panic() ! { loop { } }

fn main() i64 {
    let n: i64 = 255i64
    let c: char = 'A'
    let e: char = 'é'
    let s: String = string_from("man")
    print("hex=@{n:x} bin=@{n:b} wide=@{n:>6} left=@{n:<6} fill=@{n:*^7}\n")
    print("c=@{c:^3} e=@{e:>3} s=@{s:>5}\n")
    let f: String = format("f=@{n:x}")
    print("@{f}\n")
    return 0i64
}
```

**预期输出**：

```text
hex=ff bin=11111111 wide=   255 left=255    fill=**255**
c= A  e= é s=  man
f=ff
```

> 宽度/对齐/填充按 UTF-8 字节计（`char`/`String` 按字节；`é` 为 2 字节）；`String` 值插值**不消费** `s`；`format` 返回 `String`。`@{n:x}`/`@{n:b}` 按整数位宽输出位模式（细节见 §9.1 与 13 章）。

## 9.2 `Vec<T>`

- 常用内建：`vec_new()`、`vec_with_capacity(n)`、`vec_try_with_capacity(n)`、`vec_push(v, x)`、`vec_pop(v)`、`vec_get(v, i)`、`vec_set(v, i, x)`、`vec_len(v)`、`vec_clear(v)`、`vec_insert`/`vec_remove`/`vec_swap_remove`/`vec_retain`/`vec_drain`/`vec_truncate`、`vec_sort`/`vec_contains`/`vec_position`/`vec_binary_search`/`vec_reverse`/`vec_extend`、`vec_capacity`/`vec_reserve`/`vec_try_reserve`/`vec_shrink_to_fit`、`vec_free`；以 03 §5/源码为准。
- `vec_try_with_capacity(n) -> Option<Vec<T>>`（2027-01-01）：可失败预分配；`Option::Some(v)` 成功（`n==0` 时空 Vec）、`Option::None` = 容量溢出或 `malloc` 失败（**不 panic**）；需 `Option<Vec<T>>` 类型上下文（如 `let o: Option<Vec<i64>> = vec_try_with_capacity(8usize)`；直接 `match` 不标注会 `E-INFER-AMBIGUOUS`）；`n` 须 `usize`；可能分配（CS 内 `E-CS-EFFECT`、`#[no_alloc]`/ISR 视为分配）；目标 `Result<Vec<T>, AllocError>` 待 GL-08 G8-0 的 `AllocError`/`try_alloc`。
- `v[i]` 下标：`Copy`/纯数据元素；越界运行期 panic；含所有权元素（如 `Vec<String>`）用 `vec_pop`/`vec_set` 等搬移；`vec_get` 只适用于 Copy 元素（GL-11c 子集）；`vec_get` 值聚合元素整值复制出/可变/写/整体使用被拒（B9 R27–R30；见 `14` §14.9）。
- 排序/查找：`vec_sort` 子集；浮点 NaN 按“最大/排最后”（与 Rust `total_cmp` 不同）；`vec_contains`/`vec_position` 用 IEEE 相等（NaN 不等于任何值）；`vec_binary_search` **假设已升序，不校验**；`vec_extend(v1, v2)` 值传递保守拒（Rust 允；非 FN）；`vec_retain`/`vec_swap_remove` 等元素类型子集限制见 14 章。
- `for x in &v` / `&mut v` / `&arr` / `&mut arr` 借用遍历已支持（R17）；`for x in v` 需元素 Copy/纯数据；owned 元素用索引+`vec_pop`/`vec_remove` 显式移出（`02` 章）。
- 过渡：`vec_free(v)` 是显式释放（过渡/unsafe 语义以当前实现为准）；owned 的 `Vec` 作用域末自动清理；不要和自动析构重复。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

fn sum_slice(xs: &[i64]) i64 {
    let mut s: i64 = 0
    for x in xs {
        s += x
    }
    return s
}

fn main() i64 {
    let a: [i64; 4] = [1, 2, 3, 4]
    let s = sum_slice(&a)
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 10)
    vec_push(v, 20)
    vec_push(v, 30)
    let n = vec_len(v)
    let first = v[0]
    let last = v[2]
    print("slice_sum=@s vec_len=@n first=@first last=@last\n")
    return 0
}
```

**预期输出**：`slice_sum=10 vec_len=3 first=10 last=30`（与 `examples/08-array-slice-vec.man` 一致）。

**开区间切片与 `整数 as char` 示例（2027-01-01）**

```man
#[panic_handler]
fn on_panic() ! { loop { } }

fn main() i64 {
    let s = "hello"
    let a = s[2..]
    let b = s[..3]
    let c = s[..]
    let st: String = string_from("world")
    let t = st[1..]
    let mut arr: [i64; 4] = [10i64, 20i64, 30i64, 40i64]
    let tail = arr[2..]
    let head = arr[..2]
    let mut v: Vec<i64> = vec_new()
    vec_push(v, 1i64)
    vec_push(v, 2i64)
    vec_push(v, 3i64)
    let vs = v[1..]
    let code: char = 65i64 as char
    print("a=@{a} b=@{b} c=@{c} t=@{t} tail0=@{tail[0]} head1=@{head[1]} vs0=@{vs[0]} code=@{code}\n")
    return 0i64
}
```

**预期输出**：`a=llo b=hel c=hello t=orld tail0=30 head1=20 vs0=2 code=A`

> `s[2..]` 缺省 end 取字符串字节长度，`s[..3]` 缺省 start 取 0，`s[..]` 为整个切片；`String` 同（`&String` 也可）；数组/Vec/`&[T]` 同理（缺省 end 取元素个数/`Vec` 长度）。`65i64 as char` 校验合法 Unicode 标量值后得到 `'A'`；非法值运行期 panic、常量上下文编译期报错（规范见 06/13 章）。

## 9.3 `Box<T>`、`HashMap<i64, i64>`、`Option`/`Result`

- `Box<T>`：`box_new(x)` / `Box::new(x)` 等价；`*b` 读（Copy 元素）/写（`let mut b`）；`&*b`/`&mut *b`；`box_take(b) -> T` 移出元素并释放外壳；`*b` 非 Copy 整值移出自 2027-01-01 起支持（消费 b 并释放外壳，等价 `box_take(b)`；移出后 b 不可再用、与 `&b`/`&*b`/`&mut *b` 活跃借用冲突）；`*b =` 写回需 `let mut b`（`E-ASSIGN-IMMUTABLE`）；元素析构先于外壳 free；`#[no_alloc]`/ISR 计分配；支持 `let Box(pat)` 模式解构（`[mut] x`/`_`/元组/嵌套 `Box`/元组内 `Box`；移动盒内值并释放外壳）；仍不支持 `Box<dyn Trait>`。示例 `examples/13-box.man`（`b=7 mb=42 n=5`）。
- `HashMap<i64, i64>`：**仅 i64 键/值**（其他 → `E-UNSUPPORTED`）；`hashmap_new`/`with_capacity`/`hashmap_try_with_capacity`/`insert`/`get`/`contains`/`remove`/`len`/`clear`/`capacity`/`reserve`/`try_reserve`/`shrink_to_fit`/`get_or_insert`/`keys`/`values`/`entries`；`insert`/`remove`/`clear` 需 `let mut m`；**缺键 `get` 会 panic（有定义失败）**；`keys`/`values`/`entries` 返回 owned `Vec<i64>` 快照（顺序未定义）；无 Entry/String 键/owned 值；`&m` 活跃期写冲突；**直接 `for` 迭代（2027-01-01）**：`for (k, v) in m`/`&m`/`&mut m`/Box 链（快照式：先复制 `(i64, i64)` 键值对，顺序未定义；循环内改 `m` 不影响本轮；`for x in m` 单变量得 `(i64, i64)`；不消费 `m`）；**`hashmap_try_with_capacity(n) -> Option<HashMap<i64, i64>>`（2027-01-01）**：可失败预分配（`Some` 成功、`None` = 过大/表容量溢出/`malloc` 失败，不 panic；需 `Option<HashMap<i64, i64>>` 类型上下文，直接 `match` 不标注会 `E-INFER-AMBIGUOUS`；可能分配，CS/`#[no_alloc]` 规则同 `hashmap_with_capacity`；目标 `Result<..., AllocError>` 待 GL-08 G8-0）。示例 `examples/12-hashmap.man`（`len=3 v1=11 has2=true got3=30 cap_nonzero=true`）。
- `Option<T>`/`Result<T,E>`：`Some/None`、`Ok/Err`；`match` 穷尽；`?` 只传播 `Result`/`Option`（`05` 章）；无 `unwrap`/`expect` 等完整方法承诺（以当前实现为准；示例用 `match`）。
- `[T]`/`&[T]`/元组/元组结构体见 `03` 章；`mem_replace`/`mem_swap` 不析构替换/交换原语（BI-31/32；`*place` 始终已初始化；`T` 不含引用；owned 自别名拒；见 03 §5/`15`）。

## 9.4 trait、`&dyn Trait`、闭包

- `trait Area { fn area(&self) i64 }`；`impl Area for Square { fn area(&self) i64 { ... } }`；静态分派按静态类型解析；方法签名不匹配/缺方法 → `E-TRAIT-METHOD-MISSING`/`E-METHOD-NOT-FOUND`；对象安全不满足 → `E-DYN-NOT-OBJECT-SAFE`。
- `&dyn Trait` 是胖指针（数据+vtable）；可放结构体字段/枚举 payload/`Vec<&dyn Trait>`；`show(&s as &dyn Area)`；`&dyn Fn` 调用若在字段/Vec 元素里，先取出 `let cb = h.cb; cb(2)`（直接 `h.cb(2)` 暂不支持）；`&fn_ptr as &dyn Fn` 按设计拒绝（用闭包）。动态分派有运行时成本；ISR 中禁止间接调用（`E-ISR-INDIRECT`）。
- 闭包：`|x: i64| -> i64 { return x + base }`（闭包返回类型写法带 `->`；普通 `fn` 不带 `->`）；捕获外层局部按值快照；嵌套捕获；闭包调用 `add_n(5)`；作为 `dyn Fn` 传参用 `&closure as &dyn Fn(i64) -> i64`（按 03/09 章）。
- 借用/移动：闭包按捕获路径精确捕获字段（B9 R31/R32）；闭包捕获 owned 值 move 进 env + 体只读（R5）；`&dyn Fn` 胖指针借用跟踪（R5）；FnOnce 消费/线性化与 `if/else` 各一次等边界（R37–R40，B10-R1 收窄 A40 族、B10-R2 修 A47）；**IR-83 [P0] OPEN**——不要写成已关；更细见 `14` §14.9、`15` §15.6、`12A`。
- trait bound：当前泛型约束仅内建 `Copy`/`Send`/`Sync`（`T: Copy` 等，GL-04b S5）；用户 trait bound（`T: Ord`）/coherence/关联类型/默认方法/泛型关联类型未完成（⬜）。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

trait Area {
    fn area(&self) i64
}

struct Square {
    side: i64,
}

impl Area for Square {
    fn area(&self) i64 {
        return self.side * self.side
    }
}

fn show(a: &dyn Area) i64 {
    return a.area()
}

fn main() i64 {
    let s = Square(5)
    let n = s.area()
    let d = show(&s as &dyn Area)
    let base: i64 = 10
    let add_base = |x: i64| -> i64 {
        return x + base
    }
    let c = add_base(5)
    print("static=@n dyn=@d closure=@c\n")
    return 0
}
```

**预期输出**：`static=25 dyn=25 closure=15`（与 `examples/11-trait-dyn-closure.man` 一致）。

## 9.5 用户泛型（GL-04b 实施中；S1–S5 已落地）+ const 泛型 v1（OQ-U-06）

> **时点（2027-01-01；快照 HEAD `97c272771`）**：S1 泛型函数 `af11c4165`、S2 泛型 struct `910e46061`、S3 泛型 impl/方法 `b746f7f52`、S4 泛型 enum `db5f56283`、S5 约束/预算 `6bc60d69d`；S6 规范回填 `1042ce592` 已提交（06 §3.4.5、22 GAP-05 仍 OPEN、05 注、计划状态；不含新用户功能）。**GL-04b 是否收口由 Lead/验收决定，本文不写关闭**；后续以 core-2（b29 已退役）提交/计划为准。
>
> - **S1 泛型函数**：`fn id<T>(x: T) T`；调用必须显式 turbofish：`id::<i64>(40i64)`；泛型函数内 `id::<T>(x)`；去重（同 `(泛型,实参)` 一份实例）；MIR 名 `id$i64`、IR 符号 `@l.id$i64`。
> - **S2 泛型 struct**：`struct Pair<T, U> { a: T, b: U }`、`struct Wrap<T>(T)`；`Pair::<i64, u8>(40i64, 2u8)`；字段/嵌套/`size_of::<Pair<i64,u8>>()`。
> - **S3 泛型 impl/方法**：`impl<T> Pair<T, T> { fn first(&self) T; fn new(a: T, b: T) Pair<T, T> }`；模式 `impl<T> Pair<T, i64> { fn bval(&self) i64 }`；`impl<T> Bump for Wrap<T>`（trait 静态分派）；方法级泛型 `fn id<U>` 仍 `E-UNSUPPORTED`。
> - **S4 泛型 enum**：`enum Maybe<T> { Some(T), None }`、`Either<A,B>`；`Maybe::<i64>::Some(38i64)`；`match` 模式须写显式实参；泛型 enum impl（`impl<T> Maybe<T> { fn tag(&self) i64 }`）。
> - **S5 约束**：`T: Copy`/`Send`/`Sync`（可组合）；满足则可用、不满足 `E-TRAIT-BOUND`、未知约束 `E-UNSUPPORTED`；8MiB 体量预算启用；`E-MONO-BUDGET`。
> - **未落/后续（⬜）**：推演式调用（`id(x)` 不写 turbofish）、用户 trait bound（`T: Ord`）/coherence、泛型 trait 声明、方法级泛型、未实例化泛型体轻量检查、`Vec`/`Map` 级泛型容器 dogfood、LSP 泛型签名展示等；不要当可用。**OQ-U-06 const 泛型 v1 已落地（见 §9.5.1，不是 ⬜）**。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

struct Pair<T, U> {
    a: T,
    b: U,
}

struct Wrap<T>(T)

trait Bump {
    fn bump(&self, d: i64) i64
}

impl<T> Pair<T, T> {
    fn first(&self) T {
        return self.a
    }
    fn new(a: T, b: T) Pair<T, T> {
        return Pair::<T, T>(a, b)
    }
}

impl<T> Bump for Wrap<T> {
    fn bump(&self, d: i64) i64 {
        return d + 1i64
    }
}

enum Maybe<T> {
    Some(T),
    None,
}

fn dup<T: Copy>(x: T) T {
    return x
}

fn main() i64 {
    let p: Pair<i64, i64> = Pair::<i64, i64>::new(40i64, 2i64)
    let w: Wrap<i64> = Wrap::<i64>(0i64)
    let m: Maybe<i64> = Maybe::<i64>::Some(38i64)
    let v: i64 = match m {
        Maybe::<i64>::Some(x) => x,
        Maybe::<i64>::None => 0i64,
    }
    let a: i64 = dup::<i64>(p.first() + w.bump(1i64))
    let b: i64 = dup::<i64>(a + v)
    print("first=@{p.first()} a=@a b=@b maybe=@v\n")
    return 0
}
```

**预期输出**：`first=40 a=42 b=80 maybe=38`（S1–S5 综合；当前 `lanc` 实测）。`dup::<String>(...)` → `E-TRAIT-BOUND`（`String` 非 Copy）；缺/多类型实参 → `E-TYPE-MISMATCH`；缺 turbofish 调用泛型函数 → 报错（不静默）。

**类型参数默认值（2027-01-01）**：`struct W<T = i64> { v: T }`、`Pair<T, U = T>`、`Chain<T, U = T, V = U>`、`Boxed<T, C = Cell<T>>`、`ArrBuf<const N: usize = 2, T = [u8; N]>`、`Mixed<T = i64, const N: usize = 3>`；尾部连续带默认值的类型/const 参数可缺省，缺省实参按声明顺序补默认值（默认值只能引用前面已绑定的类型参数/const 参数）；裸类型 `W`、裸构造 `W(..)`、裸枚举变体/模式（`Opt::Some(..)`/`Opt::None`/`Arr::Data(..)`）与裸关联路径（`W::make(..)`）用默认值实例化，显式实参覆盖；裸路径含无默认值参数 → `E-TYPE-MISMATCH` 缺泛型实参；显式非默认实例需 turbofish（`Opt::<u8>::Some(..)`）；引用后面的类型参数 → `E-TYPE-MISMATCH`；impl 类型参数默认值不支持 → `E-UNSUPPORTED`；函数类型参数默认值 2027-01-01 已支持（`fn f<T = i64>` 裸调用 `f(...)` 按默认值实例化、`f::<u8>` 覆盖；缺默认实参 → `E-TYPE-MISMATCH`「泛型函数 `f` 的裸调用缺少泛型实参」）；未知默认类型 → `E-TYPE-UNKNOWN`；`tests/generics.rs` 10→13 tests（函数默认值/裸调用 2027-01-01 加 1 测试）。

### 9.5.1 const 泛型 v1（OQ-U-06，2027-01-01 已落地）

> 来源：`docs/l9.5/gl-04b-user-generics-plan-2027-01-01.md` §8、06 §3.4.5、`crates/lanc/tests/const_generics.rs`（20 tests）；本节例子经当前 `lanc --run` 实测（`len=4 sz=4 z0=0`）。**OQ-U-06 是 GL-04b 后立即做的 GL-11a 后继项；不表示 GL-04b/GAP-05 已关闭。**

- **范围**：`const N: usize`（整数）、`const B: bool`（布尔）与 `const C: char`（字符；2027-01-01 扩，**仅 `usize`/`bool`/`char`**）；`struct Buffer<const N: usize> { data: [u8; N] }`、`enum Arr<const N: usize> { Data([u8; N]), Empty }`、`fn zeros<const N: usize>() [u8; N]`、`impl<const N: usize> Buffer<N>`；`N` 参与类型身份（`Buffer<4>` ≠ `Buffer<8>`；**`N=0` 合法**，`size_of::<Buffer<0>>() == 0`）；`Buffer<4>` 等走已有 layout 唯一来源。
- **实参**：整数 / 顶层 `const` 名 / 当前 `N` / 顶层 `const` 元组/结构体的聚合字段（`T.1`/`S.x`/嵌套 `T.0.1`/别名链；2027-01-01）、顶层 `const` 数组下标（`A[1]`/`A[I]`/嵌套 `NEST[1][0]`/字段后标 `H.arr[1]`/`PS[1].x[0]`/别名/表达式；2027-01-01）、字符常量/比较（`'A' as usize`/`const C: char`；2027-01-01）、浮点常量/转换（`F as usize`/`(3.7 as usize)`/浮点算术·比较/f32 舍入；2027-01-01）/ `+ - * / %`（含括号）表达式；const 参数可带默认值 `const N: usize = 4`（尾部连续可缺省；默认值可引用前面 const 参数/顶层 `const`；裸类型 `Buf`/裸构造 `Buf(...)` 自动用默认值；显式实参覆盖；类型参数默认值见上（`T = i64`/`U = T`））；其余**必须显式**（`Buffer::<4>(...)`、`Buffer<2 + 2>`、`zeros::<3>()`、`zeros::<LEN>()`、`sum_buf::<4>(&b)`、`Arr::<2>::Data(...)`、`size_of::<Buffer<4>>()`）；去重/预算沿用 GL-04b（4096/256/8MiB；`E-MONO-BUDGET`）；mangling `Buffer$k4`、`zeros$k3`、`inherent_Buffer$k4_len`。
- **失败语义**：非 const 实参（`Buffer<i64>`、运行时值 `Buffer<n>`、`4 / 0`）、类型位置写 const（`id::<4>`）、arity 错、`Buffer<4>` vs `Buffer<8>` 类型身份不匹配 → `E-TYPE-MISMATCH`（带具体消息）；其它 const 参数类型（`<const N: i64>`/`<const U: u8>` 等，非 `usize`/`bool`/`char`）→ `E-UNSUPPORTED`（“只支持 `usize`/`bool`/`char`”）；`bool` 参数收整数/字符/浮点、`char` 参数收整数/布尔/浮点 → `E-TYPE-MISMATCH`「需要 bool/char 常量，却得到…」，`usize` 参数收 bool/char 仍报旧文案；不静默接受。
- **未做/限制（⬜）**：const 参数仅 `usize`/`bool`/`char`（其他类型未做）；`bool` const 参数已支持（`const B: bool`、`Flag<true>`/`Flag<false>`、`if B`/`return B`、`Has<const B: bool>` 的 `[u8; B as usize]`、默认值 `= true`/`= (N > 0)`、泛型 enum `Mode::<true>::On`；2027-01-01）；`char` const 参数已支持（`const C: char`、`Tag<'A'>`/`Tag<'B'>`、`C as i64`/`C == 'A'`、`[u8; C as usize]` 长度、默认值 `= 'Z'`/`= C`、bool 默认值 `= (C == 'A')`、泛型 enum `Sym::<'A'>::Lit`；2027-01-01）；const 表达式支持 `+ - * / % & | ^ <<`、括号内 `>>`/比较/逻辑 `&&`/`||`（短路）与 `!`、`as u8/u16/u32/u64/usize`（截断）与括号（不支持函数调用；顶层无括号比较/逻辑/`>>` 不支持）；const 默认值已支持；类型参数默认值已支持（`T = i64`/`U = T`；函数类型参数默认值 2027-01-01 已支持：`fn f<T = i64>` 裸调用 `f(...)` 按默认值实例化、显式 turbofish 覆盖；impl 类型参数默认值不支持 → `E-UNSUPPORTED`）；const 数组下标实参已支持（直接数组初值 `[a, b]`/`[v; N]`/别名/字段；越界/负下标/非数组/循环 → `E-TYPE-MISMATCH`）；字符常量实参已支持（`'A' as usize`/`const C: char` 转换/字符比较 `<`·`<=`·`>`·`>=`·`==`·`!=`；裸字符需 `as usize`；2027-01-01）；浮点常量实参已支持（`F as usize`/`(3.7 as usize)`/算术·比较/f32 声明宽度提示；裸浮点须 `as usize`；NaN·inf/混用/宽度不一致明确诊断；2027-01-01）；无隐式 const 推断（必须显式实参）；const 泛型与用户 trait bound/coherence 交互未做；const 泛型上的方法级泛型/泛型 trait 声明仍未落。

```man
#[panic_handler]
fn on_panic() ! { loop { } }

struct Buffer<const N: usize> {
    data: [u8; N],
}

enum Arr<const N: usize> {
    Data([u8; N]),
    Empty,
}

fn zeros<const N: usize>() [u8; N] {
    return [0u8; N]
}

impl<const N: usize> Buffer<N> {
    fn len(&self) i64 {
        return N as i64
    }
}

fn main() i64 {
    let b: Buffer<4> = Buffer::<4>([1u8, 2u8, 3u8, 4u8])
    let z: [u8; 3] = zeros::<3>()
    let z0: u8 = z[0]
    let _a: Arr<2> = Arr::<2>::Data([5u8, 6u8])
    let n = b.len()
    let sz = size_of::<Buffer<4>>() as i64
    print("len=@n sz=@sz z0=@z0\n")
    return 0
}
```

**预期输出**：`len=4 sz=4 z0=0`。`size_of::<Buffer<0>>() == 0` 合法；`Buffer<4>` 与 `Buffer<8>` 是不同类型；实参不能是运行时变量。

## 9.6 边界速查（必须读 12A/14/15）

- 拒绝（示例）：`&mut` 嵌套聚合按值复制出；裸局部聚合移出后源再用；字段/元组部分移动后源再用；`vec_get` 值聚合整值复制出；`vec_extend` 聚合切片；`vec_extend(v1, v2)` 值传递保守拒；FnOnce 重复调用/复制；嵌套/别名链消费；闭包体元素来源/按值移出字段等（B9 R21–R40；`14` §14.9、`15` §15.6）。
- 允许（示例）：裸局部移出后源不用；`sa.w = t.0`；字段/元组/数组元素部分移动（仅用移出值，源不再用被移部分）；`vec_get(...).inner.r.a` 只读共享标量链；闭包按字段路径捕获/不相交捕获；FnOnce 每路径至多一次（R37；B10-R1 收窄 A40 族）；嵌套可消费闭包（R38/R39）。
- 不是 bug/不是保证：保守 FP（A47 等；B10-R1/R2 修，非 B9）；Rust 保守差异（C23/C23b/A32、H7/H8，非 Man FN）；GAP（返回引用、`vec_get` 可变/写、HashMap 字段来源未独立验证等）；IR-83 OPEN（不新开/不自行关/不 waiver）。
- B10–B13（非 B9）逐轮语义/边界（Never 强制转换、`&&`/`||` Never、drop 收窄、A40/A47/A55/A57、运行值探针等）见教程 §12B 与 `15` §15.8；本批未重跑，不称 clean；B10 28/40 停、B11 6/40 停、B12 1/40 停、B13 40/40 收口 clean 0/40。
- 失败语义：以上大多为**编译错误**（`E-BORROW-CONFLICT`/`E-USE-AFTER-MOVE`/`E-MOVE-OUT-OF-REF`/`E-UNSUPPORTED` 等）；复杂/未覆盖形态按保守拒绝或未验证处理；不要据此外推“任何 Rust 代码都能过”。

## 9.7 常见坑

| 现象 | 原因 | 改法 |
|---|---|---|
| `@` 打印 `&String` 报 `E-FORMAT-TYPE` | 仅 `String`/`char` 值可直接插值；`&String` 不支持 | `String` 直接 `@s`、`char` 直接 `@c`；`&String` 先转 `&str` |
| `print` 报 `E-FORMAT-MISUSE` | 格式串无 `@` | 加 `@`（如 `print("x=@x\n")`） |
| `"a" + "b"` 报错 | 字符串不能用 `+` | `format`/`string_push_str`/`format_into` |
| `vec_get`/`v[i]` 对 `Vec<String>` 报错 | 只支持 Copy/纯数据子集 | `vec_pop`/`vec_set` 搬移；或 `Vec<&T>` 只读 |
| `HashMap` 非 i64 键/值报 `E-UNSUPPORTED` | 第一刀子集 | 用 `HashMap<i64,i64>`；其他规划中 |
| `match` 漏分支/模式不支持 | 穷尽/模式子集 | 补 `_`；不用区间/守卫/嵌套/择一；拆 helper |
| 闭包不能用/字段调用 `h.cb(2)` 报错 | 当前调用语法/边界 | 先 `let cb = h.cb; cb(2)`；或静态分派 |
| 泛型调用缺 turbofish / 约束报错 | S1–S5 要求显式实参；约束不满足 | 写 `id::<i64>(x)`；`T: Copy` 换满足类型；未落形态别用 |
| const 泛型实参/身份报 `E-TYPE-MISMATCH`；其它 const 参数类型（非 `usize`/`bool`/`char`）报 `E-UNSUPPORTED` | 实参不是常量（运行时值/`Buffer<i64>`）、类型位置写常量、arity 错、`Buffer<4>`≠`Buffer<8>`、`<const N: i64>`、`Flag<1>`（bool 参数收整数）、`Tag<1>`（char 参数收整数）、`Buf<true>`（usize 参数收 bool） | 用整数/布尔（`true`/`false`、`B`、`N > 2`、`(N > 0)` 默认值）/顶层 const/当前 `N`/聚合字段（`T.1`/`S.x`/嵌套/别名）/数组下标（`A[1]`/`A[I]`/嵌套/别名）/字符（`'A' as usize`、字符比较）/浮点（`(3.7 as usize)`、`F as usize`）/`+ - * / %` 显式实参或 const 参数默认值；bool 参数（`true`/`false`、`B`、`N > 2`、`(N > 0)` 默认值）/char 参数（`'A'`、`C`、`C as i64`、`= 'Z'` 默认值）；仅 `usize`/`bool`/`char`；见 §9.5.1 |
| 想用 `Rc`/`Arc`/`Cell`/`RefCell`/`CStr`/`log`/`fmt::write` | 规划中（BI source-missing 9 名） | 用已实现子集/借用/原子；见 `19` §3、`12` 章 |

## 9.8 延伸

- 教程 §2.3、§3.2–§3.3、§6.3–§6.6、§8；示例 `07-option-result`、`08-array-slice-vec`、`09-string-format`、`11-trait-dyn-closure`、`12-hashmap`、`13-box`、`14-tuples`、`18-vec-sort-search`、`19-gap03-move-rehome`。
- 规范/边界：`12A`、`14` §14.9、`15` §15.6、03 §5（BI）、`19` §3；GL-04b 计划 `docs/l9.5/gl-04b-user-generics-plan-2027-01-01.md`；IR-83 OPEN。
