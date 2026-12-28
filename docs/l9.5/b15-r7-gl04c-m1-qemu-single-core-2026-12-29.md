# B15-R7（B15 第七轮；**GL-04c M1 §9-2：QEMU 单核非竞争 4 O 级运行**——新测试 `gl04c_m1_qemu`）——7 项断言（spin_lock 读/写/早返回；call_once/once_get 标量与聚合；once_get 前 None）在 **x86_64 QEMU 单核（不传 `-smp`）** 四档 `-O0/-O2/-O3/-Os` 串口 **`BLK`** 一致；tests **1997**（evidence 2001）；**§9-2 QEMU 缺口关闭**；**asm 断言与 verify/independent/全量门/CI 4/4 仍缺 → M1 未达退出标准**；不关闭 GL-04c——2026-12-29

> **状态（B15-R7，2026-12-29 19:3x 起）**：**B15 第七轮**（B14 40/40 收口后 D413 连续制接批；goal active）；**B13 40/40 自停（`5697b1ba`；clean 0/40）**；**B12 停 1/40、B11 停 6/40、B10 停 28/40**；**B9 40/40、clean 36/40 不变**；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡 未完成**；**GL-04c M1 进行中（task-147；非竞争/单线程/x86_64 切片 SL/OC 全条已落；OC-5 探测 R1；B15-R6 审计）**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GL-04c M1 QEMU 单核非竞争 4 O 级运行；§9-2 缺口）
- **新测试文件 `crates/lanc/tests/gl04c_m1_qemu.rs`**（`gl04c_m1_qemu_single_core_4_opt_levels`）：用 **QEMU x86_64（`-m 128 -serial file:… -display none -no-reboot`；不传 `-smp` → 默认单核）**启动 `lanc --freestanding` 生成的 M1 示例内核；`-O0/-O2/-O3/-Os` 四档串口一致。
- **内核（`M1_KERNEL`）7 项断言**（全部成立 → 串口 `K`；任一失败 → `F`；串口期望 **`BLK`** = 加载器 `BL` + 通过 `K`）：
  1. `once_get(&*O)` 在 `call_once` 前 → `Option::None`（`a0=0`）；
  2. `lock_demo()`：`spin_lock(&*L)`、`*g` 读 0、`*g = v+5` 写、**早返回**（guard drop → release store）→ 5；
  3. `call_once(&*O, init)` → 7（`init` 返回 7）；
  4. 再 `once_get(&*O)` → `Some(7)`；
  5. `call_once(&*T, init2)` → `(3,4)`（**聚合 `Once<(i64,i64)>`**）；
  6. `once_get(&*T)` → `Some((3,4))` → `x.0+x.1` = 7；
  7. 聚合 `t.0=3`、`t.1=4`。
- **实跑**（本机 QEMU `C:\Program Files\qemu\qemu-system-x86_64.exe`；`--nocapture`）：
  `GL04C_M1_QEMU_SINGLE_CORE serial=BLK opt_levels=4 (no -smp; non-contention; x86_64)`；`test result: ok. 1 passed; … finished in 22.28s`。
- **边界/声明**：**单核（默认 1 vCPU，无 `-smp`）、非竞争、x86_64**；**不验证互斥/HB/自旋竞争/多核/弱序**（M1 不宣称；M2+）；**不称安全/多核/GL-04c 关闭**；无 QEMU 时测试跳过（同 `qemu.rs`；不假装验证过）。
- **排障记录（重要，非编译器缺陷）**：首版用 `asm!("outb $0, $1", in(reg) ch, in("dx") port)`（动态 `%al`）→ LLVM 把 `ch` 分配到 `%r9b`，`outb %r9b, %dx` 非法（x86 端口 DX 形式只接受 AL）→ 构建失败；改固定立即数 `movw $$0x3F8, %dx; movb $$N, %al; outb %al, %dx` 后 `-O2/-O3/-Os` 曾出现末位丢失——根因是 **inline asm 写了 `%al/%dx` 但未声明 clobber（v1 asm 仅支持 in/out；`out("al")` 形式不可用）→ LLVM 保留跨 asm 活值被破坏（测试内核 UB）**，**不是编译器 miscompile**；最终改**固定立即数输出 + 内核内 7 项比较后只打印一个 `K/F`**（无动态寄存器分配）→ 4 O 全部 `BLK`。**不登记 FN/P0**。（另：`outb %r9b` 的非法 asm 由 LLVM 正确报错。）
- 计数：tests 1996→**1997**（新测试 1）；evidence OK（bins **130**；快照 tests=2001 ignored=6 cargo-passed=1995 门预期=1997）；clippy **0**；contract-bi **PASS**；miscompile 72/72；矩阵 129；borrow 179；R-12 11/11 均不变。

## 2. M1 退出标准审计更新（§9；见 `gl-04c-m1-exit-criteria-audit-2026-12-29.md` 的 R7 更新）
- **§9-2 QEMU 单核非竞争 4 O：✅ 已补（本轮；7 断言、4 O 级 `BLK`）**——此前缺口关闭（其余 M1 host 4 O 证据保留）。
- **仍缺**：**§9-4 asm 断言（x86_64）未做**（`lanc --emit-asm` 已确认可用；仅 IR 断言）；**§9-7 verify + independent + 全量门 + CI 4/4 未完成**；§9-6 23 章/03/教程/手册同步与 v2 一致性复核待 Lead；§9-3 的 `E-STATIC-NOT-SYNC` 不可达/近似点不变。
- **结论：M1 仍未达退出标准（asm、verify/gate/CI），不称 M1 完成/安全/多核；不关闭 GL-04c；不写 1.0 就绪。** 下一步：asm 断言；回填 CI；锁窗口全量门；Lead/task-147 verify/independent/文档。

## 3. CI / 门 / 锁（本轮查询）
- **新确认 success：R36 `c456ccc2`**；success 合计：R1–R4、R8、R9、**R15–R26**、**R28**、**R30–R34**、**R35 补 `19b3afc2`**、**R36**；**failure 保留**：**R10–R14**（BI 漂移，修复前）、**R35 主 `1336f02f`**（探针缺失；已由补提交 success 验证修复；不追溯）；**仍 in_progress**：R27 `cd032b6d`、R29 `207cfcb8`、R38 `9bd2a952`、R39 `bc359746`、B15-R2 `a80b29cb`、B15-R3 `19b0e8d7`、B15-R4 `a5f44d70`、B15-R5 `2c1159d0`；R37/R40/B15-R1/R6 skip；B13 终稿产品轮 32/32 success（R9/R35 att2）。
- **锁/全量门**：`ai-write.lock` 仍存在（1B；mtime 2026-12-28 12:19 旧）但**打不开（句柄被占）**；无 cargo/lanc/qemu 进程（本轮 QEMU 已 kill/wait，无孤儿）→ 依 D407 不回收 → **全量门未跑**；B14 clean 0/40、B15 0/7；不称 clean。
- **并行 Lead**：task-173 verify（B14 R1–R8 探针 34/34）；task-174 independent（R1–R8：34/34；无新 FN/P0/IR）；D398 待用户；不关 GL-01/GL-10。

## 4. 边界/记录
- 本轮改动：`crates/lanc/tests/gl04c_m1_qemu.rs`（新，1 测试）、`docs/l9.5/evidence-counts.json`、报告/审计更新/B15 台账 R7/P-413/21 §649/17/三环/AGENTS/HANDOFF/manifest；单次推送（含测试）；D363/D365；D367 public 免费。
- 不动 IR-83（OPEN）；不新开 IR/P0；不关闭 GL-04c；矩阵行 129 不变；borrow 179；R-12 11/11（`AADCC60594F1B8FA`）。
- **下一步（B15-R8+）**：**asm 断言（x86_64）**（`lanc --emit-asm`：`lock cmpxchg`、acquire/release `mov`、fence、guard drop release 等；§9-4 缺口）；回填 CI；锁窗口全量门；GL-11j 批 57+；SL-2 一般 borrow（P-384；待 Lead）；交 Lead/task-147 独立 verify；D398 等用户项。
