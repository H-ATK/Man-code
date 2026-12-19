# G8-0：分配失败（OOM）的有定义语义

> 归属：GL-08 / G8-0；规范正文 `Man语言开发\设计文档/24-平台契约与host std.md` §4.2/§5.3；GAP-17。
> 状态：🟡 **第一刀已落地（2026-12-14 第 130 轮）**：`String`/`Vec`/`alloc` 的不可恢复分配失败一律 **panic（有定义失败）**，不再静默返回空串/空指针/丢 `push`。
> 纪律：默认 API 失败 = abort/panic；可恢复 API（`try_*`）与 allocator 注入是后续 G8-0 项，**尚不存在**，不得对外说有。

## 1. 策略（写死一种，不允许两套并存）

24 章 §5.3 的默认列：

| 构造 | 默认（不可恢复） | 当前实现（第 130 轮） |
|---|---|---|
| `String::from(&str)` | abort/panic | ✅ malloc null → `call void @l.panic() noreturn`（不再返回零初始化空串） |
| `String::push_str` 增长 | abort/panic | ✅ 增长前检查 null → panic（不再 memcpy 到 null） |
| `Vec::push` 增长 | abort/panic | ✅ malloc null → panic（不再静默丢 push/保持旧值） |
| `alloc(size, align)` | abort/panic | ✅ 经 `@__man_alloc_checked`：null → panic（不再把 null 交给安全代码） |
| `try_*`（`try_reserve`/`try_format`/`Box::try_new`） | — | ⬜ 1.x/后续 G8-0；当前不存在 |
| `Region::try_alloc`/`Pool::alloc` | — | ⬜ 无 `Region`/`Pool` |

理由（D73 要求 2）：越界/溢出/OOM 必须是**编译报错或有定义失败**，禁止"静默错值"。
之前的行为是典型的静默错值：`String::from` 返回空串、`Vec::push` 静默不增长、`push_str` 直接写 null。全部改成 panic 后，失败至少是可观察、可诊断的。

## 2. 实现落点（`crates/l-codegen-llvm/src/emit.rs`）

- `@__man_string_from`：`fail:` 块由 `ret zeroinitializer` 改为 `call void @l.panic() noreturn; unreachable`。
- `@__man_string_push_str`：`grow` 块 malloc 后新增 `icmp eq ptr %buf, null` + `oom:` 块（panic），成功走 `grow_ok:` 再 memcpy/free。
- `@__man_vec_push_<elem>`：`bail:` 块由 `ret void` 改为 panic（原行为是静默丢这次 push）。
- `alloc` 内建（`Rvalue::Alloc`）：改为 `@__man_alloc_checked(i64)`；helper 内 malloc null → panic。32 位目标先把 `usize` 零扩展成 i64。
- 所有 helper 仍只在**实际用到**时生成（`uses_str_to_owned` / `uses_alloc_builtin`），freestanding 不白带 `malloc` 依赖。

## 3. 证据（IR 形状，24 章 §8.3 第 ① 层）

`crates/l-codegen-llvm/tests/oom.rs`（4 条，全部过 `llvm-as`）：

- `string_from_oom_panics_instead_of_silent_empty`
- `string_push_oom_panics_before_memcpy`
- `vec_push_oom_panics_instead_of_silent_drop`
- `alloc_builtin_uses_checked_helper`

运行级 OOM 注入（T-24-HS-03）需要 allocator 抽象/失败注入器，**尚未做**；在此之前不得声称"OOM 端到端已验证"。

## 4. 仍未关闭的 GAP-17 项

- `try_*` 可恢复 API（`try_reserve`/`try_format`/`Box::try_new`）——1.x；
- allocator 抽象 / `Region`/`Pool` / freestanding 分配器注入（未注入 + 有分配点 → 编译错误目标）；
- freestanding 下 `String`/`Vec` 的可用性口径（需要注入分配器 + 链接 `core`/`alloc`）；
- OOM 注入测试（T-24-HS-03）与 `llvm-nm -u` 空/符号审计（GAP-18，G8-3）。

## 5. 与其他计划的关系

- 执行版总计划：`docs/l9.5/gl-08-platform-contract-plan.md` §G8-0（本文件是其第一刀的设计记录）。
- 失败语义总纲：11 章（panic=abort、`#[panic_handler]` 必须发散）；24 章 §5.3。
- 不得把"OOM 改成 panic"说成"安全性已闭合"：GAP-17 仍开，`try_*`/allocator 注入未做。
