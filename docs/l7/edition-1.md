# Edition 1 与 1.0 迁移说明（L7e 前置）

> 状态：edition 1 已落库并被 `mans.toml` 校验；`lanc migrate` **尚未实现**（等真有 edition 2 再写）。

## 1. 1.0 = edition 1

`mans.toml` 的 `[package]` 现在接受：

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "1"
```

- `edition` **缺省视为 `"1"`**（老包不用改）；
- 只接受 `"1"`；`edition = "2"` 当场报 `E-PKG-TOML`，**不静默按 1 处理**；
- `lanc new` 生成的模板显式写 `edition = "1"`；
- 解析在 `crates/lanc/src/pkg.rs`，回归 `edition_defaults_to_one_and_rejects_unknown`。

## 2. 1.0 冻结范围（与 17 章 §3.6.1 一致）

冻结：27 关键字 / 65 token 词法、`let`/`fn`/`struct`/`enum`/`match`/`while`/`loop`/`if`
语法形状、标量集与 `layout_of`、既有诊断码含义、`--emit-*`/`--check`/JSON 诊断 CLI 契约、
`mans.toml`/`mans.lock` schema、`lanc lsp` JSON 字段。

不冻结（1.x 只增不改）：新诊断码、新 `#[attr]`、优化实现细节、标准库新增（L8+）。

## 3. edition 2 的候选（尚未发布）

只有**破坏性语义变化**才开 edition 2，例如 L9 的 `dyn`/闭包如果改变现有名字解析或
默认 `self` 规则。新增集合/字符串/UI 库**不需要**新 edition。

## 4. 迁移规则（写进 1.0 发布说明）

1. 1.0 代码默认 `edition = "1"`；不写 edition 的旧包按 1 处理。
2. edition 2 发布时，`lanc migrate` 负责机械改写；**没写之前不要手动改 edition**。
3. 新 edition 不改变 1.x 包的语义；跨 edition 依赖由包图各自解析（等包模型支持后再定）。
4. `X`/`Y` 版本号遵循 semver；edition 与版本号解耦。
