# bytescan 向量化笔记（2026-12-12）

## 现状

- `scripts\bench.ps1 -Only bytescan`：Man 49.4ms，C 27.9ms，speed **0.567**。
- `bench/bytescan.man` 已用 `unchecked { }` 包住循环（与 C 的 `-O2` 有符号溢出=UB 对齐）。
- Man 的 IR 里确实有 `add nsw i64`，但 LLVM **不向量化**这个归约。

## C 为什么能向量化

`clang -O2 -emit-llvm` 对同一个循环给出：

```llvm
%25 = load <4 x i8>, ptr %23, align 16
%27 = zext <4 x i8> %25 to <4 x i32>
%29 = add <4 x i32> %21, %27
...
%45 = add <4 x i32> %39, %38
%46 = tail call i32 @llvm.vector.reduce.add.v4i32(<4 x i32> %45)
```

C 把 i8 归约**窄化**成 `<4 x i32>` 累加器，再用 `llvm.vector.reduce.add`。
注意：`total` 是 i64，但 C 的有符号溢出是 UB，编译器可以按 i32 累加；
输出只取 `& 255`，低 8 位一致。

## Man 的差距

Man 的 IR 保持 `i64` 累加器：

```llvm
%t47 = zext i8 %t37 to i64
%t50 = add nsw i64 %a9.113, %t47
```

`unchecked` 给了 `nsw`，但没有给 LLVM"可以窄化"的理由；代价模型仍拒绝
i8→i64 的归约。`-force-vector-width=8` 能强制，但不是可移植的默认。

## 实验（未采纳）

在含 `BinaryUnchecked` 的函数里，给回边循环挂
`llvm.loop.vectorize.width=8`（带分支也挂）：

- bytescan：**0.567 → 0.616**（49.4ms → 48.2ms），仍远低于 0.95；
- 宽度 8 是主机相关提示，可能让其他 `unchecked` 循环变慢；
- 代码已还原，仓库无此改动。

## 实验二：把 `--loop-vec-width auto` 设成默认（未采纳）

把 `loop_vec_width_auto` 默认改为 `true`，跑完整 22 对 `-Release`：

| 指标 | 默认关 | 默认 auto |
|---|---:|---:|
| 中位 | 1.00 | 1.00 |
| ≥1.00 项 | 11（第一次） | 10 |
| <0.95 项 | 5（第一次） | **6** |

`auto` 对 `i64` 循环算出 VF=2（128/64），与 LLVM 自己选的一致，所以
`matvec`/`call_heavy` 没有变化；`call_heavy` 仍 0.59。**实验后已还原默认关**。
要拿到 2.13l 的 `width=4` 收益，得允许 256 位（或按 host 探测），那是另一个决策。

## 实验三：给 C 加 `-fwrapv` 对齐"有定义回绕"（无效果）

Man 的 `-O2` 是有定义回绕（F-4），C 的 `-O2` 是 UB；为了公平，试着给 C 加
`clang -O2 -fwrapv`：

- bytescan：C 29.8ms，Man 51.9ms，speed **0.574**，与不加 `-fwrapv` 基本一样。
- 说明这个基准的差距**不是**来自"C 利用了 UB 做窄化"这一条；
  `-fwrapv` 没有阻止 LLVM 的向量化/归约选择。
- 已还原，未改基准口径。

## 坑：编辑 `scripts/bench.ps1` 会丢 UTF-8 BOM

`edit` 工具保存后 BOM 会消失；PowerShell 5.1 把无 BOM 的 `.ps1` 当 ANSI 读，
中文注释会破坏解析（报 `Unexpected token` / 一堆行号）。改完必须用
`[IO.File]::WriteAllText(..., UTF8Encoding($true))` 补回 BOM，或改用 `write` + 手动补 BOM。
本轮已踩一次，脚本已恢复原样。

## 下一步（按顺序）

1. 让 LLVM 愿意**窄化**归约（if-conversion / 代价模型），而不是塞全局宽度；
2. 若必须用宽度，只对显式 `--loop-vec-width` 生效，不做默认；
3. 任何改动都要跑完整 22 对，不能只看 bytescan。
