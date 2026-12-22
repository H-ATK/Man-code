# dogfood/ — Gate-L Dogfood 预演（GL-06）

> 状态：⬜ **未开始**（2026-12-22）。本目录目前只有说明，**没有可运行代码**；请勿把计划当成果。
> 计划与依赖：`docs/l7/dogfood-plan.md`；Gate 清单：`规划清单/Man三环Gate清单.md` GL-06。
> 纪律：只做语言/工具链验证，**不是编辑器产品**；不复制 `Man编辑器开发` 代码；不写 Rust/TS/Python 运行时替代。

## 当前为什么还没写代码

- GL-06 要求用 Man 写 **≥5k 行非平凡程序**（建议编辑器核心：文本缓冲 + 高亮 + 文件树 + LSP 客户端），并在 Windows/Linux 跑通 `lanc` + LSP/DAP/fmt/pkg。
- 其中“打开/保存文件”与“LSP stdio 客户端”依赖 **GL-08 host std（文件/进程/环境/线程/时间/stdio）**，该门当前 **⬜ 未实现**（见 `docs/l9.5/gl-08-platform-contract-plan.md`）。因此完整闭环被 GL-08 阻塞，不能假装可用。
- 可先行的是 **D0 纯内存核心**（行缓冲/undo、词法高亮、文件树模型、命令表、LSP 消息模型），用 `lanc test` 在本机验证；D0 代码留第二阶段（本轮优先交付 GL-05 示例集 / GL-07 契约脚本）。

## 计划中的目录（尚未创建代码）

```text
dogfood/
  README.md                 # 本文件（现状/依赖/规则）
  editor-core/
    src/                    # D0：text_buffer / highlight / file_tree / command / lsp_msg（纯内存）
    tests/ 或内联 #[test]    # lanc test
    README.md               # 模块边界/验证命令/行数统计口径
```

## 验证方式（D0 起）

```powershell
# 例：单模块测试（D0 落地后；当前无代码）
lanc test dogfood\editor-core\src\text_buffer.man
# 例：宿主运行
lanc --run dogfood\editor-core\src\main.man
```

## 必须记录的指标（D0 起，逐阶段累计）

- 行数（总/测试/非生成）；借用检查误报：每千行次数 + 最小复现；缺库/缺语言能力（按 GL-04/GL-11 分类）；编译时间/产物大小；打开 1 万行文件/输入延迟/内存（D1 后）；工具链卡点（fmt/pkg/LSP/DAP/doctor）；崩溃/错值/UB 必须为 0。
- 最终报告：`docs/l7/dogfood-report.md`（Gate-L 判定项；未做不得标过）。

## 相关证据

- `docs/manual/examples/16-tests.man`：`#[test]` + `lanc test` 当前可用（`docs/l9.5/gl-05-manual-verify-2026-12-22.json` 实测 2 passed）。
- `docs/l9.5/gl-05-06-07-common-01-plan-2026-12-22.md`：GL-06 矩阵与阶段计划。
- `docs/l9.5/parallel-docs-requests-2026-12-22.md` R-09：GL-08 解锁请求。
