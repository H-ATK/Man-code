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


> 新条目格式：
> - **ISS-YYYYMMDD-NN**｜发现时间 / 来源（b29 切片）｜严重度（P0/P1/P2/阻塞/非阻塞）｜状态（OPEN / FIXING / FIXED-待复核 / WONTFIX-用户决定）
>   - 现象：
>   - 复现：
>   - 期望：
>   - 实际：
>   - 疑似文件/行：
>   - 是否阻塞当前切片：
>   - fixer 修复 commit/验证：
