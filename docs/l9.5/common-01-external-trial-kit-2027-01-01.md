# 外部试用准备包（COMMON-01 外部试用 / 反馈入口；2027-01-01；B7；**准备稿，未对外邀请/发布**）

> **这是什么**：为外部试用者准备的现状说明、试用步骤、已知限制、反馈问题清单与隐私说明；配套 GitHub issue 表单 `.github/ISSUE_TEMPLATE/trial-feedback.yml`。
> **这不是什么**：**不是发布公告/邀请函/市场宣传**；本文件不主动发帖、不邀请、不发布二进制/tag/Release；**COMMON-01-4（实际使用）仍 ⬜ 未达成**，需要真实外部用户按文档复现/使用后的反馈；**本文件本身不构成外部用户/市场证据**。
> **D519 后置（用户 2027-01-01）**：整个语言设计清单全部写完再搞试用——本文件仅草稿保留、不激活/不公开/不邀请/不填外部用户证据；COMMON-01-4 仍 ⬜。
> **依据/时点**：用户 2027-01-01“直接开”（D518）；`规划清单/Man三环Gate清单.md` §0.1 COMMON-01-1..5；`docs/l9.5/common-01-evidence-2027-01-01.md`（B6/B9）；快照 **HEAD `5224c77f0`（B8 后；OQ-U-05 位域 S1–S6 已落、未收口；GL-05 文档已同步到 S1–S6/教程 v0.3.6）**；以仓库最新提交/文档为准。**不关 COMMON-01、不代签、不称 clean/1.0/已发布。**

## 0. 一句话给试用者

**Man 语言还在开发中：Gate-L NOT_PASSED、1.0 未完成、没有正式 Release/二进制、不承诺生产可用；当前可做的是“源码/文档审阅 + 在具备环境时从源码构建并试跑示例 + 反馈问题”。** 许可为 **MITNC-1.0（source-available，非 OSI/FSF 开源；排除 Anthropic/Claude）**；Pure 暂搁置、不在本次试用范围。

## 1. 当前现状与边界（先读，避免误解）

| 项 | 现状（2027-01-01 快照；以最新仓库为准） |
|---|---|
| Gate-L | **NOT_PASSED**；GL-05/06/07 = 1/3（仅 GL-07 CLOSED F1）；GL-04a/04c 未完成；GAP-03/07/25、IR-83 **OPEN**；GL-04b 用户泛型 S1–S5 已落、S6 规范回填已提交，**是否收口由 Lead/验收（不写关闭）**；GAP-05/28 仍开 |
| 1.0 / 发布 | **1.0 未完成；无正式发布版本（NO_RELEASED_VERSION）；无 Release/公开二进制/安装包；不 tag/不上传**；C+4 冻结/DEFERRED；发布仅用户决定 |
| 许可 | **MITNC-1.0（MIT + NO CLAUDE；SPDX `LicenseRef-MITNC-1.0`）**：source-available，**不是 OSI 开源/FSF 自由软件**；除 Anthropic/Claude 等排除方外可商用+公开源码；**Pure 恢复时计划 PolyForm Noncommercial 1.0.0 + 反 Anthropic/Claude（当前 LICENSE 不改、当前未生效）**；Man-App 暂搁置、私有、未建仓；Pure 系统私有、暂搁置（不在本次试用范围） |
| 公开范围 | 9 仓公开（Man-code、编辑器、三 UI、四驱动；D507）；Pure 系统私有；**编辑器/UI/驱动当前以文档/契约为主（Gate-E 前 HOLD / post-Gate-E / Pure 搁置）**，当前可试用的主要是**语言 + 文档 + 示例 + 工具链**；不要期望完整 IDE/OS/驱动/应用 |
| 语言实现进度（用户可感知） | 教程 **v0.3.6**（B8 `5224c77f0` 已同步 OQ-U-05 位域 **S1–S6**；含 §2.8 布局、§6.1 位域 S1–S6 与完整示例、§8.4/8.4.1 用户泛型 + OQ-U-06 const 泛型 v1、§12B B10–B13 逐轮摘要）；参考手册 01–13 草稿；**OQ-U-05 位域：S1–S6 已落、未收口（S6 `2725a829d` 规范回填 + const 泛型位宽；`bitfields` 14 tests；GAP-28/GL-11a 仍 OPEN、GL-05 未关）——位域按开发中特性对待，不要当稳定/完整功能**；B10–B13 仅台账同步、未重跑/未独立复核；`mod` 未实现；无完整 std/线程/SMP/async；`Rc/Arc/Cell/RefCell/MaybeUninit/CStr/log/fmt::write` ⬜；LSP/DAP 为子集（GL-11e 进行中）；完整列表见教程 §12、参考手册 01–13、`19-complete-list.md` |
| 平台（D398，D518 定案） | 见 §5；**GL-01/GL-10 仍未过（最终验证仍需跑）**；不称 clean；不构成发布支持声明 |
| 外部使用/审计 | **无外部用户/市场证据（COMMON-01-4 ⬜）；外部人工审计/第三方审计待；运行态无遥测抓包观察（verify-runtime 内部有界任务）**；本 kit 是准备稿，尚无真实外部试用结果 |

## 2. 当前可以做什么（试用范围）

| 轨道 | 可以做什么（当前） | 前置/说明 |
|---|---|---|
| **A. 文档审阅/试读（无需构建）** | 按教程从 §1 读到 §11/§12B；对照参考手册 01–13、示例集 14、不变量 15、完整清单 19；检查“能否只读文档写代码”、例子/预期/错误/坑是否清楚、状态标注是否诚实；报告错误/歧义/缺失/过期 | 只需要读仓库文档；**这是当前最稳妥的试用入口**；不要求本地有 `lanc` |
| **B. 从源码构建（如环境具备）** | 公开仓库取源码；按仓库根 `AGENTS.md`、`scripts/`、`Cargo.toml` 的开发期入口构建 `lanc`（例如 `cargo build -p lanc` 之类的入口，**以仓库实际文档/环境为准**；本 kit 未在外部全新环境验证）；记录 `git rev-parse HEAD`、Rust/LLVM 版本、命令/日志 | **无 Release/一键安装包**；当前构建入口是开发期入口，不是 polished quickstart；需要 Rust 工具链与 LLVM 23.1.7/ld.lld/clang 等（详见 README/AGENTS/`docs/l7`）；**外部全新环境一次构建成功不作保证**；失败也是有效反馈 |
| **C. 试跑示例/校验（如已有本地 `lanc` 构建）** | `lanc --version`；`lanc --check/--run` 示例集（`docs/manual/examples/`）；`lanc test docs/manual/examples/16-tests.man`；`lanc audit unsafe docs/manual/examples/17-unsafe-pointer.man`；`lanc fmt --check`/`lanc doc`；如环境有 PowerShell，可跑 `scripts/manual-verify.ps1`（历史 34/34）、`manual-tutorial-check.ps1`（历史 14/14）、`manual-reference-check.ps1`（历史 17/17）；可选 QEMU x86_64：`scripts/manual-qemu-verify.ps1`（历史 8/8） | 预期结果是**内部历史快照**（2027-01-01）；外部环境/构建不同可能有差异——**差异请报告**；QEMU 仅目标机，不等于真机/arm64/干净 VM；不要求你装 QEMU；如无构建可只做 A |
| **D. 边界/平台/许可审阅** | 对照 §1/§5 检查文档诚实性；如环境满足 D398 平台，可按教程/工具链试运行并反馈；报告许可证/来源/隐私/平台描述不清处 | 不要求你自备所有平台；没有环境就在反馈里写明“未测/ENV” |

**当前不能做/不要期待**：下载正式安装包/Release/tag；生产环境使用；完整 IDE/编辑器/三 UI/四驱动/Pure；完整标准库/线程/async/web/数据库；完整 DAP/LSP；任意 Rust/C 代码直接迁移；位域/泛型/const 泛型的所有形态；无签名/公证的发布物；官方 SLA/付费支持。**不要把示例/预期输出当作生产保证。**

## 3. 试用步骤（从零到反馈；按你选的轨道做 A–D，不必全做）

1. **先读边界**：本文件 §1/§5 + `README.md` + `docs/manual/README.md`（尤其 §45–§47 的状态/证据/未做）+ `docs/manual/15-不变量清单.md`。确认你接受：开发期、无发布、不承诺生产可用、非 OSI。
2. **记录环境**：OS/版本/架构；`git rev-parse HEAD`（源码）；`lanc --version` 输出（如已构建）；LLVM/QEMU/PowerShell 版本（相关时）；构建方式（源码/本地构建；无发布包）。**不要贴主机名/用户名/密钥；日志先脱敏。**
3. **文档轨道（A）**：按 `docs/manual/00-零基础教程.md` 的 §1→§2→§3→§4→§5→§6→§7→§8（含 §8.4.1）→§9→§10→§11→§12/§12B 试读；遇到“按文档做不出来/看不懂/和代码不一致/预期输出对不上”，记录**章节/行号、你做了什么、期望、实际**。参考手册 `01`–`13`、示例集 `14`、不变量 `15`、完整清单 `19` 可交叉核对。
4. **构建轨道（B，可选）**：取源码；按 `AGENTS.md`/`scripts/`/`Cargo.toml` 的入口构建；记录命令、exit code、stderr/stdout 关键段；失败时附完整首错与最后 30 行、环境、是否有 LLVM/LLD/clang。不要为“必须成功”而强行跳过错误或使用不明二进制。
5. **示例轨道（C，可选）**：最小 smoke（见下），再按兴趣试 `docs/manual/examples/` 正例/负例、`lanc test`、`audit`、QEMU UART（如环境有 QEMU x86_64）。每一步记录命令/预期/实际/exit code；**与教程/示例头注释/`examples.json` 的预期对比**。
6. **边界/平台轨道（D，可选）**：按 §5 D398 口径核对你的平台；如不在通过列表（Rocky 9.9、Debian 12 占位、arm64/物理/air-gap ENV 等），如实写“ENV/未测”，不要伪造通过。
7. **反馈**：用 GitHub issue 表单 `trial-feedback`（`.github/ISSUE_TEMPLATE/trial-feedback.yml`）；按 §6 问题清单填；**先脱敏**；说明是否愿意公开、联系方式可选。不要贴密钥/个人数据/未公开第三方资料/安全利用细节。
8. **不要做的事**：不要以本 kit 名义发帖/邀请/发布；不要要求我们提供未发布二进制；不要把内部证据/路径/私密信息贴到公开 issue；不要用生产数据试用。

**最小 smoke（如已有本地 `lanc`；历史预期，供对照）**：

```text
lanc --version
lanc --check docs/manual/examples/01-hello.man
lanc --run docs/manual/examples/01-hello.man          # 预期 stdout: Hello, Man! No.1；exit 0
lanc --check docs/manual/examples/03-control-flow.man
lanc --run docs/manual/examples/03-control-flow.man  # 预期: grade=2 sum=10 range_sum=6 label=20
lanc test docs/manual/examples/16-tests.man            # 预期: 2 passed
lanc audit unsafe docs/manual/examples/17-unsafe-pointer.man
```

- 更多示例：`docs/manual/examples/examples.json`（19 正例 + 15 负例；历史 34/34）与第 14 章说明；QEMU UART：教程 §11 / `examples/qemu/uart.man` → 历史串口 `BLM`（需 QEMU x86_64；非真机；本轮未重跑）。
- 没有 `lanc` 时直接做文档轨道（A）；**不要把“没有二进制”写成产品失败**；如实描述“仅文档审阅/未能构建（原因）”。

## 4. 已知限制（试用前必读；详细见教程 §12、参考手册 01–13、`19`、`15`）

- **状态**：Gate-L NOT_PASSED；1.0 未完成；无 Release/二进制；不承诺生产可用/安全认证；外部审计待；`COMMON-01-4` ⬜。
- **语言**：无 `mod`/`pub`；`use` 子集；无完整 std（文件/进程/线程/时间/网络/Unicode）；无 `Rc/Arc/Cell/RefCell/MaybeUninit/CStr/log/fmt::write/c"..."`；`Vec/String/Box/HashMap` 为子集（`HashMap` 仅 `<i64,i64>`；`Vec` 下标限 Copy/纯数据等）；无 async/线程/SMP 完整模型；无用户 `Drop` trait/panic=abort 完整清理；无生命周期参数/返回引用多被保守拒；无 `#[derive]`/`#[cfg]`/用户宏；用户泛型 S1–S6 未收口（隐式推断/方法级泛型/泛型 trait 声明/用户 trait bound/coherence/`Vec`·`Map` dogfood/LSP 等未做）；const 泛型仅 v1（仅 `usize`/显式实参/`+ - * / %`、无默认值/推断）；**位域 OQ-U-05：S1–S6 已落、未收口（S6 `2725a829d` 规范回填 + const 泛型位宽；布局/读写 RMW/构造/复合赋值/泛型/packed/align 可用；`const`/`static` 初始化中位域构造、`Volatile/Mmio/Cap` 含位域等边界显式拒绝；取址/借用/`offset_of` 拒绝；GAP-28/GL-11a 仍 OPEN、GL-05 未关；B8 已同步 GL-05 文档到 S1–S6/教程 v0.3.6；勿把位域当稳定/完整功能）**；B10–B13 只按台账同步、未重跑，边界见教程 §12B/15 §15.8（IR-83 OPEN）。
- **工具链/调试**：`lanc test`/`fmt`/`doc`/`audit`/`edit`/`doctor`/`env`/`target`/`pkg` 为已实现子集；`pkg` 仅 lock/verify（无 `.manpkg`/registry/包管理器）；`lsp`/`dap` 是子集（DAP Windows x64 局部；GL-11e 进行中；多帧/完整 DWARF/跨平台/裸机等未全）；无 `lanc install`/`component`/`migrate`/`toolchain`/`lancup`；`target` 仅登记/离线装包，不是完整交叉工具链。
- **平台（D398）**：见 §5；QEMU 仅 x86_64 目标机；真机/arm64/物理/air-gap 多数 ENV_BLOCKED；`--run` 在部分 clean VM 因 host crt/gcc 前置受限（历史 task-168 NOTE；`--check` PASS）；Ubuntu strict air-gap 未完成；Debian 12 占位。
- **文档**：教程 v0.3.6 是 2027-01-01 快照（B8 `5224c77f0` 已同步 OQ-U-05 S1–S6；GAP-28/GL-11a 仍 OPEN、GL-05 未关）；参考手册 01–13 为草稿 v0.1；完整清单 19 的 §7 特性快照是手工摘要（非源码枚举；104 诊断码等生成表除外）；OQ-U-05 S1–S6 已同步（S6 `2725a829d` 规范回填 + const 泛型位宽）；B10–B13 台账未经本线重跑；旧证据/旧版文档为历史，不代表当前。
- **外部使用/审计**：无外部用户/市场采用证据；无第三方审计；无运行态抓包/无遥测的完整观察（内部 verify-runtime 有界任务另做；本 kit 不宣称已做）；无签名发布物；无付费/账号/店铺/广告。
- **其他**：编辑器/三 UI/四驱动/Pure 当前无完整产品实现（文档/契约阶段；HOLD/post-Gate-E/Pure 搁置）；不要按 UI/IDE/OS 预期试用。

## 5. D398 平台口径（D518 定案；2027-01-01）

按 `设计文档/19` D518/AGENTS 当前口径（**D398 已按用户“直接开”定案；GL-01/GL-10 仍未过，最终验证仍需跑；不称 clean；不构成 1.0 发布支持声明**）：

- **`lanc` 本体 = musl static-pie**：无 NEEDED/无 PT_INTERP/无 glibc 动态依赖；**不要写“lanc 本体最低 glibc ≥2.38/≥2.39”**。
- **完整工具链最低 glibc ≥ 2.38**（捆绑的 clang/ld.lld/llvm-as 等与 `libstdc++.so.6`/`libgcc_s.so.1` 的需求；以当前 bundle 实测为准）。
- **Rocky 9.9 / RHEL 9（glibc 2.34）：完整工具链不支持/整体不通过**（历史 52/10/3；仅 lanc/安装/rpm/回滚可运行，完整工具链 doctor/`--run` 不支持）。
- **Rocky 10.3（当前终稿 bundle）：PASS**（strict air-gap clean VM 历史 62/0/3；LLVM 23.1.7、doctor 0/0、`--check` PASS；tar/rpm/D180 回滚/残留通过；`--run` 因 host crt/gcc 为 NOTE/ENV；deb 未测）。
- **Ubuntu 24.04：通过**（clean VM deb 历史 32/0/2；**strict air-gap 尚未取得 PASS**，task-170 尝试 3 次：phase1 通过、phase2 no-net cloud-init 卡住，attempt2 26/6/2 占位符误报不计 PASS）。
- **Fedora 43：通过**（strict air-gap 历史 62/0/3）。
- **Debian 12：ENV/占位**（镜像 28,672 B 占位，未跑 deb；不伪造）。
- **旧 glibc 独立工具链：不做**（后续可选任务；当前不提供）。
- **其他**：Windows 11 clean VM（历史 full/Inno/portable）有 Lead 证据但带限制；**Windows 当前终稿 bundle clean VM/arm64、物理/真机、arm64 等 ENV_BLOCKED/未做**；不称 clean；正式发布前仍需最终验证。
- 官方细节/证据：`设计文档/19-当前有效决策速查.md` D518/D398；`README.md` 平台支持边界；`docs/l9.5/verify-task-168-rocky10-clean-vm-2026-12-28.md`、`verify-task-170-ubuntu-airgap-attempts-2026-12-28.md`、`verify-task-154-*`。

## 6. 反馈问题清单（issue 表单字段对应；可复制到正文）

1. **环境/commit**：OS+版本、架构、`git rev-parse HEAD`（若构建源码）、`lanc --version` 三行、构建方式（源码/本地；无 Release）、LLVM/ld.lld/clang 版本（相关时）、QEMU/PowerShell（相关时）；是否在 §5 D398 通过平台列表（Rocky 9.9/Debian 12/arm64/物理等请标 ENV）。
2. **你试了什么**：轨道 A/B/C/D；章节/示例/命令/文件；完整最小复现（可附 `.man` 片段/链接；**先脱敏**）。
3. **步骤**：按顺序写下命令/操作（尽量可直接重放；不要省略失败步骤）。
4. **期望**：你期望发生什么（引用教程/参考/示例/`examples.json` 的预期；或“按说明应可…”）。
5. **实际**：实际输出/错误码/诊断/行为；与期望的差异；是否可重复（一次/稳定）；是否尝试绕过及结果。
6. **日志/证据**：关键 stdout/stderr（首错/最后 30 行）、exit code、截图（可选）、诊断 JSON（`--diag-format json`）；**去掉用户名/主机名/绝对路径中的个人目录/令牌/密钥/第三方隐私**；大文件不必贴，给最小片段。
7. **文档问题**（如轨道 A）：文件/章节/行号、原句、问题类型（错误/过期/歧义/缺例/承诺过度/状态标注不准）、建议。
8. **平台/许可/隐私**（如相关）：D398 环境结果、许可理解（MITNC-1.0/source-available 非 OSI；Pure 例外计划）、是否看到任何意外联网/账号/收费/遥测迹象（源码级/运行态；未做抓包请写“未观察/未做”）。
9. **是否愿意公开**：愿意公开（脱敏后）/仅愿公开脱敏摘要/暂不愿公开（仅提交最小可公开信息）；**GitHub issue 默认公开；敏感细节不要贴；无保证私密渠道**。
10. **联系方式（可选）**：如愿意后续澄清可留（邮箱/其他）；可不填；不要贴无关个人数据。
11. **其他**：你希望优先修/补什么；是否愿意参与后续试用轮次（可选）。

**安全/敏感问题**：不要在公开 issue 贴利用细节、密钥、令牌、个人数据或未公开第三方资料；先只描述影响面/复现条件摘要并请求维护者安排渠道（当前无正式 SECURITY.md/私密渠道保证；不虚构私密入口）。

## 7. 隐私 / 无遥测说明（只写源码级；不夸大）

- **产品源码层面（2027-01-01 只读复核；`common-01-evidence-2027-01-01.md` §2）**：`crates/`、`std/` 源码未发现网络/遥测/分析/账号/登录/付费/订阅/广告/抽成代码；直接依赖仅 `crates/man-lsp` 的 `serde_json`（原型；其余 path 内部 crate）；无服务端组件/账号系统/应用商店/支付。**这是源码级证据，不是运行态抓包/无网络证明。**
- **工具/脚本**：仓库内发布/验证/CI 脚本（如 `scripts/publish-artifacts.ps1`、`verify-f05-devlatest-audit.ps1`、Linux smoke 的 QEMU 内 `wget`）和编辑器/应用 UI/Pure 的 `publish-artifacts.ps1` 会显式联网（GitHub API/测试包下载）；它们是**开发/发布工具**，不是 `lanc` 运行时；需人工/CI 显式运行；本次试用不要求运行它们。
- **尚未做**：无运行态抓包/断网观察（FI-C02/C03 未执行）；无第三方隐私/安全审计；无“绝对无遥测”的独立证明；**不宣称运行态已验证**。内部 `verify-runtime` 有界观察另做；本 kit 只如实说明现状。
- **本试用包**：不收集、不代收任何数据；不需要注册/账号/登录/付费；没有遥测/分析 SDK；不要求提交个人信息；反馈仅通过你主动提交的 GitHub issue（GitHub 平台自身的隐私/数据处理规则适用，与本项目无关的部分请读 GitHub 政策）；联系方式可选。
- **公开性**：GitHub issue 默认公开；"是否愿意公开"仅供维护者分类，**不改变 issue 的公开性**；不愿公开的细节不要写进 issue（只给可公开摘要/最小复现）；如后续有私密渠道由维护者安排（当前不承诺）。
- **日志脱敏**：错误/日志可能包含本地路径/用户名/主机名/环境路径；请替换为 `<path>`/`<user>`/`<host>`；不要贴 API key/token/密码/私有仓库 URL/客户数据/未公开第三方代码；截图注意遮挡。
- **许可提示**：提交反馈/代码片段即表示你同意其可在 MITNC-1.0 / 项目文档改进范围内被维护者使用/引用（不要提交你无权授权的第三方材料）；反馈不构成付费/合同/SLA。

## 8. 试用范围外（不要在本轮期待/反馈为“应该可用”）

- 正式 Release/二进制/安装包/自动更新（当前无；D180 更新方式先卸载再装、GAP-35 OPEN；不发布）；
- 编辑器/三 UI/四驱动/Pure 实现（当前文档/契约/搁置；Gate-E 未开；不要按产品试用）；
- 完整 std/async/线程/SMP/网络/文件/进程/图形/Web/数据库/IDE 插件；
- 完整 LSP/DAP/调试器/性能验收/安全认证/第三方审计；
- 生产可用/数据安全/合规认证/签名发布物；付费支持/SLA；
- “市场用户按文档可复现”的结论：**需要真实外部试用者反馈 + 用户/Lead 判定；当前 COMMON-01-4 ⬜**。

## 9. 反馈之后（诚实说明）

- 反馈将作为**文档/工具/语言改进的输入**；本 kit 不承诺修复时限/路线图；不设工期；问题可能登记 `docs/l9.5/open-issues-2027-01-01.md` 或后续台账；安全/阻断问题由 Lead/维护者分级。
- **外部试用反馈本身不自动关闭 COMMON-01-4**；COMMON-01-4 需“外部用户按文档可复现/可用”的证据链，由 Lead/用户判定；本文件/issue 表单/内部 dogfood 不替代真实反馈；**当前仍 ⬜**。
- 本 kit 的发布/邀请/推广由用户/Lead 决定；**本文件不主动对外发帖/邀请/发布二进制/tag/Release**；COMMON-01 未关闭；Gate-L NOT_PASSED；1.0 未完成；不称 clean。

## 10. 配套文件/证据

- GitHub issue 表单：`.github/ISSUE_TEMPLATE/trial-feedback.yml`（环境/commit、步骤、期望、实际、日志/证据、是否愿意公开、联系方式可选；隐私/脱敏提示）。
- 现状/证据：`docs/l9.5/common-01-evidence-2027-01-01.md`（B6/B9；COMMON-01-1..5 逐项；B9 已更新位域状态为 B8 同步 S1–S6）；`docs/l9.5/common-01-evidence-2026-12-22.md`（历史，保留）；`docs/l9.5/gl-05-06-common-01-night-prep-2026-12-27.md` §5（可准备清单）；`docs/manual/README.md` §45–§48（教程/参考/清单状态/证据/未做）；教程 `00-零基础教程.md` v0.3.6；参考手册 `01`–`13`；`14-可运行示例集.md`；`15-不变量清单.md`；`19-complete-list.md`。
- 决策：`设计文档/19-当前有效决策速查.md` D505/D507/D518/D398；`AGENTS.md`/`HANDOFF.md`/`status/manifest.json` 当前状态；`docs/l9.5/parallel-docs-requests-2027-01-01.md`（本线请求/未做）。
- 本文件为 **B7 准备稿（2027-01-01）**：未对外发帖/邀请/发布；尚无真实外部试用结果；COMMON-01-4 ⬜；不关闭 COMMON-01；不代签；不称 clean/1.0/已发布。
