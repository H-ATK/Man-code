# Man 语言开发 · 交接文档（新窗口第一读）

> 写于 **2026-12-13 第 97 轮**（会话缓存快满，用户要求换窗口）。
> 开工顺序：**本文件 → `AGENTS.md` → `status/manifest.json` → `KNOWN_PITFALLS.md` → 桌面 `C:\Users\20823\Desktop\Man语言-待修清单.md`
> → 规范 `C:\Users\20823\Desktop\Man语言设计文档\README.md`**。
> 本文件是「当前真相」；`21-实测记录（第5轮）.md` 是历史实测；旧 `新语言设计路径.md` 只是历史基线。

---

## 0. 一句话现状（2026-12-14，第 129 轮收口）

- 代码基线 **`4553104`**（G8-0 第一刀：String/Vec/alloc 的 OOM 改为 panic；修 Vec<标量> Drop 非法 IR、for-each Vec move 误报；上轮 `fd04c56` = GL-04a 主体）。工作树**干净**。
- **`scripts\check.cmd` exit 0 / 1084 条测试**（第 131 轮已收口；H3/H1 压测为 `#[ignore]` 夜间用例，不计入门内数）。
- 并行会话已结束；此前 GL-04a WIP 已由本会话收口并提交。当前状态快照：`status/manifest.json`；**以后当前值只认它**，不要从 21 章历史数字里猜。
- **Gate 权威清单：C:\Users\20823\Desktop\Man三环Gate清单.md（v2，GL/GE/GS/COMMON-01 编号）**；Gate-L **未过**：GL-04a 部分完成，缺 **GL-04b..f、GL-08**、GL-05/06/07、GL-01；**COMMON-01 未签核**。GL-04a..f 计划 `docs/l9.5/implementation-plan.md`；**GL-08 执行计划 `docs/l9.5/gl-08-platform-contract-plan.md`**；GL-05/06/07 计划在 `docs/l7/`。
- **1.0 语义冻结已重开（D70）**：F-4 改为“默认所有优化级别检查”；**P0-26 已实现（第 127 轮）**。**唯一 1.0 门 = 17 章 §3.6.2 的 9 条**（不是各章自写）；安装/CI/Linux 未绿，**未发布**。
- **1.0 采用边界（D71）**：只承诺内核/驱动/裸机；应用/UI/通用库生态等 1.x；对外不写“通用语言/更好的 Rust”。
- **规划 v2（2026-12-14 大改）**：规范 **25 文件**（01–19 + **22 章 GAP-01..27** + **23 章 并发/内存模型/ISR** + **24 章 平台契约/host std** + README）；**GAP-01..27 全开**（GAP-01/02/03 是 P0 安全缺口）；Gate-L 新增 **GL-04f 语法人体工程学（GAP-19）**、**GL-08 平台契约（24 章；GAP-17/20）**、**GL-09 地基硬化门**、**GL-10 稳定性门（D81）**；三环清单 v2 增 **COMMON-01（开源/不圈钱/可复现/实际使用/诚实状态）**。**GL-08/GL-09/GL-10 未过不得开工编辑器/Pure。**
- **GAP-02 已关闭（第 134–138 轮，P0）**：读-写/移走冲突已查（`let m=&mut x; let y=x` 报 E-BORROW-CONFLICT）；`noalias`/`nonnull`/`dereferenceable` 默认关（`--param-attrs=on` 实验性）；`borrow_soundness.rs` 33 例反例 + 3 known-open + 3 正例。**未关闭**：路径敏感数据流（循环回边/分支 join）、经字段/解引用/下标读、`asm!` 操作数已补（第 135 轮）。
- **GAP-18 部分（第 139 轮，P1）**：freestanding `--kernel-only` ELF 符号审计进 CI（`llvm-nm -u` 空、`llvm-readelf -d` 无 NEEDED/.dynamic，x86_64+i386；`crates/lanc/tests/symbols.rs`）；12 章 §12.3.5.1 分开写"已保证/未保证"。**第 140 轮**：`_start` 打开 CR4.OSFXSR；ISR 用 fxsave/fxrstor 保存 x87/XMM（含 r12/ebx），IR + QEMU boot/interrupt 通过。**未关闭**：浮点 QEMU 专项往返、启动状态全量、嵌套/重入契约。
- **GAP-01 关闭（第 133 轮，P0）**：安全子集 5 类 UB 反例全部关闭——返回引用 `E-BORROW-ESCAPE`（保守）、引用算术 `E-REF-ARITH`、负移位 trap、返回型 panic handler `E-PANIC-HANDLER-RET`、越界既有检查；诊断码 84→87，5 条回归（含 QEMU 负移位 trap）。**GAP-02（借用覆盖 vs noalias）仍开，不得宣称"安全子集无 UB"。**
- **GL-09 进度（第 131 轮）**：GAP-18 第一刀——x86 `_start` 先 `cld` 再清 `.bss`、x86_64 裸机 `-mno-red-zone`（`clang`/boot image 共用）；回归 2 条。**未做**：符号审计自动化、ISR/并发。
- **规范目录审计（2026-12-14 第 131 轮）**：`Man语言设计文档\` **25 个 .md**（01–24 + README，无子目录/非 md）；README 索引 01–24 齐全、无缺号/重号；修正 README `D1–D72→D1–D81`/`GAP 26→27`、19 §2.4 标题、17 §3.2.16.1 GAP-27 规则；补 GAP-27（服务器系统软件，1.x 非 Gate-L）索引。**repo 缺口 P17-5 已于第 132 轮修复：`TyData::ALL_KINDS` + `kind()` 穷尽 + 25/25 矩阵（含 Format 无布局负例），硬规则 3 达成。**
- **地基硬化门 GL-09（2026-12-14 新增）**：9 项（语义健全性/并发 ISR/能力地址空间/生命周期分配/ABI-FFI/工程模型/调试/编译器正确性/规范手册契约）；**P0（GAP-01/02/03/07/25）不得 waiver**；**GAP-26 可选不进 Gate-L**；执行计划 `docs/l9.5/gl-09-floor-hardening-plan.md`。**GL-09 未过不得进入编辑器/Pure 真实系统开发。**
- **三阶段严格串行（D72）**：语言（1.0+L8+L9+**L9.5**）→ 编辑器（man-ui U1/U2 + E0–E5）→ Pure（S0–S7）。**Gate-L 未过，不写编辑器/Pure 代码；不并行。**
- 已完成：L0–L7 + **1.0 语义冻结重开（D70）** + **L8 核心**（切片/str/String/Vec/Result/Option/`?`/原子/分配器/`#[no_alloc]`）
  + **L9 核心**（函数指针 / 闭包 / `dyn Trait` / `dyn Fn`）+ **D57 语言原语全齐**（fence / Volatile/Mmio / repr(packed) / Cap<Mmio<T>>）
  + **L5-format D 的 `format` 与 `print`** + **浮点格式化**（`f32`/`f64`；最多 6 位小数去尾零、
  `|x| ≥ 2^64` 指数形式、`NaN`/`inf`/`-inf`；纯指令展开，不走 `snprintf`）
  + **无堆 sink `format_into`**（`&mut [u8]` + `Result<usize, usize>`）
  + **`kprint`**（UART sink，x86 freestanding；`Target` 加 `arch`/`freestanding`）。
- 未做/剩余见 §5。**UI 库 U1 的语言前置已经全部满足**（`String`/`Vec`/`Result`/`?`/切片/函数指针/闭包）。
- **文档治理**：`21-实测记录` 是历史证据，不是当前状态；`17/18/README` 的当前数字以 `status/manifest.json` 为准。

## 0.1 四条要求（用户 2026-12-14 澄清，D73–D75；**最高优先级**）

> 详见 `AGENTS.md`「🎯 四条要求」、规范 `01` 章 §4.3、`19` 章 §2.4。

1. **极致性能 = 可预测性能**：零隐藏成本、与 C/Rust 同量级、热路径经审计 `unchecked`/`unsafe` 追平或超过 C；**不承诺全面超越 C**；证据必须是真实负载基准（GAP-13）。
2. **安全 = 默认安全、用户放心写**：越界/整数溢出/未初始化/悬垂/数据竞争 = 编译错或有定义失败、**禁止静默错值**；安全默认不可关；GAP-01/02/03 最高优先，修好前不得宣称"安全子集无 UB"。
3. **简洁 = 语法短、概念少**：27 关键字、无分号/`->`/`pub`/宏(v1)/隐式转换；冻结参考 ≤100 页、概念 ≤12；**不是功能少**。
4. **易用 = 表层语法人体工程学 + 编译器代管内存**：`@` 插值、表达式导向、模式糖、`fmt` 折行、强诊断；普通值 RAII 自动析构、**不用手动 malloc/free**；**不是傻瓜化/一行流/隐藏魔法**。
5. **裁决顺序**：安全 > 性能 > 简洁 > 易用；易用糖必须编译期去糖、零运行时、无隐藏分配、格式化稳定；每 edition 新糖 ≤5（D74）。
6. **并发/平台**：数据竞争/happens-before/ISR 借用/Send-Sync 见 **23 章**；host std/allocator/`PlatformSpec`/freestanding 见 **24 章**；它们是 **GL-04c/GL-08** 的规范正文，**未落地前不得开工编辑器/Pure**。

## 0.2 文档大改（2026-12-14，本轮已完成）

- 规范目录从 22 → **25 个文件**：01–19 规范、**22 章《规范缺口与冻结条件》（GAP-01..27）**、**23 章《并发、内存模型与 ISR 契约》**、**24 章《平台契约与 host std》**、20/21 非规范台账、README 重写为诚实索引。
- 数字单一源：各章删除手写"当前测试数/诊断码/HEAD"，只引用 `status/manifest.json`；历史数字带日期。
- 已按实现真值修正：D70 全量回写、关键字 27、诊断码 84、TokenKind 77、属性 25/11/8、优先级唯一表、`;`/括号换行/嵌套泛型/repr/CLI/target；安全子集 UB 4 类写入 GAP-01。
- 用户要求写入：01 §4.3、19 D73–D81、22 GAP-06（内存代管）/17（OOM）/19（语法人体工程学）/20（平台契约）；17 章新增 **GL-04f（语法人体工程学）**、**GL-08（平台契约）**。
- **23/24 章 = 编辑器/Pure 的共同前置**（D76/D77）：23 章定义执行上下文/数据竞争/happens-before/原子序/Send-Sync/ISR 借用/同步原语；24 章定义 core/alloc/std 分层、allocator/Region/OOM、host std 最小 API（文件/进程/线程/时间）、freestanding、FFI/ABI、`PlatformSpec`。**两章都是规范+目标形态，实现全 ⬜**。
- 未覆盖项见 22 章 §4.1（12/09/05 大表重生成、行号快照等）；下一步优先：GAP-01/02/03（安全+并发）→ GAP-06/17/20（内存代管/OOM/平台契约）→ GAP-19（`@`/表达式/模式糖/`fmt` 折行）。**GL-08 未过不得开工编辑器/Pure。**
- **UI 库规划清单 v1.2（2026-12-14）**：已按 01 §4.3 / 22 GAP-01..27 / 23 并发 / 24 平台契约 / GL-08 校准；新增 **动画 + 2D Canvas**（U1）与启动动画边界（Pure 启动阶段负责，UI 库只提供 `no_std` Canvas 核心）；U 代码等 Gate-L，U2 host backend 等 GL-08；最终 UI 必须 Man（Rust/TS 不进发布包）；core 必须 portable/no_std（Pure UI 复用）；`lanc test` 不存在（测试先外部 harness）。
- **Pure 安装介质/开机动画（2026-12-14 补充）**：Pure **P4** 定义 ISO/U 盘安装介质、主安装程序在 **PE/Windows** 运行、UEFI/BIOS 启动、分区/ESP/A-B/回滚、开机 2D 动画；**Gate-S 不含安装器/ISO/动画**；编辑器只提供“构建安装介质”入口，不实现 ISO/安装器。规范落点：Pure 03 §4.1、系统设计路径 §4.2/§7.1/§10.1、编辑器 16 §3.1.1。
- **编辑器设计文档 v2（2026-12-14）**：`Man编辑器设计文档\` 25 章 + README + 台账；路线收口（Gate-L 后 E0 全 Man，bootstrap 仅 mock/probe/夹具）；新增 25 章护城河/最小堡垒/退出策略；24 章 Gate-E 可判定；21 章 G 表重挂语言 GAP-01..27/GL；语言侧新增 **GAP-21（LSP 工程上下文与语言智能）**、**GAP-22（多包工程/目标选择）** 并写入 22 章/17 章 Gate-E 前置；README/01–25 契约基线 2026-12-14。
- **开放/商业定位（2026-12-14 用户澄清）**：语言/编辑器/man-ui/Pure **全部开源**（最终 MIT，发布前落 LICENSE）；**不圈钱、不做封闭生态/许可/账号/遥测锁定**；护城河 = **Man 语言根基 + 四产品垂直整合 + 开源可自持**。Pure 面向**实际使用**（先自用、再给其他用户用、市场多一个选择），不以替代 Windows/macOS 为定位；Windows 应用兼容是 Pure 产品目标（VM/无缝/GPU 直通/Win32 子集）。三环清单 v2：共同门 **COMMON-01**、GL-04a..f/GL-08/**GL-09 地基硬化门**/**GL-10 稳定性门**、GE-01..04、GS-M1..M4 + P1–P5；D78–D81 已入语言 19 章；**不写工期**。
- **稳定性（2026-12-14 用户追加，D81）**：稳定性优先于新特性；语义/ABI/布局/工具链行为不得静默改变；破坏性变更只进 edition + 迁移；发布可复现/可回滚/可离线/工具链可固定；数据损坏/静默错值/无法启动/无法回滚 = P0；对应 **GL-10 稳定性门**（17 章 §3.2.16.2）。
- **服务器系统软件（2026-12-14 补充，1.x 生态）**：服务器系统软件（init/服务管理、设备服务、网络数据面、存储/安全服务、嵌入式服务器）是 **1.x 扩展方向**，不是 1.0；**不新增服务器专用关键字/语法、不改语言核心**；缺口 **GAP-27**（host 网络/异步/FS/TLS/可观测/部署），方向见 17 章 §3.2.19、24 章 §9.3。**通用 Web/后端/控制面/云原生业务不是目标。**
- **地基硬化（2026-12-14 新增）**：语言 17 章 §3.2.16.1、22 章 §4.0。GL-09 = 语义健全性（GAP-01/02/04/08）+ 并发/ISR（GL-04c/GAP-03/18）+ 能力/地址空间（GL-04d/GAP-07/23）+ 生命周期/分配（GL-04a/GL-08/GAP-06/17/20）+ ABI/FFI（GAP-10）+ 工程模型（GAP-22/11）+ 调试（GAP-24）+ 编译器正确性（GAP-25）+ 规范/手册/契约（GL-05/06/07）；GAP-26（形式化/认证）可选不进 Gate-L。**先过地基门，再谈编辑器/Pure 的真实系统开发。**
- **对外状态（2026-12-14）**：语言**尚未对外公布、无公开版本、无公开用户**；文档里的 **“1.0” 只是内部版本边界/语义冻结目标**，不是已发布版本；当前开发阶段（Gate-L 未过）。对外只能写“开发中/Gate-L 未过/未发布”。**后续补足**（泛型/GL-04b、Drop 剩余/GL-04a、并发/GL-04c、Cap 撤销/GL-04d、包可见性/GL-04e、host std/GL-08 为 Gate-L；NLL/宏/完整 std 为 1.x 可选）集中表见语言 17 章 §3.7.1。

---

## 0.3 工作环境备份与恢复（GitHub，用户 2026-12-14 要求）

> 目标：**电脑全没了**也能从 GitHub 恢复到原路径并继续干活。GitHub 不只存源码，还存工作环境文本。

- **备份内容**：`workspace/`（四套设计文档镜像、三环 Gate、待修清单、暴力测试规划、`restore/` 脚本与 `workspace-manifest.json`）+ 各仓库源码/脚本/配置/status。
- **日常同步（关键）**：改完任何设计文档/规划/清单后，先跑：
  ```powershell
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\sync-workspace.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "docs: ..."
  ```
  提交前可用 `sync-workspace.ps1 -Check` 校验镜像是否最新（有差异退出 1）。
- **恢复（新电脑/全丢）**：
  ```powershell
  git clone git@gh-man-code:H-ATK/Man-code.git C:\Users\20823\Desktop\Man语言开发
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\workspace\restore\restore-workspace.ps1 -BasePath C:\Users\20823\Desktop
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\环境准备\下载大文件.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\20823\Desktop\Man语言开发\scripts\check.cmd
  ```
  `restore-workspace.ps1` 会克隆/更新 Man-code、Man-code-editor、Man-ui、Man-pure-system 四仓库，并把设计文档/Gate/清单复制回 `Desktop` 原路径。
- **不备份（所以不是整机镜像）**：LLVM/Rust/QEMU 等工具链二进制、`target/`、`dist/out/`、日志/缓存、密钥/证书、本机 IDE 配置；工具链由 `环境准备\下载大文件.ps1` 重装，SSH key/签名需重配。
- **详细规则**：`workspace/README.md`；镜像权威关系：Desktop 工作副本为准，`workspace/` 为备份，`sync-workspace.ps1` 单向镜像。

## 1. 环境与开场命令（Windows，只有 PowerShell 5.1）

```powershell
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
cd 'C:\Users\20823\Desktop\Man语言开发'

Get-Content HANDOFF.md -TotalCount 120
Get-Content 'C:\Users\20823\Desktop\Man语言-待修清单.md' -TotalCount 160
git status --porcelain
git log --oneline -12
.\scripts\check.cmd          # 必须 exit 0；约 5-10 分钟（含 QEMU 测试）
```

工具链：Rust **1.100.1**、LLVM **23.1.7**（`C:\Users\20823\llvm`）、Git（`C:\Users\20823\git`）、
QEMU（`C:\Program Files\qemu`）。`target/`、`dist/out/` 是指向 `Man大文件` 的 junction（D54）。

**仓库布局（别搞混）**：
- 主线编译器 crate：`crates/l-frontend`、`l-types`、`l-hir`、`l-mir`、`l-borrow`、`l-codegen-llvm`、`lanc`（CLI）。
- **`crates/man-*` 是 v0.1–v0.5 旧原型，不是主线**（它里面有 `volatile {}` 等旧实现——别当成主线已有能力）。
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`（01–19 规范，20/21 台账；**权威**）。
- 规划清单：`C:\Users\20823\Desktop\Man语言-待修清单.md`（跨窗口交接 + 停止规则）。
- 桌面其他：`Man语言ui库-开发规划清单.md`（UI 库，D56）、`Man语言ui库`（UI 仓库，语言 AI 不写 UI）。

**GitHub 同步（D52，强制）**：
```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\github-sync.ps1 -Message "说明"
# 或直接： git push origin HEAD:main   （origin 是 SSH 别名 gh-man-code，不要改 HTTPS）
```
产物发 `dev-latest` 用 `scripts\publish-artifacts.ps1`（打包内容变了才需要）。**不 bump 版本、不打 tag、不 force push。**

---

## 2. 硬纪律（用户明确要求，违反即 P0）

1. `match Ty/TyData` **必须穷尽**；codegen 禁用 `_ =>`。
2. 「语义层接受、代码生成拒绝」= P0；「静默错值」= P0。
3. 加 `Type/Ty/ExprKind/Rvalue/Place` 变体后，**人工搜所有 match 点**（`_` 兜底不报警）。
4. 单一布局源：`layout_of(TyId)`；packed 时 **布局 / LLVM 类型 / align 指令三层必须一致**（见 §6）。
5. 改 Rust 源码**只用编辑工具**（edit/write），不要用 PowerShell 做行级手术。
6. 每轮收工：`check.cmd` 绿 → 更新 `docs/` + 21 章 + 清单 → 中文提交 → push → 工作树干净。
7. 用户已授权**每轮结束自动做下一轮**；缓存 > 900M token 时按清单 §1 写 `⛔ STOPPED` 并收尾。
8. 有清单以外的决定按自己建议来，但**先登记**到清单/HANDOFF。

---

## 3. 当前语言能力（主线 l-* crates）

```text
前端：类型、泛型语法（Result/Option/Vec/Volatile/Mmio 实例化；自定义泛型显式拒绝）、
      控制流 while/loop/`for i in a..b`（整数范围，D62）/`for x in xs`（切片遍历，D63）；
      **trait impl 静态分派**（D65 第 112 轮：`impl Trait for Ty` + `recv.m(args)` 直接调用；`&mut self` 可用；`&self` 方法体写 `(*self).r`）
      闭包 |x: i64| -> i64 {..}（不捕获；捕获 = E-UNSUPPORTED）、fn(A)->R 类型、
类型：TyData = Int/Float/Bool/Char/Never/Unit/Ptr/Ref/Array/Slice/Tuple/Struct/Enum/Cap/
      Atomic/Str/String/Vec(elem)/Fn{params,ret}/Volatile(inner)/Mmio(inner)/Format
      —— 每个变体都有矩阵测试（crates/l-types/tests/layout.rs）
语义：名字解析/借用（词法，无 NLL）/能力/域检查/unsafe 检查/穷尽性
MIR ：CFG、Slices、原子 load/store/RMW/cmpxchg、fence、Volatile/Mmio、Cap<Mmio<T>>、
      Vec（new/len/free/push/get/pop/set/clear）、String（new/from/len/free/push_str/
      eq/eq_str、str_eq）、format/print（编译期展开）、FnAddr/间接调用、DCE/验证器
后端：LLVM 23、freestanding/QEMU/UEFI/Linux、packed 与 align 指令、参数属性
工具：--check/--emit-ir/--emit-mir/--run/--version/doctor/new/build/run/target/pkg/lsp/dap/fmt/doc/audit
```

常用 API 速查（Man 源码里直接可调）：
- Vec：`vec_new()`（要类型上下文）`vec_len(v)` `vec_push(v,x)` `vec_get(v,i)` `vec_pop(v)` `vec_set(v,i,x)` `vec_clear(v)` `vec_free(v)`
- String：`string_new()` `string_from(&str)` `string_len(s)` `string_push_str(s,&str)` `string_eq(a,b)` `string_eq_str(s,&str)` `str_eq(a,b)` `string_free(s)`
- Result/Option：`Result::Ok/Err`、`Option::Some/None` + `match` + `expr?`（同构 T/E）
- 原子：`atomic_load_u32/u64(ptr, order)` 等；`fence(order)`（0=Relaxed 无指令）
- 驱动：`volatile_new/read/write`、`mmio_new/read/write`（unsafe）、`cap_from_mmio(addr)`、`cap_mmio_read/write(cap,i)`（unsafe）
- 格式化：`format("x=@x b=@{true} n=@{3i32}") -> String`、`print("...")`（stdout，host）、
  `format_into(buf: &mut [u8], "x=@x") -> Result<usize, usize>`（无堆 sink；`Ok(写入)` / `Err(所需)`）、
  `kprint("x=@x")`（UART；x86 `--freestanding` 专用）
- 函数指针/闭包：`let f: fn(i64)->i64 = double`、`|x: i64| -> i64 { return x+1i64 }`
- 循环：`for i in a..b { }`（整数范围，左闭右开；两端同型；`continue` 先自增）、
  `for x in xs { }`（切片/`&[T]`/`&[T;N]`/数组值/`&mut [T;N]`/`Vec<T>`；元素复制；Vec 不消费）、
  `while`、`loop`；`str`/`&Vec<T>` 直接遍历与 `Iterator` 未支持（D63）

---

## 4. 本次会话的提交（从旧到新，便于回溯）

```text
74b2a67 docs: D58 驱动覆盖优先级
c06ef43 feat(l9a): fn(A)->R 类型层（AST/parser/TyData::Fn 8字节/显示/矩阵）+ D57/D58 核对
062a2b4 feat(l9a): 函数指针端到端（函数名当值 + 间接调用）；修 DCE 删掉 fn 指针存值的 P0
3ef327b feat(d57): fence(order) 内存屏障（relaxed 为 no-op，LLVM 不允许 monotonic fence）
7163fae feat(d57): Volatile<T>/Mmio<T> 透明包装类型 + volatile load/store 内建
46303f4 feat(d57): repr(packed) 结构体（无填充布局 + packed LLVM 类型 + 全量 align 指令）
9961d93 feat(d57): Cap<Mmio<T>> 能力句柄 + cap_mmio_read/write；解析器支持嵌套泛型 >> 闭合
f3f922c feat(l9b): 不捕获环境的闭包（反糖成匿名 HirFn + FnRef）；捕获显式 E-UNSUPPORTED
060d0d6 feat(l8c): Vec pop/set/clear（空/越界 panic + clear 保留容量）
7c15768 feat(l8b): String 追加 + 按字节比较（push_str/eq/eq_str/str_eq）
ebe38c4 feat(format): format(fmt) -> String 编译期展开（整数/bool/&str；@name 统一 Interp 并修类型检查漏洞）
bf81b9e feat(format): print(fmt) stdout sink（编译期展开、不建中间 String；跨 CRT 取 stdout）
b406d78 feat(format): 浮点格式化（f32/f64；最多 6 位小数去尾零、|x|>=2^64 指数、NaN/inf，不走 snprintf）
5cbd209 feat(format): format_into(buf, fmt) 无堆 sink（Result<usize, usize>，Err=所需字节数；不越界写）
adf702f feat(format): kprint(fmt) UART sink（x86 freestanding；Target 加 arch/freestanding；helper 排用户函数后修入口偏移）
```

---

## 5. 下一步（按优先级；有清单外决定先登记）

> **v2 顺序（三环清单 v2 / D72/D78–D80，不写工期）**：
> ① 语言环：**GL-04c（23 章并发）→ GL-04d（Cap 撤销/UserPtr）→ GL-04a 剩余 → GL-04b 用户泛型 → GL-04e 包可见性 → GL-04f 语法人体工程学**；
> ② **GL-08（24 章 host std/平台契约）** → GL-05 手册 + GL-06 dogfood + GL-07 契约生成 → GL-01 安装/CI/Linux（含 **D70 后性能重测**）；
> ③ **COMMON-01** 随三环一起签核；**GL-08/GL-09/GL-10 未过不得开工编辑器/Pure**。
> GAP 优先级：**GAP-01/02/03（P0）> GAP-06/17/20 > GAP-19 > 其余**；不得先把 GAP 写成已实现。


### ✅ P1. `format`/`print` 的浮点格式化（第 98 轮完成，`b406d78`）
- 规则（已写进 `docs/l5/formatting-design.md` 阶段 D）：最多 **6 位小数**、四舍五入、去尾零；
  `|x| ≥ 2^64` 用指数形式（`1e20`）；`NaN` / `inf` / `-inf` 固定拼写；`-0.0` → `-0`。
- 实现：MIR `FormatPart::Float`；`__man_string_push_f64` + `__man_push_fixed6`（纯指令展开，
  **不走 `snprintf`**，freestanding 同路径）；`f32` 在 codegen 里 `fpext` 成 `f64`。
- 测试：`format_interpolates_floats`、`print_float_special_and_large_values`。

### ✅ P2. `format_into(buf: &mut [u8], fmt) -> Result<usize, usize>`（无堆 sink；第 99 轮完成，`5cbd209`）
- 语义（D59）：`Ok(写入字节数)` / `Err(所需字节数)`；容量不足**不越界写**（`Err` 时缓冲区内容未定义）。
  `&mut 数组` 实参走 L8 unsizing 强转；`&mut [u8]` 形参直接可用。
- 实现：MIR `Rvalue::FormatInto { buf, parts, ret }`；片段 helper
  `@__man_fmt_copy` / `@__man_fmt_{i64,u64,bool,f64}`（「放得下才写」+ 累计 pos），
  `pos <= cap` 造 `Ok`/`Err`（tag 0/1 + payload，偏移问布局层）。
  浮点/整数数字逻辑与阶段 D 共用 `__man_fmt_digits` / `__man_fmt_fixed6_buf`（无 CRT、无堆）。
- 测试：`format_into_writes_bytes_and_reports_size`、两个负例。

### ✅ P3. `kprint(fmt)`（UART sink，stage C；第 100 轮完成，`adf702f`）
- 语义（D60）：写 COM1 `0x3F8`（`outb` 逐字节）；**只在 x86 `--freestanding` 可用**，
  其它目标在 **checker** 报 `E-UNSUPPORTED`（`Target` 新增 `arch`/`freestanding`，布局仍只看指针宽度）。
- 实现：`@__man_kprint_byte`（inline asm `movw $0x3F8,%dx; outb %al,%dx`）+
  `@__man_kprint_bytes`（逐字节循环）；整数/浮点/布尔复用 `fmt_*` 缓冲 helper（无堆、无 CRT）。
- **顺手修的入口偏移 P0**：IR 里 helper 函数体原来排在用户函数**前面**，`.text` 顺序 = 定义顺序，
  `_start` 不再等于镜像基址（`ld.lld` 断言当场失败）；现在 helper 收进 `helper_tail`，
  在所有用户函数之后追加。
- 测试：`kprint_writes_formatted_text_to_uart`（QEMU 串口 `BLx=42 ok=true f=1.5`）、
  `kprint_rejected_outside_x86_freestanding`（E-UNSUPPORTED）。

### 🔴 P0（新，2026-12-13 用户更新）：D61 安装/卸载零残留
- 规范：19 章 **D61** + 14 章 §3.9.4.1；清单 §0.6；17 章 P-15 / L7 门（安装/卸载/升级）。
- 要求：安装器写 `<install_root>/install-manifest.json`（files/dirs/path_entries/env/registry/shortcuts/
  cache_roots/uninstaller）；卸载**只按 manifest 白名单**删；PATH 条目精确删除；环境变量恢复安装前
  值/删除；快捷方式/卸载项/缓存清掉；**用户工程绝不删**；可重复卸载；升级清旧版本独有文件；
  拒 `..`/绝对路径越界、不跟随 junction/symlink。
- **仓库现状（2026-12-13 核对）**：`dist/linux/install.sh` 有 `--uninstall` 但按约定 `rm -rf <prefix>/lib/man`
  （不是 manifest 白名单，会误删用户放进安装根的文件）；无 `--modify-path`/标记块；**没有 install-manifest.json**。
  `dist/windows/inno.iss` 已是 per-user + HKCU 卸载项 + 用户 PATH 精确增删，但同样无 manifest、
  无升级旧文件清理；`dist/package.ps1` 产的是**包清单** `manifest.json`（D16 自校验用），不是安装清单。
  deb 由包管理器删除（不需要 manifest）。验收：`docs/l7/acceptance-18.8.md` #3 仍 SKIP（需安装器+VM），
  无"安装前/后快照"自动化。
- 建议落地顺序：① `install.sh` 写 manifest + 按 manifest 卸载 + `--modify-path` 标记块；
  ② Windows 侧加一个可本地测的 `install.ps1`（zip/portable，写 manifest、支持 `-Uninstall`）供快照验收，
  Inno 再按同一 manifest 约定接（本机无 ISCC，编译仍 SKIP）；③ 快照/重复卸载/升级脚本化。
- **进度（2026-12-13 第 101–102 轮）**：① **已完成** —— `dist/linux/install.sh` 写 `install-manifest.json`
  （files/dirs/sha256/kind + `profile_edits`），`--uninstall` 白名单删除、可重复、用户文件保留、
  `../` 越界拒绝、`--force` 升级清旧文件、`--modify-path` 标记块；
  `dist/linux/install-smoke.sh` **ALL PASS**（Git Bash；证据 `docs/l7/install-d61-2026-12-13.md`）。
  ② **Windows 便携 zip 已完成**：`dist/windows/install.ps1` 同一 schema + `-Uninstall` 白名单 +
  用户 PATH 精确增删 + `-Force` 升级；`install-smoke.ps1` **ALL PASS**
  （测试用 `MAN_INSTALL_PATH_KEY` 隔离，不碰真实用户 PATH）。
  ③ **零残留快照验收已完成（便携两平台）**：`dist/linux/install-snapshot.sh`（装前拷 HOME，
  卸载后 `diff -r` 逐字节一致）、`dist/windows/install-snapshot.ps1`（真实 HKCU Path/类型、
  `MAN_*`、开始菜单/桌面、安装根逐项回到快照）均 **ALL PASS**；manifest 加 `created_root`
  （只删安装器自建的根）。
  ④ **Inno 安装包已完成**（2026-12-13 第 104 轮）：本机装 Inno Setup 6.7.3（winget, per-user），
  `inno.iss` 首次真编译（2.77 MB）；`[Code]` 写 `install-manifest.json`、`[UninstallDelete]`
  删 manifest + 空目录；`dist/windows/inno-smoke.ps1` **ALL PASS**（静默装/卸、隔离 PATH、
  真实 PATH 未变、开始菜单/HKCU 卸载项零残留）。编译还暴露并修了 3 个旧 bug：
  `[Files]` 的 `..\out\stage` 路径错、`[Code]` 注释里的 `{app}` 提前结束注释、变量名 `Out` 保留字。
  **静态 CRT 前置**：`RUSTFLAGS='-C target-feature=+crt-static' cargo build --release -p lanc`。
  ⑤ **真实 Linux 已实测**（2026-12-13 第 105 轮）：`scripts/linux-install-smoke.ps1` 在
  **QEMU+Alpine**（musl，无 Rust/LLVM）里跑新版 `install.sh` → **ALL PASS**（31 条断言：manifest/sha256、
  真实 symlink 分支、lanc 可运行、用户文件保留、重复卸载 no-op、`created_root` 删根、
  `--modify-path` 卸载后 `~/.bashrc` 逐字节还原）；日志 `%TEMP%\d61-linux-install.log`。
  仍缺：干净 Windows VM 端到端（Linux 干净环境已被 Alpine 覆盖）。

### P4. UI 库 MU-REQ
- UI 规划清单：`C:\Users\20823\Desktop\Man语言ui库-开发规划清单.md`。
- 语言侧只补能力，不写 UI；缺什么登记到清单 §0.4/§3。

### P5. 更大的（不阻塞 UI）
- D66 H1 结构化 fuzz（120 例/check）+ H2 差分骨架（夜间 30 例，`scripts/fuzz-long.ps1`）
- **D68 drop(v) 延后 1.x**（2026-12-13 用户定案，规则细化）：不是关键字、不实现；编译器强制 R1–R10 见 Man语言设计文档\09 §5.4（owned/借用/Copy/Cap/double drop/顺序/Drop trait/
o_alloc/panic=abort），诊断码 E-DROP-*/E-USE-AFTER-MOVE 等；1.0 用作用域/clear/Option::take/unsafe free。别提前写 elease/ree 关键字。`n- `dyn Trait`（D67：`&dyn`/`&mut dyn` + vtable 分派端到端可用）；`dyn Fn` S3a 语法 + S3b-0/1 已落地：**捕获闭包可用**（按值快照、嵌套穿透、直接调用）；`dyn Fn` **端到端可用**（S3c-0/1，第 122/123 轮）：`&closure as &dyn Fn` + 签名级 vtable/thunk；D67 收口；设计 `docs/l9/dyn-fn-design.md`；捕获闭包押在 `dyn Fn`
- 更多 ARM 目标（属 L7d 构建矩阵，不是新语言特性）
- `str`/`&Vec<T>` 直接遍历与 `Iterator`（`for x in xs` 已支持切片/数组/Vec，D63；`for i in a..b` D62）
- **trait impl 静态分派已实现（D65，第 112 轮）**：`impl Trait for Ty` + `recv.m(args)` 直接调用
  impl 方法；接收者 `self`/`&self`/`&mut self`；`&mut self` 可用（临时引用按语句释放）；
  **固有 `impl Ty` 已支持（第 114 轮，固有方法优先）**；**关联函数 `Ty::new(...)` 已支持（第 115 轮，仅结构体）**；
  **未做**：trait 签名里的 `Self`、泛型 impl、枚举关联函数、`dyn`/vtable（D67）；
  v1 无字段自动解引用（`&self` 方法体写 `(*self).r`）；设计 `docs/l9/traits-design.md`
- **捕获闭包按 D64 推迟**（无命名闭包类型/无 `dyn Fn`，只能局部用；设计草案
  `docs/l9/capture-closures-design.md`，等 trait 系统一起做）

---

## 6. 本次会话踩过的坑（**新窗口务必看**）

1. **PowerShell 里 `'''` 会往 Rust 文件里插单引号**：曾多次造成 `unterminated character literal`。
   教训：改 Rust 一律用 **edit/write 工具**；用 PowerShell 时只用 `@'...'@` 单引号 here-string。
2. **Rust 字符串行续行对 CRLF 敏感**：`"...\n\` + CRLF → `\` 被当成 escape 报错
   （"unknown start of token: \"）。`edit` 工具写文件可能带 CRLF；如果 Rust 文件从某行开始整段报
   `unknown start of token: \`，先检查/转成 LF。
3. **`repr(packed)` 是三层一致**：`layout_of` 无填充 + LLVM 类型必须是 `<{...}>`（尖括号）
   + 所有 load/store 带显式 `align 1`。少任一层都是**静默错值**（实测读字段得 0，不是 panic）。
   锚点：`crates/l-codegen-llvm/src/ty.rs` `llvm_typedefs`、`emit.rs` `place_align`。
4. **helper 必须按需发射**：字符串/format 的 helper 引用 `malloc/fwrite/...`；freestanding 下多一个
   未用定义就会链接失败（boot 测试踩过）。锚点：`emit_string_helpers` 里的 `need_*` 扫描。
5. **DCE 不认识的「读」会删出静默错值**：间接调用的 callee 指针原先没算读，`let f = double` 被当死赋值删掉，
   运行时 `call %fp` 调未初始化槽（那次退出码 5）。新增 rvalue 时记得同时补 dce/verify/borrow/print。
6. **解析器 `>>`**：嵌套泛型 `Cap<Mmio<u32>>` 的 `>>` 是 `Shr` 单 token；`eat_gt()` + `pending_gt` 负责拆。
7. **主线没有 `print` 关键字**：`print`/`format` 都是普通内建函数名（`Callee::Print/Format`）。
   `volatile {}` 是旧原型 crate 的东西，主线没有（别被 `crates/man-*` 误导）。
8. **QEMU 测试是串行 + 轮询**：并行全量时 CPU 争抢会 flake；`boot()` 已改成"先给足窗口再宽限 15s 轮询 `BL`"，
   OVMF 轮询 90s，跨目标 QEMU 20s 轮询串口文件——如果又红，先单跑确认是不是 flake。
9. **闭包 FnId 方案**：闭包在 resolver 里反糖成匿名 `HirFn`，`FnId = closure_base + 序号`，
   解析完顶层函数后追加到 `hir.fns`（body 全新作用域；捕获用 `lookup_scoped` 下标 < floor 判定）。
10. **`Mir` 的测试字面量**：`crates/l-mir/tests/{print,verify}.rs` 里构造 `Mir` 要带 `strings: Vec::new()`。
11. **词法/解析器死循环曾 OOM**：`match` 分支 body 写成块（`=> { ... }`）曾让 parser 不前进 → 无限诊断 → 51GB OOM；
   已加「分支必须前进」守卫（`E-PARSE-EXPR` + 强制 bump），别把守卫删了。
12. **浮点格式化必须先取 `|x|` 再拆位数**：`select` 选成 `-abs` 会让 `fptoui` 吃到负数 → poison，
   实测 `-0.5` 输出 `-0.051617`、`-1e20` 打成一串垃圾（静默错值）；现在只传 `%abs`。
   IR 里的 `fptoui` 只允许 `[0, 2^64)`，所以 `>= 2^64` 必须先走指数分支。
13. **%TEMP% 被测试产物堆爆会表现为「拒绝访问」**：`--run` 与集成测试都在 `%TEMP%` 建
   `manc-*` / `lanc-*` / `l-types-*` / `man-dap-*` 目录；堆到约 7 万项时 Windows 起新 exe 会
   `os error 5（拒绝访问）`，一批 `run_in` 测试假红（2026-12-13 实测：清理 3 万项 + 重启后恢复）。
   处理：清掉这些前缀的旧目录；测试失败会留目录，别让它无限堆。
   **同类假红**（2026-12-13 实测，用户确认是**卡巴斯基**拦截）：目录很干净也会偶发
   `lld-link: error: failed to write output ...\lanc-<pid>\a.out: permission denied`
   （杀软实时保护锁住/拦截刚生成的 exe）。表现是单个 `--run` 集成测试失败、直接重跑就过；
   先清 `%TEMP%\lanc-*` 再跑，别当语言 bug。
   **已验证的绕法**（第 109 轮）：跑门前把测试临时目录挪出 `%TEMP%` ——
   `New-Item -ItemType Directory C:\tmp\man-temp -Force; $env:TEMP='C:\tmp\man-temp'; $env:TMP=$env:TEMP;`
   再跑 `scripts\check.cmd`（第 109 轮这样一次全绿）。
   **但第 110 轮在 `C:\tmp` 也偶发了一次同样的 `lld-link permission denied`**——说明是杀软锁刚生成的
   exe，不是路径问题；**标准动作：清临时目录后整门重跑一次**（重跑即过）。
   要一劳永逸：把 `%TEMP%` 加进杀软排除项。
14. **手造 `Result` 要问布局层**：`FormatInto` 写 tag(i32)@0 + payload@`enum_payload_field_offset(...)`，
   别假设 payload 偏移是 4/8/12（`Result<usize, usize>`：tag@0、payload@8、size 16、align 8）。
15. **helper 函数体必须排在所有用户函数之后**：freestanding 的链接脚本断言 `_start == 镜像基址`，
   而 `.text` 内的顺序就是 IR 里的定义顺序；helper（Vec/String/format）排在 `_start` 前面会让
   入口偏移，`ld.lld` 直接失败（2026-12-13 做 `kprint` 时踩到，已改成 `helper_tail` 末尾追加）。
16. **平台相关内建要在 checker 拒绝**：`Target` 现在带 `arch` + `freestanding`；`kprint` 只在
   x86 freestanding 放行。别等到 codegen 才拒绝（违反硬规则 2）。

---

## 7. 质量门与测试口径

```powershell
cargo fmt --all                     # 收工前必须先跑（fmt --check 在 check.cmd 里）
.\scripts\check.cmd                 # fmt --check + clippy -D warnings + cargo test --workspace
```

测试条数 = `check.cmd` 输出里所有 `test result: ok. N passed` 的 N 求和。
**当前以 `status/manifest.json` 为准**（第 140 轮收口 **1138** 条测试；每个新功能都要带回归测试，运行级 + 负例）。

---

## 8. 停止规则（用户定的，必须遵守）

- 每轮结束看窗口 token 缓存用量（GUI 会话用量/上下文计数）。
- **> 900,000,000 token → 立即停止**：在清单顶部写 `⛔ STOPPED: <日期> 缓存 <数值>`，
  把成果提交干净，不开始下一轮。
- 未超 → 已授权自动开始下一轮。
- 需要用户裁决的决策：登记到清单 §3.1，**不要干等**，继续做不依赖它的下一项。

---

## 9. 新窗口第一轮建议

1. 跑 `git status` / `git log -3`；**不要假设干净**：并行 AI 的 WIP 可能还在，先看 `status/manifest.json` 的 `worktree_notes`，不要回滚/替它提交。
2. 读 `status/manifest.json`、`KNOWN_PITFALLS.md`、待修清单 §0（固定动作）§0.9（D69）§2（顺序）§3（待修）。
3. 跑 `scripts\check.cmd` 确认 exit 0 / **1138**（以 status 为准；P0-26、GL-04a Drop 主体、G8-0 OOM→panic、GAP-18 cld/red-zone、P17-5 类型矩阵、GAP-01 五类 UB 关闭、GAP-02 部分修复；Drop trait/pattern binding/泛型 move/panic=abort、GL-09 地基均未做）。
4. **不要重做 L8/L9**：L8 核心、L9 dyn/闭包已收口；D66 H3 已落地（第 126 轮）。下一轮优先 **L9.5（Gate-L）**、CI 实跑、文档漂移复核；P0-26 已完成。
5. **不要提前写编辑器/Pure**：D72 Gate-L 未过，编辑器/UI/Pure 只读文档、不写代码；L9.5 是当前语言出口。
6. **Gate-L 执行计划**：`docs/l9.5/implementation-plan.md`（GL-04a..f）、**`docs/l9.5/gl-08-platform-contract-plan.md`（GL-08，已补齐）**、`docs/l7/dogfood-plan.md`、`docs/l7/contract-generation-plan.md`；先按 L9.5 → GL-08 → dogfood → 契约生成，不跳。

---

## 10. 需要用户注意的未决项

- `dyn Trait`（L9c）与 `更多 ARM 目标`（L7d）尚未做——后者属构建矩阵。
- **实现与 D75 的差异**：`vec_free`/`string_free` 目前是**安全调用**内建；D75 要求降级为 `unsafe` 兼容 API 或废弃（配合 RAII 代管内存）。下一轮 GL-04a/f 修正时处理，别把它当"已符合 D75"。
- **GAP-01..27 全开**：安全子集（GAP-01/02/03）修好前，对外不得写"安全子集无 UB"；不要用微基准/waiver 充性能证据（GAP-13）。
- `Pure系统开发\drivers` 目录仍不存在（D57 说早期驱动放那，系统侧未开工；语言侧原语已备齐）。
- 1.0 冻结时的 1.0 门（安装 PARTIAL、coverage fuzz、Linux install.sh/全量测试）按 19 章 OQ 处理过；
  之后没有新的冻结重审——如需重审请先问用户。
