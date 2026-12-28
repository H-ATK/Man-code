# GL-04c M1 — OC-5 探测（B15-R1，2026-12-29）：init panic → fail-stop / 挂起（非 UB）

> 性质：**探测证据（脚本 timeout；非 cargo 测试；不进 tests 计数）**；mainline 自测；非验收。B15 R1；B14 40/40 收口后 D413 连续制 → B15。**不关闭 GL-04c；不称 M1 完成/安全/多核。**

## 程序
- `P0_control.man`：`init() -> 7`；`call_once(&*O, init)` → 7 → exit 0。
- `P1_init_divzero_panic.man`：`init()` 内 `let z: u64 = 0u64; return 5u64 / z`（除零 → panic；`#[panic_handler] fn on_panic() ! { loop { } }` → 死循环）。`main` 仅 `call_once(&*O, init)`。

## 运行（`lanc -O0 --run`；`Popen` + poll 0.5s×12；超 6s 无返回即判挂起并 kill 本进程）
| 用例 | 结果 |
|---|---|
| P0_control | **exit 0**，elapsed ~1.0s（正常） |
| P1_init_divzero_panic | **HUNG >6s（timeout；kill）**——除零触发 panic → handler `loop {}` → call_once 永不返回 |

## 结论（OC-5 语义，M1 非竞争/单线程）

- init panic（除零）→ fail-stop（进程不返回；`on_panic` 为 `loop {}` 时挂起）；**call_once 不返回**（无重试/无恢复）；与**定义失败/死锁**口径一致（**不 UB**）。
- 与 R29 状态机一致：init 在 `CAS(0→1)` 赢家路径里 panic → **state 留 1（InProgress）**；若并发对手进入 `chk` 见 st==1 → 回 chk 自旋 → 卡住（单线程探针未观测对手；依 R29 IR 状态机推得）。
- **限制**：单线程探针（挂起本身）；未做多核/多线程对手观测；未做「panic 后恢复」；panic handler 必须 `loop {}`（返回 `!`）——若 handler abort 则进程终止（同样 fail-stop）。
- **不称安全；不新开 IR/P0；IR-83 OPEN；不预判 v57。**
