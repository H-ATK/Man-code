# 待修专项证据索引（修复 AI · 新窗口 383–422，2026-12-20）

> 本文件是**新窗口 383–422** 的逐轮导航索引（修复 AI）；旧窗口 342–382 索引见 `docs/l6/repair-index-342-381.md`。
> 权威状态以 `规划清单/Man语言-待修清单.md`（精简版：「当前窗口与状态」块每轮原地更新）与 `docs/l7/acceptance-18.8.md` §0.4 为准。
> 用户 2026-12-20 新规则：**每修完一条并验证 → 立即从待修清单彻底删除**；本索引只记「本轮做了什么 + 证据」，不复制正文。

## 逐轮索引

| 轮 | 证据文件 | 内容 |
|---|---|---|
| 383 | [`repair-383-list-slimming-2026-12-20.md`](repair-383-list-slimming-2026-12-20.md) | 待修清单彻底瘦身（539,389 B/1,294 行 → 40,659 B/300 行；−92.5%）+ 建立「修复即删」规则 + 新窗口 383–422 状态块（`06d0536`） |
| 384 | [`repair-384-mode-conflicts-and-run-output-path-2026-12-20.md`](repair-384-mode-conflicts-and-run-output-path-2026-12-20.md) | **真 bug ×2**：单文件编译 7 模式互斥校验（旧静默忽略：`--check --run` 不跑、`--emit-ir --emit-mir` 只出 MIR、`--run --emit-ir` 不跑、`--hover --hints` 无输出、`--check -o` 不写…；现 exit 2）+ `--run -o <相对文件名>` 旧「program not found」→ 相对路径转绝对后运行；`cli` 36→38（`d9bcd27`） |
| 385 | [`repair-385-option-parsing-and-run-guards-2026-12-20.md`](repair-385-option-parsing-and-run-guards-2026-12-20.md) | **真 bug ×3 类**：未知选项当文件名（`--bogus r7.man` 旧报「多给输入文件」、`-O9`/`-O` 同）→「不认识的参数/非法优化级别」；`-o`/`--target` 缺值静默忽略 → exit 2、`--loop-vec-width` 错码 1→2；`--run` 交叉 target 旧冒充宿主跑出 7、`--run --freestanding` 静默不跑 → 明确拒绝（只跑宿主非裸机）；`cli` 38→40（`ecadc15`） |
| 386 | [`repair-386-dap-rejects-arguments-2026-12-20.md`](repair-386-dap-rejects-arguments-2026-12-20.md) | `lanc dap` 拒绝多余参数：旧 `dap --bogus`/`dap foo`/`dap --version`/`dap -x` 静默忽略并起服务 exit 0（同 353 `lsp` 类）→ exit 2 +「不接受参数」；`--help`/`-h` 保持只打印用法；`cli` 40→41（`97f0853`） |
| 387 | [`repair-387-edit-args-and-build-opt-exit-2026-12-20.md`](repair-387-edit-args-and-build-opt-exit-2026-12-20.md) | `edit --script`+`--keys` 旧两者都生效（用法二选一）→ exit 2；`edit f.man --script/--keys` 缺值旧落交互误导 → exit 2；`build/run -O9` 用法错误旧 exit 1 → exit 2；`cli` 41→43（`7eec093`，base=R7 收口 `0cbbe15`）；附 R7 收口事实（`f7d416c`+`0cbbe15`；门 1572/最终 1577；E-UNINIT-USE=102） |
| 388 | [`repair-388-audit-unsafe-unknown-options-2026-12-20.md`](repair-388-audit-unsafe-unknown-options-2026-12-20.md) | `audit unsafe` 未知选项旧被当文件名（`--bogus`→「读不到」；`--bogus d.man`/`d.man --bogus`→「多给输入」）→「`lanc audit unsafe` 不认识选项」exit 2；多输入保留 373 行为；`cli` 43→44（`96f4ae2`） |
| 389 | [`repair-389-lsp-state-machine-2026-12-20.md`](repair-389-lsp-state-machine-2026-12-20.md) | **LSP 状态机**：旧 initialize 前 hover/shutdown 回 result:null、didOpen 照常处理、重复 initialize 被接受、shutdown 后请求仍回 result、缺 params 也回 capabilities → 现 init 前请求 -32002、重复 init -32600、shutdown 后 -32600、非法/缺 params -32602；未 shutdown exit 1 / shutdown 后 exit 0 保持；`lsp` 7→8（`b79fa16`） |
| 390 | [`repair-390-dap-state-machine-2026-12-20.md`](repair-390-dap-state-machine-2026-12-20.md) | **DAP 状态机**：旧 initialize 前请求照常 success、重复 initialize 被接受并再发 initialized、未 launch 的 continue/单步 success 空转、重复 launch 静默覆盖 → 现 init 前（除 disconnect）失败「尚未 initialize」、重复 init 失败、continue/单步未 launch 失败、重复 launch 失败「已经 launch 过」；失败 launch 可重试、evaluate 纯表达式/空结果行为保持；`dap` 102→103（`85bda92`） |
| 391 | [`repair-391-pkg-name-path-traversal-2026-12-20.md`](repair-391-pkg-name-path-traversal-2026-12-20.md) | **真 bug：包名路径穿越**——手写 `mans.toml` `name = "../evil"` 旧 `lanc build` 写出 `proj/evil.exe`（target 之外）；`a/b`/绝对路径/`..`/前导 `-` 同理 → `parse_manifest` 校验包名（仅字母数字 `_` `-`、不以 `-` 开头）→ `E-PKG-TOML` / build exit 2；`cli` 44→45（`3552f24`） |
| 392 | [`repair-392-target-list-corrupt-warning-2026-12-20.md`](repair-392-target-list-corrupt-warning-2026-12-20.md) | `target list` 损坏的已装 target 旧被静默跳过（输出「没有装其它 target」，但 `target remove` 又能删）→ 扫描区分合法/损坏，损坏项逐个 stderr 告警（点名+原因+remove 提示），仅全空才打「没有装」；`cli` 45→46（`268f833`） |
| 393 | [`repair-393-edit-unreadable-file-data-loss-2026-12-20.md`](repair-393-edit-unreadable-file-data-loss-2026-12-20.md) | **真 bug（数据丢失）**：`edit --keys` 对非 UTF-8 文件旧 `unwrap_or_default()` 当空缓冲 → exit 0 且原文件被覆盖成按键结果（5 字节 → 1 字节 `Z`）；目录当文件同；现仅 NotFound 当新文件，其它读错 → exit 2「读不了」不覆盖；`cli` 46→47（`c1758f6`） |
| 394 | [`repair-394-doc-out-and-md-conflicts-2026-12-20.md`](repair-394-doc-out-and-md-conflicts-2026-12-20.md) | `doc --out` 缺值/空/`-` 开头旧被静默忽略（照常写 target/doc；`--out --format md` 误报多输入）+ `--format md --out` 静默丢 `--out` → 均 exit 2 明确报错； md→stdout / `--out` html / 默认 target/doc 保持；`cli` 47→48（`0362c45`） |
| 395 | [`repair-395-run-freestanding-before-build-2026-12-20.md`](repair-395-run-freestanding-before-build-2026-12-20.md) | `run --freestanding` 旧先构建（打印「启动镜像」+ 写 `target/<name>.exe`）再报裸机跑不了 → 现构建前拒绝 exit 2（无 stdout/不建 target/）；`build --freestanding`、`run --target` 交叉、普通 `run` 不变；`cli` 48→49（`125ec66`，随 R8 收口 P-51 追加）；附 R8 收口（`bd72ae6`+`c491cc5`+`7b6a86e`；门 1585/最终 1589；诊断码仍 102；init_flow 2；P-65） |
