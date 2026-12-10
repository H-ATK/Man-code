# L5b-2 `static mut` 全局：交接

> 2026-12-10 状态：**未开始实现，已试过一次并回退。** 下次从这里接。

## 为什么需要

规划 §0.5 L5b-2 要求：

```man
static mut IDT: [u8; 4096] = [0u8; 4096]
```

> x86_64 的 IDT 门是 **16 字节**，256 项 = 4096 字节；IDTR 是 10 字节。
> 旧文档写成 2048/8 字节是 32 位布局，必须按 4096 做。IDT 还要 16 字节对齐。

IDT 必须活在整个系统生命周期；栈驻留只是权宜（见 `interrupts-design.md` §2），
**规划明确要求全局**，以规划为准。

## 前置已就绪

- ✅ `[0u8; 4096]` 重复语法（`f840228`）：MIR `Rvalue::Repeat`，零值 → `zeroinitializer`
- ✅ 指针 ↔ 整数转型（`576443f`）
- ✅ `unsafe` 块（只放开域检查）
- ✅ `str`/`Format` 引入后，`TyData` 的 match 点都已补全

## 必须动到的五层（这是它「大」的原因）

| 层 | 要加什么 | 注意 |
|---|---|---|
| AST | `Item::Static { name, ty, init, mutable, span }` | `static` 已是关键字 |
| parser | `static mut NAME: T = init` | 顶层 item |
| HIR | `HirStatic { name, ty, init }` + `hir.statics` | **`Hir` 的手写 `Default`**（TyId/HirExpr 没有 Default） |
| resolve | 登记 static；`Path(name)` 命中 global → `GlobalAddr` | **resolve 有两个 `match item` 站点**，都要加（试的时候只加了一个，编译器报错） |
| check | `GlobalAddr` 的类型 = `*mut T` | **Checker 需要拿到 `hir.statics` 的类型表**；试的时候缺 `hir_static_ty` 方法 |
| MIR | `Rvalue::GlobalAddr { name, ty }` | print/verify（两处）/borrow/codegen 都要加分支 |
| codegen | 模块级 `@name = global [N x i8] zeroinitializer`；`GlobalAddr` → `ptr @name` | 名字不要 mangle（IDT 要能查符号） |

## 上次试到哪、为什么回退

- 已完成：AST 变体、dump、parser、`HirStatic`、`Hir::default` 手写
- 卡在：resolve 第二个 match 站点、Checker 拿不到 statics
- **回退原因**：上下文不足以安全做完，留着是红树

回退是干净的（`git checkout -- crates/`），`f840228` 全绿 727 条测试。

## 建议的实现顺序（每步都要能编译）

1. **只加 MIR + codegen 的 global 输出**：先让 `static mut X: u8 = 0` 生成
   `@X = global i8 0`，但**还不能被访问**——测试只查 IR 里有这个 global。
2. 加 `HirExprKind::GlobalAddr` + resolve 名字查找（注意两个 match 站点）。
3. Checker：把 `&hir.statics` 传进去（或在 `Checker` 里存 `Vec<TyId>`）。
4. codegen `GlobalAddr` → `ptr @name`。
5. 端到端：`static mut IDT: [u8; 4096] = [0u8; 4096]` + 取地址 + 检查非零。
6. 对齐：用 `repr(align(16))` 包装或链接脚本 `ALIGN(16)`；验收 `addr % 16 == 0`。
7. `#[link_section]` / `#[no_mangle]`：**先不做**，等确有必要；默认 `.bss` 即可。

## 验收（规划 §0.5）

- IDT 地址稳定、16 字节对齐
- 读写走 `unsafe`
- 初始化正确
- 链接段可查（`readelf -S` 能看到 `.bss`；`nm` 能看到符号）

## 别做

- 不要把 `static` 访问做成「静默返回 0」——必须有真实符号。
- 不要为 `static` 引入借用检查；全局是无处不在的别名，
  **访问必须在 `unsafe` 里**，这是唯一的纪律。
- 不要顺手做 `static`（非 mut）——先把 `static mut` 跑通。
