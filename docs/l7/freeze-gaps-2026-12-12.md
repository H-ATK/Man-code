# 1.0 冻结门剩余项：处置建议（第 57 轮，2026-12-12）

> 冻结清单里三类"本机能给结论、但不该由我拍板"的项，这里逐条给建议与触发条件。
> 主席按清单 §1 规则：需要用户拍板的登记、继续做不依赖它的下一项。

## 1. #4 P1 清点（建议全部 **waiver 到 1.x**，理由逐条）

| P1 | 现象 | 建议 | 理由 |
|---|---|---|---|
| 跨包 `#[internal]` | 跨 crate 可见性未强制 | **waiver** | 1.0 是单仓工具链，没有第三方包生态；等 L8 包管理稳定再补，补起来是 borrow/visibility 层的小改动 |
| `lanc dap` 局部变量/参数 | 无 DWARF 变量位置信息 | **waiver** | DAP v1 的验收口径是"断点/单步/寄存器/单帧寄存器视图"，已达成；变量位置要另做 DWARF `.debug_info` 变量描述，属 1.x |
| `lanc dap` 运行中 `pause` | `continue` 同步阻塞 | **waiver** | 同上；协议层要做异步事件泵，与调试器后端重构一起 |
| `lanc dap` 多帧回溯 | 无 CFI/unwind | **waiver** | 要 CFI 表或 frame-pointer 链；L4 起就明确"没有 CFI"，1.x 再做 |
| `static` 结构体数组字面量 | 只支持零初始化/标量 | **建议修（若进 1.0 前有余量）** | 系统轨道（S）写 IDT 会很难受；无新语义、改动小。**不阻塞 1.0**（当前 `[u8; 4096]` 写法可用） |

**结论**：P1 无"必须 1.0 前修"的项；上表只登记，不阻塞冻结。

## 2. #5 fuzz 口径（写死，不再含混）

- 现状：`scripts/fuzz-long.ps1` 固定种子长跑 50k/20k/10k 已绿；**不是 coverage-guided**。
- 阻塞原因：稳定版 rustc **没有 `-Zsanitizer=fuzzer`**（nightly 才有），cargo-fuzz 也要 nightly。
- **口径**：1.0 冻结要求保持"确定性 fuzz smoke 绿"；**coverage-guided 列入 1.x**，
  触发条件 = 允许引入 nightly 工具链（或 CI 单独 job 用 nightly）。
- 这不是"假装做了 fuzz"：确定性 fuzz 有真实断言（不 panic / 不挂），只是没有覆盖率引导。

## 3. #6 Linux 全量测试（OQ 提案，需规划清单裁决）

- 现状：935 条测试是 **Windows oracle**（用 clang 产 Windows PE 并直接执行），
  Linux 上跑不了同样断言；Linux 侧已验 CLI/LSP/`--check`/`--emit-ir`/`fmt`/
  `build`/`run`/`install.sh`/`deb`（见 `linux-host-smoke`、`deb-packaging` 两文档）。
- **提案 A（建议）**：Tier-1 的 Linux 验收口径 = "工具链在 Linux 上能构建、能跑通 CLI/构建/安装"
  + "测试套件仍以 Windows oracle 为准"；不要求 Linux 上重跑全量 cargo test。
- **提案 B**：把测试驱动移植成平台无关（用 `lanc --emit-ir` + 宿主 clang 直接编本机 PE/ELF），
  代价大（涉及 935 条里的 clang/QEMU 依赖），建议排到 1.x。
- 我倾向 **A**：与 17 章"1.0 门以主线测试为准"一致，且不降低对语言语义的验证强度
  （语义验证在 Windows oracle 上已全绿）。
