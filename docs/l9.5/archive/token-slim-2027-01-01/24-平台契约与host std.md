# Archive — 24-平台契约与host std.md

> 来源：`设计文档/24-平台契约与host std.md`（D508 token 瘦身；原文未改，仅移出正文）
> 备份：`Man大文件/token-slim-2027-01-01/Man语言开发/24-平台契约与host std.md`
> 说明：以下为移出的非规范/历史/证据/实现状态内容；正文保留指针。当前口径见 19 D505/D507/D508。

---

## 归档段：原 §7–§11（实现落点/测试与验收/现状与差距/开放问题/交叉引用） 归档

## 7. 实现落点

### 7.1 与既有章的落点

| 落点 | 本章要求 | 现状 |
|---|---|---|
| 13 章 §13.3.1/§13.3.2/§13.3.3/§13.3.5/§13.4.1/§13.6.2 | 分层、默认 core-only、无 libc 符号、分配器契约、能力×层矩阵、目标布局 | 契约已写；crate 不存在（13 章 §13.6.1）；符号审计缺测试 |
| 12 章 §12.3.4/§12.4.3/§12.3.6/§12.4.4 | C ABI/符号/入口；`TargetSpec`/Tier；`PlatformSpec` 从 `TargetSpec` 投影 | `extern "C"` 最小；版本化/回调 ⬜ GAP-10；`--target` 无白名单 GAP-16 |
| 14 章 §3.8.4/§3.9.5/§3.9.6/§3.9.8 | `MAN_STD`/`env --json`/doctor D3；full 包带 std；target 包带 std/sysroot/link.ld/target.json | `std` 字段存在但路径不存在；D3 skip；full/target 包未交付（GAP-12） |
| 07 章 §3.4/§4.2 | `mans.toml` std 开关、包可见性、`lib::f` | 只解析 package/dependencies/edition；`[workspace]` 被拒；`lib::f` 不可用 |
| 23 章（并发/内存模型/ISR 契约） | 线程 API 语义底座：数据竞争、happens-before、ISR 借用、`Send`/`Sync` | 未实现（GAP-03）；本章只定义 `has_threads` 与 API 形状 |

### 7.2 规划中的 crate（目标，⬜ 均未创建）

```text
lib/core/*.mans   # 无 OS：mem/atomic/volatile/maybe_uninit/cell/ffi
lib/alloc/*.mans  # Layout/Allocator/GlobalAlloc/Region/Pool/Box/Vec/String
lib/std/*.mans    # fs/process/env/thread/time/io/fmt/collections
Rust 侧（编译器仓库，规划名）：l-core / l-alloc / l-std（最终命名见 OQ-24-02；16 章 OQ-16-01 已登记）
```
规则：`l-std` **只**放"host 平台适配 + std 实现"，不得把 `lanc` 的 CLI/工具逻辑放进 std；`.mans` 与 Rust crate 的实现分工由 OQ-24-02 定。

### 7.3 编译器必须认的钩子（不能放库）

| 钩子 | 为什么必须编译器认 | 落点 | 状态 |
|---|---|---|---|
| `PlatformSpec` 校验 | 能力来自目标，源码不能伪造 | `lanc` 目标解析 + HIR/包检查 | ⬜ |
| std opt-in（包描述符） | 默认 core-only 要在解析期生效 | `pkg.rs`（07/14） | ⬜ |
| `#[global_allocator]` | 要确定默认分配后端 | HIR/MIR/链接 | ⬜（属性未实现） |
| `#[no_alloc]` 调用图 | 效果检查必须在编译期 | `l-main`（✅ 已有） | 🟡 覆盖 std 待补 |
| `#[panic_handler]` 发散检查 | 失败块签名是链接契约 | MIR 验证器 | ✅ 第 133 轮（GAP-01 关闭） |
| `extern "C"`/`repr(C)`/`no_mangle`、版本化结构体 | 符号与跨语言布局确定 | HIR+codegen（✅ 最小） | 🟡/⬜ |

---

## 8. 测试与验收

### 8.1 测试清单

| ID | 测试 | 断言 | 状态 |
|---|---|---|---|
| T-24-HS-01 | host std smoke（`lanc new` 工程） | 写文件→读回；`args`/`env`；`spawn`+`join`；`sleep`；stderr；Unicode 往返 | ⬜ |
| T-24-HS-02 | 无隐藏分配 | `#[no_alloc]`+`format_into` 通过；`#[no_alloc]`+`alloc` 失败；IR 无 `malloc`（`format` 的分配覆盖为目标，⬜） | 🟡 内建已测（`no_alloc_attribute_is_enforced`） |
| T-24-HS-03 | OOM 注入 | 失败分配器注入：默认 API abort/panic；`try_*` 返回 `Err`；无空串/UB | ⬜（当前反例未失败 = GAP-17） |
| T-24-FS-01 | freestanding 分配器 + 启动契约 | `Region::try_alloc` 预算内成功、超预算 `Err`；`llvm-nm -u` 为空；`_start` 先 `cld`、`.bss` 清零、`-mno-red-zone` 生效 | 🟡 启动契约 ✅（`BLM`/`cld`/red zone/ISR 浮点往返均已测）；`Region::try_alloc` ⬜ |
| T-24-ABI-01 | ABI 往返 | C 调 Man `extern "C"`；`repr(C)` 结构按值；错误码；版本不匹配返回定义错误 | ⬜ GAP-10 |
| T-24-PLAT-01 | 能力缺失编译期拒绝 | none 目标 `use std` / 用 `fs` → `E-PLATFORM-*`（计划码） | ⬜ |
| T-24-EDIT-01 | 编辑器前置检查 | 用 fs+thread+time+env+text 的 fixture 编译并运行；`lanc env --json` 的 `std` 路径存在 | ⬜ §9.2 |
| T-24-TXT-01 / T-24-SYM-01 | Unicode 边界 / 符号审计 | `get` 非字符边界 → `None`；`from_utf8` 非法字节 → `Err`；`chars` 不分配；`llvm-readelf -d` 无动态段、`llvm-nm -u` 空 | ⬜ / 🟡 部分（13 章 §13.3.3-c） |

### 8.2 验收命令（现状能跑的部分）

```powershell
cd 'C:\Users\20823\Desktop\Man语言开发'
cargo test -p lanc --test cli --test boot --test qemu   # 产物/QEMU 启动
cargo test -p lanc --test checks -- no_alloc            # #[no_alloc] 调用图
# 计划（⬜，文件不存在时不得写进验收脚本）：tests/platform.rs（HS-01/03、PLAT-01）、tests/abi.rs（ABI-01）
```

### 8.3 三层验证与编辑器前置

每个 ✅ 必须走 15 章的四层验证：① IR/接口形状断言；② `llvm-as` 或 `lanc --check` 契约；③ 产物结构（`llvm-readelf`/`llvm-nm`）；④ 真跑（宿主/QEMU）。**只有"编译通过"不算完成**；没有测试名的 ✅ 一律降 🟡/⬜。编辑器/Pure 前置（本章口径，**当前全部不可用**）：

| 检查 | 判据 | 当前 |
|---|---|---|
| file / thread / time / process+env | `fs::*` 读写；`spawn`+`join`（与 23 章一致）；`Instant`/`sleep`；`args`/`env::var`/`exit`；可展示的 `io::Error`（无堆） | ⬜ |
| string/text；安装 | `String` 增长 + `chars`/`get` 边界安全；`lanc doctor` D3 + `std` 路径有效 | 🟡 `String` 内建、文本 API ⬜；D3 现为 skip（14 章 §3.9.8） |

---

## 9. 现状与差距

### 9.1 逐条对应 22 章 GAP

| GAP | 与本章关系 | 现状 | 关闭条件（22 章） | 负责章 |
|---|---|---|---|---|
| **GAP-06** 内存代管/析构 | 要求 std 句柄 RAII（`File`/`Thread`）、dogfood 手动 free=0 | `drop(v)`/隐式 Drop 部分落地；`Drop` trait/泛型 move/`panic=abort` 规则未做；无 std 句柄 | Drop trait + move 状态机 + 析构顺序 + `vec_free`/`string_free` 降级 | 02/09/11/13 |
| **GAP-10** FFI/ABI | 要求 C ABI 子集 + 回调 + 版本化结构体 + 双向互测 | `extern "C"` 最小可用；无版本化/回调/互测；mangling 只有 `l.<name>` | C ABI 子集规范 + 版本化结构体规则 + Man↔C 互测 + mangling 落地 | 07/12 |
| **GAP-11** 增量/缓存/LSP | 受影响（**Gate-E 入口：仅 E0–E1 限时 waiver，E2 前必须关闭；A5/D500**），不属本章实现 | 无增量编译/缓存；LSP 每次 didOpen 全量 spawn | 增量或查询级缓存 + LSP 复用 + 10k 行 <200ms/次 | 07/14 |
| **GAP-17** OOM/分配边界 | 要求失败可见（abort/`Result`）、`try_alloc`、freestanding 分配器注入、null 负例 | CRT 直映射；`String::from` 静默空串；`push_str` 不查 null；无 `try_*` | OOM 语义三选一写死 + codegen 检查 + freestanding 禁止/注入 + 注入测试 | 11/12/13 |
| **GAP-20** 平台契约/host std | **本章即其规范正文**（17 章 **GL-08**；GL-09 的“生命周期/分配”地基项）：host std 最小 API + allocator/freestanding + `PlatformSpec` + 分层/`#[no_alloc]` 闭环 + 五项验收 | 全部 ⬜（无 std/allocator/`PlatformSpec`；OOM 另见 GAP-17） | 22 章 GAP-20 的 6 条关闭条件 | 13/14/24 |
| **GAP-23** 地址空间/syscall/`UserPtr` | 本章 §4.8-c 定义 `Cap`/`UserPtr` 安全边界（`UserPtr` 不可直接解引用、必须“校验+拷贝”）；GL-09“能力/地址空间”地基项；独立页表/CR3/syscall ABI 形状归 10/12 章 | 仅契约，`UserPtr` 类型与 syscall ABI 均未实现 | 22 章 GAP-23 关闭条件（三章联动） | 10/12/24 |
| **GAP-27** 服务器系统软件扩展 | **已删除（D108）**；仅保留 GL-11c/GL-08/host std/Pure 内部基础 | — | 19 D108；22 GAP-27 删除 |
| GAP-01/02/18（已关闭）及 GAP-03/07/12/16（相邻） | handler 发散（已关闭）；借用（已关闭）；线程语义（23 章）；`Cap`/`UserPtr` 隔离；安装/full 包；target 白名单；启动/ISR（已关闭） | 分别见 §4.4-d、§7.1、§4.8、§7.1、§3.3、§4.4-a | 见 22 章各条 | 见 22 章 |

### 9.2 为什么"现在写不了编辑器"

| 编辑器需要 | 依赖本章 | 现状 |
|---|---|---|
| 打开/保存工程文件、配置文件 | `fs::*`、`Path` | ⬜ |
| 后台检查/IO 不阻塞 UI | `thread::spawn`/`join`、23 章线程模型 | ⬜ |
| 定时器/防抖/时钟；调 `lanc`/LSP 子进程、读环境 | `Instant`/`sleep`；`process`/`env`（或 OS 层等价） | ⬜ |
| 编辑缓冲区/光标/搜索（Unicode）；错误展示 | `chars`/`char_indices`/`get`、`String` 增长；`io::Error` | 🟡 `String` 内建、文本/错误 API ⬜ |
| 大文件不卡；用户装到 std；不手写 free | 增量/LSP（GAP-11）；full 包 + doctor D3（GAP-12）；RAII/`Drop`（GAP-06） | ⬜/🟡 |

**结论**：本章定义的 host std 最小集**一条都未实现**；`String`/`Vec` 只是编译器内建子集且 OOM 不满足"安全默认"。按 **D72**，编辑器代码本身也要等 Gate-L；**"现在写不了编辑器"是能力事实，不是排期问题**。现在真实可用的只有：`print`/`format`/`format_into`/`kprint`（✅ 编译期内建）、`String`/`Vec` 子集与 `malloc/free` 直映射（🟡，GAP-17）、`extern "C"` 最小 ABI（🟡，GAP-10）、`--freestanding` 启动（✅ x86_64）、`#[no_alloc]` 调用图（✅ 限内建）、工具链 `lanc fmt/lsp/dap/doc/pkg`（✅，工具侧）。

> **Gate-E 入口 GAP（A5/D500）**：**GAP-21、GAP-22 是 Gate-E 入口硬条件**，在语言阶段（Gate-E 前）关闭，**不再允许通用 waiver**；**GAP-11 仅 E0–E1 允许限时 waiver**（仅当全量同步达到性能门；E0–E1 期间可记录），**E2 前必须关闭**，不接受长期 blanket waiver；**GAP-21/22 不是 Gate-L 新增必选，不改变 Gate-L 清单/定义**。

### 9.3 系统基础原语（D108；非服务器产品）

> 服务器产品线/完整栈/服务器 profile 已由 D108 删除；仅保留 **std/Pure/工具链/安全** 必需的系统基础；不新增 async 关键字、不加服务器方言。

| 保留的层 | 内容 | 归属 |
|---|---|---|
| 异步/事件循环 | 作为 Man 库；不新增 async 关键字；**当前 1.0 GL-11c（GAP-30）** | GL-11c |
| 线程/TLS | 线程/TLS 基础 **当前 1.0 GL-11c（GAP-30）**；主机会话/UI/服务事件循环需要 | GL-11c |
| host std | 文件/进程/线程/时间/allocator/`PlatformSpec` + 最小 FS/网络/TLS（工具链/包/Pure 内部/安全审计所需） | GL-08 / 本节保留项（非服务器产品） |
| 日志/可观测/崩溃转储 | 审计/安全事件、日志、崩溃转储/多帧栈（与 GAP-24、Pure 安全/可追踪目标衔接） | 系统基础/Pure |
| **不保留** | HTTP/DB C ABI 服务器栈、服务监管/部署/回滚产品化、服务器 SDK、服务器 profile、Web/后端/云原生 | —（D108 删除） |

**边界**：GL-08/GL-09/GL-10 是前置；不改语言核心；不新增服务器/Web/云原生关键字；与 Pure 内部系统服务（微内核/IPC/进程/FS/用户/AppReg/Rescue/审计）分开，不把 Pure 内部组件当服务器产品。

### 9.4 本地 AI 小模型与事件代理（1.0 内（D103），非 1.0；Pure A 轨道）

> 用户 2026-12-15 想法：Pure 集成**本地小模型**，在特定路径的新图片/文档变动时做识别/分类/打标；**路径限定、事件驱动、低资源、默认关、不联网、不进 TCB**。不是 1.0 承诺，**不改语言核心**；详见 Pure `08-本地AI小模型与事件代理.md`。

| 需要补的层 | 内容 | 归属 |
|---|---|---|
| FS 变化通知（A-API-01） | 目录/卷的 create/rename/move-in 事件；授权根白名单；去抖/过滤/去重；无通知时仅显式扫描、不默认周期全盘扫 | **1.0 内（D103）host API**（**不在 1.0 host std**；24 章后续扩展） |
| 线程/定时器/有界队列 | 低优先级 worker；按需加载/空闲卸载；暂停/恢复；资源上限 | GL-08 扩展 + GL-04c |
| 模型运行时（C ABI） | 本地小模型推理库的 C ABI 绑定；Man 侧服务/包装；不新增 AI 关键字/张量类型 | GAP-10 + 1.0 内（D103；阶段后置） |
| allocator/内存上限 | 模型内存/索引缓存上限；不 overcommit；超限停 AI 不拖系统 | GL-08/GAP-17 |
| 服务/IPC/权限 | AI 服务用户态；只拿授权路径读 + AI 卷/索引写；无网络能力；不进 TCB | 24 章 + Pure 08 |
| 模型槽/硬件档 | 固定槽位（image-classify/doc-classify/assistant）；manifest（任务/格式/算子/资源/许可/hash/版本）；导入校验/未签名警告/回滚；双层模型（小任务默认 + 4B/8B 可选）；S/M/L 硬件档 | 1.0 内（D103；阶段后置） + Pure 08 §7 |
| 安全/残余风险 | 开源=可审计≠绝对安全；路径逃逸/解析器/模型/提示注入/资源耗尽负例；不执行模型代码；不宣称绝对安全/100% 准确 | 1.0 内（D103）+ Pure 08 §6.1 |
| 可观测/配额 | CPU/内存/队列/暂停/错误计数；**空闲/事件/峰值/长期平均四口径**；本地日志；无遥测 | 1.0 内（D103；阶段后置） |

**边界**：AI 是用户态服务，不进内核；**不加 `model`/`tensor` 关键字、不改编译器核心**；A0–A4（A1a/A1b/A1c）为可选产品门（默认关），不阻塞 Gate-L/P1–P5；A3 GPU 依赖 guest/直通或后续 FFI；A1a CPU 路径不依赖 GPU；**4B/8B 默认关、不是低占用默认；开源≠绝对安全**。

### 9.5 多语言运行时区（1.0 内（D103），非 1.0；Pure MR 轨道/RZ）

> 用户 2026-12-15 明确：**不在 Man 语言核心/编译器内置其他语言**；而是让 Pure 能安装语言运行时并被应用/游戏调用。详见 Pure `10-多语言运行时区.md`；19 D85。

| 需要补的层 | 内容 | 归属 |
|---|---|---|
| C ABI/FFI、回调、符号导出/导入 | Man 调 C 库/被 C 调；运行时 C API；C++/COM 用 C shim/适配 | GAP-10 + 1.0 内（D103）强化（G8 扩展） |
| 动态加载/原生链接 | 运行时加载、版本化库、符号解析；不建全局 DLL 搜索/PATH | GAP-10 + 1.0 内（D103）host API |
| 线程/TLS/原子/同步 | 运行时线程/GC/JIT 线程；TLS；事件循环 | GL-04c + 23 章 + 1.0 内扩展（D103） |
| JIT/可执行内存 | W^X/能力化；按 provider 授权/审计；只在运行时沙箱；**不进内核** | 1.0 内（D103）Host API（安全审计） |
| FS/网络/时间/事件 | 文件门户/配额、网络能力/取消、事件/定时器/看门狗 | GL-08 + 1.0 内扩展（D103） |
| UI/GPU/音频/输入 | 窗口/合成器、2D Canvas、GPU（U4/可选）、音频/输入/剪贴板/通知 | UI 规划 + Pure Host API |
| 进程/服务/沙箱 | runtime 进程/沙箱、能力、配额、崩溃隔离、更新/回滚 | Pure 10（MR 轨道） |
| 供应链/许可 | 签名/hash/SBOM/许可/版本；不全局安装 | 1.0 内（D103；阶段后置） |
| 运行时提供者 | hosted/embedded/WASM/VM-backed；VM 显式标注 | Pure 10 + MR0–MR4 |

**边界**：**不改 Man 语言核心、不加 per-language 关键字、不把 POSIX/Win32/COM/注册表放进语言/内核**；Host API 是通用能力，不解释语言语义；运行时区可选、用户态、不进 TCB、无全局 PATH/注册表；**MR 属 P4 后/1.0 内（D103；阶段后置），不进 Gate-L/Gate-S/P1–P4，不阻塞 P1–P5**；不承诺全语言/现有应用/反作弊/DRM；**MR0–MR1/MR3 不依赖 VM；MR2 才需要 VM**。

---

## 10. 开放问题（OQ-24-##）

> 编号按本章属地（24 章）；若要进 19 章总表，按 D42 转 `OQ-U-##` 登记，不重编号本章。

| ID | 问题 | 选项 | 建议 | 影响章 |
|---|---|---|---|---|
| **OQ-24-01** | host std 错误模型：统一 `io::Error` 还是每 API 专用枚举？ | A 统一 `io::Error{kind,code}`（无堆）；B 每模块专用 | A（可组合、无堆、可比较） | 13/24 |
| **OQ-24-02** | 规划 crate/包命名与分工：`l-core`/`l-alloc`/`l-std` 与 `lib/*.mans` 谁是权威实现？ | A Rust 实现；B `.mans` 实现、Rust 只做胶水；C 双轨到自举 | B（D75：std 用 Man 写）；命名进 16 章 OQ-16-01 | 13/16/17 |
| **OQ-24-03** | 线程模型：1:1 OS 线程还是 green thread？`join` 返回与 panic 交互 | A 1:1（host）；B green；C 两套 | A 先做；`Send`/`Sync` 以 23 章为准 | 23/24 |
| **OQ-24-04** | 时间 API：只给单调钟还是同时给墙钟？`Duration` 溢出策略 | A 单调钟 + 1.0 内（D103）墙钟；B 两者；C 只墙钟 | A；溢出 panic（与 D70 一致） | 13/23/24 |
| **OQ-24-05** | `PlatformSpec` 来源与优先级（编译器 triple 表 / target 包 `target.json` / `mans.toml`，冲突谁优先）；UEFI 这类"有 fs/console/time 但无进程/线程"的目标是能力子集还是单独层？ | A 编译器权威、target 包只能收紧，能力子集；B target 包权威；C 源码声明/单独 uefi 层 | A（防伪造；矩阵已按能力表达）；冲突报 `E-PLATFORM-SPEC-CONFLICT` | 12/14/24 |
| **OQ-24-06** | freestanding 分配器注入形式：`#[global_allocator]` 静态 vs `#[entry]` 传参 `Region`；多 Region 如何选 | A 静态；B 进入点注入；C 两者 | A 做默认，B 做内核 `Region`（并存由 13 章定） | 13/24 |
| **OQ-24-07** | C 回调 ABI 何时进当前 1.0：函数指针类型 + 上下文指针；与 `dyn Fn` 的关系 | A 1.0 内（D103）随 GAP-10；B 当前 1.0（GL-11h）；C 不做 | **B（D88 GL-11h 当前 1.0 必过）**；`dyn Fn` 不能替代 C 回调 | 07/12/24 |
| **OQ-24-08** | OS 字符串/路径与 Unicode 版本：`Path`/`OsStr` 表示；Unicode 表版本；是否做 NFC | A `Path` 不透明 + `to_str` 失败；B 强制 UTF-8；C 字节串 | A；版本随工具链并在 04 章写清（GAP-08）；不隐式 NFC | 04/06/24 |

---

## 11. 交叉引用

| 章 | 关系 |
|---|---|
| **01** 定位/不变量 | S1（不依赖 libc）、S7（C ABI 稳定）、S9（编译器代管内存）、INV-04/06/07/09、C-02、§4.3 四条要求（D73/D75） |
| **02** 执行模型 | §4.3 内存区域（栈/静态/堆/Region/MMIO）、§7 四产品边界（本章不写 UI/驱动） |
| **12** 代码生成/ABI/目标 | §12.3.4 C ABI、§12.4.3 符号表、§12.3.6 `TargetSpec`、§12.4.4 Tier 矩阵；`PlatformSpec` 是 `TargetSpec` 的能力投影 |
| **13** 运行时/core/std | §13.3.1 分层、§13.3.2 默认 no_std、§13.3.3 无 libc 边界、§13.3.5 分配、§13.3.6 panic、§13.6.2 目标布局 |
| **14** 工具链/安装 | §3.8.4 `MAN_STD`/`env --json`、§3.9.5 full 包、§3.9.6 target 包、§3.9.8 doctor D3；§4.3 环境变量表 |
| **17** 路线图/Gate | L8（std 集合/字符串）、L9.5（GL-04a..f）、**GL-08 平台契约 + GL-09 地基硬化（24 章）**、Gate-L 与 1.0 门（§3.6.2）；D72 串行 |
| **22** GAP 台账 | **GAP-20/GAP-23（本章即规范正文）** + GAP-06/10/11/17（本章要求）+ GAP-01/02/18（已关闭）/GAP-03/07/12/16（相邻）；§1 承诺-前置表 |
| **23** 并发/内存模型/ISR 契约 | 线程 API 语义（数据竞争/happens-before/ISR 借用/`Send`/`Sync`）；本章只给 `has_threads` 与 API 形状 |
| 07/11/15/16/18/19 | 07 包/可见性；11 失败三分类；15 四层验证；16 crate 映射；18 诊断码单一源（`E-PLATFORM-*` 须登记）；19 D73–D75/D69 |

### 5.8 D103：全部设计清单项纳入 1.0（2026-12-22 用户决定）

- D102 的 7 类排除项（宏/L10、GPU/NPU/加速器、原生游戏/W2、P5/W3、完整 U5、GAP-26、原后-BOMB 长尾/非产品线）**全部纳入 1.0**；无排除项；1.0 完整交付 = Gate-L + 全部设计清单项；主线先、其他后；D72 阶段不变；BOMB-01 既有清单不变。
- 硬平台/硬件边界保留：8/16 位、XT/AT、macOS host/target（**Xtensa 由 D109 改为 Tier 3 规划，不改变当前 Tier/未实现前不宣称支持**）、Windows 内核驱动/反作弊、WebView/Electron、C++ ABI/动态加载；通用宏/L10 纳入 1.0 但作为 L10 层、不塞入语言核心。
- C ABI/WASM/RZ/VM 不变；详见 19 §4.26。

---

