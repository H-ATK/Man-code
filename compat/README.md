# `compat/` — 兼容层源码隔离区（D93）

> 本目录只放**可选的兼容层**；主线核心代码在 `crates/`、`lanc`、内核/UI/驱动 core 中。
> 用户 2026-12-22 决定：主线核心完成后，在 1.0 周期内尽量把兼容做到最大；**兼容源码必须分开放**，便于区分“核心”与“兼容”。

## 目录规则

- **一个兼容项 = 一个顶层目录**：`compat/<name>/`
  - 硬件目标/BSP：`compat/esp32-c6/`、`compat/esp32-h2/`、`compat/esp32-c5/`、`compat/esp32-p4/`、`compat/<board>/`
  - 第三方 SDK/ABI：`compat/<sdk-name>/`
  - 旧格式/旧平台：`compat/legacy-<feature>/`
- 每个兼容项目录必须有 `README.md`：类型（target/BSP/SDK/legacy）、状态（planned/partial/supported/blocked）、支持矩阵、QEMU/真机证据、构建开关、移除边界、依赖/许可；
- 第三方源码放在 `compat/<item>/third_party/`，保留上游许可证；
- 禁止把厂商/板卡/兼容特判写进核心 crates、内核、UI、驱动 core；核心只允许加通用扩展点（target spec / PlatformSpec / ABI hook / driver host）并配通用测试；
- 默认构建/发布**不编译** `compat/`；通过 target/feature/显式开关 opt-in；
- 移除兼容 = 删除对应 `compat/<item>/` + 关闭开关，不得牵动核心；
- 未实现/未验证的项只能标 `planned`/`partial`，不得标 `supported`；"写了就算支持"禁止。

## 当前状态

**尚无可运行兼容层**（计划阶段）。候选（全部 `planned`，按 D93 主线核心完成后再排）：

| 兼容项 | 类型 | 状态 | 备注 |
|---|---|---|---|
| `esp32-c6` / `esp32-h2` / `esp32-c5` | target/BSP | planned | RV32IMAC，目标最接近；需新 BSP/驱动 |
| `esp32-p4` | target/BSP | planned | 高性能 RISC-V；非当前目标 |
| `esp32-c3` | target/BSP | planned（不建议） | RV32IMC 无 A，与当前 riscv32imac 目标不匹配 |
| `win32` / `legacy-*` | SDK/legacy | planned | 按成本/价值/隔离/验证排序，另行评审 |

**默认不做（不因兼容最大化重开）**：Xtensa（ESP8266/ESP32/S2/S3）、8/16 位、XT/AT、8086。
**平台顺序不变**：主线核心 →（Gate-L）→ 1.0 兼容批次（尽量最大化）→ BOMB-01。
**详见**：`设计文档/19-风险登记册与决策记录.md` §4.16 D93。
