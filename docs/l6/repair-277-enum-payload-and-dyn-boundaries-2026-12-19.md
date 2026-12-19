# 待修专项第 277 轮：枚举 payload 类型边界收窄 + `&dyn` 核心缺口发现（2026-12-19）

> 修复 AI 续期窗口（用户 2026-12-19：“继续。每轮结束后自动下一轮。先修能修的”；项目额度 130→160）。
> 轮次：第 277 轮 = 项目 **135/160**（续期窗口 5/30）。
> 待修来源：§3.2 DAP 条“payload 不可表示；`*p.f()`/函数调用（观察用不执行）”；以及第 276 轮收口列出的“核实并收窄 payload 不可表示边界”。
> **范围**：无生产代码改动；补 2 个端到端回归、收窄待修边界、把 `*p.f()`/函数调用归为“明确不做（观察用求值不执行调用）”；并把探测中发现的 **3 个编译器核心缺口**写入待修“交主线”（`l-hir`/`l-mir`/`l-borrow` 属主线 R11 WIP，修复 AI 不碰）。未碰主线 WIP（`l-frontend`、`l-hir`、`l-mir` 等）。

## 1. 枚举 payload 类型：所有可命名类型都能显示（DAP 侧已验证）

程序（`enum W { S(&str), A([i64;3]), C(fn(i64)->i64), O(Option<i64>), V(Vec<i64>), F(&dyn Fn(i64)->i64), R(&[i64]), P(*const &[i64]), U }`）实测：

| 变体构造 | DAP 结果 | 路径/子项 |
|---|---|---|
| `W::S("hi")` | `W::S("hi")` | `ws.0`=`"hi"`（`&str`）；子 ref `0`→`&str` |
| `W::A([1,2,3])` | `W::A([i64; 3] { 0: 1, 1: 2, 2: 3 })` | `wa.0[1]`=2；子 ref `0`→数组 |
| `W::C(double)` | `W::C(0x00007ff6…)` | `wc.0`=地址（`fn(i64) -> i64`）；子 `0` 无子 ref |
| `W::O(Some(5))` | `W::O(Option<i64>::Some(5))` | `wo.0`=`Option<i64>::Some(5)`；子 ref `0`→Option |
| `W::V(vec![9])` | `W::V(Vec<i64> { ptr: 0x…, len: 1, cap: 4, elems: [9] })` | `wv.0[0]`=9；子 ref `0`→Vec→`[0]`=9 |
| `W::F(h)`（`&dyn Fn`） | `W::F(&dyn Fn(i64) -> i64 { data: 0x…, vtable: 0x… })` | `wf.0` 胖指针、`wf.0.data`；子 ref `0`→`&dyn Fn`（带子 ref）→data/vtable |
| `W::R(s)`（`&[i64]`） | `W::R(&[i64] { ptr: 0x…, len: 3, elems: [1, 2, 3] })` | `wr.0[1]`=2；子 ref `0`→`&[i64]`→`[1]`=2 |
| `W::P(p)`（`*const &[i64]`） | `W::P(0x0000009d…)` | `wp.0`=`&[i64] *` 地址、`wp.0[2]`=3（下标自动解一层）；子 `0` 无子 ref |

**结论**：**所有可在 Man 里声明的 payload 类型**（标量/指针/结构体/枚举/数组/切片/`Vec`/`String`/`Option`/`Result`/`fn` 指针/闭包以外的容器/`&[T]`/`&str`/`*const &[T]`/`&dyn Fn`）都已能显示、取路径、展开子 ref。
`payload 不可表示` 只剩：
- **闭包值**（`TyData::Closure`）：Man 无法声明“闭包类型”的枚举 payload（类型不可命名），非 DAP 限制；
- **`&dyn Trait` payload**：被编译器 trait 查找缺口挡住（见 §2.1），声明即报错——不是 DAP 不显示。

## 2. 修复 AI 277 发现（编译器核心；交主线；修复 AI 不碰 l-hir/l-mir/l-borrow）

### 2.1 `&dyn Trait` 出现在结构体字段 / 枚举 payload 时 trait 查找失败（E-TYPE-UNKNOWN）
实测矩阵（同文件已声明 `trait Op` + `impl Op for Add`）：

| 位置 | 结果 |
|---|---|
| `fn work(d: &dyn Op)` 形参 | ✅ 编译/运行正常，DAP `d`=`&dyn Trait { data, vtable }` |
| `let d: &dyn Op = &o as &dyn Op` 局部 | ✅ |
| `let x: Option<&dyn Op> = Option::Some(d)` 局部 | ✅（DAP `Option<&dyn Op>::Some(&dyn Trait { … })`、`o.0`） |
| `fn make(o: &Add) &dyn Op` 返回 | 按设计拒绝：`E-BORROW-ESCAPE`（v1 无生命周期） |
| `struct Holder { d: &dyn Op }` 字段 | ❌ `E-TYPE-UNKNOWN：找不到 trait Op（dyn Trait 要先声明该 trait）` |
| `enum W { D(&dyn Op) }` payload | ❌ 同上 |
| `enum W { O(Option<&dyn Op>) }` payload | ❌ 同上（嵌套泛型实参里也找不到 trait） |
| `struct H { cb: &dyn Fn(i64) -> i64 }` 字段 | ✅ 编译/运行正常（`&dyn Fn` 是内建签名，不查 trait 表） |
| `enum W { F(&dyn Fn(i64) -> i64) }` payload | ✅ 编译/运行正常，DAP 显示胖指针 |
| `struct H { d: &dyn Op }` 用在形参/局部以外的任何名义类型 | 同上 ❌ |

→ 判断：**结构体字段/枚举 payload（含泛型实参）的类型解析路径没有带 trait 表**；形参/局部/`Option<&dyn Trait>` 局部走另一条路径所以正常。影响：无法定义持有 trait object 的结构体/枚举（系统语言常见需求）。属 `l-hir` 名字解析/类型解析（主线 R11 WIP 文件 `l-hir/resolve.rs`，修复 AI 不碰）→ 待修“交主线”。

### 2.2 `Vec<&dyn Trait>`：`v[0].run(1)` 误报 `E-DOUBLE-DROP`
- `let mut v: Vec<&dyn Op> = vec_new(); vec_push(v, d); return v[0].run(1i64)` → ❌ `E-DOUBLE-DROP：v 被重复 drop/free`（假阳性）；
- 规避：`let r = v[0]; return r.run(1i64)` ✅、`return vec_len(v) as i64` ✅（数组/结构体方法调用无此问题；仅 `Vec<&dyn Trait>` 元素直接 `.方法()` 触发）；
- 判断：MIR/借用检查把 `v[0]` 接收者当成 move/drop 了 `v`（l-borrow/l-mir 一侧）；属主线 → 待修“交主线”。
- 附：`vh: Vec<&dyn Fn(i64)->i64>` 的 `vh[0](2i64)` → `E-RESOLVE-NOT-CALLABLE 只能调用函数名`（调用语法只支持函数名/闭包名/`&dyn` 变量；经索引/字段调用需先 `let cb = vh[0]` 或 `let cb = hh.cb` 再 `cb(2)`）；`&fn_ptr as &dyn Fn` → `E-UNSUPPORTED`（设计如此，用闭包）——这两条属语言调用语法边界，记待修提示，不改。

## 3. 回归（dap 47→**49**；bin 单测 61 不变；全仓 1399→**1401** 预期）

- 新端到端 `crates/lanc/tests/dap.rs::dap_enum_payload_types`：上述 8 类 payload（`S/A/C/O/V/F/R/P`）+ 20 组求值（含 `ws.0`/`wa.0[1]`/`wc.0`/`wo.0`/`wv.0[0]`/`wf.0`/`wf.0.data`/`wr.0`/`wr.0[1]`/`wp.0`/`wp.0[2]`）+ Locals 8 项 + 子 ref 展开（wf→0→data/vtable、wr→0→[1]=2、wp→0 地址、wv→0→[0]=9）+ 运行期 exit 38；
- 新端到端 `dap_dyn_trait_param_and_closure_field`：`&dyn Op` 形参 + `Option<&dyn Op>` 形参 + 结构体 `&dyn Fn` 字段（局部拷贝调用）；`d.data`/`d.vtable`/`o.0`/`o.0.data`/`hh.cb`/`hh.cb.data`/`hh.cb.vtable` 等 11 组求值 + Locals + 子 ref（o→0→data/vtable、hh→cb→data/vtable）+ 运行期 exit 19；
- `cargo test -p lanc --test dap` **49/49**；`--bin lanc` 61/61；fmt 0；
- clippy：`cargo clippy -p lanc --all-targets -- -D warnings` 当前被**主线 R11 WIP 的 `l-mir`** 3 个 `too_many_arguments` 挡住（非本轮/非我文件）；加 `-A clippy::too_many_arguments` 后 **0**（我的 `tests/dap.rs` 无警告）。主线收口前应会消掉。
- 未并发跑全量 `scripts\check.cmd`（协作规则；CI 全量覆盖）。

## 4. 待修表述更正
- “`*p.f()` 方法调用、函数调用（观察用求值；不执行任意调用）”：从“仍没做（接着修）”移到**明确不做（观察用求值边界）**——`evaluate` 不执行函数/方法调用（会执行副作用）；`&dyn Fn`/fn 指针/闭包调用只能走源码语句（`cb(2)` 可对局部/`&dyn` 变量名调用）。
- “payload 不可表示”：收窄为“不可命名的闭包值 + 目前被编译器 trait 查找挡住的 `&dyn Trait` payload”（后者见 §2.1，修好后 DAP 侧已就绪：`&dyn Trait` 合成结构体已存在，只待能声明）。

## 5. 验证 / 提交 / 协作纪律
- 改动文件：`crates/lanc/tests/dap.rs`、本证据、待修清单+镜像（无生产代码改动）；未碰主线 R11 WIP（`l-frontend`/`l-hir`/`l-mir`/docs 等）；
- 提交/CI：见收口报告（`44480ab` 之后新提交）。

## 6. 仍待修（下一轮起，待修清单 §3.2）
- 主线（修复 AI 发现，交主线）：§2.1 `&dyn Trait` 字段/payload 解析；§2.2 `Vec<&dyn Trait>` 元素方法调用误报 `E-DOUBLE-DROP`；
- DAP：CFI/多帧回溯、运行中 `pause`、跨平台/裸机、词法块结束隐藏；`&dyn Trait` 具体 trait 名（需 HIR 提供 trait 名）；payload 不可表示（仅不可命名闭包 + 上述编译器缺口）；已知调试信息限制（第 273 轮行表回跳，LLVM 常量物化）；`jmp` 链/优化尾调不识别；
- 明确不做（观察用求值边界）：`*p.f()`/函数调用求值；
- `lanc test`：`String`/聚合断言设计门（OQ-22）；断言宏/参数化/跨文件 fixture（非 v1/设计门）；
- rpm、CI arm64/Linux 全量、§18.8、UEFI、性能 GAP-13、签名（D48 1.0 不做）；Vec/String/str 小缺口；
- 主线 GL-11a §6.2/GL-11b、P0 GAP-03/07/25。
- **Gate-L 未过、无发布**。
