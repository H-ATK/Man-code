# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-16 第 196 轮已收口**（项目 **54/60**；续期 50→60 剩 **6 轮**；目标第 **4/10** 轮已执行，下一目标轮 5/10）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。

## 一、当前进行到哪一步

- **第 196 轮**（项目 **54/60**；目标第 **4/10** 轮）：**工具链固定 + release 严格化**；Rust 代码/测试未改（改 `.github/workflows/*`、`dist/linux/package-full.sh`、文档）。
  - **CI**：`dtolnay/rust-toolchain@1.100.1` + CI 断言（`rustc --version` 含 1.100.1）；`rust-toolchain.toml` 故意不加（本机 stable=1.100.1；加文件触发 rustup 下载独立 toolchain，实测卡住本地门）；CI run `49788577082`（`9ae1c96`）**success**。
  - **release**：改完整 **LLVM 23.1.7** Linux tar.xz（2,014,889,512 B）；Sanity 用干净 env 强制 `doctor` **0 errors, 0 warnings**、`lanc --version`/`manifest.llvm`=23.1.7、`man-env.sh` source；**去掉 `|| true`**；逐步 `::error::` 注解。
  - **首次严格 Sanity 抓到的真 bug**：run `49788577227` → `[FAIL] D12 E-DOCTOR-PKG: ./mans.lock 与当前依赖树不一致`；根因：`package-full.sh` 里 `LANC=target/release/lanc` 相对路径，生成锁时 `cd "$lock_tmp"` 后找不到 lanc，`|| true` 吞错 → 包缺 `mans.lock`（旧 `|| true` 掩盖）。修 `f4db805`（LANC 绝对化）；另修 `manifest.llvm` 提取（原把 `--version` 传给 sed）与 `man-env.sh` source 根（BASH_SOURCE/向上找包根）。
  - **release run `49790009685`（`f4db805`）= success**：LLVM 下载 41s、Build lanc 14s、full 包 22s、Sanity 通过、上传完成；`dev-latest` Linux full **173,486,103 B**（原 68,945,317 B），digest `sha256:04287c1311ee97cd1ebd7a66eee263b3926a55cdeab94b883e0dad85dadaa9a0` 与 `SHA256SUMS-linux` 一致；旧 caveat（apt LLVM + `doctor || true`）在 Linux full 路径上消除。
  - **CI `f4db805`**：run `49790009820` **completed / success**（Windows Tests 1255 项全过 + Ubuntu 绿；固定 Rust 1.100.1 后再次全绿）。
- 本地门（代码未改）：exit 0 / **1255** / 93 result 行 / 全门 **484.7s**；conformance 13 / 94.08s；探针 8 / 3.41s；DAP 13 / 8.01s；**门后孤儿 0**。
- 报告：13 / 102.84s / groups 211/211 / ELF true / 探针 8 / 3.73s / grammar 4 / wall 108.68s / `commit=f4db805`（生成时 HEAD；代码基线 `b2c8057`）。
- 证据：[ci-runs-2026-12-16.md](C:/Users/20823/Desktop/Man语言开发/docs/l9.5/ci-runs-2026-12-16.md)。
- 代码基线 `b2c8057`（第 193 轮）；**Gate-L 未过、无发布**；剩余 P0 = **GAP-03/07/25**；**GAP-24 未关闭**。
- 账本：项目已用 54/60（剩 6 轮：197–202）；目标已用 4/10；到 60 轮后需用户续期。

## 二、下一步做什么

1. **第 197 轮（项目 55/60；目标第 5/10）**：
   - `f4db805` 的 CI run `49790009820` 已 **success**（Windows + Ubuntu 全绿）；直接回主线；
   - **回主线待修清单**：P0 GAP-03/07/25、GAP-25 收尾（真机/parser 完整等价性/独立评审/Linux 全量）、DAP payload/>32 第 32+ 字段/CFI/多帧、`lanc test` 并行/项目级发现、GL-11；
   - 可选：更新 Windows 资产（full zip/portable/deb 仍 2026-12-12 旧包）。
2. **每轮收尾必须**：
   - 读 HANDOFF/manifest/待修清单/三环 Gate；跑 `scripts\check.cmd`；更新 manifest（`commit`/`docs_commit`/`tests`/`updated_at`/轮次条目）、HANDOFF、待修清单、`17`/`22`/`21`、`AGENTS.md`。
   - `scripts\sync-workspace.ps1`；`scripts\同步AI规则.ps1`；提交代码 → 规则 → 文档/报告/镜像 → `docs_commit` → `git push origin main`。
   - 轮末孤儿清理（`a.out` 等按 PID/父进程核对；禁止全局按名 kill）；确认候选 0、镜像 `-Check` 最新、工作树干净。
   - **直接覆盖本文件**：写清“进行到哪一步 / 下一步做什么 / 最新提交与门/测试数/账本”。
3. **额度**：项目剩 6 轮（197–202）；目标剩 6 轮；到 60 轮或真实阻塞再停。

## 三、关键路径 / 命令

- 仓库：`C:\Users\20823\Desktop\Man语言开发`
- 规范：`C:\Users\20823\Desktop\Man语言设计文档\`；待修：`C:\Users\20823\Desktop\Man语言-待修清单.md`；三环 Gate：`C:\Users\20823\Desktop\Man三环Gate清单.md`
- 状态：`HANDOFF.md`、`status/manifest.json`；CI 证据：`docs/l9.5/ci-runs-2026-12-16.md`；历史：`21` 章 §162–§182
- 门：`scripts\check.cmd`（基线 **1255 绿**，约 6–15 分钟）
- 同步：`scripts\sync-workspace.ps1`、`scripts\同步AI规则.ps1`
- CI/Release：<https://github.com/H-ATK/Man-code/actions>（无 token；日志不可读，注解可读；未认证 API 限 60 次/小时）

## 四、当前边界（诚实口径）

- **CI**：矩阵第 195 轮全绿（run `49785271602`）；Rust 固定 1.100.1 后 run `49788577082` 绿、`f4db805` run `49790009820` **绿**（Windows Tests 1255 项全过 + Ubuntu）。Windows 用完整 LLVM 23.1.7（tar.xz 901MB）+ QEMU；Ubuntu 只 build+smoke（OQ-U-01）。
- **release**：严格 Sanity 绿（run `49790009685`）；Linux full 173,486,103 B，完整 LLVM 23.1.7；Windows 资产仍是 2026-12-12 旧包；`dev-latest` 是滚动预发布，不是 1.0 发布。仍缺：Linux 全量测试、真机、独立评审、parser 完整等价性、干净 Windows VM。
- `assert(cond)`：只有条件断言；无 `assert_eq`/失败消息/断言宏；需要 `#[panic_handler]`。
- `lanc test`：MVP+；无并行/项目级发现/panic 捕获；测试源不能含 `fn main`。
- DAP 已做：标量/指针、结构体摘要+展开、`String`/`&str` 内容（≤4096）、`Vec`/`&[T]` 前 8 个标量/指针元素、固定数组（≤32 全字段；>32 前 32 + `... (N total)`；`.len` 真实；`a[≥32]` 报错）、枚举变体名（单位 `Color::Green`；带载荷 `Msg::Move`，**payload 不显示**）、`evaluate` 整数/bool + 成员/下标路径、`stopOnEntry`。
- DAP 未做：带载荷枚举 payload 字段/值、>32 数组第 32+ 字段、`Vec`/`&[T]` 聚合元素、结构体里带载荷枚举/切片、指针解引用、函数调用/浮点/char/寄存器、CFI/多帧、pause、词法块隐藏、跨平台/裸机。
- 测试孤儿：第 189 轮根因已修；第 189–196 轮门后均 0；用户侧 `lanc --run` 被外部强杀时子进程未保证随死。
- **Gate-L 未过、无发布**；P0 = GAP-03/07/25；GAP-24 未关闭；AI 铺路/AI-H 已移除，不进主线。

## 五、最近收口证据（第 196 轮）

- CI：run `49788577082`（`9ae1c96`，Rust 1.100.1）success；run `49790009820`（`f4db805`）**success**。
- release：run `49790009685`（`f4db805`）**success**；dev-latest Linux full 173,486,103 B（digest 04287c13... 与 SHA256SUMS-linux 一致；LLVM 23.1.7；doctor 0/0）。
- 本地门：exit 0 / **1255** / 93 result 行 / 诊断码 99 / 全门 484.7s；conformance 13 / 94.08s；探针 8 / 3.41s；DAP 13 / 8.01s；**门后孤儿 0**。
- 报告：13 / 102.84s / groups 211/211 / ELF equal+smoke true / 探针 8 / 3.73s / grammar 4 / wall 108.68s / commit `f4db805`（生成时 HEAD；代码基线 `b2c8057`）。
- 本轮提交：`45d2342`（package-full 修 manifest.llvm/man-env）、`9ae1c96`（CI/release 固定工具链+LLVM 23.1.7+严格 Sanity）、`45a622d`（Sanity 注解）、`f4db805`（LANC 绝对化）；收口规则/文档/docs_commit 待补（见 git log）。
- 账本：项目已用 **54/60**（剩 6）；目标已用 4/10；下一目标轮 5/10。
