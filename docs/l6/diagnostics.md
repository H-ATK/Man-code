# L7p 诊断码（发布线 / 自检）

> **单一源**：与 `crates/l-frontend/src/diag.rs` 的 `codes` 双向一致，
> 由 `crates/l-frontend/tests/contract.rs` 强制。
>
> 这些码**只由 `lanc doctor` 产生**（14 章 §3.9.9），不走源码编译路径——
> 所以它们没有 span/行列，只有 `id`（D1…D15）、`code`、`message`、`advice`。

| 码 | 级别 | 含义 | 怎么办 |
|---|---|---|---|
| E-DOCTOR-SELF | error | 拿不到 lanc 自身路径或版本串 | 重装；确认 PATH 里没有同名程序 |
| E-DOCTOR-HOME | error | `MAN_HOME` 不存在或不可写 | 设 `MAN_HOME` 到可写目录，或修权限 |
| E-DOCTOR-LLVM | error | `llvm-as` 找不到或版本不匹配（期望 23.x） | 装 LLVM 23.x 并把它的 `bin` 加进 PATH |
| E-DOCTOR-LLD | error | `ld.lld` 找不到（链接裸机产物要用） | LLVM 自带 lld；确认 PATH |
| E-DOCTOR-CLANG | error | `clang` 找不到（IR → 目标文件） | 装 clang / 加 PATH |
| E-DOCTOR-TARGET | error/warn | `--target` 的 triple 不是 host（能编、不能在本机跑） | 要跑用 host triple |
| E-DOCTOR-CACHE | warning | 包缓存目录不可写 | 设 `MAN_HOME` 到可写目录 |
| E-DOCTOR-LSP | error | `lanc lsp` 5 秒内没回 `initialize` | 单独跑 `lanc lsp` 看 stderr |
| E-DOCTOR-SMOKE | error | 内置冒烟源码过不了 `--check` | 把 stderr 贴出来（前端/语义层有问题） |
| E-DOCTOR-PKG | error | 当前目录的 `mans.toml` / `mans.lock` 不一致 | 跑 `lanc pkg lock` 重新生成并提交 |
| E-DOCTOR-MANIFEST | error | 便携包的 `manifest.json` 与内容不一致（sha256 不符/文件缺失） | 重装便携包，或重跑 `dist/package.ps1` |

**输出契约**（14 章 §3.9.9）：

- 每项一行 `[ok]` / `[warn]` / `[FAIL]` / `[skip]` + 可行动建议；
- 末尾 `N errors, M warnings`；**只有 `[FAIL]` 影响退出码**（1）；
- `--json`：`{"schema":1,"checks":[{"id","status","code","message","advice"}]}`
  （`status` 取 `ok`/`warning`/`error`/`skip`；`code`/`advice` 可为 `null`）。
