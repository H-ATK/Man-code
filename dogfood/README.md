# dogfood/ — Gate-L Dogfood 预演（GL-06）

> 状态：🟡 **D0–D0.8 已落地（2026-12-22 二/四/五/六/七期）；GL-06 未完成**。`dogfood/editor-core/` 有 18 个纯内存模块 / 91 个 `#[test]`（**5,355 行**；`lanc test` **91 passed / 0 failed**，21.38s）；**行数数值已过 5k，但文件 I/O、LSP stdio、Win/Linux 闭环、最终版报告未做 → GL-06 未完成**（阶段收口报告已落盘 `docs/l7/dogfood-report.md`；不为凑数继续堆模块；D1/D4 等 GL-08）。
> **2026-12-23 17:35 恢复同步**：清单冻结/HOLD 解除；**D112/D113 为 Pure 1.0 设计稿（未实现），不属 GL-06/GL-08**；QEMU CI Stage 2 已接（B5-R1）；F-04 带限制关闭（真机/arm64/物理仍 ENV_BLOCKED）；**GL-06 未完成/未重跑**。
> 计划与依赖：`docs/l7/dogfood-plan.md`；证据：`docs/l9.5/gl-06-dogfood-d0-2026-12-22.md` / `.json`；Gate 清单：`规划清单/Man三环Gate清单.md` GL-06。
> 纪律：只做语言/工具链验证，**不是编辑器产品**；不复制 `Man编辑器开发` 代码；不写 Rust/TS/Python 运行时替代。

## 当前状态

- **已做 D0–D0.8**：`editor-core/src/` 的 `text_buffer`（行缓冲/删除-撤销）、`highlight`（词法级高亮）、`file_tree`（内存树；可见行/expand_all）、`command`（命令/快捷键表）、`lsp_msg`（LSP 帧；Content-Type 帧/body 查询）、`selection`（选区/光标）、`search`（行搜索）、`command_history`（命令历史/前缀）、`undo_redo`（多级 undo/redo）、`range_edit`（整行范围编辑）、`json_scan`（JSON 子集校验）、`dispatch`（消息分派表）、`search_replace`（单行查找替换）、`command_palette`（命令面板过滤/排序）、`lsp_session`（LSP 会话状态机+pending 表）、`outline`（顶层符号大纲）、**`multi_cursor`**（多光标）、**`path_util`**（纯字符串路径）；验证 `dogfood\editor-core\verify.ps1`。
- **未做 / 阻塞**：GL-06 要求用 Man 写 **≥5k 行非平凡程序**（编辑器核心）并跑通 `lanc`+LSP/DAP/fmt/pkg；其中“打开/保存文件”与“LSP stdio 客户端”依赖 **GL-08 host std（文件/进程/环境/线程/时间/stdio）**，当前 **⬜ 未实现**（见 `docs/l9.5/gl-08-platform-contract-plan.md`）。因此完整闭环仍被 GL-08 阻塞，不能假装可用。
- **不把 D0–D0.8 当 GL-06**：5,355 行（行数过 5k）、纯内存、无文件/进程；**阶段收口报告已落盘 `docs/l7/dogfood-report.md`（明确 GL-06 未完成；最终版待 D1–D4）**；D1/D4 等 GL-08。
- **2026-12-23 17:35 恢复同步**：清单冻结/HOLD 解除；**D112/D113（Pure 默认应用/桌面外壳）为 1.0 设计稿、未实现，不属 GL-06/GL-08**；QEMU CI Stage 2 已接（B5-R1）；F-04 带限制关闭（真机/arm64/物理仍 ENV_BLOCKED）；**GL-06 仍未完成、未重跑**；D1/D4 仍等 GL-08。

## 目录（当前）

```text
dogfood/
  README.md                 # 本文件（现状/依赖/规则）
  editor-core/
    README.md               # 模块/验证/边界/D0 发现
    verify.ps1              # 只读验证：lanc test 目录 + 行数/测试统计 + JSON
    src/
      text_buffer.man       # 行缓冲 + 删除/撤销
      highlight.man         # 词法级高亮（27 关键字/注释/字符串/数字/属性）
      file_tree.man         # 文件树模型（纯内存；D0.5 可见行/expand_all）
      command.man           # 命令表/快捷键模型
      lsp_msg.man           # LSP Content-Length 帧模型（D0.5 带 Content-Type 帧/body 查询；不接 stdio/JSON）
      selection.man         # D0.5：选区/光标模型
      search.man            # D0.5：行搜索（字面量）
      command_history.man   # D0.5：命令历史/前缀匹配
      undo_redo.man         # D0.6：多级 undo/redo 快照
      range_edit.man        # D0.6：整行范围编辑
      json_scan.man         # D0.6：JSON 子集校验/根类型
      dispatch.man          # D0.6：LSP/消息分派表
      search_replace.man    # D0.7：单行查找替换
      command_palette.man   # D0.7：命令面板过滤/排序
      lsp_session.man       # D0.7：LSP 会话状态机+pending 表
      outline.man           # D0.7：顶层符号大纲
      multi_cursor.man      # D0.8：多光标模型
      path_util.man         # D0.8：纯字符串路径工具
```

## 验证方式（D0 起）

```powershell
# 例：单模块测试（当前已有 D0–D0.8 18 模块 / 91 测试；用现有 lanc）
lanc test dogfood\editor-core\src\text_buffer.man
# 全目录（91 测试）
lanc test dogfood\editor-core\src
# 统计 + JSON（只读；不跑 cargo）
powershell -NoProfile -ExecutionPolicy Bypass -File dogfood\editor-core\verify.ps1 -JsonOut docs\l9.5\gl-06-dogfood-d0-2026-12-22.json
```

## 必须记录的指标（D0 起，逐阶段累计）

- 行数（总/测试/非生成）；借用检查误报：每千行次数 + 最小复现；缺库/缺语言能力（按 GL-04/GL-11 分类）；编译时间/产物大小；打开 1 万行文件/输入延迟/内存（D1 后）；工具链卡点（fmt/pkg/LSP/DAP/doctor）；崩溃/错值/UB 必须为 0。
- 报告：`docs/l7/dogfood-report.md`（**D0–D0.8 阶段收口已落盘；明确 GL-06 未完成**；最终版待 D1–D4；不得标 Gate-L 过）。

## 相关证据

- `docs/manual/examples/16-tests.man`：`#[test]` + `lanc test` 当前可用（`docs/l9.5/gl-05-manual-verify-2026-12-22.json` 实测 2 passed）。
- `docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`：GL-06 矩阵与阶段计划。
- `docs/l9.5/parallel-docs-requests-2026-12-22.md` R-09：GL-08 解锁请求。
