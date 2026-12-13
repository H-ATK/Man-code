# 契约表生成化计划（GL-07）

> 状态：🟡 **诊断码全量清单已生成（78 条）**；属性/关键字/CLI/CI 未做。
> 目标是把 18 章/属性/CLI 从“手写双源”变成“代码生成 + CI 校验”。
> Gate 清单：`C:\Users\20823\Desktop\Man三环Gate清单.md` GL-07。

## 1. 诊断码表

- 源：`crates/l-frontend/src/diag.rs` 的 `codes::ALL`（当前 **78** 条）。
- 生成：`scripts/gen-diag-list.ps1`（已落地；`-CheckOnly` 可做 CI 校验），输出 `18` 章 §3.0 的全量表。
- CI：生成后 `git diff --exit-code`；漂移即失败。
- 内容：代码、级别、消息模板、首次出现版本、稳定性（1.0/1.x/实验）。

## 2. 属性表

- 源：`KNOWN_ATTRS` / `UNSUPPORTED_ATTRS`。
- 生成：18 章属性索引；未实现属性必须标 `E-ATTR-UNSUPPORTED`。
- CI：同诊断码。

## 3. 关键字/内建表

- 源：lexer 关键字表 + 内建函数表。
- 生成：18 章关键字/内建索引；与 `docs/syntax-changes.md` 对照。
- 规则：`drop` 不是关键字（D68）；`unchecked` 是上下文关键字。

## 4. CLI 表

- 源：`lanc --help`/子命令定义。
- 生成：18 章 CLI 表 + 14 章命令索引。
- 测试：`--help` 的每一行都能在表中找到；反之亦然。

## 5. 顺序

```text
诊断码 → 属性 → 关键字/内建 → CLI
```

先做诊断码，因为 P-18/18 章漂移最严重；再做属性/关键字；CLI 最后。

## 6. 出口

- [ ] 生成脚本可重复运行；
- [ ] CI 有 `git diff --exit-code`；
- [ ] 18 章不再手写“当前 78 条”；
- [ ] 契约测试双向一致（代码 ↔ 文档）。
