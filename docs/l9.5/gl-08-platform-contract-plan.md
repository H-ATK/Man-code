# GL-08 平台契约 / host std 实施计划（Gate-L 项）

> 状态：🟡 **部分已落**（2027-01-01 核对）：G8-0 首刀（第 130 轮 OOM→panic）；G8-3 启动契约（GAP-18 第 141 轮）；独立 `std/` 运行时参考 55/55（std-host 分片 1–4）；**编译器侧 G8-5a**：`PlatformSpec` 能力投影 + `use std` 能力门 `E-PLATFORM-STD-UNAVAILABLE`（2027-01-01，见 `gl-08-platform-spec-wiring-2027-01-01.md`）。**GL-08 未关闭**；本文件只排实施顺序、交付物与验收，**不代表已实现**。
> 规范正文：`Man语言开发\设计文档/24-平台契约与host std.md`（下称 24 章）；GAP：22 章 **GAP-17（OOM/分配边界）**、**GAP-20（平台契约/host std）**、相邻 GAP-10（FFI/ABI）、GAP-18（启动/ISR 契约）。
> Gate 清单：`C:\Users\20823\Desktop\Man语言开发\规划清单\Man三环Gate清单.md` **GL-08**；共同门 **COMMON-01**。
> 纪律：GL-08 未过**不得开工编辑器/UI/Pure**（D72/D77）；不写工期，只写门/证据。

## 0. 为什么它在 Gate-L 里

24 章 §9.2 的结论是能力事实：编辑器/UI/Pure 的 host 侧需要**文件/进程/线程/时间/Unicode/错误**，而当前一条都不可用——
`String`/`Vec` 只是编译器内建子集（`malloc/free` 直映射、OOM 静默），没有 `std` 层、没有 `PlatformSpec`、没有 `E-PLATFORM-*`。
因此 GL-08 不是"编辑器阶段顺手做"，而是 **Gate-L 的语言出口项**，必须在语言环内完成。

## 1. 现状盘点（2026-12-14 核对，均为真）

| 项 | 当前 | 证据/缺口 |
|---|---|---|
| `core`/`alloc`/`std` 分层 | ⬜ 不存在；`l-*` 是编译器 crate，不是 std | 24 章 §7.2 目标 crate 均未创建 |
| allocator / `Region` / OOM | 🟡 **第一刀已落地（第 130 轮）**：`String`/`Vec`/`alloc` 的 malloc 失败一律 panic（有定义失败）；仍无 `try_*`、`Region`/`Pool`、分配器注入 | GAP-17；24 章 §4.2；`docs/l8/oom-policy.md` |
| host std 最小 API | ⬜ 全无（fs/process/env/thread/time/stdio） | 24 章 §4.3 R-24.3-a..f |
| freestanding 契约 | ✅ 启动契约（GAP-18 已关闭）：`cld`/`-mno-red-zone`/符号审计/ISR 浮点往返；⬜ 无 host std 断言 | 12 章 §12.3.5.1；24 章 §4.4 |
| FFI/ABI | 🟡 `extern "C"`/`#[no_mangle]` 最小可用；无版本化结构体/回调/Man↔C 互测；mangling 仅 `l.<name>` | GAP-10；24 章 §4.5 |
| `PlatformSpec` / `E-PLATFORM-*` | ⬜ 无实现；计划码**未进 `codes::ALL`** | 24 章 §4.7 R-24.7-d |
| RAII 句柄前提 | 🟡 `drop(v)`/隐式 Drop 部分落地；`Drop` trait/泛型 move/`panic=abort` 规则未做 | GL-04a 剩余 |
| 线程前提 | ⬜ 23 章线程模型/`Send`/`Sync` 未实现 | GL-04c |

## 2. 依赖与顺序（不跳）

```text
GL-04a 剩余（Drop trait/move/panic=abort） ─┐
GL-04b 用户泛型（thread::spawn<F> 需要）   ─┤
GL-04c 并发/内存模型（23 章；线程语义）    ─┼→ G8-2 线程/时间
GL-04d Cap 撤销/UserPtr（Unsafe 边界）      ─┘
G8-0 分层与 allocator（GAP-17）→ G8-1 fs/process/env → G8-2 thread/time/stdio
  → G8-3 freestanding/启动契约（GAP-18）→ G8-4 FFI/ABI（GAP-10）→ G8-5 PlatformSpec + 验收
```

- **G8-0 可以最先做**（不依赖泛型/线程）：`core`/`alloc`/`std` 分层 + `AllocError`/`try_alloc` + OOM 三选一（24 章 §5.3）。
- **G8-2 的 `thread::spawn<F: FnOnce()+Send>` 依赖 GL-04b/GL-04c**；没有泛型前只做 `Thread` 句柄/`join` 语义设计，**不提供半成品 API**。
- `File`/`Thread` 的关闭语义依赖 **RAII/Drop**（GAP-06）；GL-04a 未收口前不把句柄做成"安全 API 但泄漏"。

## 3. 分阶段交付（G8-0..G8-5）

### G8-0 分层与 allocator / OOM（GAP-17）\n\n> 进度（2026-12-14 第 130 轮）：**第一刀已落地**——`String::from`/`push_str`/`Vec::push`/`alloc` 的 OOM 从"静默空串/丢 push/null 交给安全代码"改为 **panic**（定义失败），IR 测试 `l-codegen-llvm/tests/oom.rs` 4 条；策略与证据见 `docs/l8/oom-policy.md`。**未做**：`try_*` 可恢复 API、`Region`/`Pool`、freestanding 分配器注入、OOM 注入运行级测试。

**交付**
- 新建 `core`/`alloc`/`std` 的 crate 骨架（或先最小 `alloc` 层）：依赖方向 `std → alloc → core`；`core` 不依赖 OS。
- `alloc::AllocError`；`try_alloc`/`try_reserve`；默认分配失败策略**写死一种**（24 章 §5.3：abort 还是 `Err`，不允许"两边都行"）。
- freestanding 无注入分配器 + 有分配点 → **编译错误/链接期明确失败**；注入 `Region`/`#[global_allocator]` 后可分配。
- 禁止 malloc 直映射的静默 null：`String::from`/`push_str`/`Vec::push` 走 `try_*` 或 abort 前有定义错误。

**测试（映射 24 章 T-24-HS-02/03、T-24-FS-01）**
- `alloc_failure_is_defined`（注入失败分配器：abort/panic 或 `Err`，二选一写死）
- `try_alloc_returns_err_not_null`
- `freestanding_without_alloc_rejects_allocation`
- `freestanding_region_try_alloc_budget`
- `no_alloc_still_enforced`（复用现有 `#[no_alloc]` 调用图测试）

**出口**：OOM 策略写死并有负例；`--freestanding` 有分配点报错路径自动化；`no_alloc` 回归不退化。

### G8-1 文件 / 进程 / 环境 / 文本（host std 第一批）

**交付**
- `Path`（平台原生表示，24 章 §4.6-e）；`fs::read/write/open`、`File::read/write`、`remove/metadata/read_dir`（最小集）；错误 `io::Error { kind, code }`（无堆）。
- `process::args/exit`、`env::var/vars/set_var`（`set_var` 单线程启动期约束写清）。
- 文本：`str::chars/bytes/char_indices/is_char_boundary/get`、`String::from_utf8`/`push_char`（错误 `Utf8Error`/`AllocError`）。
- `print`/`kprint` 与 `io::stdout/stderr` 的分工写清（24 章 R-24.3-e）。

**测试（T-24-HS-01 一部分、T-24-TXT-01）**
- `fs_read_write_roundtrip`
- `fs_invalid_path_is_err_not_ub`
- `file_short_write_not_silent_success`
- `args_env_roundtrip`
- `unicode_boundary_get_none`
- `from_utf8_invalid_is_err`
- `string_push_char_alloc_error_defined`

**出口**：Windows/Linux 宿主真实文件读写；无堆错误类型；Unicode 边界负例通过。

### G8-2 线程 / 时间 / stdio（依赖 GL-04b/c）

**交付**
- `thread::spawn<F: FnOnce()+Send+'static> -> Result<Thread, thread::Error>`、`Thread::join(self)`；`spawn` 可失败、不静默同步降级；panic=abort 语义写清（与 11/23 章一致）。
- `Instant`/`Duration`（单调时钟）、`sleep`（EINTR 重试写死）；`SystemTime` 明确 1.x（OQ-24-04）。
- `io::stdout/stderr` + `io::Write::write_all`；缓冲/锁语义文档化。

**测试（T-24-HS-01、T-24-EDIT-01 一部分）**
- `thread_spawn_join`
- `thread_spawn_failure_is_err`
- `join_consumes_handle`（move 语义）
- `instant_is_monotonic`
- `sleep_retries_eintr`
- `stdio_write_all_short_write_retry`

**出口**：两线程 create+join；时间单调；写失败返回 `Err`；编辑器 host 前置 fixture 能编译。

### G8-3 freestanding / 启动契约（GAP-18）——✅ 启动契约已关闭（2026-12-14 第 141 轮）

**交付**
- ✅ `_start` 先 `cld`；x86_64 `-mno-red-zone`；`.bss` 清零；启动状态契约写入 12 章 §12.3.5.1（已保证/环境要求/不保证）。
- ✅ `llvm-readelf -d` 无动态段、`llvm-nm -u` 为空的自动化审计（第 139 轮，`crates/lanc/tests/symbols.rs`，x86_64+i386）。
- ✅ ISR 保存 x87/XMM + QEMU 浮点往返（第 140/141 轮，`crates/lanc/tests/fp_context.rs`）。
- ⬜ freestanding 禁止 host std（`use std` → `E-PLATFORM-STD-UNAVAILABLE`；当前无 `std`，属 G8-0/G8-1）。

**测试（T-24-FS-01）**
- `freestanding_start_clears_direction_flag`（IR/反汇编断言 `cld`）✅
- `freestanding_no_red_zone`（IR 属性）✅
- `freestanding_undefined_symbols_empty`（`llvm-nm -u` 自动化）✅
- `isr_restores_xmm_and_x87_state`（QEMU 浮点往返）✅
- `freestanding_std_unavailable` ⬜

**出口**：QEMU 启动 smoke 不退化；符号审计已在 `check.cmd`（`symbols.rs` 进 workspace 测试）。

### G8-4 FFI / ABI（GAP-10）

**交付**
- C ABI 子集 + 回调（函数指针）+ 版本化结构体规则；`repr(C)` 按值往返；错误码；Man→C、C→Man 双向互测。
- mangling 契约（`l.<name>`/`#[no_mangle]`）与 ABI 版本不匹配的有定义错误。

**测试（T-24-ABI-01）**
- `c_calls_man_export`
- `man_calls_c_callback`
- `repr_c_struct_by_value`
- `abi_version_mismatch_defined_error`

**出口**：真实 host C 互测；版本化规则进 12 章；不把未验证 ABI 当稳定。

### G8-5 PlatformSpec + 总验收

> 进度（2027-01-01，G8-5a）：`PlatformSpec`（`l-types`；`from_triple`：host/裸机/wasm32/UEFI）+ `resolve_with_platform` + `use std` 能力门
> （`has_os=false` → `E-PLATFORM-STD-UNAVAILABLE`，已进 `codes::ALL`；host 仍 `E-LIB-NOT-FOUND`）已落；7+8 定向测试。
> **未做**：其余 8 个 `E-PLATFORM-*`、Man 可见 `std` 模块/`use std::*` 真实解析、target.json 收窄/冲突、`lanc env --json` 的 `std`、
> `lanc doctor` D3、编辑器 host fixture、`std/` 进根工作区/CI。**GL-08 / GAP-20 仍 OPEN。**

**交付**
- `PlatformSpec`：`has_os/has_threads/has_fs/has_alloc/has_stdio/has_time`，由构建目标决定（源码不得覆盖）；`TargetSpec`（12 章）同步。
- `E-PLATFORM-STD-UNAVAILABLE` / `E-PLATFORM-NO-{THREADS,FS,ALLOC,STDIO,TIME}` / `E-PLATFORM-ALLOC-NOT-INJECTED` / `E-PLATFORM-SPEC-CONFLICT` / `E-PLATFORM-DEP-DIRECTION` 进 `codes::ALL` + 18 章生成表；负例：none 目标 `use std`/用 `fs` 必须编译错误。
- 编辑器 host 前置 fixture（fs+thread+time+env+text）编译并运行；`lanc env --json` 的 `std` 路径有效；`lanc doctor` D3 不再是 skip。

**测试（T-24-PLAT-01、T-24-EDIT-01）**
- `platform_spec_from_target`
- `platform_spec_cannot_be_overridden`
- `none_target_use_std_rejected`
- `none_target_fs_rejected`
- `editor_host_fixture_runs`（Windows/Linux）

**出口**：24 章 §5.2 平台矩阵每格有证据；`E-PLATFORM-*` 全部进诊断表；GL-08 的 3 条清单项全绿。

## 4. GL-08 完成定义（Gate 判据）

对照三环清单 GL-08 与 22 章 GAP-20：

- [ ] core/alloc/std 分层、allocator/`Region`/OOM（GAP-17）落地，OOM 有定义、负例可失败；
- [ ] host std 最小 API（文件/进程/线程/时间/Unicode/stdio）Windows/Linux 真实可用；
- [x] freestanding 启动契约（`cld`/`-mno-red-zone`/符号审计/ISR 浮点往返）自动化（GAP-18 第 141 轮关闭）；⬜ 无 host std 断言；
- [ ] FFI/ABI 子集 + 版本化 + 双向互测（GAP-10）；
- [ ] `PlatformSpec`/`E-PLATFORM-*` 编译期拒绝能力缺失（GAP-20）；
- [ ] 编辑器/UI/Pure 的 host 侧 fixture 可用；**未过不得开工编辑器/Pure**；
- [ ] COMMON-01 相应证据（可复现构建/无账号遥测/诚实状态）。

**证据命令（文件不存在时不得假装跑过）**
```powershell
cargo test -p lanc --test checks -- no_alloc
cargo test -p lanc --test platform      # 计划：tests/platform.rs
cargo test -p lanc --test abi           # 计划：tests/abi.rs
cargo test -p lanc --test boot
llvm-nm -u <freestanding产物>            # 期望为空
llvm-readelf -d <freestanding产物>       # 期望无动态段
```

## 5. 风险

| 风险 | 缓解 |
|---|---|
| 变成"写一个完整 std"的无限工程 | 只做 24 章 §4.3 最小集；OQ 扩展项明确推迟 1.x |
| 隐藏分配（`fs::read` 内部 String 等） | 每 API 走 24 章 §6.2 不隐藏检查清单；错误类型无堆 |
| OOM 语意二义（abort vs Err） | G8-0 先写死一种并加负例；不允许两套并存 |
| 线程 API 依赖未完成的泛型/并发 | 顺序锁死：GL-04b/GL-04c 未过不做 G8-2 线程 |
| freestanding 符号审计缺失导致"假 freestanding" | G8-3 把 `llvm-nm -u` 自动化纳入 exit 条件 |
| 把 host std 当"编辑器先行" | D72/D77：GL-08 未过不写编辑器/Pure 代码 |

## 6. 与其他计划的关系

- `docs/l9.5/implementation-plan.md` §9 是 GL-08 的摘要；**以本文件为执行版**。
- `docs/l7/dogfood-plan.md`：dogfood 需要 host std 的文件/线程/时间，**排在 GL-08 之后**。
- `docs/l7/contract-generation-plan.md`：`E-PLATFORM-*` 进诊断表后，GL-07 的生成表自动覆盖。
- 17 章 §3.7.1：host std 属 Gate-L；NLL/宏/完整 `Box`/`HashMap` 不属。
