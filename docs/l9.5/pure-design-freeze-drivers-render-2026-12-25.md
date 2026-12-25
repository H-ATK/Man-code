# Pure 设计冻结清单：驱动/连接 + 渲染/动画/视效（2026-12-25，D195）

> 目的：按用户要求“在设计阶段先弄好”，先把契约/归属/接口/验收冻结，避免实现阶段大改。**当前只是清单/设计阶段；不实现、不宣称已支持。**

## 1. 驱动/连接（D194）
- 归属：四驱动库（核心/通用/iso/embedded）；Pure 专用驱动在 iso；驱动用户态 DriverOps；BSP 不进驱动库；无第三方内核模块。
- 必做范围（待用户确认 1.0/BOMB）：有线 Ethernet/NIC、WiFi、蓝牙；网络/WiFi/BT 用户态栈。
- 需冻结：
  - 芯片/设备支持矩阵（首批型号、优先级、不承诺所有硬件）；
  - 固件来源/许可/分发；WiFi 监管/WPA2/WPA3；蓝牙 HCI/音频/HID 配置；
  - NIC/WiFi/BT 驱动 API/能力/权限；net/wifi/bt 服务 API；配置/诊断/日志；
  - 电源/休眠唤醒/热插拔/RF kill/恢复；错误/降级/看门狗；
  - QEMU virtio 基线 + 真机验收矩阵；性能/功耗/安全负例；
  - 阶段：B0 启动不含网络；P1 network（有线）；P2 USB；P4 网络服务；WiFi/BT 按支持列表/阶段；Gate-S 不做网络。
- 支持列表/已知限制必须写；不能写“全兼容/已支持”。

## 2. 渲染/动画/视效
- 归属：`Man-ui-application` U1/U2（应用+编辑器 UI）；`pure系统ui库` U3/U4（系统壳/合成器/GPU 可选）；开机动画 P4；全部用户态，不进 TCB。
- 应用 UI：2D Canvas/DisplayList；`begin_frame→apply_input→layout→paint→present`；damage 合并/局部重绘；时间线/关键帧/缓动/属性动画；调用方帧时钟；不建线程/不读系统时钟/不隐藏分配；减少动画/低性能降级；60fps 目标/预算。
- 系统 UI/合成器：窗口/任务栏/开始菜单/Alt+Tab/通知/过渡；开始菜单 160–220ms ease-out；受保护显示平面（20 章）；U4 GPU 可选；不承诺所有硬件 60fps/无撕裂。
- 开机：framebuffer → 2D Canvas → Lottie；默认紫色彼岸花；默认一次、加载并发、至少一遍、加载完成+>8s 强切、硬上限 30s、失败回退静态；不进内核/不阻塞 Rescue；Lottie 渲染器 OQ-BOOT-02。
- 需冻结：UI backend 契约/头文件/API；渲染命令/DisplayList/伤害区；动画数据结构/时间轴/缓动；合成器接口/窗口生命周期；GPU 后端范围（U4）；性能预算/基准；测试（headless/伤害区/60fps/降级/无障碍/Lottie 安全）；不支持 WebView/Electron；3D/游戏走 Windows 模式/后续原生 Game SDK。

## 3. 用户已确认（2026-12-25 按推荐来；D196）
1. 有线/WiFi/蓝牙列为 1.0 日常 Must（有限 HCL；Ethernet 先、WiFi/BT 后）。
2. 首批芯片/设备由 Lead 提案（见 Pure 26 §6；待用户审）。
3. 2D Canvas/软件基线必做；GPU U4 可选；60fps 不承诺所有硬件。
4. 设计章 Lead 起草；其他 AI 仍暂停；设计评审/冻结待安排。

## 3.1 已落（2026-12-25）
- Pure 26/27 v0.1 设计稿（`7ceef88`）；BOMB-DRV5/BOMB-UI8/SYS2 更新；D196。
- 待：芯片清单用户审；26/27 设计评审/冻结；实现不启动。

## 4. 当前状态
- 设计先行要求已记 D195；未启动实现/未写代码/未改 1.0/BOMB；Pure 慢速/暂停；其他 AI 暂停；无发布/P0 不 waiver/L2。
