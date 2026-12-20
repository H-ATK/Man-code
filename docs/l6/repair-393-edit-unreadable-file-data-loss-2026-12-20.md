# 待修专项第 393 轮：`lanc edit` 读不了/非 UTF-8 文件不再静默当空文件（数据丢失）（`cli` 46→47）（2026-12-20）

> 修复 AI 新窗口（383–422）第 11 轮；项目 **251/280**；goal 轮次头 10/40。
> 来源：新窗口自查（发现型真 bug，**数据丢失**类；旧清单无此项——按「修复即删」不进清单，仅证据+验收）。
> 范围：`crates/lanc/src/main.rs`（+12/−1）、`crates/lanc/tests/cli.rs`（+1 端到端，+80）；提交 `c1758f6`（基于 `4fa62ba`）。

## 1. 真 bug ⑮：`edit` 读错误静默当空文件 → 覆盖原文件（数据丢失）
旧实测：
- `bad.man` = 5 字节 `FF FE 61 62 0A`（非 UTF-8）；`k.txt` = End→`Z`→Ctrl-S；
- `lanc edit --keys k.txt bad.man` → **exit 0**，渲染屏 `Z`，**`bad.man` 被覆盖成 1 字节 `5A`（`Z`）**——原内容无提示丢失；
- 目录当 `<file>`：先被当空缓冲，保存时才报「写不了 `adir`」（而非「读不了」）。
根因：`run_edit` 里 `let text = std::fs::read_to_string(&file).unwrap_or_default();` 把**一切**读错误（非 UTF-8、权限、是目录）当空文件。

## 2. 修（`run_edit`）

```rust
let text = match std::fs::read_to_string(&file) {
    Ok(t) => t,
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(), // 新文件：保留既有「edit 可新建」行为
    Err(e) => { eprintln!("错误：读不了 `{file}`：{e}"); return ExitCode::from(2); } // 非 UTF-8/权限/目录：拒绝，不覆盖
};
```
拒绝发生在读/改文件之前；`--script`/`--keys`/交互三模式一致。

## 3. 新增端到端（`cli` 46→**47**）

`lanc_edit_rejects_unreadable_or_non_utf8_file_without_overwriting`：
1. `--keys` 非 UTF-8 → **exit 2** +「读不了 `bad.man`」+ 无 stdout + **原字节逐字节不变**（旧代码变 `Z`）；
2. `--script` 非 UTF-8 → 同拒且不变；
3. 目录当文件 → **exit 2**「读不了 `adir`」、目录仍在；
4. 不存在文件（NotFound）仍当新文件：`--keys` End→`Z`→保存 → 创建 `newfile.man` 内容 `Z`。

## 4. 验证（快照 `C:\tmp\man-origin-393` = `4fa62ba` 干净树 + 改动；`CARGO_TARGET_DIR=C:\tmp\target-283`）

- **旧代码实测 FAILED**：旧 `edit --keys` 非 UTF-8 文件 exit 0 并渲染 `Z`（1.74s；touch mtime 重编）→ 新代码 PASS。
- 全量 `cli` **46→47（5.94s）**；`checks edit` 3/3；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；清测试目录。
- 落盘 `c1758f6`（`main.rs` +12/−1、`tests/cli.rs` +80；仅 own 2 文件；base=`4fa62ba`）。

## 5. 主线 / 发布 / 计数（11:45）

- **主线**：R4/R5/R6/R7 已落/收口（R7 门 1572/最终 1577；诊断码 102）；**R8 WIP 收口准备/预检中**：`crates/l-mir/src/lower.rs`、新 `crates/lanc/tests/init_flow.rs`、新 `docs/l9.5/gap-03-init-flow-2026-12-20.md`、`KNOWN_PITFALLS.md`/`mainline-40-rounds`/三环/设计文档 10/17/21/22（未提交/无锁；**未触碰**）。
- **dev-latest 中间态**（`03:45:29Z`：linux 已更新；`SHA256SUMS`/win 仍 `03:39:40/36`）；`268f833` release **pending**、`3552f24` **queued**、`85bda92` cancelled、`c1758f6` 将触发 → 下轮核终态。
- **计数**：当前 **1577**（R7 最终）；387 `cli`+2、388 `cli`+1、389 `lsp`+1、390 `dap`+1、391 `cli`+1、392 `cli`+1、393 `cli`+1 → **下一门预期 1585**；`cli` **47**、`dap` 103、`lsp` 8、`fmt` 7、`checks` 372（373 含 1 ignored）、`test_cmd` 25、`replace_drop` 2、bin 63；**诊断码 102**；**Gate-L 未过、无发布**；D90 约 60–65%。
- 待修清单：原地更新状态块（393=251/280；计数 1585；本轮 393 说明）；保持 ~42 KB。
- 下一步（394）：核 dev-latest 终态与 **R8 收口/门**；继续发现型修复/待修（避开 R8 WIP）；修完即删。
