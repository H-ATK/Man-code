# Open Issues 队列（D514；2027-01-01 清单优先模式）

> 用途：实现阶段中，b29 自查发现**既有代码问题/超范围 bug/需要独立修复的问题**时写入本队列，由 Lead 派另一个 AI（fixer）修复；b29 继续写下一项。
> 规则：① 当前项新写代码自查没过，由 b29 当场改到能编译/通过，不进本队列；② 本队列的问题不删失败测试、不掩盖、不 waiver P0；③ fixer 修复前确认写作用域，避免与 b29 当前切片冲突；修完回填 commit/验证，未验证不得标 FIXED；④ Lead 只登记/分派/验收，不写 Man 代码。

## 队列

- **ISS-20270101-01**｜2027-01-01 / 来源：b29 GL-04b S1 相关回归（`cargo test -p l-frontend`）｜严重度 P1（既有契约测试与 D508 瘦身后文档漂移）｜状态 OPEN（交 fixer）
  - 现象：`cargo test -p l-frontend --test grammar_contract` 的 `grammar_doc_copy_is_in_sync_with_machine_readable_copy` 失败：`05 文档缺少 BEGIN 标记：(* === BEGIN man-grammar.ebnf === *)`（其余 4 项通过）。
  - 复现：`cargo test -p l-frontend --test grammar_contract grammar_doc_copy_is_in_sync_with_machine_readable_copy`。
  - 期望：05 正文仍含 BEGIN/END 机器可读 EBNF 块且与 `docs/spec/man-grammar.ebnf` 逐字一致；或契约测试改为读取 D508 归档副本/新位置（契约与瘦身口径二选一并同步）。
  - 实际：D508 瘦身（`5aaf57830`，12:26）把 05 §4.1.1 移入 `docs/l9.5/archive/token-slim-2027-01-01/`（`设计文档/05-语法完整文法.md:870` 注明“权威 EBNF 见 §4.1 与 docs/spec/man-grammar.ebnf”），契约测试仍强制 05 正文含 BEGIN/END 标记。
  - 疑似文件/行：`crates/l-frontend/tests/grammar_contract.rs:386-414`；`设计文档/05-语法完整文法.md:870`；`docs/spec/man-grammar.ebnf`。
  - 是否阻塞当前切片：**否**（与 GL-04b 泛型实现无关；S1 定向 `generics` 3/3 通过）。
  - fixer 修复 commit/验证：待定。

- **ISS-20270101-02**｜2027-01-01 / 来源：std-host GL-08 新文件基础（G8-0 分片 1，非 bug）｜严重度 P2（非阻塞；需 compiler core / 根 Cargo 接入协调）｜状态 OPEN（待 Lead 排期/交 core writer）
  - 现象：独立运行时基础 `std/`（`man-core`/`man-alloc`/`man-std`，26 tests）可独立构建测试，但尚未被 `lanc` 与根工作区消费：无 Man 可见 `std` 模块（`use std`、`::` 限定路径、`std` 包声明/解析未实现）；`PlatformSpec`/`E-PLATFORM-*` 未进 compiler `codes::ALL`；`String`/`Vec`/`alloc` 内建仍直连 `malloc`+`l.panic`，未接 `try_*`/`AllocError`/分配器抽象；`#[global_allocator]` 与 freestanding 分配器注入未实现；根 `Cargo.toml`/`Cargo.lock` 未包含 `std/`（本线未改，避免与 b29 WIP 抢写）。
  - 复现：`cargo test --manifest-path std/Cargo.toml`（独立 26/26 pass）；`lanc` 侧仍无 `std` 可用路径（24 章 §5.1 全 ⬜）。
  - 期望：① Lead 决定何时把 `std/` 接入根工作区/CI（或保持独立 job）；② core writer 后续在 `lanc` 暴露 Man 层 `std`、`PlatformSpec`/`E-PLATFORM-*`、内建 helper 的 `try_*`/OOM 注入接线；③ 当前独立切片不阻塞 GL-04b/GL-08 后续规划。
  - 实际：运行时不变量（Layout/Allocator/Region/AllocError/try_*/OOM 策略/失败注入/core 文本边界）已独立落地并自测；Man 端到端未做。证据：`std/README.md`、`docs/l9.5/gl-08-host-std-slice1-2027-01-01.md`、`std/crates/*/tests/*.rs`。
  - 疑似文件/行：`crates/l-codegen-llvm/src/emit.rs`（malloc/l.panic helper；未改）；compiler 诊断码表（未改）；根 `Cargo.toml`（未改）。
  - 是否阻塞当前切片：**否**（独立切片已完成并自测通过；GL-08 仍未关闭）。
  - fixer 修复 commit/验证：不适用（非 bug；待 Lead/core writer 接入；本线可继续独立 G8-1 切片）。


> 新条目格式：
> - **ISS-YYYYMMDD-NN**｜发现时间 / 来源（b29 切片）｜严重度（P0/P1/P2/阻塞/非阻塞）｜状态（OPEN / FIXING / FIXED-待复核 / WONTFIX-用户决定）
>   - 现象：
>   - 复现：
>   - 期望：
>   - 实际：
>   - 疑似文件/行：
>   - 是否阻塞当前切片：
>   - fixer 修复 commit/验证：
