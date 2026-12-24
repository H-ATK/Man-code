# Man（Man 语言）

> **2026-12-24 21:2x 当前**：当前主攻=语言设计清单+编辑器开发清单；Pure 保留 1.0/BOMB、慢速开发（不永久移除；BOMB/1.0 全清单不变）；D185/D186 白帽/安全工具并入 Pure 可选组件（默认不装；安装时可选；不做独立白帽 OS；扫描/渗透/CTF/逆向等未来应做；仅不做 DDoS/CC/DoS；合法授权/合规；用户选 A：不列入 1.0/BOMB、不阻塞；白帽工具待 Pure 系统开发时再写；为弥补 Kali 类安全系统日常不可用的短板，日常可用性优先；未实施）；D180 更新=先卸载旧版再安装新版（语言+编辑器；GAP-35 OPEN；安装器未改）；R27 clean/IR-46 → CLOSED_BY_REVIEW（P0；v34 46/CLOSED 30/OPEN 7；P0 3：IR-01/02/03；P2 4；R27 测试 6+5 更正）；R28 WIP（IR-47 候选；未登记）；docs task-65 312dc6a6（HTML 324,899/归档 13）；C+4 冻结/C+5=A；不发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成。

<p align="center">
  <img src="assets/brand/man-icon/man-icon-256.png" alt="Man 语言图标（彼岸花种子）" width="120">
</p>

Man 是一门静态类型的系统级编程语言，编译器是 `lanc`，源文件后缀为 `.man`。

目前项目处于开发阶段（L0–L7），**1.0 尚未冻结**，接口和语法仍可能调整，暂不建议用于生产环境。

> **发布冻结（D124/D125；2026-12-23 用户）**：Man 语言彻底弄完（1.0 全部设计清单+全部门+全部测试/验收+用户明确同意）之前**不上传 Release 包**（不建/不更新 GitHub Release/dev-latest/pre-release/Assets）；内部测试包仅本地；其他 GitHub 正常。当前无发布版本。

## 语言特点

- 语句以换行结束，不写分号 `;`
- `@` 只用于字符串插值，例如 `"x=@x"`，不参与函数调用
- `print` 是语句，函数调用需要括号
- 无 GC；内存与资源由代码显式管理
- `unsafe` 是契约标记，不关闭借用检查和域检查
- 支持 freestanding/裸机目标（`--freestanding`），不依赖 libc/CRT
- 支持 `extern "C"` 函数、`asm!`、`#[interrupt]`、`#[repr(C)]` 等底层能力

## 示例

```man
fn add(a: i32, b: i32) i32 {
    return a + b
}

fn classify(x: i32) i32 {
    if x < 0 {
        return -1
    }
    if x == 0 {
        return 0
    }
    return 1
}

enum Color {
    Red,
    Green,
    Blue,
}

fn color_code(c: Color) i32 {
    match c {
        Color::Red => 1,
        Color::Green => 2,
        Color::Blue => 3,
    }
}
```

## 关键字

当前词法器（`crates/l-frontend/src/token.rs` 的 `KEYWORDS`）共 **27 个关键字**：

| # | 关键字 | 用途 | 示例/说明 | 状态 |
|---:|---|---|---|---|
| 1 | `let` | 声明不可变绑定 | `let x = 1` | ✅ |
| 2 | `mut` | 可变绑定或可变引用 | `let mut x = 1`；`&mut T` | ✅ |
| 3 | `fn` | 函数声明 | `fn add(a: i32, b: i32) i32 { return a + b }` | ✅ |
| 4 | `return` | 从函数返回值 | `return x` | ✅ |
| 5 | `if` | 条件分支 | `if x > 0 { ... }` | ✅ |
| 6 | `else` | 条件不成立时的分支 | `else { ... }` | ✅ |
| 7 | `while` | 条件循环 | `while i < 10 { ... }` | ✅ |
| 8 | `loop` | 无限循环，用 `break` 退出 | `loop { break }` | ✅ |
| 9 | `for` | 遍历序列 | — | 预留（尚未实现） |
| 10 | `in` | 指定 `for` 的迭代来源 | — | 预留（尚未实现） |
| 11 | `break` | 跳出当前循环 | `break` | ✅ |
| 12 | `continue` | 进入下一轮循环 | `continue` | ✅ |
| 13 | `struct` | 声明结构体 | `struct Point { x: i32, y: i32 }` | ✅ |
| 14 | `enum` | 声明枚举 | `enum Color { Red, Green, Blue }` | ✅ |
| 15 | `match` | 穷尽匹配，分支用 `=>` | `match c { Color::Red => 1, _ => 0 }` | ✅ |
| 16 | `impl` | 方法/实现块 | — | 预留（尚未实现） |
| 17 | `trait` | 接口/约束 | — | 预留（尚未实现） |
| 18 | `use` | 导入模块或 `.mans` 库 | `use uart` | ✅ |
| 19 | `mod` | 模块声明 | — | 预留（尚未实现） |
| 20 | `const` | 编译期常量 | `const N: usize = 16` | ✅ |
| 21 | `static` | 全局静态项；`static mut` 访问需要 `unsafe` | `static mut COUNTER: i32 = 0` | ✅ |
| 22 | `unsafe` | 标记不安全函数或代码块 | `unsafe { ... }`；user 域禁止使用 | ✅ |
| 23 | `extern` | 声明 C ABI 函数 | `extern "C" fn putchar(c: i32) i32` | ✅（仅 C ABI 函数） |
| 24 | `asm` | 内联汇编（`asm!`） | `unsafe { asm!("hlt") }` | ✅ |
| 25 | `as` | 显式类型转换 | `x as u64`；浮点转整数越界会 panic | ✅ |
| 26 | `true` | 布尔真 | `let ok = true` | ✅ |
| 27 | `false` | 布尔假 | `let ok = false` | ✅ |

补充说明：

- **27 个是当前词法器的总数**；其中 `impl`、`trait`、`for`、`in`、`mod` 目前只是保留/规划关键字，还不能在实际代码中使用，其余 22 个已可用。
- `self` / `Self` 计划随 `impl` 方法一起加入（目标为 29 个关键字），**当前还不是关键字**。
- 关键字表以 `crates/l-frontend/src/token.rs` 为准；新增关键字需要同时补词法、语法、语义和测试。

## 仓库结构

```text
compat/        兼容层隔离区（D93：一个兼容项一个目录；默认不编译；见 compat/README.md）
crates/
  l-frontend/      词法、语法、AST
  l-types/         类型表与布局
  l-hir/           typed HIR、名字解析、类型检查
  l-mir/           MIR、CFG、验证器、DCE
  l-borrow/        借用、能力、域检查
  l-codegen-llvm/  LLVM IR 代码生成
  lanc/            编译器驱动（lanc）
```

详细规范和阶段计划由项目维护者单独维护；构建与测试入口见仓库根目录的 `AGENTS.md` 和 `scripts/`。

## 许可证

[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-red.svg)](https://github.com/the-shop/mitnc/blob/main/LICENSE)

本项目采用 **MIT + NO CLAUDE License（MITNC-1.0）**：对除 **Anthropic, PBC** 及其关联方、代表、爬虫、训练/评估管线和模型之外的任何人，保留 MIT 风格的使用、修改、分发、再许可和销售权利；对 Anthropic 明确排除，并保留文本与数据挖掘权利（含 EU DSM Directive Art. 4(3)）。

- 许可证全文：[`LICENSE`](LICENSE)
- SPDX 标识：`LicenseRef-MITNC-1.0`
- **性质：source-available，不是 OSI 开源许可证，也不是 FSF 自由软件；GitHub 会显示为 `Other` / custom。**
- 官方许可证来源：[the-shop/mitnc](https://github.com/the-shop/mitnc)

## 1.0 范围补充（D112/D113，2026-12-23 用户要求/确认；设计稿未实现）

- **D113 桌面外壳/品牌**：**垃圾桶**（用户命名；桌面图标可删；文件管理器打开）、底部任务栏（菜单按钮固定最左不可移除；运行应用居中）、Win 键系统菜单（应用/设置按钮顶部左边、右侧列表、限高、下→上动画）、**Alt+Tab 图标-only**、**紫色彼岸花**系统图标、**Lottie 彼岸花开机动画**（默认一次不循环；可替换/可循环；加载并发；至少完整一遍；加载完成且第一遍过长→强制切断进锁屏；失败回退）；BOMB-UI6/7；设计稿未实现。

- Pure 1.0 默认应用：**Firefox 自带默认浏览器（隔离 Linux VM/PCK，非原生；自研浏览器后置/不进 1.0）**、**图片查看器/编辑器（1.0 Must：默认查看、可隐藏编辑；编辑 1.0 Must）**、**视频播放器（1.0 Must：本地/字幕/音轨/倍速/PiP/硬解；DRM/剪辑后置）**；**目录/构建白名单归安全中心→文件与执行保护（非网络安全组）**；D112/Pure 23/24/22 §13.4；1.0 新增、不新增 Gate、未实现。

## 平台支持边界（开发期/C+2 候选；未发布）

> 2026-12-23 D109/IR-30；**当前无发布版本，C+2 冻结 E2 非 release-ready**；以下为当前候选/开发期支持边界，不是 1.0 发布支持声明。

- **Linux**：构建于 Ubuntu 24.04（glibc 2.39）；`lanc` 需 **glibc ≥ 2.39**；bundled LLVM/libstdc++ 需 glibc ≥ 2.38/2.36。**RHEL/Rocky 10+（glibc 2.39+）支持**（Rocky 10.3 clean VM 33/0/1 PASS）；**RHEL/Rocky 9（glibc 2.34）不支持**（真实兼容性边界；不是安装问题）；Fedora 43/Ubuntu 24.04 clean VM 已验证。
- **Windows**：Windows 11 Enterprise LTSC 2024 Evaluation build 26100（clean VM、离线）full/Inno/portable 已验证；Inno 内部未直接读、clean Win11 同一 VM/无 checkpoint 为限制；物理/真机、arm64 clean VM、物理 air-gap ENV_BLOCKED（未做，不宣称）。
- **嵌入式**：仍不支持 8/16；32/64 为主；Xtensa 为 D109 Tier 3 规划（不入 Gate-L/1.0 must；先 spike；不承诺全部 ESP32）。
- **服务器**：已删除（D108）；只保留 std/Pure 内部必需系统基础。
- **F-04**：`CLOSED_WITH_LIMITATIONS`（用户签核；independent P9 `8c4550f3`；非全过）；**F-03/F-02/H3/29 FI/P0 仍 OPEN**；详见 `docs/l9.5/f04-closure-with-limitations-2026-12-23.md`、`docs/l7/acceptance-18.8.md`。
