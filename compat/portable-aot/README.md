# `compat/portable-aot/` — D94 构建期 AOT 翻译（MIR→C / MIR→LLVM）（planned，D94）

MIR → C（厂商 C 编译器）与 MIR → LLVM；目标 profile/ABI/BSP；保留 Man 安全检查；不运行时翻译；性能逐目标实测。

- 地位：D93/D94 **1.0 兼容批次**（主线核心完成后、BOMB-01 前）；**不是 Gate-L 阻塞项**；不改语言核心/语法。
- 状态：**planned / 未实现**；不得标 supported；需要目标 profile、BSP/工具链、conformance/差分/UB-free、逐目标性能与真机/QEMU 证据。
- 范围：仅 **32/64 位**；8/16 位不做；运行时机器码翻译仅 PC/旧二进制兼容，不是本项默认。
- 源码边界：只在本目录（可复用 `third_party/`）；core 不加厂商/设备特判。
- 详见：`设计文档/19 §4.17 D94`、`12 §12.4.4-C`、`24 §5.4`、`14 §3.8.6`。

- **D97 元数据（planned）**：AOT 工具链/后端：仅 32/64 目标；`supported_modes` 由目标 profile/项目模式决定；未声明/能力不满足不启用；不默认运行时翻译；不得绕过模式/目标限制。 详见 19 §4.20、24 §5.6、编辑器 26.10。
