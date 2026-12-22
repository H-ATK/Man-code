# `compat/` — 兼容层源码隔离区（D93 / D94 / D95）

> 本目录只放**可选的兼容层**；主线核心代码在 `crates/`、`lanc`、内核/UI/驱动 core 中。
> 用户 2026-12-22：主线核心完成后，在 1.0 周期内尽量把兼容做到最大；**兼容源码必须分开放**，便于区分“核心”与“兼容”。

## 目录规则

- **一个兼容项 = 一个顶层目录**：`compat/<item>/`；
- 每个兼容项目录必须有 `README.md`：类型、状态（planned/partial/supported/blocked）、范围、支持矩阵、QEMU/真机证据、构建开关、移除边界、依赖/许可；
- 第三方源码放 `compat/<item>/third_party/`，保留上游许可证；
- **禁止**把厂商/板卡/兼容特判写进核心 crates、内核、UI、驱动 core；核心只允许加通用扩展点（target spec / PlatformSpec / ABI hook / driver host / backend trait）并配通用测试；
- 默认构建/发布**不编译** `compat/`；通过 target/feature/显式开关 opt-in；
- 移除兼容 = 删除对应 `compat/<item>/` + 关闭开关，不得牵动核心；
- 未实现/未验证的项只能标 `planned`/`partial`，不得标 `supported`；“写了就算支持”禁止。

## 当前状态（2026-12-22）

**尚无可运行兼容层**（计划阶段）。D93 兼容批次在主线核心完成后、1.0/BOMB-01 前；D94 是 32/64 位多架构 AOT 兼容（非运行时翻译默认）；D95 是编辑器嵌入式烧录助手（post-Gate-E）。

| 兼容项 | 类型 | 状态 | 说明 |
|---|---|---|---|
| `portable-aot` | AOT 后端 (D94) | planned | MIR→C / MIR→LLVM / 目标 profile；覆盖有 C/LLVM 的 32/64 冷门/DIY CPU |
| `fat-binary` | 打包 (D94) | planned | 多目标原生镜像 + manifest；无运行时翻译；体积可大；裸机多镜像包 |
| `portable-vm` | VM/JIT (D94) | planned（可选） | 仅应用级/沙箱，非默认、非系统级；性能/TCB 有代价 |
| `embedded-flash` | 编辑器/工具链 (D95) | planned | probe-first、板卡 profile、容量/自检/烧录/校验；跨编辑器/嵌入式仓 |
| `esp32-*`（如 C6/H2/C5/P4、Xtensa 经 C 工具链） | target/BSP (D93/D94) | planned | 32/64 位；需板卡 profile/BSP/证据；8/16 仍不做 |

**默认不做（不因兼容最大化重开）**：8/16 位、XT/AT、8086；**Xtensa 原生后端**不做（可通过 C 工具链/VM 做应用级兼容，不承诺 native Tier）。
**平台顺序不变**：主线核心 →（Gate-L）→ 1.0 兼容批次（尽量最大化）→ BOMB-01；D95 post-Gate-E。
**详见**：`设计文档/19-风险登记册与决策记录.md` §4.16 D93 / §4.17 D94 / §4.18 D95；`12 §12.4.4-C`、`14 §3.8.6`、`24 §5.4`。

## D96 增补（2026-12-22）

- 三平台分层（PC/桌面、嵌入式、服务器）共用语言核心；平台差异走 target/BSP/驱动/SDK/`compat/`，不在 core 加平台特判。
- 服务器完整栈 GAP-27 1.x，不进 Gate-L/1.0/BOMB must；嵌入式 post-Gate-E；PC Gate-S；D94/D95 按 D93 1.0 兼容批次；8/16 仍非目标。
- 详见 `设计文档/19 §4.19 D96`、`17 §5.4`、`22 GAP-27`、`24 §5.5`。

## D97 增补（2026-12-22 用户批准：五模式/目标能力/库使用矩阵与负例测试）

- **D97 不是 compat 层**；模式隔离规则见 19 §4.20、24 §5.6、编辑器 26.10/26.7.3。`compat/` 是可选兼容层源码隔离区，不得成为绕过模式/目标/库限制的通道。
- 每个 compat 项必须在 README/清单声明：`supported_modes`、`supported_targets`（仅 32/64）、`requires`（目标能力/平台/BSP）、默认关闭、移除边界；**未声明的项默认不允许任何模式**。
- 禁止：compat 项被应用/ISO/嵌入式/driver 模式越权导入；默认运行时翻译/VM 回退；把 host std/Pure App SDK/系统 UI/应用 UI 带入嵌入/驱动；8/16 位；把兼容特判塞 core。
- 负例：compat 项缺 `supported_modes`/`targets`、模式不支持仍导入、嵌入使用 app-only compat、D94 AOT/VM 默认回退、D95 烧录不识别仍写、8/16 目标 → 必须拒绝；与 26.10 D97-N01..N24 一起验收。
- 当前所有 compat 项均为 `planned`/README 占位；D97 完整落地前不得宣称“模式隔离已保证”。

## D98/D99 增补（2026-12-22 用户批准：单文件库包 + 全量验证/模式强制）

- 库/驱动/UI 发布物 = **单文件 `.manpkg`**（不是文件夹/通用 `.so`；静态链接；源码仓不提交构建产物；发 Releases/registry）；具体见 19 §4.21、14 §3.7.6。
- 安装/编译/链接前全量验证：签名/哈希/整包内容/所有模块与依赖/预编译符号/ABI/target/模式/禁用 API/宿主 libc/CRT；编辑器只是前端，包管理器/编译器/链接器/CI 同规则；跑测试只补充；见 19 §4.22、24 §5.7、26.11。
- compat 项发布也按 `.manpkg`/验证规则（声明 `supported_modes`/`supported_targets`/`requires`）；不得借 compat 绕过模式/验证；当前 planned/未实现。
