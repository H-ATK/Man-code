# `lanc test --shuffle[=<种子>]`（2026-12-17，第 218 轮）

> `lanc test` 自第 187/190/193/198/200/203/211 轮起支持 `#[test]`、`--list/--filter/--exact`、
> `assert`/`assert_eq`、`--jobs` 并行、`--timeout`、自动 panic handler；待修清单一直列着 **shuffle** 未做。
> 本轮新增确定性洗牌选项：同一 seed 可复现、不同 seed 顺序不同、`--list` 仍按发现顺序。

## 1. 语义 / 用法

- `lanc test --shuffle=<种子> <文件或目录>...`：过滤后按种子（`u64`，含 0）打乱测试执行顺序，并在测试输出前打印 `shuffle seed: <种子>`；同一 seed 重跑顺序完全相同；
- `lanc test --shuffle <文件或目录>...`：不指定种子时用当前时间（纳秒）作种子，仍打印 `shuffle seed: <N>`，可用该 N 复现；
- 与 `--jobs <N>` 兼容：并行执行，但结果仍按**洗牌后**的顺序输出（确定性）；`--filter/--exact` 先过滤再打乱；
- `--list` 不受 `--shuffle` 影响：仍按发现/声明顺序列出（方便机器解析）；`--shuffle=abc`/超 u64 → 用法错误 exit 2，不跑测试；
- 洗牌算法：SplitMix64 生成器 + Fisher–Yates（固定实现、跨平台一致；不用系统随机源）；种子确定 → 顺序确定。

## 2. 实现（`crates/lanc/src/test_runner.rs`）

- 新增 `shuffle_cases(&mut [TestCase], seed: u64)`：SplitMix64（`state += 0x9E3779B97F4A7C15`；`z=(z^(z>>30))*0xBF58476D1CE4E5B9`；`z=(z^(z>>27))*0x94D049BB133111EB`；`z^(z>>31)`）+ 逆序 Fisher–Yates；
- `run`：新增 `shuffle: Option<Option<u64>>`；解析 `--shuffle`（时间种子）与 `--shuffle=<u64>`（非法报错 exit 2）；用法行补 `[--shuffle[=<种子>]]`；
- 过滤/`--list`/空集合检查之后、编译运行之前：`shuffle_cases(&mut selected, seed)` 并 `println!("shuffle seed: {seed}")`；`--list` 已提前返回故不打乱；
- 文件头注释更新（支持与“仍不支持参数/方法 self/断言宏”）。

## 3. 回归（test_cmd 12→13；全仓 1282→1283）

- `crates/lanc/tests/test_cmd.rs::lanc_test_shuffle_is_reproducible_and_lists_in_order`（新）：
  - 源文件 5 个空测试 `t1..t5`；
  - `--shuffle=7 --jobs 1`：exit 0、打印 `shuffle seed: 7`、5 个全过、顺序 ≠ 声明顺序；
  - 再跑 `--shuffle=7`：顺序与第一次完全相同（可复现）；
  - `--shuffle=8`：顺序与 seed 7 不同；
  - `--shuffle`（不带种子）：打印 `shuffle seed: `、5 个全过；
  - `--list --shuffle=7`：仍按 `t1..t5` 发现顺序列出；
  - `--shuffle=abc`：exit 2、stderr 含“种子”。
- 既有 test_cmd 12 测试全过；test_cmd 12→**13**、全仓 1282→**1283**；诊断码 99 不变。

## 4. 文档

- 证据 `docs/l6/lanc-test-shuffle-2026-12-17.md`、21 §204；手册 `docs/manual/00-零基础教程.md` 的 `lanc test` 行补 `--shuffle`；待修/HANDOFF/manifest/滚动交接/AGENTS 更新（第 218 轮 = 76/80；目标 6/10）。

## 5. 仍没做（不假装）

- `lanc test` 剩余：参数化、断言失败消息（两侧值）、字符串/聚合/枚举比较、跨文件 fixture、`--fail-fast`（未列）；用户自写 `loop {}` 仍等 `--timeout`；
- DAP 剩余（`Vec<&String>`、聚合 pointee 真实 DIE/`*pp`、`*p` 复合表达式、`Vec` 各层前 8 项、>32 数组后段等）；
- 编译器：`Vec` 下标、`vec_get` 等；聚合 `==` 语义；`&mut str` 目标；
- P0 GAP-03/07/25；GAP-25 收尾；GL-11；Windows 资产/Linux 全量；Gate-L 未过、无发布。
