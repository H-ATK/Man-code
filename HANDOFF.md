# Man 语言开发 · 交接文档（第 40 轮结束时）

> 写于 2026-12-12，给**下一个窗口的 AI**。
> 先读这一页，再读 `AGENTS.md`，再读桌面上的 `Man语言-待修清单.md`。
> 这三份是「当前真相」；21 章只作历史证据。

---

## 0. 一句话现状

**仓库 929 条测试全绿（`scripts\check.cmd` exit 0），HEAD = `3812ef0`（功能 `3812ef0`），工作树干净，无垃圾产物。**
15 条 P0 **全部修完**。清单第 1 项（L6 余项）**4/4 完成**（`lanc dap` v1 + 语句级 DWARF 行表）；
第 2 项（L7c）第 36 轮复测：中位 1.00、9 项 ≥1.00，但 **6 项 <0.95**
（bytescan 0.581、call_heavy 0.594、matvec 0.866、shifts 0.774、sieve 0.936、iter_fib 0.948），
bytescan 已裁 **A `unchecked {}`**（D44）并实现；第 3 项（L7d）交叉全链路 + UEFI OVMF 启动已过
（aarch64/riscv64，`#[entry]` 仍 x86-only；**Linux 宿主未验**）；第 4 项（L7p）命令层 7/7 + 便携包 + 安装器骨架
+ **§18.8 逐条可执行化** + **SPDX SBOM**，签名按 D48 不做；第 5 项（L7e）冻结清单已更新到 928 条，
**1.0 门仍红**（性能 6 项、Linux 宿主、coverage fuzz、rustc 基线、安装 PARTIAL）。

---

## 1. 必须遵守的纪律（用户明确要求）

1. **跟着规划清单顺序走**（17 章 §3.3）：
   L6 余项 → L7c → L7d → L7p → L7e。**不许跳、不许换序**，除非某条被环境硬阻（要在清单里记原因）。
2. **优先级例外（用户补充，2026-12-11）**：
   **桌面清单里如果有一条"影响后面规划任务"的条目，先修它**——哪怕它不在当前顺序位上。
   典型例子：某个缺口会让后续某项直接做不下去（例如 MIR 缺 span → 语句级行表做不了 → `lanc dap` 全卡住）；
   或者某个 P0/P1 会让后面的验收假绿。
   判断标准：**"不修它，下一项是不是只能假装完成？"** 是 → 先修。
   修完在清单里划掉，然后**回到原顺序**继续。
3. **每轮结束前**：
   - 跑 `scripts\check.cmd`，必须 exit 0；
   - 更新 `Man语言设计文档\` 的 17/19/21 章与 `AGENTS.md` 状态源；
   - `git commit`（工作树干净）；
   - 删除工作目录里的垃圾产物（`.exe/.elf/.o/.ll/.log` 一律不入库、不留；`target/`、`dist/out/`、`dist/stage/` 已在 `.gitignore`）；
   - **更新桌面清单** `Man语言-待修清单.md`：修完的划掉/删除，新发现的加上；
   - **检查窗口缓存**：超过 **900M token** 就**停止**，不再开始下一轮（见清单 §停止规则）。
4. **每轮结束后自动开始下一轮**（用户授权了连续自动推进，不必等他确认）。
   如果某轮被设计决策卡住（例如 bytescan 的 A/B/C），**不要卡在那里等**：
   在清单里登记该决策，然后**继续做清单里不依赖它的下一项**。
5. **这是专业编程语言，不是玩具**。判据永远是：**出错时是「报错」/「错值」/「UB」？**
   「静默错值」一律按 P0 处理。不许"假装支持"（解析了但不生效 = 最严重的坑）。

---

## 2. 开工前三步

```powershell
$env:PATH = "$env:USERPROFILE\llvm\bin;$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\git\cmd;$env:PATH"
cd 'C:\Users\20823\Desktop\Man语言开发'
Get-Content 'C:\Users\20823\Desktop\Man语言-待修清单.md'   # ← 先看待修清单
.\scripts\check.cmd                                        # ← 起点必须绿（约 4 分钟）
git log --oneline -5
```

---

## 3. 仓库结构（你只需要记这些）

| 路径 | 作用 |
|---|---|
| `crates/l-frontend` | lexer / parser / AST / 诊断码（`diag.rs` 的 `codes::ALL` 是契约） |
| `crates/l-types` | `TyId` / `layout_of`（**单一布局源**） |
| `crates/l-hir` | AST→HIR、名字解析、类型检查、属性/可见性、`display_type`（诊断与 hover 共用） |
| `crates/l-mir` | HIR→MIR（CFG/Place/Drop）、验证器（CFG 数据流）、DCE、`LowerOptions` |
| `crates/l-borrow` | 借用 + 能力 + 域 |
| `crates/l-codegen-llvm` | MIR→LLVM IR 文本（`emit.rs`，1800+ 行，改它要小心） |
| `crates/lanc` | 驱动：编译/`--check`/`--emit-*`/`lsp`/`fmt`/`doc`/`edit`/`audit`/`pkg`/`build`/`run`/`doctor`/`env`/`target`/`new` |
| `dist/` | `package.ps1`（便携包）、`package.sh`（Linux，**未验证**）、`windows/inno.iss`（**未编译**）、`linux/install.sh`（真跑过） |
| `docs/l0..l7`、`docs/l6/diagnostics.md` | 仓库内的阶段文档 |
| `C:\Users\20823\Desktop\Man语言设计文档\` | **规范正文**（01–19 规范、20/21 台账、README 索引）。改文档改这里 |

**测试口径**：`scripts\check.cmd` 输出里所有 `test result: ok. N passed` 求和 = 当前条数。
当前 **883**。每条修复必须带回归测试。

---

## 4. 当前状态表（按清单顺序）

| 清单项 | 状态 | 具体差什么 / 下一步 |
|---|---|---|
| **1) L6 余项** | **4/4 ✅** | hover ✅ `4ad34cf`、`lanc doc` ✅ `75e4a32`、inlay hint ✅ `04d79ea`。`lanc dap` ✅ `118ef88`：语句级 DWARF 行表 + Windows x64 行断点/继续/单步/寄存器/单帧；**局部变量、运行中 pause、多帧回溯明确未做**（21 章 §18）。 |
| **2) L7c** | 收尾 | 2026-12-12 两次 -Release：中位 1.00/0.99、≥1.00 项 11/6、**<0.95 项 5/7**（bytescan 0.57/0.58、call_heavy 0.59、matvec 0.87/0.88、shifts 0.76/0.78；iter_fib/arr2d/ptrchase 在 0.94 波动）→ 达标门红（`docs/l7/bench-2026-12-12.md`）。`#[no_mangle]`/P1-02/`unchecked`（D44）/复合赋值（D45）已落地；`unchecked` 的 -O2 bug 已修，bytescan 仍不被向量化 |
| **3) L7d** | 🟡 交叉全链路 ✅（QEMU）+ UEFI 启动 | `scripts/cross-smoke.ps1`：aarch64/riscv32/riscv64 QEMU `A`/`S`/`R`；thumbv8m `EM_ARM`、wasm32 WASM 编译级；**UEFI PE32+ 在 OVMF 真启动**（0xE9 0x55）；**Linux 宿主未验**（21 章 §19） |
| **4) L7p** | 命令层 7/7 + 便携包 + 安装器骨架 + §18.8 可执行化 + SBOM + CI 文本 | 见 §5；`docs/l7/acceptance-18.8.md`。便携包 **752,898 B**、SHA256SUMS 一致、解压 doctor 0 errors（D16 **5 文件**）、SPDX SBOM + **LICENSE=MIT** 进包；`#10/#13/#15` PASS、`#2/#12/#14` PARTIAL；CI 文本已写未实跑；**签名 D48 不做** |
| **5) L7e 冻结** | 🟡 清单已写、门红 | `docs/l7/freeze-checklist.md`：9 条前置逐条对证据；阻断项 = 性能/安装/Linux 宿主/fuzz；LICENSE 已解，签名 D48 不做，复合赋值已裁 v1 待实现 |

---

## 5. L7p 剩余（按可做性排序）

1. **`ISCC` 真编译** `dist/windows/inno.iss`：本机没装 Inno Setup。装了就能验；没装就保持"静态校验"，**别写成已支持**。
2. **deb/rpm 打包**：`dist/linux/debian/`、`dist/linux/rpm/man-lang.spec`（需要 Linux 或 `dpkg-deb`/`rpmbuild`，本机没有）。
3. **签名 / SBOM**：`manifest.json` 已经把每个文件的 sha256 算好了（`crates/lanc/src/sha256.rs` 是自写的 FIPS 实现），签名/SBOM 可以挂在它上面。
4. **CI 矩阵**：仓库没有 `.github/`。可以先写 workflow 文本（不能在本机验证，要在清单标注）。
5. **§18.8 的 15 条**：✅ 已逐条改写成"可执行命令 + 期望 + 本机状态"
   （`docs/l7/acceptance-18.8.md`）：本机 #10/#13/#15 PASS、#2/#12/#14 PARTIAL；
   便携包 736,872 B、SHA256SUMS 一致、解压 `doctor` 0 errors（D16 4 文件）、SPDX SBOM 进包；
   #1–#9、#11 需要 VM/容器/arm64/安装器，标 SKIP 原因；**签名/LICENSE 未做**；
   CI 文本已写（`.github/workflows/ci.yml`，Windows/Linux x64）但**未在 GitHub 实跑**。
   下一步是把它变成真绿：先打全量/slim 包，再做签名/CI 实跑。

---

## 6. 我踩过的坑（照抄别再踩）

### 6.1 工具/平台

- **QEMU 不能吃中文路径**：构建物放 `$env:TEMP`（ASCII）。
- **Windows PowerShell 5.1 按 ANSI 读 BOM-less `.ps1`**：脚本里的中文会把引号吃掉、解析直接失败。
  → `.ps1` 要么纯 ASCII，要么带 BOM。本机**没有 `pwsh` 7**。
- **git 自带 `usr/bin` 只有 57 个工具**，没有 `chmod` / `ln`：shell 脚本对它们要能退化。
- `[IO.File]::ReadAllText` 用**进程当前目录**解析相对路径（PowerShell 的 `cd` 不总生效）→ 传绝对路径。
- **`Set-Content -Encoding utf8` 会写 BOM**：写 JSON 时用 `[IO.File]::WriteAllText` + 无 BOM 编码；
  读的时候容忍 `\u{feff}`（记事本/VS 也会加）。

### 6.2 编辑代码（**最重要**）

- **不要在 PowerShell 里用字符串拼接/按行号改 Rust 源码**。我这一轮又踩了一次：
  `` `n `` 会被当成字面量、行号插入会错位，把 `emit.rs` 改乱两次（都回滚重做）。
  **只用 `edit` / `write` 工具改源码**；批量改必须先 `git checkout --` 再重做。
- 改 `emit.rs` 前先看清楚 IR 文本形状（多行 `switch`、`define ... {` 等），
  加元数据/属性时注意 LLVM 的硬规则（上面 §L6/DWARF 那三条）。

### 6.3 语义/契约

- **`-O2` 溢出回绕是规格（11 章 F-4）**，不是 bug；`--overflow-checks=on|off` 才是旋钮。
  曾经的"永远检查"改动被两条测试按回去——**改之前先读规范**。
- **诊断码是契约**：新增码必须同时进 `codes::ALL` + `docs/l1|l2|l6/diagnostics.md`
  （`crates/l-frontend/tests/contract.rs` 双向检查）。
- **`static mut` 的名字在表达式里是它的地址**（`*mut T`），要读写必须解引用。
- **`.mans` 库的 items 被拼进同一程序**：它们的 span 偏移相对**库文件**，
  任何"用主文件源码反查位置"的逻辑（行号、hover）都要考虑这点。

### 6.4 调试器（`lanc dap`）

- **`llvm-dwarfdump` 的地址是链接期地址，不是运行地址**：Windows ASLR 会换基址。
  第一版直接拿行表地址下断点，`ReadProcessMemory` 报 **错误 299（ERROR_PARTIAL_COPY）**。
  必须用 `CREATE_PROCESS_DEBUG_EVENT` 的 `lpBaseOfImage` 与 PE 头 `ImageBase` 求差值，
  把行表/函数表整体平移（21 章 §18.3）。
- **int3 命中后 RIP 在断点后一个字节**：要改回 `RIP=addr` 才能执行原指令；
  继续时先恢复原字节、设 TF 单步越过，再重新写回 0xCC（`pending_reinsert`）。
- **`continue` 是同步阻塞的**：`lanc dap` 在等调试事件时读不了新请求，
  所以运行中的 `pause`/`disconnect` 不生效——这是已知边界，别写成"支持"。

---

## 7. 关键数字（写文档时照抄）

```text
测试        929（check.cmd exit 0）
HEAD        3812ef0（extern "C" 定义）/ 50c621c（冻结清单）
规范        22 文件 / 16,507 行（01–19 规范、20/21 台账）
P0          15/15 已修；L6 余项 4/4；L7d 交叉出码/链接 ✅
基准        22 对，中位 1.00；11 项 ≥1.00；5 项 <0.95（bytescan 0.57 / call_heavy 0.59 / iter_fib 0.93 / matvec 0.87 / shifts 0.76）
性能开关    --overflow-checks=on|off、--loop-vec-width N|auto、--emit-asm
```

---

## 8. 下一步建议（下一窗口直接照做）

1. 读桌面清单，确认没有 STOP 标记、缓存没超 900M。
2. 跑 `check.cmd` 确认绿。
3. 按清单顺序挑下一项：
   - **L7c**：等用户裁决 bytescan 的 A/B/C（`unchecked` / `#[no_overflow]` / `--assume-no-overflow`）；
     不依赖它的部分已经做完（`--loop-vec-width auto`、shifts 量化）。
   - **L7d 已做**：`scripts/cross-smoke.ps1` + aarch64/riscv32/riscv64 出码/链接/entry 桩/**QEMU 启动**（904 条）；
     thumbv8m/wasm32 编译级；UEFI PE32+ **OVMF 启动**；仍缺：**Linux 宿主**未验。
   - **L7p 可继续**：`docs/l7/acceptance-18.8.md` 已逐条化；接下来打全量/便携/slim 包，
     补签名/SBOM、deb/rpm、CI 文本。**别把 manifest 的 sha256 当签名**。
   - 裁决/环境都未到时**不要干等**：先做 L7e 的冻结清单核对（文档/诊断/CLI 表一致性），
     或把 §18.8 的 #14 签名/SBOM 做成真实产物（需要密钥/生成器）。
   - L6 余项已完成，不要再回去重做 `lanc dap` 的已交付部分。
4. 做完：门禁 → 文档（17/19/21 + AGENTS）→ commit → 更新桌面清单 → 看缓存 → 下一轮。
