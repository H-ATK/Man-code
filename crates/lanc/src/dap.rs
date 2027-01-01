//! `lanc dap` —— Debug Adapter Protocol（stdio）。
//!
//! 范围（v1，Windows x64）：
//! - 行断点：用 `llvm-dwarfdump --debug-line` 读产物行表，行号 ⇄ 地址；
//! - 启动 / 继续 / 单步（`next` 会识别常见 `call` 并设临时断点，`stepIn` 单步到行变化）；
//! - `stopOnEntry` 停在 prologue 之后的第一条语句（第 175 轮；避免 RSP 未调整时按 `DW_OP_fbreg` 读错局部变量）；
//! - `threads` / `stackTrace`（单帧，RIP 所在函数）/ `scopes` / `variables`
//!   （**寄存器** + **标量/指针/结构体/String/Vec 聚合局部变量/参数**，第 162/177/178/179/180 轮；读 DWARF `DW_OP_fbreg`；
//!   指针以 `T *`/`void *` + 16 位十六进制地址显示，不解引用；结构体显示 `Name { f: v, ... }` 摘要，
//!   Locals 里可经 `variablesReference` 展开子字段（第 179 轮；嵌套结构体可继续展开）；
//!   `String`/`Vec` 显示 `{ ptr, len, cap }` 元数据（第 180 轮）；`String`/`str`/`&str` 读 `ptr+len`
//!   显示内容（第 181 轮；最多 4096 字节）；`Vec<T>` 显示前 8 个元素（第 182 轮；元素：标量/指针/枚举/结构体/String）；
//!   固定数组 `[T; N]` 显示 `{ 0: v, 1: v, ... }` 并可展开（第 183 轮；摘要 >32 只发前 32 字段 + `... (N total)`，第 188 轮；
//!   **第 269 轮起展开可列出 32+ 字段（最多 128 个，超 128 追加 `... (N total)` 占位）、`evaluate a[idx]` 支持任意合法下标
//!   （标量/指针/结构体/String/枚举/嵌套数组；越界照旧报错）**）；
//!   切片 `&[T]` 显示 ptr/len + 前 8 个标量/指针元素（第 184 轮）；`&str` 参数读内容；
//!   枚举显示变体名（`Color::Green`，第 185 轮；第 191 轮起带载荷枚举显示变体名如 `Msg::Move`；第 197 轮起
//!   显示/展开 payload 值：`Msg::Move(9)`、`Shape::Line(3, 4)`；位置字段名 `0`/`1`…；可经 ref 展开，
//!   `evaluate` 支持 `m.0`/`m[0]`；第 199 轮起结构体字段里的枚举显示值（`Holder { color: Color::Green, msg: Msg::Move(7) }`），
//!   `Vec<Enum>`/`&[Enum]` 显示前 8 个枚举元素（`elems: [Msg::Move(9), Msg::Quit]`），`evaluate v[0]` 可用；
//!   第 270 轮起 `Vec`/`&[T]` 展开列前 32 个元素（原前 8；超 32 追加 `... (N total)` 占位；嵌套各层同规则；
//!   摘要 `elems:` 仍前 8 + `... (N total)`）；第 201 轮起 `Vec<结构体>`/`Vec<String>` 显示聚合元素（`elems: [Point { x: 1, y: 2 }, ...]`、`elems: ["hi", "yo"]`），
//!   `evaluate pts[0]`/`names[1]` 用结构体 DIE 的 `DW_AT_byte_size` 步长；第 204 轮起展开 Locals 里
//!   `Vec`/`&[T]` 的引用时除 ptr/len/cap 外追加前 8 个元素子项 `[0]`…（结构体/String 元素带子 ref 可继续
//!   展开字段；标量/枚举元素只显示值；仍受 8 元素上限约束）；第 205 轮起结构体/数组字段里的带载荷枚举
//!   与 `Vec<Enum>` 元素也带子 ref（payload 字段 `0`/`1`… 可展开；unit 变体无子 ref）；第 206 轮起
//!   `evaluate` 支持 payload 子路径（`h.msg.0`/`h.msg[0]`、`v[0].0`/`v[0][0]`）；unit 变体/越界字段返回错误；
//!   第 209 轮起 `Vec<T>`/`&[T]` 的元素类型递归发 DIE 并进 retainedTypes：嵌套 `Vec<Vec<T>>` 内层
//!   `Vec<T>`、`Vec<Point>` 的 `Point`、`Vec<String>` 的 `String` 无需另设同类型局部变量也能显示/展开；
//!   `evaluate` 深层路径 `outer[0][1]`、`outer[1].len`、`pts[0].x` 可用；
//!   第 217 轮起 `Vec<&str>`/`Vec<&[T]>` 元素按 16 字节矮引用读内容（`Vec<&str> { ..., elems: ["hi", "yo"] }`、
//!   `Vec<&[i64]> { ..., elems: [&[i64] { ptr: ..., len: 3, elems: [1, 2, 3] }] }`，类型名 `Vec<&str>`/`Vec<&[i64]>`）；
//!   `evaluate v[0]`/`vs[0]` 可用；不再把 `&str` 元素误当 8 字节指针；
//!   第 220 轮起 `Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 元素解引用显示被指值
//!   （类型名 `Vec<String *>`/`Vec<Point *>`/`Vec<Msg *>`；`elems: ["hi", "yo"]`/`[Point { x: 3, y: 4 }]`/`[Msg::Move(9)]`）；
//!   `evaluate vs[0]`/`vp[0].x`/`vm[0].0` 路径可用；
//! - `evaluate`（第 174/176/186 轮）：当前帧标量局部变量/参数名、整数/布尔字面量，
//!   整数/布尔标量表达式（`+ - * / %`、比较、`&& || !`、括号；短路；除零/溢出报错），
//!   以及成员/下标路径（`p.x`、`a[1]`、`a.len`、`v[1]`、`v.len`；第 186 轮；只读，不调用）；
//!   第 216 轮起支持指针局部变量解引用 `*p`（标量 pointee，如 `*const i64`/`&i64` 读值；
//!   第 221 轮起聚合/枚举/`String`/`Vec` pointee 也发真实 DWARF baseType：`*const Point`→`Point *`、
//!   `*const Msg`→`Msg *`、`&String`→`String *`，`*pp`/`*mp`/`*sp` 分别显示结构体摘要/枚举变体+payload/字符串内容；
//!   第 228 轮起指针指向指针（`*const *const T`/`&*const T`）也发真实 baseType（`i64 **`），`evaluate **pp`
//!   逐层解引用（至多 8 层 `*`；`*pp` 得到 `i64 *` 地址；层数超过实际 → “不是指针”明确报错）；
//!   第 231 轮起复合指针表达式：`(*pp).x`/`(**pp).x`（括号解引用后接成员/下标）、`*p + 1`/`*p * 2`/`*p == 7`
//!   （解引用结果参与整数/bool 标量表达式）、`p.x`/`h.p.x`/`*h.p.x`（路径中指针字段/局部自动解一层，至多 8 层；
//!   空指针/`void *`/层数过多明确报错）；
//!   第 254 轮起浮点表达式：浮点字面量（`1.5`/`1e3`/`1.5e-3`/`2.5f32`/`1.5f64`）、`f32`/`f64` 局部、
//!   指针解引用浮点（`*fp`、`*fp + 1.5`、`*fp + *fp`、`(*fp) * 2 + 1`、`*fp == 1.5`）、浮点与整数混合
//!   观察求值（`*p + f` → 8.5）、浮点比较/逻辑（`f + 1.5 == 3`）；除零/取余零/非数字逻辑报错；结果统一
//!   按 `f64` 显示（`format!("{}", f)`，观察用不复制 Man 精确类型规则；纯变量仍按原类型显示）；
//!   第 235 轮起复合指针算术：括号解引用/成员之后再接标量表达式（`(*pp).x + 1`/`(*pp).x * 2 + 1`/
//!   `(*pp).x + *q`）与右侧同为解引用（`*p + *q`/`*p * *q`/`*p == *q`）；左侧/右侧解引用结果须为标量
//!   （整数/浮点/bool/char）；非标量/非指针/更复杂混合（`*p + 1 + *q`、`*p.f()`）明确报错；
//!   第 238 轮起 `Vec<*const T>`/`Vec<&T>`（标量被指类型）与 `&[*const T]` 元素自动解引用显示值
//!   （`elems: [7, 3, 0x0000000000000000]`；空指针显示地址、读失败 `?`；Locals `[i]` 子项一致；
//!   `evaluate v[0]` 仍返回指针地址，可用 `*v[0]` 解引用）；
//!   `void *`（不可表示 pointee）、非指针、读失败明确报错）；
//! - 异常停住（第一次机会），`exited` / `terminated` 事件。
//! - 第 288 轮：**词法块结束隐藏**——Locals/`evaluate` 按源码 `{}` 估算变量声明所在块的结束行，
//!   出块后隐藏块内局部（同名外层变量恢复可见；同名遮蔽按最近声明行）；调试目标的 stdout/stderr
//!   不再继承 DAP 协议管道（程序里的 `print` 曾写进父进程 stdout 破坏 Content-Length 帧）。
//! - 第 423 轮：**调试目标输出转发 `output` 事件**——调试目标 stdout/stderr 重定向到
//!   `%TEMP%\lanc-dap-<adapter-pid>.{stdout,stderr}.log`（仍不继承 DAP 协议管道）；在停点（`stopped` 前）、
//!   退出（`exited` 前）按行增量读成 `output` 事件（`category`=`stdout`/`stderr`；两流各自保序、跨流在停点
//!   合并时 stdout 先）；目标持续运行且无停点时**不会实时流式**（只在停点/退出送达）；`disconnect
//!   keepDebuggee` 时日志留给目标继续写、由 403 清扫（死 PID，含 `.stdout.log`/`.stderr.log`）回收；
//!   会话结束/异常退出删除日志（keep 除外）。
//! - 第 289 轮：**运行中 `pause`**（读请求线程 + 等待调试事件 20ms 轮询；`pause` → `DebugBreakProcess`
//!   → 显式冻结目标线程并把停点切到主线程——DebugBreakProcess 的断点落在它注入的辅助线程上，
//!   行号/寄存器/Locals 必须取主线程；`stopped` reason=`pause`，应答先于事件；resume 时放行冻结
//!   线程；停住后重复 `pause` 只应答）。
//! - 第 291 轮：**`next` 断点正好落在 `call` 上时关 TF**（此前统一打开的 TF 未关 → 单步进被调函数、
//!   在其首行 `fn` 行就按 step 停住，`next` 退化成 `stepIn`）；补 pause 边界：`pause`→`next`→
//!   `continue`→再 `pause`；`next` 跨调用（返回地址临时断点）期间 `pause` 停在 callee（主线程）；
//!   已停住时 `pause` 只应答、后续 `continue` 不注入 pause 停点。
//! - 第 295 轮：`evaluate` 的 `frameId` 校验——越界报错（`frameId=N 越界（当前停点只有 M 帧）`）；
//!   调用者帧（frameId>1）里含 `$reg` 的表达式曾明确报错（寄存器未恢复）；GL-11e 切片 2 起改为
//!   恢复并支持调用者帧**非 volatile** 寄存器（rip/rsp/rbp/rbx/rsi/rdi/r12..r15），volatile
//!   （rax/rcx/rdx/r8..r11）仍明确报错、不静默给当前线程寄存器；调用者帧的普通局部/表达式仍正常；
//!   `jmp`/尾调边界实测当前 codegen 不可达（`-g`/`-g -O2`）。
//! - 第 292 轮：**多帧栈回溯 + 调用者帧 Locals/evaluate**——PE `.pdata`/`.xdata` 展开（RSP 帧与
//!   RBP 帧寄存器帧；不依赖 DWARF CFI；仅 Man 函数帧，CRT 边界即停）；`stackTrace` 返回 top→callers
//!   （id 1..N）；`scopes` frameId=N 返回 Locals ref=100+N + Registers ref=200+N（帧 1 仍 ref=2/1）；
//!   `evaluate` 按 frameId 取对应帧局部（表达式/聚合路径）；调用者帧 `RBP` 帧基与聚合子变量可用。
//! - GL-11e 切片 2：**调用者帧 `$reg`/Registers 恢复**——PE `.pdata`/`.xdata` 的 unwinding 同时恢复
//!   非 volatile 寄存器（RBX/RSI/RDI/R12..R15 及 RBP；RSP/RIP 由展开给出）；调用者帧 Registers 列出
//!   17 个寄存器：已恢复者显示 `0x…`，volatile（RAX/RCX/RDX/R8..R11）显示「不可用」；`evaluate`
//!   在调用者帧可读已恢复寄存器与表达式（`$rbp`、`$rsp as i64` 等），volatile `$rax` 明确报错；
//!   不返回当前帧寄存器值。RIP 为调用指令地址（`call_pc`，与该帧显示行一致）。当前 `-g`/`-g -O2`
//!   实测 Man 函数均为 RSP 帧（`DW_OP_reg7 RSP`）；RBP 帧恢复路径沿用既有 unwind，未在 Man RBP 帧样本
//!   上端到端验证（RBP 在 RSP 帧调用链里按非 volatile 值传播）。
//! - GL-11e：**Globals（全局/静态变量）**——`-g` CU 级 `DW_TAG_variable` + `DW_OP_addr` 由 `parse_globals`
//!   解析（DIE 地址 + `image_delta` 得运行时地址）；`scopes` 所有帧都含 `Globals` ref=3；`variables` ref=3
//!   列出标量/指针/聚合/枚举/String/Vec/切片等（聚合/载荷枚举带子 ref 可展开）；`evaluate` 全局名可用
//!   （本地/参数优先遮蔽全局；局部未声明/出块时全局可见）；`variables` 有效引用新增 3=Globals；
//!   `DW_AT_decl_line`/`file`（2027-01-01）由 `GlobalVar` 解析：Globals 变量带
//!   `declarationLocationReference`，`locations` 请求返回 `{source:{path},line,column}`；
//!   `evaluate` 支持 `::G`/`::G.x`/`::G + 1` 显式全局限定（同名局部仍遮蔽裸 `G`）；
//!   读失败/未支持类型跳过不显示假值。
//! - GL-11e（ISS-20270101-06 子项 1）：`Box<T>`/`HashMap<K,V>` 局部/参数发合成类型 DIE 与
//!   `DILocalVariable`——`Box<T>` 显示 `Box<T> { ptr: 0x… }`（内容不解引用）、`HashMap<K,V>` 显示
//!   `HashMap<K,V> { ptr, len, cap }` 元数据并可展开字段（不列键值条目）；`evaluate` 名称/摘要可用。
//! - 第 293 轮：**`stepOut` 用 PE 展开求返回地址**（旧实现对 `RBP!=0` 读 `[RBP+8]`，在 RSP 帧函数上
//!   取错地址 → 临时断点永不命中、程序直接跑完）；顶层 `main`（返回 CRT）的 `stepOut` 直接跑到退出
//!   （不再停在 CRT/未知地址）；`stepOut` 运行中 `pause` 停在被调函数；补回归 inner→outer（RBP 帧）→main。
//! - GL-11e：**panic 故障帧**——在 `l.panic`（用户 `#[panic_handler]` 的 DWARF 符号）入口装隐藏断点；
//!   命中报 `reason=exception`、`text` 说明 panic 故障帧、`exceptionInfo` 返回 `exceptionId="panic"`；
//!   `stackTrace` 顶层为 `l.panic`、调用者帧为 panic 调用所在函数（帧名/行号/可见局部/`evaluate` 可用；
//!   调用者帧行号=panic 表达式行：fixer `3376fbaae` 修 open-issues `ISS-20270101-03` 后，`l.boom` 的
//!   溢出 `call @l.panic` 归到 `return m + x` 行，声明行之前的局部因此也可见；DAP 只如实报 DWARF 行表）；
//!   `continue` 先单步越过入口再继续执行 handler（`loop {}` 或 `exit` 型都行）；`disconnect keepDebuggee`
//!   的 `detach` 会还原入口原字节（不把 0xCC 留给目标）。用户断点/临时断点/pause 清理/`pending_reinsert`
//!   与断点同路径；找不到 `l.panic`（无 handler/被 DCE/无 DWARF）则不装，行为与旧版一致。
//!
//! 明确**没做**（不假装支持）：
//! - 元素数超过 128 的固定数组完整字段（展开到前 128；其余下标用 `evaluate a[idx]` 求值）；结构体字段里的其它复杂类型（未完整验证，可能显示 `?`）；
//!   `Vec` 展开超过 32 个元素子项（前 32 + `... (N total)` 占位；嵌套 `Vec<Vec<T>>` 各层同规则；摘要 `elems:` 仍前 8 + total；完整访问用 `evaluate v[i]`）；
//!   payload 字段类型不可用 DWARF 表示时该变体只显示变体名；
//!   DWARF 未发的变量不显示；`Box<T>`/`HashMap<K,V>` 局部已发合成 DIE（2027-01-01，ISS-06 子项 1），
//!   但 Box 只显示 `{ ptr }` 不解引用内容、HashMap 只显示 `{ ptr, len, cap }` 不列键值条目；`static`/全局已由 emit `6d2ac69a4`
//!   发 DIE 并由本代码显示；2027-01-01 起全局 DIE 带 `DW_AT_decl_line`（MIR `MirGlobal.span`），Globals 经
//!   `declarationLocationReference`/`locations` 可跳声明行、`::G` 可显式限定全局；`print(...)` 行表已复核
//!   有独立行（ISS-06 子项 3 验证满足）；
//!   更复杂的复合表达式（函数调用/方法调用 `*p.f()`）、跨平台/裸机；char 字面量/变量与比较见第 262 轮；
//!   `evaluate` 支持聚合成员/下标路径（含 `Vec<Enum/Struct/String>` 下标与枚举 payload 子路径）、多层指针解引用 `*p`/`**pp`（连续 `*` 前缀，至多 8 层）、括号解引用后接成员/下标 `(*pp).x`、路径中指针自动解一层 `p.x`/`h.p.x`、以及解引用结果参与整数/bool 表达式（`*p + 1` 等；右侧可含局部变量）；不支持函数调用/浮点/char 表达式、寄存器求值；
//!   指针参与表达式仅限上述形式（`(*pp).x + 1`、`*p + *q`、`*p.f()` 等不支持）；结果类型不复制 Man 精确类型规则；
//! - 词法块隐藏是**源码花括号位置启发式**（无 DWARF 作用域表/列号）：局部变量按声明名在源码行的字节
//!   位置取最内层块（GL-11e：修 `if c { let inner = ...` 等「声明行同时开块」出块后仍显示/可 evaluate
//!   的旧边界；同行开/闭块同样按最内层块隐藏）；参数与找不到声明位置时回退按声明行启发式——`match`
//!   绑定/闭包参数等模式绑定、跨行模式仍为启发式边界；
//!   调试目标输出非实时流式（仅停点/退出时经 `output` 事件送达；长跑无停点期间不推送；跨流顺序在停点合并）；
//! - 运行中收到的其它请求（`next`/`step`/`evaluate`/`terminate`/`disconnect` 等）排队到停下后由
//!   主循环处理；程序永不停止时 `terminate`/`disconnect` 只能等其停止（`pause` 已支持，见上；已知边界）；
//! - 多帧展开是 **PE `.pdata`/`.xdata` 启发式（非 DWARF CFI）**：仅 Man 函数帧（到 CRT 停止）；链式
//!   unwind（CHAININFO）停止展开；无 `.pdata` 的叶子函数按 `[RSP]` 返回地址处理；内联帧/尾调不显示；
//!   `scopes`/`variables` 的 `frameId`/`variablesReference` 越界：第 295 轮起 `evaluate` 对越界 `frameId`
//!   明确报错；第 301 轮起 `scopes`（frameId 越界）与 `variables`（调用者帧 Locals ref=100+N 越界、
//!   无效 ref=100）也**明确报错**（不再静默空 Locals；未停止仍空、聚合子变量 ref≥1000 越界仍空为既有
//!   边界）；GL-11e 切片 2 起调用者帧 Registers ref=200+N（N≥2，越界同样报错），**volatile 寄存器不随
//!   调用栈恢复**（unwind 信息无法给出；Registers 显示不可用、`evaluate $rax` 等明确报错）；GL-11e
//!   Globals ref=3（所有帧可用；无全局时返回空列表；其余无效引用仍报错）；仅单线程目标验证
//!   （Man 尚无线程原语，多线程目标暂不可测）；
//!   `jmp`/尾调：295 实测 `-g` 与 `-g -O2` 均不发跨函数 `jmp`（`return g()` 为 `call+ret` 或被内联），
//!   当前不可达，保留为未来 codegen 优化开启时的边界。
//! - panic 捕获是 **`l.panic` 入口隐藏断点**（不是硬件异常）：覆盖经 `call @l.panic` 的 Man panic
//!   （溢出/越界/除零/断言/分配失败等）；直接硬件异常仍走 `reason=exception` + Win32 码 `exceptionInfo`。
//!   当前 `-g`/`-g -O2` 实测 panic 调用均为 `call @l.panic`；若未来 codegen 改为尾跳，调用者帧会缺失
//!   （边界）。panic handler 无参数，message 不含 panic 文本/位置；若用户行断点落在 `l.panic` 入口同一
//!   地址，命中按 panic 故障帧处理（不再报 breakpoint）；`l.panic` 入口已有外部 0xCC 时不覆盖（不装）。
//!   panic 调用帧行号归因（`ISS-20270101-03`：panic 冷块行表原归到函数声明行）已由 fixer `3376fbaae`
//!   在 codegen 侧修复（`-g` 下按触发检查表达式行）；DAP 侧不改 codegen、只显示 DWARF 行表。
//! - 第 426 轮：**`stepOut` 返回地址已有用户断点的显式守护**——两处 StepOut 分支补 `!breakpoints.contains_key(&ret)`
//!   （与 `next`/`entry` 一致）：返回地址若已有用户断点就不装临时断点（用户断点自己会停），避免
//!   `make_temp` 报「临时断点与已有断点重叠」→ resume Err → 调试器错误 + terminated；并补真正 callee 场景端到端
//!   `dap_step_out_from_callee_with_user_breakpoints_at_call_and_next_line`（R347 探针实际停在 main 调用行、
//!   `stepOut` 目标=离开 main（返回地址在 CRT）→ 未覆盖 callee→caller 返回地址场景）。
//! - 第 424 轮：**`stepIn` 进入长调用期间 `pause` 的竞态修复**——`pause` 的 `DebugBreakProcess` 断点事件
//!   可能晚于单步/用户断点/异常停点才到；旧代码把迟到的 DebugBreak 当新 pause，下一次 `continue` 又在
//!   callee `fn` 行假停 `reason=pause`（实测 3/3）。现在 `Debugger` 记 `pause_pending`/`stale_pause`：
//!   非 pause 停点时把未到的 DebugBreak 记为过时、`wait_loop` 收到即吞掉继续运行；pause 停点消费计数；
//!   退出/`kill`/`detach` 清零；新增端到端 `dap_pause_during_step_in_into_long_call_then_continue`。
//! - 第 298 轮：运行中 `pause` 落在 `next`/`stepOut` 的「越过调用」或单步期间时，暂停会清理未决
//!   `temp_break`（恢复原字节，避免后续 `continue` 在返回地址假停或被下次 step 覆盖后残留 0xCC）、
//!   `StepState` 与目标线程 TF，并对未决 `pending_reinsert` 断点补回 0xCC；`pause → continue`、
//!   `pause → stepOut → continue` 已端到端（298）；`stepIn` 进入长调用期间 pause 已端到端（424：
//!   `dap_pause_during_step_in_into_long_call_then_continue`）；多线程目标仍未单测。
//! - 第 299 轮：`launch` 传 `.man` 源文件时 DAP 编译到 `%TEMP%\lanc-dap-<pid>`；该目录在编译失败时立即回收、
//!   成功时由 `Adapter::drop` 在会话结束/异常退出时删除（并 `kill` 调试目标）；此前每次源码启动都泄漏一个目录。
//! - 第 302 轮：`stepIn` 修复——`on_single_step` 此前不区分模式、在 `call` 指令处一律按 `next`
//!   「越过调用」处理，从行首非 call 指令单步到 call 时 `stepIn` 退化成 `next`；现以
//!   `StepState.step_in` 区分：`stepIn` 真正进入被调函数，`next` 仍越过调用。新增 `stepIn` 与
//!   `disconnect` 端到端（此前测试均未覆盖；`disconnect` 默认/显式 `terminateDebuggee=true` 终止目标并退出）。
//! - 第 303 轮：`disconnect {"terminateDebuggee":false}` 修复——此前 Drop 无条件 `kill`，选项被忽略；
//!   现 Adapter 记 `keep_debuggee`，Drop 时 `Debugger::detach`（放行挂起调试事件 + 解开 pause 冻结 +
//!   `DebugActiveProcessStop`），目标继续自由运行；源码启动场景保留 `lanc-dap` 临时目录（目标 exe 在
//!   其中，不回收）；新增端到端（保活后目标进程仍存活、自行跑完退出，exe 可删）。
//! - 第 305 轮：`next` 在 `return g()`（调用在返回行）——非 main 调用者：越过 `g` 后回到调用者调用行
//!   （1 帧 main）；顶层 main 返回 CRT（非 Man 区）不再停在 CRT 原始地址（此前 frame 名 `0x...`、
//!   行号错报），改为直接跑到退出（与 293 顶层 `stepOut` 一致）；`stepIn` 进入外部/运行时函数仍停
//!   （边界）。端到端 2 例。
//!
//! 配置来自 DAP `launch` 请求：
//! `{ "program": "a.man" | "a.exe", "args": [...], "stopOnEntry": false }`
//! `program` 是 `.man` 时先调用当前 `lanc -g` 编译到临时目录。

// Windows-only 调试后端：非 Windows 平台只保留 `serve()` 的"不支持"分支，
// 其余 DAP 辅助函数在该平台上是死代码（Linux 构建要 `-D warnings` 干净）。
#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(windows)]
use std::collections::{BTreeMap, VecDeque};
#[cfg(windows)]
use std::io::Write;
use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;

use crate::lsp::Json;
#[cfg(windows)]
use crate::lsp::{parse_json, read_message, write_message};

/// 第 222 轮：`evaluate` 结果的 `(显示值, 类型名)`；用于解引用/路径的局部类型标注（避免嵌套元组类型过长）。
type EvalVal = (String, String);

/// 入口：跑 stdio DAP 循环。返回退出码。
pub fn serve() -> i32 {
    #[cfg(not(windows))]
    {
        eprintln!(
            "错误：`lanc dap` 目前只支持 Windows x64（Win32 调试 API）；Linux 需另写 ptrace 后端"
        );
        2
    }
    #[cfg(windows)]
    {
        serve_windows()
    }
}

// ---------------------------------------------------------------- JSON 小工具

fn js(v: impl Into<String>) -> Json {
    Json::Str(v.into())
}

fn jn(v: u64) -> Json {
    Json::Num(v as f64)
}

fn jobj(items: Vec<(&str, Json)>) -> Json {
    Json::Obj(items.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn as_str(v: &Json) -> Option<&str> {
    v.as_str()
}

fn as_bool(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}

fn as_usize(v: &Json) -> Option<usize> {
    match v {
        Json::Num(n) if *n >= 0.0 => Some(*n as usize),
        _ => None,
    }
}

fn as_i64(v: &Json) -> Option<i64> {
    match v {
        Json::Num(n) => Some(*n as i64),
        _ => None,
    }
}

/// 第 174 轮：DAP `evaluate` 的标量字面量（bool / 整数，带可选整型后缀）。
/// 只做字面量，不做表达式；变量名走 `visible_locals`。
fn eval_literal(expr: &str) -> Option<(String, String)> {
    if expr == "true" || expr == "false" {
        return Some((expr.to_string(), "bool".to_string()));
    }
    let suffixes = [
        "i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize",
    ];
    let (body, ty) = suffixes
        .iter()
        .find_map(|s| expr.strip_suffix(s).map(|body| (body, *s)))
        .unwrap_or((expr, "i64"));
    if body.is_empty() {
        return None;
    }
    let (neg, digits) = match body.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, body),
    };
    let raw: i128 = if let Some(hex) = digits.strip_prefix("0x") {
        i128::from_str_radix(hex, 16).ok()?
    } else if let Some(bin) = digits.strip_prefix("0b") {
        i128::from_str_radix(bin, 2).ok()?
    } else {
        digits.parse::<i128>().ok()?
    };
    let value = if neg { raw.checked_neg()? } else { raw };
    let fits = match ty {
        "i8" => (-128..=127).contains(&value),
        "i16" => (-32768..=32767).contains(&value),
        "i32" => (i32::MIN as i128..=i32::MAX as i128).contains(&value),
        "i64" | "isize" => (i64::MIN as i128..=i64::MAX as i128).contains(&value),
        "u8" => (0..=255).contains(&value),
        "u16" => (0..=65535).contains(&value),
        "u32" => (0..=u32::MAX as i128).contains(&value),
        "u64" | "usize" => (0..=u64::MAX as i128).contains(&value),
        _ => false,
    };
    if !fits {
        return None;
    }
    Some((value.to_string(), ty.to_string()))
}

/// 第 176 轮：DAP `evaluate` 的标量表达式（整数/bool；`+ - * / %`、比较、`&& || !`、括号）。
/// 只做观察用求值：整数按 i128 计算，结果在 i64 内报 `i64`、否则在 u64 内报 `u64`；
/// 不复制 Man 的精确类型/溢出规则；char 字面量/变量与比较见第 262 轮；`as` 转换见第 267 轮；
/// 寄存器求值（`$rax`/`$rip`/`$rsp`/…）见第 268 轮；位运算（`& | ^ << >>`，整数；优先级同 Man）
/// 见第 271 轮；不支持函数调用、聚合。
#[derive(Debug, Clone)]
enum EvalExpr {
    Var(String),
    Int(i128),
    /// 第 254 轮：浮点字面量（`1.5`/`1e-3`/`2.5f32`；统一按 f64 求值）。
    Float(f64),
    Bool(bool),
    /// 第 262 轮：char 字面量（`'A'`/`'é'`/`'\n'`/`'\''`/`'\\'`/`'\u{1F600}'`）。
    Char(char),
    Unary(char, Box<EvalExpr>),
    Binary(&'static str, Box<EvalExpr>, Box<EvalExpr>),
    /// 第 267 轮：`expr as T`（T 为整数/浮点/char 类型名；与 Man `as` 白名单一致：整数↔整数、
    /// 整数↔浮点、浮点↔浮点、整数→char（校验合法标量值）、bool/char→整数；`as bool`/指针不在白名单）。
    /// 优先级与 Man parser 一致：`-x as i64` = `(-x) as i64`（`as` 紧于 `* / %`、松于一元）。
    Cast(Box<EvalExpr>, String),
    /// 第 268 轮：寄存器（`$rax`/`$rip`/`$rsp`/`$r8` …；17 个通用寄存器，名字大小写不敏感，
    /// 规范成小写）。顶层 `$reg` 按 Registers 面板同格式报告 `0x…`/`u64`；在表达式内按整数
    /// 值参与运算/`as`（`$rax + 1`、`$rsp as i64`）。
    Reg(String),
}

#[derive(Debug, Clone, PartialEq)]
enum EvalTok {
    Int(i128),
    Float(f64),
    Bool(bool),
    /// 第 262 轮：char 字面量。
    Char(char),
    Ident(String),
    /// 第 267 轮：`as` 关键字（用于 `expr as T` 转换）。
    As,
    /// 第 268 轮：寄存器（`$rax` 等；已规范成小写）。
    Reg(String),
    LParen,
    RParen,
    Op(&'static str),
}

#[derive(Debug, Clone, Copy)]
enum EvalValue {
    Int(i128),
    Float(f64),
    Bool(bool),
    /// 第 262 轮：char 值（按 Unicode 码位参与比较；`==`/`!=`/`<`/`<=`/`>`/`>=`）。
    Char(char),
}

fn tokenize_eval(expr: &str) -> Result<Vec<EvalTok>, String> {
    let bytes = expr.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if i + 1 < bytes.len() {
            // 第 199 轮 P1 修复：按**字节**比较双字符操作符；原来 `&expr[i..i+2]` 在非 ASCII
            // 输入（中文/emoji）上会切到 UTF-8 字符中间而 panic（整个 DAP 会话断开）。
            let two = &bytes[i..i + 2];
            let op = match two {
                b"==" => Some("=="),
                b"!=" => Some("!="),
                b"<=" => Some("<="),
                b">=" => Some(">="),
                b"&&" => Some("&&"),
                b"||" => Some("||"),
                // 第 271 轮：移位（必须在单字符 `<`/`>` 之前匹配）。
                b"<<" => Some("<<"),
                b">>" => Some(">>"),
                _ => None,
            };
            if let Some(op) = op {
                out.push(EvalTok::Op(op));
                i += 2;
                continue;
            }
        }
        let op = match c {
            '+' => Some("+"),
            '-' => Some("-"),
            '*' => Some("*"),
            '/' => Some("/"),
            '%' => Some("%"),
            '<' => Some("<"),
            '>' => Some(">"),
            '!' => Some("!"),
            // 第 271 轮：位运算（`&&`/`||` 已在双字符分支优先匹配）。
            '&' => Some("&"),
            '|' => Some("|"),
            '^' => Some("^"),
            _ => None,
        };
        if let Some(op) = op {
            out.push(EvalTok::Op(op));
            i += 1;
            continue;
        }
        if c == '(' {
            out.push(EvalTok::LParen);
            i += 1;
            continue;
        }
        if c == ')' {
            out.push(EvalTok::RParen);
            i += 1;
            continue;
        }
        // 第 262 轮：char 字面量（`'A'`、`'é'`、`'\n'`、`'\''`、`'\\'`、`'\u{1F600}'`）。
        if c == '\'' {
            let rest = &expr[i + 1..];
            let mut chars = rest.chars();
            let Some(first) = chars.next() else {
                return Err("char 字面量未闭合（缺少 `'`）".to_string());
            };
            let (ch, consumed_bytes) = if first == '\\' {
                match chars.next() {
                    Some('n') => ('\n', 2usize),
                    Some('t') => ('\t', 2usize),
                    Some('r') => ('\r', 2usize),
                    Some('0') => ('\0', 2usize),
                    Some('\\') => ('\\', 2usize),
                    Some('\'') => ('\'', 2usize),
                    Some('"') => ('"', 2usize),
                    Some('u') => {
                        let after = chars.as_str();
                        let Some(body) = after.strip_prefix('{') else {
                            return Err("无效的 char 转义：`\\u` 需要写成 `\\u{...}`".to_string());
                        };
                        let Some(end) = body.find('}') else {
                            return Err("char 字面量 `\\u{...}` 缺少 `}`".to_string());
                        };
                        let hex = &body[..end];
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| format!("无效的 char 码位：`\\u{{{hex}}}`"))?;
                        let Some(ch) = char::from_u32(code) else {
                            return Err(format!("无效的 char 码位：`\\u{{{hex}}}`"));
                        };
                        // `\` + `u` + `{` + hex + `}`
                        (ch, 4 + end)
                    }
                    Some(other) => {
                        return Err(format!("不支持的 char 转义：`\\{other}`"));
                    }
                    None => {
                        return Err("char 字面量未闭合（缺少 `'`）".to_string());
                    }
                }
            } else {
                (first, first.len_utf8())
            };
            let close_at = i + 1 + consumed_bytes;
            if expr.as_bytes().get(close_at) != Some(&b'\'') {
                return Err("char 字面量只能含一个字符，且必须以 `'` 结束".to_string());
            }
            out.push(EvalTok::Char(ch));
            i = close_at + 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            // 第 254 轮：浮点字面量——小数（`1.5`）/指数（`1e3`、`1.5e-3`），可选 `f32`/`f64` 后缀。
            let mut is_float = false;
            if i + 1 < bytes.len() && bytes[i] == b'.' && (bytes[i + 1] as char).is_ascii_digit() {
                is_float = true;
                i += 1;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                    i += 1;
                }
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let mut j = i + 1;
                if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] as char).is_ascii_digit() {
                    is_float = true;
                    i = j;
                    while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let num_end = i;
            while i < bytes.len()
                && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_')
            {
                i += 1;
            }
            let number = &expr[start..num_end];
            let suffix = &expr[num_end..i];
            if is_float {
                let base = number
                    .parse::<f64>()
                    .map_err(|_| format!("无法识别浮点字面量：{number}{suffix}"))?;
                let f = match suffix {
                    "" | "f64" => base,
                    "f32" => (base as f32) as f64,
                    _ => return Err(format!("无法识别浮点字面量：{number}{suffix}")),
                };
                out.push(EvalTok::Float(f));
                continue;
            }
            let full = format!("{number}{suffix}");
            let Some((val, ty)) = eval_literal(&full) else {
                return Err(format!("无法识别整数字面量：{full}"));
            };
            if ty == "bool" {
                return Err(format!("无法识别字面量：{full}"));
            }
            let n = val
                .parse::<i128>()
                .map_err(|_| format!("整数字面量超出范围：{full}"))?;
            out.push(EvalTok::Int(n));
            continue;
        }
        // 第 268 轮：寄存器引用（`$rax`/`$rip`/`$rsp`/`$r8` …；大小写不敏感，规范成小写）。
        if c == '$' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() {
                let ch = bytes[j] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    j += 1;
                } else {
                    break;
                }
            }
            if j == start {
                return Err("`$` 后需要寄存器名（如 `$rax`/`$rip`/`$rsp`）".to_string());
            }
            out.push(EvalTok::Reg(expr[start..j].to_ascii_lowercase()));
            i = j;
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            let word = &expr[start..i];
            match word {
                "true" => out.push(EvalTok::Bool(true)),
                "false" => out.push(EvalTok::Bool(false)),
                // 第 267 轮：`as` 是 Man 关键字，变量名不会是 `as`，可安全当转换符。
                "as" => out.push(EvalTok::As),
                _ => out.push(EvalTok::Ident(word.to_string())),
            }
            continue;
        }
        // 非 ASCII 字符按真实字符报错（不 panic；i 一定在字符边界，因为只有 ASCII 字节会推进 i）。
        let bad = expr[i..].chars().next().unwrap_or('?');
        return Err(format!("表达式含不支持的字符：`{bad}`"));
    }
    Ok(out)
}

struct EvalParser {
    toks: Vec<EvalTok>,
    pos: usize,
}

impl EvalParser {
    fn peek(&self) -> Option<&EvalTok> {
        self.toks.get(self.pos)
    }

    fn eat_op(&mut self, op: &str) -> bool {
        if matches!(self.peek(), Some(EvalTok::Op(x)) if *x == op) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_expr(&mut self) -> Result<EvalExpr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_and()?;
        while self.eat_op("||") {
            let rhs = self.parse_and()?;
            lhs = EvalExpr::Binary("||", Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_cmp()?;
        while self.eat_op("&&") {
            let rhs = self.parse_cmp()?;
            lhs = EvalExpr::Binary("&&", Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// 比较与 `|` 同优先级（3；与 Man parser 的 `binary_op` 表一致：`BitOr`=3、比较=3）。
    fn parse_cmp(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_bitand()?;
        loop {
            let op = match self.peek() {
                Some(EvalTok::Op("==")) => "==",
                Some(EvalTok::Op("!=")) => "!=",
                Some(EvalTok::Op("<=")) => "<=",
                Some(EvalTok::Op(">=")) => ">=",
                Some(EvalTok::Op("<")) => "<",
                Some(EvalTok::Op(">")) => ">",
                Some(EvalTok::Op("|")) => "|",
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_bitand()?;
            lhs = EvalExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// 第 271 轮：位运算优先级与 Man parser 一致：
    /// `||`(1) < `&&`(2) < 比较/`|`(3) < `&`(4) < `^`(5) < `<<`/`>>`(7) < `+`/`-`(8) < `*`/`/`/`%`(9) < `as` < 一元。
    fn parse_bitand(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_bitxor()?;
        while self.eat_op("&") {
            let rhs = self.parse_bitxor()?;
            lhs = EvalExpr::Binary("&", Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_bitxor(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_shift()?;
        while self.eat_op("^") {
            let rhs = self.parse_shift()?;
            lhs = EvalExpr::Binary("^", Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_shift(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = if self.eat_op("<<") {
                "<<"
            } else if self.eat_op(">>") {
                ">>"
            } else {
                break;
            };
            let rhs = self.parse_add()?;
            lhs = EvalExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = if self.eat_op("+") {
                "+"
            } else if self.eat_op("-") {
                "-"
            } else {
                break;
            };
            let rhs = self.parse_mul()?;
            lhs = EvalExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<EvalExpr, String> {
        let mut lhs = self.parse_cast()?;
        loop {
            let op = if self.eat_op("*") {
                "*"
            } else if self.eat_op("/") {
                "/"
            } else if self.eat_op("%") {
                "%"
            } else {
                break;
            };
            let rhs = self.parse_cast()?;
            lhs = EvalExpr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    /// 第 267 轮：`as` 转换（与 Man parser 同优先级：`-x as i64` = `(-x) as i64`，
    /// `2 * 3 as i64` = `2 * (3 as i64)`）；可链式 `x as u8 as u16`。
    fn parse_cast(&mut self) -> Result<EvalExpr, String> {
        let mut expr = self.parse_unary()?;
        while self.peek() == Some(&EvalTok::As) {
            self.pos += 1;
            let Some(EvalTok::Ident(ty)) = self.peek().cloned() else {
                return Err("`as` 后需要目标类型名（如 i64 / u8 / f32）".to_string());
            };
            self.pos += 1;
            // 只支持 Man `as` 白名单里可观察的标量数值目标：整数/浮点。
            // `as char`/`as bool`/指针在 Man 里也不允许（char/bool 只能转整数；指针转换不是标量求值）。
            if !matches!(
                ty.as_str(),
                "i8" | "i16"
                    | "i32"
                    | "i64"
                    | "isize"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "usize"
                    | "char"
                    | "f32"
                    | "f64"
            ) {
                return Err(format!(
                    "DAP evaluate 的 `as` 目标类型 `{ty}` 不支持（仅整数/浮点/char：i8..i64/isize/u8..u64/usize/char/f32/f64；Man 的 `as` 不允许 `as bool`）"
                ));
            }
            expr = EvalExpr::Cast(Box::new(expr), ty);
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<EvalExpr, String> {
        for op in ["-", "+", "!"] {
            if self.eat_op(op) {
                let inner = self.parse_unary()?;
                let ch = op.chars().next().unwrap_or('?');
                return Ok(EvalExpr::Unary(ch, Box::new(inner)));
            }
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<EvalExpr, String> {
        let tok = self.peek().cloned();
        match tok {
            Some(EvalTok::Int(n)) => {
                self.pos += 1;
                Ok(EvalExpr::Int(n))
            }
            Some(EvalTok::Float(f)) => {
                self.pos += 1;
                Ok(EvalExpr::Float(f))
            }
            Some(EvalTok::Bool(b)) => {
                self.pos += 1;
                Ok(EvalExpr::Bool(b))
            }
            Some(EvalTok::Char(c)) => {
                self.pos += 1;
                Ok(EvalExpr::Char(c))
            }
            Some(EvalTok::Ident(name)) => {
                self.pos += 1;
                Ok(EvalExpr::Var(name))
            }
            Some(EvalTok::Reg(name)) => {
                self.pos += 1;
                Ok(EvalExpr::Reg(name))
            }
            Some(EvalTok::LParen) => {
                self.pos += 1;
                let inner = self.parse_expr()?;
                if self.peek() != Some(&EvalTok::RParen) {
                    return Err("表达式缺少右括号 `)`".to_string());
                }
                self.pos += 1;
                Ok(inner)
            }
            _ => Err("表达式语法错误：期望变量、字面量或 `(`".to_string()),
        }
    }
}

/// 第 186 轮：`evaluate` 的成员/下标路径（`p.x`、`a[1]`、`v[1]`、`v.len`、`a.len`）。
#[derive(Debug, Clone, PartialEq)]
enum PathSeg {
    Field(String),
    Index(usize),
}

fn parse_eval_path(expr: &str) -> Option<(String, Vec<PathSeg>)> {
    let bytes = expr.as_bytes();
    let mut i = 0;
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let base = expr[..i].to_string();
    let mut segs = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'.' => {
                i += 1;
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                if i == start {
                    return None;
                }
                segs.push(PathSeg::Field(expr[start..i].to_string()));
            }
            b'[' => {
                i += 1;
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start || i >= bytes.len() || bytes[i] != b']' {
                    return None;
                }
                let idx = expr[start..i].parse::<usize>().ok()?;
                i += 1;
                segs.push(PathSeg::Index(idx));
            }
            _ => return None,
        }
    }
    if segs.is_empty() {
        None
    } else {
        Some((base, segs))
    }
}

/// 从类型名 `[T; N]` 取数组长度（第 183 轮合成名；仅用于 `.len`/路径求值）。
fn array_len_of(ty: &str) -> Option<usize> {
    let inner = ty.strip_prefix('[')?.strip_suffix(']')?;
    let (_, n) = inner.rsplit_once(';')?;
    n.trim().parse::<usize>().ok()
}

/// 第 269 轮：从类型名 `[T; N]` 取元素类型名（支持嵌套数组：`[[i64; 2]; 3]` → `[i64; 2]`）。
fn array_elem_of(ty: &str) -> Option<&str> {
    let inner = ty.strip_prefix('[')?.strip_suffix(']')?;
    let (elem, n) = inner.rsplit_once(';')?;
    let elem = elem.trim();
    if elem.is_empty() || n.trim().parse::<usize>().ok().is_none() {
        return None;
    }
    Some(elem)
}

/// 从 `Vec<T>`/`&[T]` 类型名取元素类型（第 186 轮路径求值用；与 `format_aggregate` 同规则）。
fn seq_elem_of(ty: &str) -> Option<&str> {
    ty.strip_prefix("Vec<")
        .and_then(|s| s.strip_suffix('>'))
        .or_else(|| ty.strip_prefix("&[").and_then(|s| s.strip_suffix(']')))
}

fn parse_eval_expr(expr: &str) -> Result<EvalExpr, String> {
    let toks = tokenize_eval(expr)?;
    if toks.is_empty() {
        return Err("evaluate 需要非空 expression".to_string());
    }
    let mut p = EvalParser { toks, pos: 0 };
    let ast = p.parse_expr()?;
    if p.pos != p.toks.len() {
        return Err("表达式有多余内容（不会执行任意语句/调用）".to_string());
    }
    Ok(ast)
}

fn eval_operand(value: &str, ty: &str) -> Result<EvalValue, String> {
    match ty {
        "bool" => match value {
            "true" => Ok(EvalValue::Bool(true)),
            "false" => Ok(EvalValue::Bool(false)),
            _ => Err(format!("bool 变量值无法解析：{value}")),
        },
        "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => value
            .parse::<i128>()
            .map(EvalValue::Int)
            .map_err(|_| format!("整数变量值无法解析：{value}")),
        // 第 254 轮：浮点局部（`f32`/`f64`；按显示值解析；统一按 f64 观察求值）。
        "f32" | "f64" => value
            .parse::<f64>()
            .map(EvalValue::Float)
            .map_err(|_| format!("浮点变量值无法解析：{value}")),
        // 第 262 轮：char 局部/解引用值（面板显示 `'A'`/`'\u{a}'`）。
        "char" => parse_char_display(value)
            .map(EvalValue::Char)
            .ok_or_else(|| format!("char 变量值无法解析：{value}")),
        _ => Err(format!(
            "变量类型 `{ty}` 暂不支持表达式求值（仅整数/浮点/bool/char；聚合/指针未做）"
        )),
    }
}

/// 第 262 轮：char 结果/变量显示格式（与 `format_scalar("char", ..)` 一致）：
/// 可打印字符写成 `'A'`/`'é'`；控制字符写成 `'\u{a}'` 形式。
fn format_eval_char(c: char) -> String {
    if c.is_control() {
        format!("'\\u{{{:x}}}'", c as u32)
    } else {
        format!("'{c}'")
    }
}

/// 第 262 轮：从变量面板显示值解析 char（`'A'`、`'é'`、`'\u{a}'`）。
fn parse_char_display(value: &str) -> Option<char> {
    let inner = value.strip_prefix('\'')?.strip_suffix('\'')?;
    if let Some(hex) = inner.strip_prefix("\\u{").and_then(|s| s.strip_suffix('}')) {
        return u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
    }
    let mut chars = inner.chars();
    let c = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(c)
}

fn eval_bool(v: EvalValue, op: &str) -> Result<bool, String> {
    match v {
        EvalValue::Bool(b) => Ok(b),
        EvalValue::Int(_) | EvalValue::Float(_) | EvalValue::Char(_) => {
            Err(format!("`{op}` 两边必须是 bool"))
        }
    }
}

/// 第 254 轮：把整数/浮点统一成 f64 做“观察用”混合求值（不复制 Man 的精确类型规则；`bool` 拒绝）。
fn eval_num_f64(v: EvalValue, op: &str) -> Result<f64, String> {
    match v {
        EvalValue::Int(n) => Ok(n as f64),
        EvalValue::Float(f) => Ok(f),
        EvalValue::Bool(_) | EvalValue::Char(_) => {
            Err(format!("`{op}` 两边必须是数字（整数/浮点）"))
        }
    }
}

/// 第 267 轮：整数目标类型的 (位宽, 是否有符号)；非整数目标返回 `None`。
fn int_target_meta(target: &str) -> Option<(u32, bool)> {
    match target {
        "i8" => Some((8, true)),
        "i16" => Some((16, true)),
        "i32" => Some((32, true)),
        "i64" | "isize" => Some((64, true)),
        "u8" => Some((8, false)),
        "u16" => Some((16, false)),
        "u32" => Some((32, false)),
        "u64" | "usize" => Some((64, false)),
        _ => None,
    }
}

/// 第 267 轮：按目标整数宽度/符号性截断（与 Rust/Man `as` 的整数转换同形：低 N 位、符号扩展）。
fn wrap_int_target(n: i128, bits: u32, signed: bool) -> i128 {
    let mask: i128 = if bits >= 128 { -1 } else { (1i128 << bits) - 1 };
    let m = n & mask;
    if signed && bits < 128 && (m & (1i128 << (bits - 1))) != 0 {
        m - (1i128 << bits)
    } else {
        m
    }
}

/// 第 267 轮：浮点 → 目标整数（观察用饱和截断，不 panic：NaN→0，越界钳到目标类型边界，
/// 其余向零截断；不复制 Man 的精确 IEEE/UB 边界）。
fn float_to_int_target(f: f64, bits: u32, signed: bool) -> i128 {
    if f.is_nan() {
        return 0;
    }
    let t = f.trunc();
    if signed {
        let min = -(1i128 << (bits - 1));
        let max = (1i128 << (bits - 1)) - 1;
        if t <= min as f64 {
            min
        } else if t >= max as f64 {
            max
        } else {
            t as i128
        }
    } else {
        let max = (1i128 << bits) - 1;
        if t <= 0.0 {
            0
        } else if t >= max as f64 {
            max
        } else {
            t as i128
        }
    }
}

/// 第 267 轮：`as` 转换求值（观察用；白名单与 Man 的 `as` 一致：整数↔整数、整数↔浮点、
/// 浮点↔浮点、整数→char（非法标量值报错，DAP 不触发 panic）、bool/char→整数；
/// bool/char→浮点、`as bool` 拒绝）。
fn eval_cast(v: EvalValue, target: &str) -> Result<EvalValue, String> {
    if let Some((bits, signed)) = int_target_meta(target) {
        let n = match v {
            EvalValue::Int(n) => wrap_int_target(n, bits, signed),
            EvalValue::Float(f) => float_to_int_target(f, bits, signed),
            EvalValue::Bool(b) => wrap_int_target(if b { 1 } else { 0 }, bits, signed),
            EvalValue::Char(c) => wrap_int_target(c as u32 as i128, bits, signed),
        };
        return Ok(EvalValue::Int(n));
    }
    match target {
        "f32" | "f64" => match v {
            EvalValue::Int(n) => {
                let f = n as f64;
                Ok(EvalValue::Float(if target == "f32" {
                    (f as f32) as f64
                } else {
                    f
                }))
            }
            EvalValue::Float(f) => Ok(EvalValue::Float(if target == "f32" {
                (f as f32) as f64
            } else {
                f
            })),
            EvalValue::Bool(_) | EvalValue::Char(_) => Err(
                "`bool`/`char` 不能 `as` 成浮点（Man 的 `as` 白名单只允许 bool/char→整数）"
                    .to_string(),
            ),
        },
        // 2027-01-01 GL-04f：整数→char（与语言语义一致，非法标量值报错；DAP 不求值 panic）。
        "char" => match v {
            EvalValue::Int(n) => u32::try_from(n)
                .ok()
                .and_then(char::from_u32)
                .map(EvalValue::Char)
                .ok_or_else(|| {
                    format!(
                        "无法 `as` 成 `char`：{n} 不是合法 Unicode 标量值（需在 0..=0x10FFFF 且不含代理区 0xD800..=0xDFFF）"
                    )
                }),
            EvalValue::Float(_) => Err("浮点不能 `as` 成 `char`（仅整数→char）".to_string()),
            EvalValue::Bool(_) | EvalValue::Char(_) => {
                Err("`bool`/`char` 不能 `as` 成 `char`（仅整数→char）".to_string())
            }
        },
        _ => Err(format!("DAP evaluate 的 `as` 目标类型 `{target}` 不支持")),
    }
}

fn eval_ast(
    ast: &EvalExpr,
    locals: &std::collections::BTreeMap<String, (String, String)>,
    regs: &std::collections::BTreeMap<String, u64>,
) -> Result<EvalValue, String> {
    match ast {
        EvalExpr::Var(name) => {
            let (value, ty) = locals
                .get(name)
                .ok_or_else(|| format!("未知变量：{name}"))?;
            eval_operand(value, ty)
        }
        EvalExpr::Int(n) => Ok(EvalValue::Int(*n)),
        EvalExpr::Float(f) => Ok(EvalValue::Float(*f)),
        EvalExpr::Bool(b) => Ok(EvalValue::Bool(*b)),
        EvalExpr::Char(c) => Ok(EvalValue::Char(*c)),
        EvalExpr::Unary(op, inner) => {
            let v = eval_ast(inner, locals, regs)?;
            match *op {
                '-' => match v {
                    EvalValue::Float(f) => Ok(EvalValue::Float(-f)),
                    EvalValue::Int(n) => n
                        .checked_neg()
                        .map(EvalValue::Int)
                        .ok_or_else(|| "表达式取负溢出".to_string()),
                    EvalValue::Bool(_) | EvalValue::Char(_) => {
                        Err("`-` 需要整数或浮点".to_string())
                    }
                },
                '+' => match v {
                    EvalValue::Float(f) => Ok(EvalValue::Float(f)),
                    EvalValue::Int(n) => Ok(EvalValue::Int(n)),
                    EvalValue::Bool(_) | EvalValue::Char(_) => {
                        Err("`+` 需要整数或浮点".to_string())
                    }
                },
                '!' => Ok(EvalValue::Bool(!eval_bool(v, "!")?)),
                _ => Err(format!("不支持的一元运算符 `{op}`")),
            }
        }
        EvalExpr::Binary(op, lhs, rhs) => match *op {
            "&&" => {
                let lv = eval_ast(lhs, locals, regs)?;
                if !eval_bool(lv, "&&")? {
                    return Ok(EvalValue::Bool(false));
                }
                Ok(EvalValue::Bool(eval_bool(
                    eval_ast(rhs, locals, regs)?,
                    "&&",
                )?))
            }
            "||" => {
                let lv = eval_ast(lhs, locals, regs)?;
                if eval_bool(lv, "||")? {
                    return Ok(EvalValue::Bool(true));
                }
                Ok(EvalValue::Bool(eval_bool(
                    eval_ast(rhs, locals, regs)?,
                    "||",
                )?))
            }
            "==" | "!=" => {
                let lv = eval_ast(lhs, locals, regs)?;
                let rv = eval_ast(rhs, locals, regs)?;
                let eq = match (lv, rv) {
                    (EvalValue::Int(a), EvalValue::Int(b)) => a == b,
                    (EvalValue::Float(a), EvalValue::Float(b)) => a == b,
                    // 第 254 轮：观察用允许 int/float 混合比较（把整数提升为 f64）。
                    (EvalValue::Int(a), EvalValue::Float(b)) => (a as f64) == b,
                    (EvalValue::Float(a), EvalValue::Int(b)) => a == (b as f64),
                    (EvalValue::Bool(a), EvalValue::Bool(b)) => a == b,
                    (EvalValue::Char(a), EvalValue::Char(b)) => a == b,
                    _ => {
                        return Err(format!("`{op}` 两边类型需一致（整数、浮点、bool 或 char）"));
                    }
                };
                Ok(EvalValue::Bool(if *op == "==" { eq } else { !eq }))
            }
            "<" | "<=" | ">" | ">=" => {
                let lv = eval_ast(lhs, locals, regs)?;
                let rv = eval_ast(rhs, locals, regs)?;
                let r = match (lv, rv) {
                    (EvalValue::Int(a), EvalValue::Int(b)) => match *op {
                        "<" => a < b,
                        "<=" => a <= b,
                        ">" => a > b,
                        _ => a >= b,
                    },
                    (EvalValue::Char(a), EvalValue::Char(b)) => match *op {
                        "<" => a < b,
                        "<=" => a <= b,
                        ">" => a > b,
                        _ => a >= b,
                    },
                    (EvalValue::Bool(_), _)
                    | (_, EvalValue::Bool(_))
                    | (EvalValue::Char(_), _)
                    | (_, EvalValue::Char(_)) => {
                        return Err(format!("`{op}` 两边必须是整数、浮点或 char"));
                    }
                    (a, b) => {
                        let a = eval_num_f64(a, op)?;
                        let b = eval_num_f64(b, op)?;
                        match *op {
                            "<" => a < b,
                            "<=" => a <= b,
                            ">" => a > b,
                            _ => a >= b,
                        }
                    }
                };
                Ok(EvalValue::Bool(r))
            }
            "+" | "-" | "*" | "/" | "%" => {
                let lv = eval_ast(lhs, locals, regs)?;
                let rv = eval_ast(rhs, locals, regs)?;
                if let (EvalValue::Int(a), EvalValue::Int(b)) = (&lv, &rv) {
                    let (a, b) = (*a, *b);
                    let r = match *op {
                        "+" => a.checked_add(b),
                        "-" => a.checked_sub(b),
                        "*" => a.checked_mul(b),
                        "/" => {
                            if b == 0 {
                                return Err("表达式除以零".to_string());
                            }
                            a.checked_div(b)
                        }
                        _ => {
                            if b == 0 {
                                return Err("表达式取余零".to_string());
                            }
                            a.checked_rem(b)
                        }
                    };
                    return r
                        .map(EvalValue::Int)
                        .ok_or_else(|| "表达式整数运算溢出".to_string());
                }
                // 第 254 轮：至少一边是浮点 → 两边提升为 f64 求值（观察用；不复制 Man 精确类型规则）。
                let a = eval_num_f64(lv, op)?;
                let b = eval_num_f64(rv, op)?;
                let r = match *op {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => {
                        if b == 0.0 {
                            return Err("表达式除以零".to_string());
                        }
                        a / b
                    }
                    _ => {
                        if b == 0.0 {
                            return Err("表达式取余零".to_string());
                        }
                        a % b
                    }
                };
                Ok(EvalValue::Float(r))
            }
            // 第 271 轮：位运算（整数观察用；`<<`/`>>` 移位量 0..=127——按 i128 位宽；
            // 负值按补码/算术右移；float/bool/char 需先 `as` 成整数）。
            "&" | "|" | "^" | "<<" | ">>" => {
                let lv = eval_ast(lhs, locals, regs)?;
                let rv = eval_ast(rhs, locals, regs)?;
                let (EvalValue::Int(a), EvalValue::Int(b)) = (lv, rv) else {
                    return Err(format!("`{op}` 两边必须是整数"));
                };
                let r = match *op {
                    "&" => a & b,
                    "|" => a | b,
                    "^" => a ^ b,
                    "<<" => {
                        if !(0..=127).contains(&b) {
                            return Err("移位量必须在 0..=127（观察用 i128 位宽）".to_string());
                        }
                        a.checked_shl(b as u32)
                            .ok_or_else(|| "表达式移位溢出".to_string())?
                    }
                    _ => {
                        if !(0..=127).contains(&b) {
                            return Err("移位量必须在 0..=127（观察用 i128 位宽）".to_string());
                        }
                        a.checked_shr(b as u32)
                            .ok_or_else(|| "表达式移位溢出".to_string())?
                    }
                };
                Ok(EvalValue::Int(r))
            }
            _ => Err(format!("不支持的二元运算符 `{op}`")),
        },
        // 第 267 轮：`expr as T`。
        EvalExpr::Cast(inner, target) => {
            let v = eval_ast(inner, locals, regs)?;
            eval_cast(v, target)
        }
        // 第 268 轮：寄存器值（按 u64 → i128；未提供的寄存器明确报错）。
        EvalExpr::Reg(name) => {
            let Some(v) = regs.get(name) else {
                return Err(format!(
                    "未知寄存器：${name}（可用：rip/rsp/rbp/rax/rbx/rcx/rdx/rsi/rdi/r8..r15）"
                ));
            };
            Ok(EvalValue::Int(*v as i128))
        }
    }
}

/// 第 176 轮：对当前帧标量局部变量/参数求值一个整数/bool 表达式（无寄存器上下文；供非 evaluate
/// 路径复用；`$reg` 会报“未知寄存器”）。evaluate 命令走 `eval_expression_regs`。
fn eval_expression(
    expr: &str,
    locals: &std::collections::BTreeMap<String, (String, String)>,
) -> Result<(String, String), String> {
    eval_expression_regs(expr, locals, &std::collections::BTreeMap::new())
}

/// 第 176/254/262/267/268 轮：对当前帧标量局部变量/参数 + 通用寄存器求值一个标量表达式。
/// 第 268 轮：顶层是 `$reg`（无 `as`）时按 Registers 面板同格式返回 `0x…`/u64；参与
/// 表达式或 `as` 时按寄存器整数值求值（`$rax + 1`、`$rsp as i64`、`$rip - $rsp`）。
fn eval_expression_regs(
    expr: &str,
    locals: &std::collections::BTreeMap<String, (String, String)>,
    regs: &std::collections::BTreeMap<String, u64>,
) -> Result<(String, String), String> {
    let ast = parse_eval_expr(expr)?;
    // 第 268 轮：顶层 `$reg` 直接按面板格式（`0x...`/u64）报告。
    if let EvalExpr::Reg(name) = &ast {
        let Some(v) = regs.get(name) else {
            return Err(format!(
                "未知寄存器：${name}（可用：rip/rsp/rbp/rax/rbx/rcx/rdx/rsi/rdi/r8..r15）"
            ));
        };
        return Ok((format!("0x{v:016x}"), "u64".to_string()));
    }
    // 第 267 轮：顶层是 `as T` 时按目标类型报告（`c as i64` → type i64；`x as u8` → type u8；
    // `x as f32` → type f32 且按 f32 最短表示显示，如 `0.1`）。
    let cast_to = match &ast {
        EvalExpr::Cast(_, t) => Some(t.clone()),
        _ => None,
    };
    let value = eval_ast(&ast, locals, regs)?;
    match value {
        EvalValue::Bool(b) => Ok((
            if b { "true" } else { "false" }.to_string(),
            "bool".to_string(),
        )),
        EvalValue::Int(n) => {
            if let Some(t) = cast_to {
                return Ok((n.to_string(), t));
            }
            if n >= i64::MIN as i128 && n <= i64::MAX as i128 {
                Ok((n.to_string(), "i64".to_string()))
            } else if n >= 0 && n <= u64::MAX as i128 {
                Ok((n.to_string(), "u64".to_string()))
            } else {
                Err(format!("表达式结果 {n} 超出 i64/u64 范围"))
            }
        }
        // 第 254 轮：浮点结果按变量面板同一格式（`format!("{}", f)`）显示；类型统一报 `f64`。
        // 第 267 轮：顶层 `as f32` 时按 f32 格式（最短表示）并报 `f32`。
        EvalValue::Float(f) => match cast_to {
            Some(t) if t == "f32" => Ok((format!("{}", f as f32), "f32".to_string())),
            Some(t) if t == "f64" => Ok((format!("{f}"), "f64".to_string())),
            _ => Ok((format!("{f}"), "f64".to_string())),
        },
        // 第 262 轮：char 结果按变量面板同一格式（`'A'`/`'\u{a}'`）显示；类型报 `char`。
        EvalValue::Char(c) => Ok((format_eval_char(c), "char".to_string())),
    }
}

// ---------------------------------------------------------------- 行表 / 函数表

/// 产物 `.debug_line` 里的 (地址, 行号) 序列。
#[derive(Debug, Clone, Default)]
pub struct LineTable {
    rows: Vec<(u64, u32)>,
}

impl LineTable {
    /// 解析 `llvm-dwarfdump --debug-line` 的文本。
    ///
    /// 行表行形如：
    /// `0x0000000140001000      4      0      1   0  0  0  is_stmt`
    pub fn parse_dump(text: &str) -> Self {
        let mut rows = Vec::new();
        for line in text.lines() {
            let t = line.trim_start();
            if !t.starts_with("0x") {
                continue;
            }
            let mut it = t.split_whitespace();
            let Some(addr_s) = it.next() else { continue };
            let Some(line_s) = it.next() else { continue };
            let Ok(addr) = u64::from_str_radix(addr_s.trim_start_matches("0x"), 16) else {
                continue;
            };
            let Ok(line_no) = line_s.parse::<u32>() else {
                continue;
            };
            if line_no == 0 {
                continue;
            }
            rows.push((addr, line_no));
        }
        rows.sort_by_key(|(addr, _)| *addr);
        rows.dedup_by_key(|(addr, _)| *addr);
        Self { rows }
    }

    /// 行号 → 地址（取该行最小的地址）。没有该行返回 `None`。
    pub fn address_for_line(&self, line: u32) -> Option<u64> {
        self.rows
            .iter()
            .filter(|(_, l)| *l == line)
            .map(|(a, _)| *a)
            .next()
    }

    /// 地址 → 行号（地址落在哪条行表记录之后）。越界返回 `None`。
    pub fn line_for_address(&self, addr: u64) -> Option<u32> {
        let mut lo = 0usize;
        let mut hi = self.rows.len();
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.rows[mid].0 <= addr {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo == 0 {
            None
        } else {
            Some(self.rows[lo - 1].1)
        }
    }

    /// 行表里最小的地址（`stopOnEntry` 找不到函数表时的兜底）。
    fn first_address(&self) -> Option<u64> {
        self.rows.first().map(|row| row.0)
    }

    /// 把行表地址整体平移到运行时加载基址（ASLR）。
    fn shift(&mut self, delta: u64) {
        if delta == 0 {
            return;
        }
        for row in &mut self.rows {
            row.0 = row.0.wrapping_add(delta);
        }
    }
}

/// `.debug_info` 里的子程序范围（用于 stackTrace 的函数名）。
#[derive(Debug, Clone)]
pub struct FunctionRange {
    pub low: u64,
    pub high: u64,
    pub name: String,
}

impl FunctionRange {
    fn contains(&self, addr: u64) -> bool {
        addr >= self.low && addr < self.high
    }
}

fn hex_in_parens(line: &str) -> Option<u64> {
    let open = line.find('(')?;
    let rest = &line[open + 1..];
    let close = rest.find(')')?;
    let text = rest[..close].trim().trim_start_matches("0x");
    u64::from_str_radix(text, 16).ok()
}

fn quoted(line: &str) -> Option<String> {
    let open = line.find('"')?;
    let rest = &line[open + 1..];
    let close = rest.find('"')?;
    Some(rest[..close].to_string())
}

/// 解析 `llvm-dwarfdump --debug-info` 的子程序范围。
pub fn parse_functions(text: &str) -> Vec<FunctionRange> {
    let mut out = Vec::new();
    let mut low = None;
    let mut high = None;
    let mut name = None;
    let mut in_sub = false;

    let flush = |out: &mut Vec<FunctionRange>,
                 low: &mut Option<u64>,
                 high: &mut Option<u64>,
                 name: &mut Option<String>| {
        if let (Some(lo), Some(hi), Some(n)) = (*low, *high, name.take()) {
            let hi = if hi < lo { lo.saturating_add(hi) } else { hi };
            if hi > lo && !n.is_empty() {
                out.push(FunctionRange {
                    low: lo,
                    high: hi,
                    name: n,
                });
            }
        }
        *low = None;
        *high = None;
    };

    for line in text.lines() {
        let t = line.trim();
        if t.contains("DW_TAG_subprogram") {
            flush(&mut out, &mut low, &mut high, &mut name);
            in_sub = true;
            continue;
        }
        if !in_sub {
            continue;
        }
        if t.contains("DW_TAG_") && !t.contains("DW_TAG_subprogram") {
            flush(&mut out, &mut low, &mut high, &mut name);
            in_sub = false;
            continue;
        }
        if t.starts_with("DW_AT_low_pc") {
            low = hex_in_parens(t);
        } else if t.starts_with("DW_AT_high_pc") {
            high = hex_in_parens(t);
        } else if t.starts_with("DW_AT_name") {
            name = quoted(t);
        }
    }
    flush(&mut out, &mut low, &mut high, &mut name);
    out
}

fn function_at(functions: &[FunctionRange], addr: u64) -> Option<&str> {
    functions
        .iter()
        .find(|f| f.contains(addr))
        .map(|f| f.name.as_str())
}

/// 第 162 轮（DAP 局部变量/参数）：`DW_AT_location` 的形式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VarLoc {
    /// `DW_OP_fbreg ±N`：地址 = frame base + N（`-O0` 下 LLVM 对 alloca 局部变量发这个）。
    Fbreg(i64),
    /// `DW_OP_regN <REG>`：值在寄存器里（优化构建才出现；v1 不读）。
    Reg(&'static str),
    /// 其它（`breg`/`loclist`/…）：不支持，DAP 不显示（不假装）。
    Unsupported,
}

/// 第 162 轮：`DW_TAG_variable`（DAP 局部变量/参数）。
#[derive(Debug, Clone)]
pub struct VarInfo {
    pub name: String,
    pub loc: VarLoc,
    /// 基础类型名（我们发的 `DIBasicType`：`i64`/`u32`/`f64`/`bool`/`char`…）。
    pub ty: String,
    pub decl_line: u32,
}

/// 一个子程序的变量表。
#[derive(Debug, Clone)]
pub struct VarScope {
    pub name: String,
    pub decl_line: u32,
    /// `DW_AT_frame_base` 的寄存器名（x86_64：`RSP`/`RBP`）；不支持的形式为 `None`。
    pub frame_base: Option<String>,
    pub vars: Vec<VarInfo>,
}

/// GL-11e：DWARF 编译单元级全局/静态变量（`-g` 下 emit 的 `DW_TAG_variable` + `DW_OP_addr` + 类型名）。
/// DAP 用 `DW_OP_addr` 链接期虚拟地址 + `Debugger::image_delta` 得运行时地址；
/// 2027-01-01 起带 `DW_AT_decl_line`/`DW_AT_decl_file`（`declarationLocationReference` → `locations`）。
#[derive(Debug, Clone)]
pub struct GlobalVar {
    pub name: String,
    /// `DW_AT_location (DW_OP_addr 0x...)` 的链接期虚拟地址。
    pub addr: u64,
    /// `DW_AT_type` 引号里的类型名（`i64`/`u32`/`Point`/`String`/…）。
    pub ty: String,
    /// `DW_AT_decl_line`（1 基；旧产物/无行 = None）。
    pub decl_line: Option<u32>,
    /// `DW_AT_decl_file`（dwarfdump 打印的源路径；无 = None）。
    pub decl_file: Option<String>,
    /// DAP `declarationLocationReference`（0 = 无；Adapter 载入后分配，供 `locations` 请求）。
    pub decl_location_ref: u64,
}

fn paren_text(t: &str) -> Option<&str> {
    let open = t.find('(')?;
    let rest = &t[open + 1..];
    let close = rest.rfind(')')?;
    Some(&rest[..close])
}

fn parse_frame_base(t: &str) -> Option<String> {
    let inner = paren_text(t)?.trim();
    let rest = inner.strip_prefix("DW_OP_reg")?;
    // `DW_OP_reg7 RSP` → 取寄存器名；只认 x86_64 的 RSP/RBP（DAP 侧能取到值）。
    let reg = rest.split_whitespace().last()?;
    if reg == "RSP" || reg == "RBP" {
        Some(reg.to_string())
    } else {
        None
    }
}

fn parse_location(t: &str) -> VarLoc {
    let Some(inner) = paren_text(t) else {
        return VarLoc::Unsupported;
    };
    let inner = inner.trim();
    if let Some(rest) = inner.strip_prefix("DW_OP_fbreg") {
        return match rest.trim().parse::<i64>() {
            Ok(off) => VarLoc::Fbreg(off),
            Err(_) => VarLoc::Unsupported,
        };
    }
    if inner.starts_with("DW_OP_reg") {
        if let Some(reg) = inner.split_whitespace().last() {
            if reg == "RSP" {
                return VarLoc::Reg("RSP");
            }
            if reg == "RBP" {
                return VarLoc::Reg("RBP");
            }
        }
    }
    VarLoc::Unsupported
}

fn parse_decl_line(t: &str) -> u32 {
    paren_text(t)
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

/// 第 288 轮：由源码的 `{}` 估算每个行号所在最内层词法块的结束行（1 基；0=不在块内/无法判断）。
///
/// 只做轻量扫描：跳过字符串/字符字面量与 `//`、`/* */`(可嵌套) 注释，按括号配对得到
/// `(open_line, close_line)`；对声明行 L 取“覆盖 L 且结束行 > L 的最内层块”，没有则取
/// “恰在 L 行结束的最内层块”。同行内开/闭块（如 `if c { let x = 1 }`）会落到外层块（DAP 的 DWARF
/// 变量只有声明行，没有列号/词法作用域表）。GL-11e 起 `visible_locals` 对局部变量优先用
/// `block_spans`+`decl_pos_on_line` 按声明位置取最内层块；本函数作为参数/找不到声明位置时的回退。
fn block_ends(src: &str) -> Vec<u32> {
    // 1) 去掉字面量/注释，保留换行，得到仅含代码字符的副本。
    let mut code = String::with_capacity(src.len());
    let mut it = src.chars().peekable();
    let mut block_comment = 0usize;
    while let Some(c) = it.next() {
        if block_comment > 0 {
            if c == '/' && it.peek() == Some(&'*') {
                it.next();
                block_comment += 1;
                code.push(' ');
            } else if c == '*' && it.peek() == Some(&'/') {
                it.next();
                block_comment -= 1;
                code.push(' ');
            } else if c == '\n' {
                code.push('\n');
            } else {
                code.push(' ');
            }
            continue;
        }
        match c {
            '\n' => code.push('\n'),
            '"' => {
                code.push(' ');
                while let Some(d) = it.next() {
                    if d == '\\' {
                        if let Some(e) = it.next() {
                            if e == '\n' {
                                code.push('\n');
                            }
                        }
                        continue;
                    }
                    if d == '"' {
                        break;
                    }
                    if d == '\n' {
                        code.push('\n');
                    }
                }
            }
            '\'' => {
                code.push(' ');
                while let Some(d) = it.next() {
                    if d == '\\' {
                        it.next();
                        continue;
                    }
                    if d == '\'' {
                        break;
                    }
                    if d == '\n' {
                        code.push('\n');
                    }
                }
            }
            '/' if it.peek() == Some(&'/') => {
                while let Some(d) = it.peek().copied() {
                    if d == '\n' {
                        break;
                    }
                    it.next();
                }
            }
            '/' if it.peek() == Some(&'*') => {
                it.next();
                block_comment = 1;
                code.push(' ');
            }
            _ => code.push(c),
        }
    }
    // 2) 括号配对（按行号）。
    let mut stack: Vec<u32> = Vec::new();
    let mut blocks: Vec<(u32, u32)> = Vec::new();
    let mut line = 1u32;
    for ch in code.chars() {
        match ch {
            '\n' => line += 1,
            '{' => stack.push(line),
            '}' => {
                if let Some(open) = stack.pop() {
                    blocks.push((open, line));
                }
            }
            _ => {}
        }
    }
    // 3) 每行取“声明所在最内层块”的结束行。
    //    优先级：① 更早行打开且本行之后仍开着的块（open < L < close，最内层）——普通的块内
    //    声明都属于这种；② 本行打开且之后仍开着的块（open == L < close）——函数体行上的
    //    参数（`fn f(a: i64) {`）；③ 恰在本行结束的块（close == L）——单行块/闭合行声明。
    //    这样 `let g = |x| { ... }`（声明行同时开闭包块）仍按外层块算，不会被闭包块吞掉。
    let mut ends = vec![0u32; line as usize];
    for l in 1..=line {
        let mut continuing: Option<(u32, u32)> = None;
        let mut opening: Option<(u32, u32)> = None;
        let mut closed: Option<(u32, u32)> = None;
        for &(open, close) in &blocks {
            if open < l && l < close {
                if continuing.is_none_or(|(bo, _)| open > bo) {
                    continuing = Some((open, close));
                }
            } else if open == l && l < close {
                if opening.is_none_or(|(bo, _)| open > bo) {
                    opening = Some((open, close));
                }
            } else if close == l && open <= l && closed.is_none_or(|(bo, _)| open > bo) {
                closed = Some((open, close));
            }
        }
        ends[(l - 1) as usize] = continuing
            .or(opening)
            .or(closed)
            .map(|(_, c)| c)
            .unwrap_or(0);
    }
    ends
}

/// GL-11e：源码花括号块的**字节位置 + 行号**（跳过字符串/字符字面量、`//` 与可嵌套 `/* */` 注释）。
/// 与 `block_ends` 同源启发式，但保留位置，供按变量声明名在源码行的位置取**最内层**块。
#[derive(Debug, Clone, Copy)]
struct BlockSpan {
    open_line: u32,
    open_pos: usize,
    close_line: u32,
    close_pos: usize,
}

fn block_spans(src: &str) -> Vec<BlockSpan> {
    let mut stack: Vec<(u32, usize)> = Vec::new();
    let mut out: Vec<BlockSpan> = Vec::new();
    let mut line = 1u32;
    let mut block_comment = 0usize;
    let mut it = src.char_indices().peekable();
    while let Some((idx, c)) = it.next() {
        if block_comment > 0 {
            match c {
                '/' if it.peek().map(|&(_, x)| x) == Some('*') => {
                    it.next();
                    block_comment += 1;
                }
                '*' if it.peek().map(|&(_, x)| x) == Some('/') => {
                    it.next();
                    block_comment -= 1;
                }
                '\n' => line += 1,
                _ => {}
            }
            continue;
        }
        match c {
            '\n' => line += 1,
            '"' => {
                while let Some((_, d)) = it.next() {
                    if d == '\\' {
                        if let Some((_, e)) = it.next() {
                            if e == '\n' {
                                line += 1;
                            }
                        }
                        continue;
                    }
                    if d == '"' {
                        break;
                    }
                    if d == '\n' {
                        line += 1;
                    }
                }
            }
            '\'' => {
                while let Some((_, d)) = it.next() {
                    if d == '\\' {
                        if let Some((_, e)) = it.next() {
                            if e == '\n' {
                                line += 1;
                            }
                        }
                        continue;
                    }
                    if d == '\'' {
                        break;
                    }
                    if d == '\n' {
                        line += 1;
                    }
                }
            }
            '/' if it.peek().map(|&(_, x)| x) == Some('/') => {
                while let Some(&(_, d)) = it.peek() {
                    if d == '\n' {
                        break;
                    }
                    it.next();
                }
            }
            '/' if it.peek().map(|&(_, x)| x) == Some('*') => {
                it.next();
                block_comment = 1;
            }
            '{' => stack.push((line, idx)),
            '}' => {
                if let Some((open_line, open_pos)) = stack.pop() {
                    out.push(BlockSpan {
                        open_line,
                        open_pos,
                        close_line: line,
                        close_pos: idx,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// GL-11e：在 `decl_line` 行内定位变量 `name` 的声明名字节位置（1 基行号；找不到返回 None）。
/// 轻量启发式：优先 `let`/`mut` 后的出现（`let x = x + 1`、`if x == 1 { let x = 2 }` 取后者），
/// 其次参数表/模式里 `(`/`,`/`[` 后的出现（`fn f(x: i64)`、`let (a, b) = ...`），否则第一个整词出现。
/// 不跳过行内字符串/注释里的同名文本（无 DWARF 列号/作用域表；找不到/定位错时回退 `block_ends` 按行启发式）。
fn decl_pos_on_line(src: &str, decl_line: u32, name: &str) -> Option<usize> {
    if name.is_empty() || decl_line == 0 {
        return None;
    }
    let mut off = 0usize;
    let mut found: Option<(usize, &str)> = None;
    for (i, l) in src.split_inclusive('\n').enumerate() {
        if i as u32 + 1 == decl_line {
            found = Some((off, l.trim_end_matches(['\n', '\r'])));
            break;
        }
        off += l.len();
    }
    let (off, line) = found?;
    let mut best: Option<(u8, usize)> = None;
    for (pos, _) in line.match_indices(name) {
        let before_ok = line[..pos]
            .chars()
            .next_back()
            .is_none_or(|c| !is_ident_char(c));
        let after_ok = line[pos + name.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_ident_char(c));
        if !before_ok || !after_ok {
            continue;
        }
        let before = line[..pos].trim_end();
        let prev_word = before
            .rsplit(|c: char| !is_ident_char(c))
            .next()
            .unwrap_or("");
        let evidence = if prev_word == "let" || prev_word == "mut" {
            3
        } else if before.ends_with('(') || before.ends_with(',') || before.ends_with('[') {
            2
        } else {
            1
        };
        if best.is_none_or(|(e, _)| evidence > e) {
            best = Some((evidence, off + pos));
        }
    }
    best.map(|(_, p)| p)
}

/// GL-11e：包含字节位置 `pos` 的**最内层**花括号块的结束行（无则 None）。
fn innermost_block_end(spans: &[BlockSpan], pos: usize) -> Option<u32> {
    spans
        .iter()
        .filter(|b| b.open_pos < pos && pos < b.close_pos)
        // 最小跨度=最内层；同跨度（理论不出现）按 open_line 稳定决胜（也避免 open_line 仅测试读）。
        .min_by_key(|b| (b.close_pos - b.open_pos, b.open_line))
        .map(|b| b.close_line)
}

/// 第 178 轮（DAP 聚合变量）：DWARF `DW_TAG_structure_type` 的字段布局。
#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub ty: String,
    pub offset: u64,
}

#[derive(Debug, Clone)]
pub struct StructType {
    pub name: String,
    pub size: u64,
    pub fields: Vec<StructField>,
}

/// 第 185 轮：DWARF `DW_TAG_enumeration_type`（变体名 + 值）。
/// 第 199 轮：加 `size`（整个枚举布局字节数，来自 `DW_AT_byte_size`；用于 `Vec<Enum>`/`&[Enum]` 元素步长）。
#[derive(Debug, Clone)]
pub struct EnumType {
    pub name: String,
    pub size: u64,
    pub variants: Vec<(String, i64)>,
}

/// 第 179 轮：当前帧可见局部值；结构体额外记录 `(地址, 类型名)` 供子变量展开。
#[derive(Debug, Clone)]
struct LocalEntry {
    value: String,
    ty: String,
    aggregate: Option<(u64, String)>,
}

fn flush_member(cur: &mut Option<StructType>, member: &mut Option<StructField>) {
    if let (Some(st), Some(m)) = (cur.as_mut(), member.take()) {
        if !m.name.is_empty() && !m.ty.is_empty() {
            st.fields.push(m);
        }
    }
}

fn flush_struct(
    out: &mut std::collections::BTreeMap<String, StructType>,
    cur: &mut Option<StructType>,
    member: &mut Option<StructField>,
) {
    flush_member(cur, member);
    if let Some(st) = cur.take() {
        // 第 274 轮：`fn(...) -> ...` 是函数指针的合成结构体（8 字节）——不登记为聚合，
        // 由 `is_fn_ptr_type` 按地址显示（Locals/字段/`Vec` 元素/`evaluate` 一致）。
        if !st.name.is_empty() && !is_fn_ptr_type(&st.name) {
            out.insert(st.name.clone(), st);
        }
    }
}

/// 解析 `llvm-dwarfdump --debug-info` 里的结构体类型（字段名/类型/偏移/总字节数）。
/// 只取 `DW_TAG_structure_type` 的直接成员；嵌套/数组/枚举等未覆盖的成员类型由调用方按未知处理。
pub fn parse_struct_types(text: &str) -> std::collections::BTreeMap<String, StructType> {
    let mut out: std::collections::BTreeMap<String, StructType> = std::collections::BTreeMap::new();
    let mut cur: Option<StructType> = None;
    let mut member: Option<StructField> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("0x") && t.contains("DW_TAG_") {
            flush_member(&mut cur, &mut member);
            if t.contains("DW_TAG_structure_type") {
                flush_struct(&mut out, &mut cur, &mut member);
                cur = Some(StructType {
                    name: String::new(),
                    size: 0,
                    fields: Vec::new(),
                });
            } else if t.contains("DW_TAG_member") {
                if cur.is_some() {
                    member = Some(StructField {
                        name: String::new(),
                        ty: String::new(),
                        offset: 0,
                    });
                }
            } else {
                // 其它 DIE（base_type/pointer_type/subprogram 等）结束当前结构体。
                flush_struct(&mut out, &mut cur, &mut member);
            }
            continue;
        }
        let Some(st) = cur.as_mut() else {
            continue;
        };
        if let Some(m) = member.as_mut() {
            if t.starts_with("DW_AT_name") {
                if let Some(n) = quoted(t) {
                    m.name = n;
                }
            } else if t.starts_with("DW_AT_type") {
                if let Some(n) = quoted(t) {
                    m.ty = n;
                }
            } else if t.starts_with("DW_AT_data_member_location") {
                if let Some(v) = hex_in_parens(t) {
                    m.offset = v;
                }
            }
        } else if t.starts_with("DW_AT_name") {
            if let Some(n) = quoted(t) {
                st.name = n;
            }
        } else if t.starts_with("DW_AT_byte_size") {
            if let Some(v) = hex_in_parens(t) {
                st.size = v;
            }
        }
    }
    flush_struct(&mut out, &mut cur, &mut member);
    out
}

fn parse_const_value(t: &str) -> Option<i64> {
    let raw = paren_text(t)?.trim();
    if let Some(rest) = raw.strip_prefix("-0x") {
        i64::from_str_radix(rest, 16).ok().map(|v| -v)
    } else if let Some(rest) = raw.strip_prefix("0x") {
        i64::from_str_radix(rest, 16).ok()
    } else {
        raw.parse::<i64>().ok()
    }
}

fn flush_enum_member(cur: &mut Option<EnumType>, member: &mut Option<(String, i64)>) {
    if let (Some(e), Some((name, value))) = (cur.as_mut(), member.take()) {
        if !name.is_empty() {
            e.variants.push((name, value));
        }
    }
}

/// 第 185 轮：解析 `llvm-dwarfdump --debug-info` 里的单位变体枚举（`DW_TAG_enumeration_type` + enumerators）。
pub fn parse_enum_types(text: &str) -> std::collections::BTreeMap<String, EnumType> {
    let mut out: std::collections::BTreeMap<String, EnumType> = std::collections::BTreeMap::new();
    let mut cur: Option<EnumType> = None;
    let mut member: Option<(String, i64)> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("0x") && t.contains("DW_TAG_") {
            flush_enum_member(&mut cur, &mut member);
            if t.contains("DW_TAG_enumeration_type") {
                if let Some(e) = cur.take() {
                    if !e.name.is_empty() {
                        out.insert(e.name.clone(), e);
                    }
                }
                cur = Some(EnumType {
                    name: String::new(),
                    size: 0,
                    variants: Vec::new(),
                });
            } else if t.contains("DW_TAG_enumerator") {
                if cur.is_some() {
                    member = Some((String::new(), 0));
                }
            } else if let Some(e) = cur.take() {
                if !e.name.is_empty() {
                    out.insert(e.name.clone(), e);
                }
            }
            continue;
        }
        let Some(e) = cur.as_mut() else {
            continue;
        };
        if let Some((name, value)) = member.as_mut() {
            if t.starts_with("DW_AT_name") {
                if let Some(q) = quoted(t) {
                    *name = q;
                }
            } else if t.starts_with("DW_AT_const_value") {
                if let Some(v) = parse_const_value(t) {
                    *value = v;
                }
            }
        } else if t.starts_with("DW_AT_name") {
            if let Some(q) = quoted(t) {
                e.name = q;
            }
        } else if t.starts_with("DW_AT_byte_size") {
            if let Some(v) = hex_in_parens(t) {
                e.size = v;
            }
        }
    }
    flush_enum_member(&mut cur, &mut member);
    if let Some(e) = cur.take() {
        if !e.name.is_empty() {
            out.insert(e.name.clone(), e);
        }
    }
    out
}

fn flush_var(cur: &mut Option<VarScope>, cur_var: &mut Option<VarInfo>) {
    if let (Some(scope), Some(v)) = (cur.as_mut(), cur_var.take()) {
        if !v.name.is_empty() && !v.ty.is_empty() && v.loc != VarLoc::Unsupported {
            scope.vars.push(v);
        }
    }
}

fn flush_scope(out: &mut Vec<VarScope>, cur: &mut Option<VarScope>, cur_var: &mut Option<VarInfo>) {
    flush_var(cur, cur_var);
    if let Some(s) = cur.take() {
        out.push(s);
    }
}

/// 解析 `llvm-dwarfdump --debug-info` 的 `DW_TAG_subprogram` + `DW_TAG_variable`。
/// 只取 `DIBasicType` 标量变量（`DW_AT_type` 带名字）与 `DW_OP_fbreg`/`DW_OP_reg` 位置。
pub fn parse_variables(text: &str) -> Vec<VarScope> {
    let mut out: Vec<VarScope> = Vec::new();
    let mut cur: Option<VarScope> = None;
    let mut cur_var: Option<VarInfo> = None;
    let mut sub_indent: usize = 0;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(pos) = t.find("DW_TAG_") {
            let tag = &t[pos..];
            let before = &t[..pos];
            let indent = before.chars().rev().take_while(|c| *c == ' ').count();
            if tag.starts_with("DW_TAG_subprogram") {
                flush_scope(&mut out, &mut cur, &mut cur_var);
                sub_indent = indent;
                cur = Some(VarScope {
                    name: String::new(),
                    decl_line: 0,
                    frame_base: None,
                    vars: Vec::new(),
                });
            } else if tag.starts_with("DW_TAG_variable") {
                flush_var(&mut cur, &mut cur_var);
                if cur.is_some() {
                    cur_var = Some(VarInfo {
                        name: String::new(),
                        loc: VarLoc::Unsupported,
                        ty: String::new(),
                        decl_line: 0,
                    });
                }
            } else if cur.is_some() && indent <= sub_indent {
                // CU 级其它 DIE（base_type 等）：子程序结束。
                flush_scope(&mut out, &mut cur, &mut cur_var);
            }
            continue;
        }
        if cur.is_none() {
            continue;
        }
        if t.starts_with("DW_AT_frame_base") {
            if let Some(s) = cur.as_mut() {
                s.frame_base = parse_frame_base(t);
            }
        } else if t.starts_with("DW_AT_name") {
            if let Some(v) = cur_var.as_mut() {
                if let Some(n) = quoted(t) {
                    v.name = n;
                }
            } else if let Some(s) = cur.as_mut() {
                if let Some(n) = quoted(t) {
                    s.name = n;
                }
            }
        } else if t.starts_with("DW_AT_decl_line") {
            let line = parse_decl_line(t);
            if let Some(v) = cur_var.as_mut() {
                v.decl_line = line;
            } else if let Some(s) = cur.as_mut() {
                s.decl_line = line;
            }
        } else if t.starts_with("DW_AT_location") {
            if let Some(v) = cur_var.as_mut() {
                v.loc = parse_location(t);
            }
        } else if t.starts_with("DW_AT_type") {
            if let Some(v) = cur_var.as_mut() {
                if let Some(n) = quoted(t) {
                    v.ty = n;
                }
            }
        }
    }
    flush_scope(&mut out, &mut cur, &mut cur_var);
    out
}

/// GL-11e：解析 `llvm-dwarfdump --debug-info` 里 `DW_OP_addr` 位置的变量（编译单元级全局/静态变量）。
/// 只看带 `DW_OP_addr` 的 `DW_TAG_variable`（函数局部用 `DW_OP_fbreg`/`breg`，自动排除）；属性
/// `DW_AT_name`/`DW_AT_type`/`DW_AT_location` 同 `parse_variables` 的文本形状。无 `DW_AT_location`
/// 或地址不可解析的变量跳过（不显示假值）；保持 DWARF 出现顺序（= emit 的 `mir.globals` 顺序）。
pub fn parse_globals(text: &str) -> Vec<GlobalVar> {
    let mut out: Vec<GlobalVar> = Vec::new();
    // (name, addr, ty, decl_file, decl_line)：当前 DW_TAG_variable 的已见属性；None=还没见到 DW_OP_addr。
    type Draft = (String, Option<u64>, String, Option<String>, Option<u32>);
    let mut cur: Option<Draft> = None;
    fn flush(cur: &mut Option<Draft>, out: &mut Vec<GlobalVar>) {
        if let Some((name, Some(addr), ty, decl_file, decl_line)) = cur.take() {
            if !name.is_empty() {
                out.push(GlobalVar {
                    name,
                    addr,
                    ty,
                    decl_line,
                    decl_file,
                    decl_location_ref: 0,
                });
            }
        }
    }
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(pos) = t.find("DW_TAG_") {
            flush(&mut cur, &mut out);
            if t[pos..].starts_with("DW_TAG_variable") {
                cur = Some((String::new(), None, String::new(), None, None));
            }
            continue;
        }
        let Some((name, addr, ty, decl_file, decl_line)) = cur.as_mut() else {
            continue;
        };
        if t.starts_with("DW_AT_name") {
            if name.is_empty() {
                if let Some(n) = quoted(t) {
                    *name = n;
                }
            }
        } else if t.starts_with("DW_AT_location") {
            if let Some(a) = parse_dw_op_addr(t) {
                *addr = Some(a);
            }
        } else if t.starts_with("DW_AT_type") && ty.is_empty() {
            if let Some(n) = quoted(t) {
                *ty = n;
            }
        } else if t.starts_with("DW_AT_decl_file") && decl_file.is_none() {
            if let Some(n) = quoted(t) {
                *decl_file = Some(n);
            }
        } else if t.starts_with("DW_AT_decl_line") && decl_line.is_none() {
            if let Some(n) = paren_text(t).and_then(|x| x.trim().parse::<u32>().ok()) {
                *decl_line = Some(n);
            }
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// 取 `DW_AT_location (DW_OP_addr 0x...)` 的地址（仅 DWARF 地址位置；`fbreg`/`breg` 等返回 None）。
fn parse_dw_op_addr(t: &str) -> Option<u64> {
    let pos = t.find("DW_OP_addr")?;
    let rest = t[pos + "DW_OP_addr".len()..].trim_start();
    let hex = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))?;
    let digits: String = hex.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    if digits.is_empty() {
        return None;
    }
    u64::from_str_radix(&digits, 16).ok()
}

// ---------------------------------------------------------------- DAP 协议

/// 第 403 轮：**`lanc dap` 启动时清扫死进程残留**——旧版/被强杀的 DAP 会留下 `%TEMP%\lanc-dap-<pid>`
/// （`.man` 源码启动的编译目录）与 `%TEMP%\man-dap-*-<pid>`（测试/工具临时目录）；此前只有 `lanc lsp` 有
/// 死 PID 清扫，DAP 侧从不回收。现在：只删名字匹配且 PID **已不存在**（且非自己）的目录，活进程/不可判定不碰。
#[cfg(windows)]
fn sweep_dead_dap_dirs(my_pid: u32) {
    let Ok(rd) = std::fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        // 第 423 轮：调试输出捕获文件 `lanc-dap-<pid>.stdout.log`/`.stderr.log`（文件，非目录）。
        let mut is_log_file = false;
        let pid_text = if let Some(rest) = name.strip_prefix("lanc-dap-") {
            if let Some(p) = rest
                .strip_suffix(".stdout.log")
                .or_else(|| rest.strip_suffix(".stderr.log"))
            {
                is_log_file = true;
                p.to_string()
            } else {
                rest.to_string()
            }
        } else if name.starts_with("man-dap-") {
            // `man-dap-<tag>-<pid>`（测试 TempDir）或 `man-dap-<pid>`
            match name.rsplit_once('-') {
                Some((_, tail)) if !tail.is_empty() => tail.to_string(),
                _ => continue,
            }
        } else {
            continue;
        };
        let Ok(pid) = pid_text.parse::<u32>() else {
            continue;
        };
        if pid == my_pid || crate::lsp::pid_alive(pid) {
            continue;
        }
        if is_log_file {
            let _ = std::fs::remove_file(ent.path());
        } else {
            let _ = std::fs::remove_dir_all(ent.path());
        }
    }
}

#[cfg(windows)]
fn serve_windows() -> i32 {
    // 第 403 轮：清扫死进程留下的 `lanc-dap-<pid>` / `man-dap-*-<pid>` 目录（只删已死 PID，不动活实例）。
    sweep_dead_dap_dirs(std::process::id());
    // 第 289 轮：读请求放到独立线程，主线程用通道取请求——`resume` 阻塞等调试事件时，
    // `wait_loop` 仍能轮询通道并立即处理 `pause`；其它请求排队到停下后由主循环处理。
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        let stdin = std::io::stdin();
        let mut input = std::io::BufReader::new(stdin.lock());
        while let Some(body) = read_message(&mut input) {
            if tx.send(body).is_err() {
                break;
            }
        }
    });
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut adapter = Adapter::new();
    adapter.pending = Some(rx);

    loop {
        let body = if let Some(b) = adapter.deferred.pop_front() {
            b
        } else {
            match adapter.pending.as_ref().and_then(|rx| rx.recv().ok()) {
                Some(b) => b,
                None => break,
            }
        };
        let Some(msg) = parse_json(&body) else {
            continue;
        };
        if as_str(msg.get("type").unwrap_or(&Json::Null)) != Some("request") {
            continue;
        }
        let command = msg
            .get("command")
            .and_then(as_str)
            .unwrap_or("")
            .to_string();
        let seq = msg.get("seq").and_then(as_i64).unwrap_or(0);
        let args = msg
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| Json::Obj(Vec::new()));

        if let Err(e) = adapter.handle(&mut out, &command, seq, &args) {
            adapter.respond(&mut out, seq, &command, false, None, Some(&e));
        }
        if adapter.quit {
            break;
        }
    }
    0
}

#[cfg(windows)]
struct LaunchConfig {
    program: PathBuf,
    exe: PathBuf,
    source: PathBuf,
    args: Vec<String>,
    stop_on_entry: bool,
}

/// 第 249 轮：`evaluate` 的链式解引用表达式展开（`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、
/// `*p + (*pp).x` 等）：把表达式里的解引用项求值成标量常量替换回原式，再交给既有标量
/// 表达式求值器（括号/优先级/一元负/比较/逻辑）。只有「至少替换了一项且整式可求值为标量」
/// 时返回 `Some`；否则返回 `None`，交回既有按形状处理（聚合摘要/地址路径/错误消息不变）。
#[cfg(windows)]
fn expand_dap_derefs(
    input: &str,
    locals: &BTreeMap<String, LocalEntry>,
    scalar_locals: &BTreeMap<String, (String, String)>,
    debugger: Option<&Debugger>,
    aggregates: &BTreeMap<String, StructType>,
    enums: &BTreeMap<String, EnumType>,
) -> Result<Option<(String, String)>, String> {
    fn scalar_ok(ty: &str) -> bool {
        matches!(
            ty,
            "i8" | "i16"
                | "i32"
                | "i64"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "usize"
                | "isize"
                | "f32"
                | "f64"
                | "char"
                | "bool"
        )
    }
    fn is_target_bytes(s: &str) -> bool {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'[' | b']'))
    }
    /// 解引用 `stars` 层 `target`；返回 (值, 类型, 最后一层被指地址)。
    fn deref_target(
        target: &str,
        stars: usize,
        locals: &BTreeMap<String, LocalEntry>,
        debugger: Option<&Debugger>,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Result<Option<(String, String, Option<u64>)>, String> {
        let base = if let Some(e) = locals.get(target) {
            Some((e.value.clone(), e.ty.clone()))
        } else if let Some(d) = debugger {
            d.eval_path(target, locals, aggregates, enums)?
        } else {
            None
        };
        let mut cur = base;
        let mut addr = None;
        for _ in 0..stars {
            cur = match cur {
                Some((val, ty)) => {
                    if !is_pointer_type(&ty) {
                        return Err(format!("`{target}` 不是指针（类型 `{ty}`），不能解引用"));
                    }
                    let Some(pointee) = pointee_type_of(&ty) else {
                        return Err(format!("`{ty}` 没有具体被指类型，不能解引用"));
                    };
                    let Some(a) = parse_hex_value(&val) else {
                        return Err(format!("无法解析指针值 `{val}`"));
                    };
                    let Some(d) = debugger else {
                        return Err("没有调试上下文，无法解引用".to_string());
                    };
                    let v = d.typed_value_at(a, &pointee, aggregates, enums)?;
                    addr = Some(a);
                    Some((v, pointee))
                }
                None => None,
            };
        }
        Ok(cur.map(|(v, t)| (v, t, addr)))
    }
    #[allow(clippy::too_many_arguments)]
    fn expand_inner(
        input: &str,
        locals: &BTreeMap<String, LocalEntry>,
        scalar_locals: &BTreeMap<String, (String, String)>,
        debugger: Option<&Debugger>,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
        replaced: &mut bool,
    ) -> Result<Option<String>, String> {
        let bytes = input.as_bytes();
        let mut out = String::new();
        let mut i = 0usize;
        while i < bytes.len() {
            let c = bytes[i];
            if c == b'(' {
                let mut depth = 1usize;
                let mut j = i + 1;
                while j < bytes.len() && depth > 0 {
                    if bytes[j] == b'(' {
                        depth += 1;
                    } else if bytes[j] == b')' {
                        depth -= 1;
                    }
                    j += 1;
                }
                if depth != 0 {
                    return Ok(None);
                }
                let inner = &input[i + 1..j - 1];
                let mut k = j;
                while k < bytes.len()
                    && (bytes[k].is_ascii_alphanumeric()
                        || matches!(bytes[k], b'_' | b'.' | b'[' | b']'))
                {
                    k += 1;
                }
                let suffix = &input[j..k];
                let trimmed = inner.trim();
                let stars = trimmed.chars().take_while(|ch| *ch == '*').count();
                let target = trimmed[stars..].trim();
                if stars > 0 && stars <= 8 && is_target_bytes(target) {
                    if let Some((val, ty, addr)) =
                        deref_target(target, stars, locals, debugger, aggregates, enums)?
                    {
                        if suffix.is_empty() {
                            if scalar_ok(&ty) {
                                *replaced = true;
                                out.push('(');
                                out.push_str(&val);
                                out.push(')');
                            } else {
                                out.push_str(&input[i..k]);
                            }
                            i = k;
                            continue;
                        }
                        if let Some((_, segs)) = parse_eval_path(&format!("x{suffix}")) {
                            if let (Some(a), Some(d)) = (addr, debugger) {
                                let (nv, nt) = d.walk_segs(a, ty, val, &segs, aggregates, enums)?;
                                if scalar_ok(&nt) {
                                    *replaced = true;
                                    out.push('(');
                                    out.push_str(&nv);
                                    out.push(')');
                                    i = k;
                                    continue;
                                }
                            }
                        }
                    }
                    out.push_str(&input[i..k]);
                    i = k;
                    continue;
                }
                // 括号内含运算（如 `(*p + 1)`）：递归展开内部，能整体求值就替换成常量。
                let mut inner_replaced = false;
                if let Some(expanded_inner) = expand_inner(
                    trimmed,
                    locals,
                    scalar_locals,
                    debugger,
                    aggregates,
                    enums,
                    &mut inner_replaced,
                )? {
                    if inner_replaced && suffix.is_empty() {
                        if let Ok((v, t)) = eval_expression(&expanded_inner, scalar_locals) {
                            if scalar_ok(&t) {
                                *replaced = true;
                                out.push('(');
                                out.push_str(&v);
                                out.push(')');
                                i = k;
                                continue;
                            }
                        }
                    }
                    if inner_replaced {
                        *replaced = true;
                    }
                    out.push('(');
                    out.push_str(&expanded_inner);
                    out.push(')');
                    out.push_str(suffix);
                    i = k;
                    continue;
                }
                out.push_str(&input[i..k]);
                i = k;
                continue;
            }
            // 操作数位置的 `*`（开头或前一非空格字符是运算符/`(`）= 解引用；其余是乘法。
            let prev = input[..i].trim_end().as_bytes().last().copied();
            let operand_pos = match prev {
                None => true,
                Some(p) => b"+-*/%<>=!&|(".contains(&p),
            };
            if c == b'*' && operand_pos {
                let mut stars = 0usize;
                let mut j = i;
                while j < bytes.len() && bytes[j] == b'*' {
                    stars += 1;
                    j += 1;
                }
                let start = j;
                while j < bytes.len()
                    && (bytes[j].is_ascii_alphanumeric()
                        || matches!(bytes[j], b'_' | b'.' | b'[' | b']'))
                {
                    j += 1;
                }
                let target = &input[start..j];
                if stars <= 8 && is_target_bytes(target) {
                    if let Some((val, ty, _)) =
                        deref_target(target, stars, locals, debugger, aggregates, enums)?
                    {
                        if scalar_ok(&ty) {
                            *replaced = true;
                            out.push('(');
                            out.push_str(&val);
                            out.push(')');
                            i = j;
                            continue;
                        }
                    }
                }
                out.push('*');
                i += 1;
                continue;
            }
            let Some(ch) = input[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
        }
        Ok(if *replaced { Some(out) } else { None })
    }
    let mut replaced = false;
    let Some(expanded) = expand_inner(
        input,
        locals,
        scalar_locals,
        debugger,
        aggregates,
        enums,
        &mut replaced,
    )?
    else {
        return Ok(None);
    };
    if !replaced {
        return Ok(None);
    }
    match eval_expression(&expanded, scalar_locals) {
        Ok((v, t)) if scalar_ok(&t) => Ok(Some((v, t))),
        _ => Ok(None),
    }
}

#[cfg(windows)]
struct Adapter {
    seq: i64,
    /// 第 390 轮：DAP 状态机——是否已收到过合法 `initialize`（此前没有；initialize 前请求照常成功）
    initialized: bool,
    launch: Option<LaunchConfig>,
    table: LineTable,
    functions: Vec<FunctionRange>,
    /// 第 162 轮：每个子程序的标量变量表（DAP Locals）。
    variables: Vec<VarScope>,
    /// GL-11e：`-g` 的 CU 级全局/静态变量（`DW_OP_addr` + 类型；DAP Globals scope / evaluate 全局名）。
    globals: Vec<GlobalVar>,
    /// GL-11e（ISS-06 ②b）：全局声明位置引用 → `(源文件, 1 基行)`；供 DAP `locations` 请求。
    location_refs: BTreeMap<u64, (PathBuf, u32)>,
    /// 下一个 `declarationLocationReference`（1 起；与会话同生命周期）。
    next_location_ref: u64,
    /// 第 178 轮：结构体类型表（DAP 聚合摘要显示）。
    aggregates: BTreeMap<String, StructType>,
    /// 第 185 轮：单位变体枚举表（DAP 枚举局部变量显示）。
    enums: BTreeMap<String, EnumType>,
    /// 第 359 轮：编译产物 DWARF 里的主源文件路径（`DW_AT_comp_dir` + `DW_AT_name`）；用于校验
    /// `setBreakpoints` 的 `source.path`（此前不看路径：任何文件的行号都会按主源行表验证/安装，且可污染 frame source）。
    compiled_source: Option<PathBuf>,
    /// 源文件 → 请求的行断点
    breakpoints: BTreeMap<PathBuf, Vec<u32>>,
    debugger: Option<Debugger>,
    /// 第 299 轮：`launch` 传 `.man` 源文件时，DAP 自己编译出的临时目录（`%TEMP%\lanc-dap-<pid>`）；
    /// 会话结束（Adapter Drop）时连同编译产物一起删除，避免每次源码启动都泄漏一个目录。
    temp_program_dir: Option<PathBuf>,
    /// 第 289 轮：读请求线程 → 主线程的通道（resume 期间由 wait_loop 轮询 pause）。
    pending: Option<std::sync::mpsc::Receiver<String>>,
    /// 第 289 轮：resume 期间收到的其它请求（原样排队，停下后由主循环处理）。
    deferred: VecDeque<String>,
    /// 第 303 轮：`disconnect {"terminateDebuggee":false}` 要求**保活**调试目标——Adapter Drop 时
    /// 走 `Debugger::detach`（放行事件 + 脱离）而不是 `kill`，并跳过临时程序目录回收（目标 exe 在其中）。
    keep_debuggee: bool,
    quit: bool,
}

#[cfg(windows)]
impl Adapter {
    fn new() -> Self {
        Self {
            seq: 0,
            initialized: false,
            launch: None,
            compiled_source: None,
            table: LineTable::default(),
            functions: Vec::new(),
            variables: Vec::new(),
            globals: Vec::new(),
            location_refs: BTreeMap::new(),
            next_location_ref: 1,
            aggregates: BTreeMap::new(),
            enums: BTreeMap::new(),
            breakpoints: BTreeMap::new(),
            debugger: None,
            temp_program_dir: None,
            pending: None,
            deferred: VecDeque::new(),
            keep_debuggee: false,
            quit: false,
        }
    }

    fn next_seq(&mut self) -> i64 {
        self.seq += 1;
        self.seq
    }

    fn respond(
        &mut self,
        out: &mut impl Write,
        request_seq: i64,
        command: &str,
        success: bool,
        body: Option<Json>,
        message: Option<&str>,
    ) {
        let seq = self.next_seq();
        let mut obj = vec![
            ("seq".to_string(), jn(seq as u64)),
            ("type".to_string(), js("response")),
            ("request_seq".to_string(), jn(request_seq.max(0) as u64)),
            ("success".to_string(), Json::Bool(success)),
            ("command".to_string(), js(command)),
        ];
        if let Some(body) = body {
            obj.push(("body".to_string(), body));
        }
        if let Some(message) = message {
            obj.push(("message".to_string(), js(message)));
        }
        let text = Json::Obj(obj).to_text();
        write_message(out, &text);
    }

    /// 第 423 轮：把调试目标新产生的 stdout/stderr 转成 DAP `output` 事件（在停点/退出前调用）。
    /// `flush=true`（退出/异常）时把未换行的尾巴也送出；否则只送完整行（不把多字节字符截半）。
    fn drain_debuggee_output(&mut self, out: &mut impl Write, flush: bool) {
        let Some(dbg) = self.debugger.as_mut() else {
            return;
        };
        for (category, text) in dbg.take_new_output(flush) {
            self.event(
                out,
                "output",
                jobj(vec![("category", js(&category)), ("output", js(&text))]),
            );
        }
    }

    fn event(&mut self, out: &mut impl Write, name: &str, body: Json) {
        let seq = self.next_seq();
        let text = jobj(vec![
            ("seq", jn(seq as u64)),
            ("type", js("event")),
            ("event", js(name)),
            ("body", body),
        ])
        .to_text();
        write_message(out, &text);
    }

    fn handle(
        &mut self,
        out: &mut impl Write,
        command: &str,
        seq: i64,
        args: &Json,
    ) -> Result<(), String> {
        // 第 390 轮：**DAP 状态机**——
        // ① `initialize` 必须是第一个请求（`disconnect` 例外：允许提前断开）；旧代码 initialize 前 threads/
        //    stackTrace/continue/setBreakpoints/launch 照常回 success（continue 还假报已继续、launch 报文件找不到）；
        // ② `continue`/`next`/`stepIn`/`stepOut` 在 launch+configurationDone 之前旧回 `success:true` 然后空转
        //    （resume 无 debugger 直接返回）→ 现在明确报错。
        if !self.initialized && command != "initialize" && command != "disconnect" {
            return Err("DAP 会话尚未 initialize（先发 initialize）".to_string());
        }
        if self.debugger.is_none() && matches!(command, "continue" | "next" | "stepIn" | "stepOut")
        {
            return Err(
                "尚未 launch（没有调试目标）；先 launch + configurationDone 再继续/单步"
                    .to_string(),
            );
        }
        match command {
            "initialize" => {
                // 第 390 轮：initialize 只接受一次；旧代码重复 initialize 被接受并再次发 initialized 事件。
                if self.initialized {
                    return Err("initialize 只能发一次（DAP 会话已初始化）".to_string());
                }
                self.initialized = true;
                self.respond(out, seq, command, true, Some(capabilities()), None);
                self.event(out, "initialized", Json::Obj(Vec::new()));
                Ok(())
            }

            "launch" => {
                // 第 390 轮：一次会话只允许一次**成功** launch（旧代码再 launch 会静默覆盖 cfg/重建）；
                // 失败 launch（缺 program/找不到 exe/编译失败）不占位，可重试（346 行为保持）。
                if self.launch.is_some() || self.debugger.is_some() {
                    return Err(
                        "已经 launch 过（一次会话只能 launch 一次；重启用 disconnect 后新会话）"
                            .to_string(),
                    );
                }
                let program = args
                    .get("program")
                    .and_then(as_str)
                    .ok_or("launch 缺少 program（.man 或 .exe 路径）")?;
                let program = PathBuf::from(program);
                let source = args
                    .get("source")
                    .and_then(as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| program.clone());
                let stop_on_entry = args.get("stopOnEntry").and_then(as_bool).unwrap_or(false);
                let extra_args = match args.get("args") {
                    Some(Json::Arr(items)) => items
                        .iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect(),
                    _ => Vec::new(),
                };

                let exe = if program.extension().and_then(|e| e.to_str()) == Some("man") {
                    let exe = self.compile_source(&program)?;
                    // 第 299 轮：记下 DAP 自己编出的临时目录，会话结束时由 Adapter Drop 回收。
                    self.temp_program_dir = exe.parent().map(|p| p.to_path_buf());
                    exe
                } else {
                    program.clone()
                };
                if !exe.is_file() {
                    return Err(format!("找不到可执行文件：{}", exe.display()));
                }

                self.compiled_source = load_compiled_source(&exe);
                self.table = load_line_table(&exe);
                self.functions = load_functions(&exe);
                self.variables = load_variables(&exe);
                self.globals = load_globals(&exe);
                self.aggregates = load_struct_types(&exe);
                self.enums = load_enum_types(&exe);
                self.launch = Some(LaunchConfig {
                    program,
                    exe,
                    source,
                    args: extra_args,
                    stop_on_entry,
                });
                // GL-11e（ISS-06 ②b）：全局/静态变量声明位置 → DAP `declarationLocationReference`。
                // 声明行来自 emit 的 `DW_AT_decl_line`/`DW_AT_decl_file`；源路径以编译单元主源为基准
                // （同名主源直接用它，其它文件按同目录同名解析；解析不到退回 DWARF 原字符串）。
                self.location_refs.clear();
                self.next_location_ref = 1;
                let base = self
                    .compiled_source
                    .clone()
                    .or_else(|| self.launch.as_ref().map(|l| l.source.clone()));
                for g in &mut self.globals {
                    g.decl_location_ref = 0;
                    let Some(line) = g.decl_line else {
                        continue;
                    };
                    if line == 0 {
                        continue;
                    }
                    let path = resolve_global_decl_source(base.as_deref(), g.decl_file.as_deref());
                    let id = self.next_location_ref;
                    self.next_location_ref += 1;
                    g.decl_location_ref = id;
                    self.location_refs.insert(id, (path, line));
                }
                self.respond(out, seq, command, true, None, None);
                Ok(())
            }

            "setBreakpoints" => {
                let source = args
                    .get("source")
                    .and_then(|s| s.get("path"))
                    .and_then(as_str)
                    .ok_or("setBreakpoints 缺少 source.path")?;
                let path = PathBuf::from(source);
                // 第 359 轮：**源文件匹配校验**——行表只属于本次调试的主源文件（DWARF compile unit 的
                // comp_dir + name）。此前不看 `source.path`：在别的文件（如库源码）设断点，只要行号在主源
                // 行表里就 `verified=true` 并装到主源对应行（停错位置）；且该文件会进 `breakpoints` 映射，
                // `configurationDone` 取首 key 当 frame source → 帧报错文件。现在：外来文件逐项
                // `verified=false` + 明确说明，不安装、不写映射、不动已有断点。拿不到编译源（异常/无 DWARF）时
                // 保持既有宽松行为。
                let foreign: Option<String> = match &self.compiled_source {
                    Some(cs) if !same_source(&path, cs) => Some(format!(
                        "该文件不在本次调试的源码里（当前只支持主源文件行断点：{}）",
                        cs.display()
                    )),
                    _ => None,
                };
                // 第 343 轮：条件断点/命中次数/日志点**不支持**（capabilities 对应位均 false）；此前请求里带
                // `condition`/`hitCondition`/`logMessage` 时静默当普通行断点（用户以为条件生效、实际每次都停）。
                // 现在：这些项不安装，逐项回 `verified=false` + 明确说明；普通行断点照旧。
                let mut reqs: Vec<(u32, Option<String>)> = Vec::new();
                if let Some(Json::Arr(items)) = args.get("breakpoints") {
                    for item in items {
                        if let Some(line) = item.get("line").and_then(as_usize) {
                            let mut reason: Option<String> = None;
                            if let Some(c) = item.get("condition").and_then(as_str) {
                                if !c.trim().is_empty() {
                                    reason = Some(
                                        "不支持条件断点（condition 被忽略；当前只支持普通行断点）"
                                            .to_string(),
                                    );
                                }
                            }
                            if reason.is_none() {
                                if let Some(h) = item.get("hitCondition").and_then(as_str) {
                                    if !h.trim().is_empty() {
                                        reason = Some(
                                            "不支持命中次数断点（hitCondition 被忽略；当前只支持普通行断点）"
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                            if reason.is_none() {
                                if let Some(m) = item.get("logMessage").and_then(as_str) {
                                    if !m.trim().is_empty() {
                                        reason = Some(
                                            "不支持日志点（logMessage 被忽略；当前只支持普通行断点）"
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                            reqs.push((line as u32, reason));
                        }
                    }
                }
                let mut lines: Vec<u32> = reqs
                    .iter()
                    .filter(|(_, r)| r.is_none())
                    .map(|(l, _)| *l)
                    .collect();
                lines.sort_unstable();
                lines.dedup();
                if foreign.is_some() {
                    // 外来文件：不写映射（避免 configurationDone 误取它当 frame source），也不碰已装断点。
                    self.breakpoints.remove(&path);
                    lines.clear();
                } else {
                    self.breakpoints.insert(path.clone(), lines.clone());
                }

                let resolved: BTreeMap<u32, u64> = lines
                    .iter()
                    .filter_map(|line| self.table.address_for_line(*line).map(|a| (*line, a)))
                    .collect();
                if foreign.is_none() {
                    if let Some(dbg) = &mut self.debugger {
                        dbg.set_breakpoints(&resolved)?;
                    }
                }

                let bps = reqs
                    .iter()
                    .map(|(line, reason)| {
                        // 外来文件：条件/命中/日志理由优先（更具体）；普通行断点给「不在本次调试源码」。
                        let reason = reason.clone().or_else(|| foreign.clone());
                        if let Some(msg) = reason {
                            return Json::Obj(vec![
                                ("verified".to_string(), Json::Bool(false)),
                                ("line".to_string(), jn(*line as u64)),
                                ("message".to_string(), js(msg)),
                            ]);
                        }
                        let ok = resolved.contains_key(line);
                        let mut b = vec![
                            ("verified".to_string(), Json::Bool(ok)),
                            ("line".to_string(), jn(*line as u64)),
                        ];
                        if ok {
                            b.push(("source".to_string(), source_json(&path)));
                        }
                        if !ok {
                            b.push((
                                "message".to_string(),
                                js("这行没有可执行代码（行表里没有该行）"),
                            ));
                        }
                        Json::Obj(b)
                    })
                    .collect();
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![("breakpoints", Json::Arr(bps))])),
                    None,
                );
                Ok(())
            }

            "configurationDone" => {
                let Some(cfg) = self.launch.take() else {
                    return Err("configurationDone 之前没有 launch".to_string());
                };
                let frame_source = self
                    .breakpoints
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| cfg.source.clone());
                let mut dbg = Debugger::new(
                    &cfg,
                    self.table.clone(),
                    self.functions.clone(),
                    frame_source,
                )?;
                let resolved: BTreeMap<u32, u64> = self
                    .breakpoints
                    .values()
                    .flat_map(|lines| {
                        lines.iter().filter_map(|line| {
                            self.table.address_for_line(*line).map(|a| (*line, a))
                        })
                    })
                    .collect();
                dbg.set_breakpoints(&resolved)?;
                if cfg.stop_on_entry {
                    dbg.set_entry_breakpoint()?;
                }
                self.debugger = Some(dbg);
                self.respond(out, seq, command, true, None, None);
                self.event(
                    out,
                    "process",
                    jobj(vec![
                        ("name", js(cfg.program.to_string_lossy().to_string())),
                        (
                            "systemProcessId",
                            jn(self.debugger.as_ref().unwrap().pid as u64),
                        ),
                        ("isLocalProcess", Json::Bool(true)),
                        ("startMethod", js("launch")),
                    ]),
                );
                // 从加载器断点继续；若 stopOnEntry，入口临时断点会先命中。
                self.resume(out, ResumeMode::Continue);
                Ok(())
            }

            "threads" => {
                let threads = self
                    .debugger
                    .as_ref()
                    .map(|d| d.thread_ids())
                    .unwrap_or_default();
                let arr = threads
                    .iter()
                    .map(|tid| {
                        jobj(vec![
                            ("id", jn(*tid as u64)),
                            ("name", js(format!("thread {tid}"))),
                        ])
                    })
                    .collect();
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![("threads", Json::Arr(arr))])),
                    None,
                );
                Ok(())
            }

            "stackTrace" => {
                // 第 292 轮：多帧（top→callers；PE `.pdata`/`.xdata` 展开；仅 Man 函数帧）。
                // 第 345 轮：按 DAP `startFrame`/`levels` 分页（此前忽略参数：请求 startFrame=1,levels=1 仍回全部帧，
                // 与协议不符）；`totalFrames` 始终是完整帧数；帧 `id` 仍是完整栈的 1-based 序号（scopes/variables/
                // evaluate 的 frameId 语义不变）；`levels=0`=从 startFrame 起全部；越界 startFrame → 空列表。
                let frames = self
                    .debugger
                    .as_ref()
                    .map(|d| d.stack_frames())
                    .unwrap_or_default();
                let total = frames.len() as u64;
                let start_frame = args.get("startFrame").and_then(as_usize).unwrap_or(0);
                let levels = args.get("levels").and_then(as_usize).unwrap_or(0);
                let start = start_frame.min(frames.len());
                let end = if levels == 0 {
                    frames.len()
                } else {
                    start.saturating_add(levels).min(frames.len())
                };
                let arr: Vec<Json> = frames
                    .iter()
                    .enumerate()
                    .skip(start)
                    .take(end - start)
                    .map(|(i, f)| {
                        let mut items = vec![
                            ("id".to_string(), jn((i + 1) as u64)),
                            ("name".to_string(), js(&f.name)),
                            ("line".to_string(), jn(f.line as u64)),
                            ("column".to_string(), jn(1)),
                        ];
                        if let Some(src) = &f.source {
                            items.push(("source".to_string(), source_json(src)));
                        }
                        Json::Obj(items)
                    })
                    .collect();
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![
                        ("stackFrames", Json::Arr(arr)),
                        ("totalFrames", jn(total)),
                    ])),
                    None,
                );
                Ok(())
            }

            "scopes" => {
                // 第 292 轮：多帧——frameId=1 → Locals ref=2 + Registers ref=1；
                // frameId=N≥2（调用者帧）→ Locals ref=100+N + Registers ref=200+N（GL-11e：调用者帧
                // 恢复非 volatile 寄存器；volatile 在 Registers 里标「不可用」，不返回当前帧值）。
                // GL-11e：所有帧再给 Globals ref=3（`-g` CU 级 DW_TAG_variable + DW_OP_addr；与帧无关）。
                let frame_id = args.get("frameId").and_then(as_i64).unwrap_or(1).max(1) as usize;
                // 第 301 轮：frameId 越界**明确报错**（与 295 `evaluate` 一致）；此前静默返回空 scopes。
                // 未停止（无 debugger）仍返回空（既有行为）；`frameId=0` 按 1 处理（`.max(1)`）。
                let frame_count = self
                    .debugger
                    .as_ref()
                    .map(|d| d.frames.len().max(1))
                    .unwrap_or(0);
                if self.debugger.is_some() && frame_id > frame_count {
                    return Err(format!(
                        "scopes 的 frameId={frame_id} 越界（当前停点只有 {frame_count} 帧）"
                    ));
                }
                let scopes = if self.debugger.is_some() {
                    let mut arr = Vec::new();
                    if self.variables.iter().any(|s| !s.vars.is_empty()) {
                        let reference = if frame_id == 1 {
                            2
                        } else {
                            100 + frame_id as u64
                        };
                        arr.push(jobj(vec![
                            ("name", js("Locals")),
                            ("variablesReference", jn(reference)),
                            ("expensive", Json::Bool(false)),
                        ]));
                    }
                    // GL-11e：所有帧都给 Registers（帧 1 ref=1；调用者帧 N ref=200+N，恢复非 volatile）。
                    let regs_ref = if frame_id == 1 {
                        1
                    } else {
                        200 + frame_id as u64
                    };
                    arr.push(jobj(vec![
                        ("name", js("Registers")),
                        ("variablesReference", jn(regs_ref)),
                        ("expensive", Json::Bool(false)),
                    ]));
                    // GL-11e：Globals（ref=3）——全局/静态变量（`-g` DIE；与帧无关，所有帧都可看）。
                    arr.push(jobj(vec![
                        ("name", js("Globals")),
                        ("variablesReference", jn(3)),
                        ("expensive", Json::Bool(false)),
                    ]));
                    Json::Arr(arr)
                } else {
                    Json::Arr(Vec::new())
                };
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![("scopes", scopes)])),
                    None,
                );
                Ok(())
            }

            "variables" => {
                let reference = args
                    .get("variablesReference")
                    .and_then(as_usize)
                    .unwrap_or(0);
                // 第 292 轮：ref=2 → 当前帧 Locals；ref=100+N → 调用者帧 N 的 Locals；
                // GL-11e 切片 2：ref=200+N → 调用者帧 N 的 Registers（非 volatile 恢复值）；
                // GL-11e：ref=3 → Globals（`-g` 全局/静态变量；聚合/载荷枚举带子 ref）；
                // ref=1 → 当前帧寄存器；ref≥1000 → 聚合子变量；其余 → 无效。
                // 第 301 轮：调用者帧 Locals ref=100+N 越界明确报错（与 evaluate/scopes 一致）；
                // ref=100（frame 0）视为无效引用；ref≥1000 聚合子变量越界仍返回空（既有边界）；
                // 未停止（无 debugger）仍返回空（既有行为）。
                // 第 354 轮：**无效引用（0、3..99）不得静默当寄存器**——`scopes` 约定的有效引用只有 1=Registers、
                // 2=当前帧 Locals、100+N=调用者帧 N 的 Locals、≥1000=聚合子变量；此前 `else` 分支把 0/3..99 也
                // 当寄存器返回（过期/错引用 ref=0 会给客户端一堆寄存器，误导）。停住时无效引用明确报错；
                // 未停止（无 debugger）保持既有「返回空」行为。
                if let Some(dbg) = &self.debugger {
                    let frame_count = dbg.frames.len().max(1);
                    if (100..200).contains(&reference) {
                        let frame = reference - 100;
                        if frame == 0 || frame > frame_count {
                            return Err(format!(
                                "variables 的 variablesReference={reference}（frameId={frame}）越界（当前停点只有 {frame_count} 帧）"
                            ));
                        }
                    } else if (200..300).contains(&reference) {
                        let frame = reference - 200;
                        if frame < 2 || frame > frame_count {
                            return Err(format!(
                                "variables 的 variablesReference={reference}（调用者帧 Registers frameId={frame}）越界或无效（有效 200+N：N≥2 且 ≤ 当前帧数 {frame_count}）"
                            ));
                        }
                    } else if reference != 1 && reference != 2 && reference != 3 && reference < 1000
                    {
                        return Err(format!(
                            "variables 的 variablesReference={reference} 无效（有效：1=当前帧 Registers、2=当前帧 Locals、3=Globals、100+N=调用者帧 N 的 Locals、200+N=调用者帧 N 的 Registers、≥1000=聚合子变量）"
                        ));
                    }
                }
                let vars = self
                    .debugger
                    .as_mut()
                    .map(|d| {
                        if reference == 2 || (100..200).contains(&reference) {
                            let frame = if reference == 2 { 1 } else { reference - 100 };
                            d.locals_variables(
                                frame,
                                &self.variables,
                                &self.aggregates,
                                &self.enums,
                            )
                        } else if (200..300).contains(&reference) {
                            d.register_variables_for_frame(reference - 200)
                        } else if reference == 3 {
                            // GL-11e：Globals（全局/静态变量；`-g` CU 级 DW_TAG_variable + DW_OP_addr）。
                            d.global_variables(&self.globals, &self.aggregates, &self.enums)
                        } else if reference >= 1000 {
                            d.aggregate_variables(reference as u64, &self.aggregates, &self.enums)
                        } else {
                            d.register_variables()
                        }
                    })
                    .unwrap_or_default();
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![("variables", Json::Arr(vars))])),
                    None,
                );
                Ok(())
            }

            "continue" => {
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![("allThreadsContinued", Json::Bool(true))])),
                    None,
                );
                self.resume(out, ResumeMode::Continue);
                Ok(())
            }

            "next" => {
                self.respond(out, seq, command, true, None, None);
                self.resume(out, ResumeMode::Next);
                Ok(())
            }

            "stepIn" => {
                self.respond(out, seq, command, true, None, None);
                self.resume(out, ResumeMode::StepIn);
                Ok(())
            }

            "stepOut" => {
                self.respond(out, seq, command, true, None, None);
                self.resume(out, ResumeMode::StepOut);
                Ok(())
            }

            "pause" => {
                // 第 289 轮：运行中的 pause 由 resume 的 wait_loop 轮询通道处理
                // （DebugBreakProcess → stopped reason=pause）；能走到这里的 pause 说明当前
                // 已停住/未运行，直接应答成功即可（不再注入多余的断点）。
                self.respond(out, seq, command, true, None, None);
                Ok(())
            }

            "terminate" => {
                if let Some(dbg) = &mut self.debugger {
                    dbg.kill();
                }
                self.respond(out, seq, command, true, None, None);
                self.quit = true;
                Ok(())
            }

            "disconnect" => {
                let terminate = args
                    .get("terminateDebuggee")
                    .and_then(as_bool)
                    .unwrap_or(true);
                if terminate {
                    if let Some(dbg) = &mut self.debugger {
                        dbg.kill();
                    }
                } else {
                    // 第 303 轮：`terminateDebuggee=false` 必须真正保活——Drop 时 detach 而非 kill
                    //（此前 Drop 无条件 kill，选项被忽略；恢复/继续运行目标由 detach 放行）。
                    self.keep_debuggee = true;
                }
                self.respond(out, seq, command, true, None, None);
                self.quit = true;
                Ok(())
            }

            "evaluate" => {
                let raw_expr = args
                    .get("expression")
                    .and_then(as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if raw_expr.is_empty() {
                    return Err("evaluate 需要非空 expression".to_string());
                }
                // GL-11e（ISS-06 ②b）：`::G` 显式全局限定——去掉 `::`，随后只用全局名表求值
                // （同名局部仍遮蔽裸 `G`；`::G`/`::G.x`/`::G + 1` 取全局）。
                let (globals_only, expr) = match raw_expr.strip_prefix("::") {
                    Some(rest) => (true, rest.trim().to_string()),
                    None => (false, raw_expr),
                };
                if globals_only && expr.is_empty() {
                    return Err("`::` 后需要全局变量名".to_string());
                }
                // 第 174/176/178 轮：先字面量、再当前帧可见标量/指针/结构体摘要（保留原类型）；
                // 否则按整数/bool 表达式求值；表达式不使用聚合/调用/浮点/char/寄存器。
                // 第 292 轮：按 frameId 选择调用者帧的可见局部。
                // 第 295 轮：frameId 越界明确报错。GL-11e 切片 2：调用者帧 `$reg` 改为用 PE 展开恢复的
                // 非 volatile 寄存器求值；volatile 寄存器明确报错（下方 eval 失败时补说明），绝不静默
                // 返回当前停点线程寄存器。
                let frame = args.get("frameId").and_then(as_i64).unwrap_or(1).max(1) as usize;
                let frame_count = self
                    .debugger
                    .as_ref()
                    .map(|d| d.frames.len().max(1))
                    .unwrap_or(0);
                if self.debugger.is_some() && frame > frame_count {
                    return Err(format!(
                        "evaluate 的 frameId={frame} 越界（当前停点只有 {frame_count} 帧）"
                    ));
                }
                let mut locals = self
                    .debugger
                    .as_ref()
                    .map(|d| {
                        d.visible_locals(&self.variables, &self.aggregates, &self.enums, frame)
                    })
                    .unwrap_or_default();
                // GL-11e：全局/静态变量（`-g` CU 级 DW_TAG_variable + DW_OP_addr）并入求值可见名；
                // 本地/参数优先（同名局部遮蔽全局；局部未声明/出块时全局可见）。
                if let Some(d) = self.debugger.as_ref() {
                    for (name, entry) in
                        d.global_entries(&self.globals, &self.aggregates, &self.enums)
                    {
                        locals.entry(name).or_insert(entry);
                    }
                }
                // GL-11e（ISS-06 ②b）：`::G` 只用全局表（同名局部/参数不参与；也不做遮蔽）。
                if globals_only {
                    let mut only = BTreeMap::new();
                    if let Some(d) = self.debugger.as_ref() {
                        for (name, entry) in
                            d.global_entries(&self.globals, &self.aggregates, &self.enums)
                        {
                            only.insert(name, entry);
                        }
                    }
                    locals = only;
                }
                let scalar_locals: BTreeMap<String, (String, String)> = locals
                    .iter()
                    .map(|(k, e)| (k.clone(), (e.value.clone(), e.ty.clone())))
                    .collect();
                // 第 216/221/222 轮：`evaluate *<目标>` —— 解引用指针局部/成员/下标路径
                //（`*p`、`*h.p`、`*node.next`）；`void *`/非指针/读失败明确报错。
                let deref_value = |base: EvalVal, label: &str| -> Result<Option<EvalVal>, String> {
                    let (val, ty) = base;
                    if !is_pointer_type(&ty) {
                        return Err(format!("`{label}` 不是指针（类型 `{ty}`），不能解引用"));
                    }
                    let Some(pointee) = pointee_type_of(&ty) else {
                        return Err(format!("`{ty}` 没有具体被指类型，不能解引用"));
                    };
                    let hex = val.trim().trim_start_matches("0x");
                    let addr = u64::from_str_radix(hex, 16)
                        .map_err(|_| format!("无法解析指针值 `{val}`"))?;
                    let Some(d) = self.debugger.as_ref() else {
                        return Err("没有调试上下文，无法解引用".to_string());
                    };
                    let v = d.typed_value_at(addr, &pointee, &self.aggregates, &self.enums)?;
                    Ok(Some((v, pointee)))
                };
                // 第 235 轮：解引用结果参与标量表达式（`(*pp).x + 1`、`*p + *q`、`*p * *q` 等）：
                // 左侧值来自解引用（或括号解引用+后续成员/下标），右侧可为字面量/标量局部或另一个
                // `*<路径>` 解引用；仅标量类型（整数/浮点/bool/char）可参与；仍不支持函数调用/
                // 更深混合（如 `*p + 1 + *q`、`*p.f()`）。
                let scalar_eval_ok = |ty: &str| {
                    matches!(
                        ty,
                        "i8" | "i16"
                            | "i32"
                            | "i64"
                            | "u8"
                            | "u16"
                            | "u32"
                            | "u64"
                            | "usize"
                            | "isize"
                            | "f32"
                            | "f64"
                            | "char"
                            | "bool"
                    )
                };
                let eval_tail = |left_val: &str,
                                 left_ty: &str,
                                 tail: &str,
                                 label: &str|
                 -> Result<Option<(String, String)>, String> {
                    if !scalar_eval_ok(left_ty) {
                        return Err(format!(
                            "`{label}` 解引用后的类型 `{left_ty}` 不能参与标量表达式"
                        ));
                    }
                    let t = tail.trim();
                    if t.is_empty() {
                        return Ok(None);
                    }
                    let b = t.as_bytes();
                    let op_len = if b.len() >= 2
                        && matches!(&b[..2], b"==" | b"!=" | b"<=" | b">=" | b"&&" | b"||")
                    {
                        2
                    } else {
                        1
                    };
                    if op_len > t.len() || !"+-*/%<>=!&|".contains(&t[..1]) {
                        return Ok(None);
                    }
                    let op = &t[..op_len];
                    let rest = t[op_len..].trim();
                    if rest.is_empty() {
                        return Ok(None);
                    }
                    let right = if let Some(after_star) = rest.strip_prefix('*') {
                        let rstars = 1 + after_star.chars().take_while(|c| *c == '*').count();
                        let rname = rest[rstars..].trim();
                        if rname.is_empty() || rname.contains(char::is_whitespace) {
                            return Ok(None);
                        }
                        let base = if let Some(e) = locals.get(rname) {
                            Some((e.value.clone(), e.ty.clone()))
                        } else {
                            match self.debugger.as_ref() {
                                Some(d) => {
                                    d.eval_path(rname, &locals, &self.aggregates, &self.enums)?
                                }
                                None => None,
                            }
                        };
                        let mut cur = base;
                        for _ in 0..rstars {
                            cur = match cur {
                                Some(base) => deref_value(base, rname)?,
                                None => None,
                            };
                        }
                        match cur {
                            Some((rv, rty)) => {
                                if !scalar_eval_ok(&rty) {
                                    return Err(format!(
                                        "`{rname}` 解引用后的类型 `{rty}` 不能参与标量表达式"
                                    ));
                                }
                                rv
                            }
                            None => return Ok(None),
                        }
                    } else {
                        rest.to_string()
                    };
                    if right.contains('*') && !rest.starts_with('*') {
                        // 右侧不是单个 `*<路径>` 而是更复杂表达式（如 `1 + *q`）；本轮不做。
                        return Ok(None);
                    }
                    let r = eval_expression(&format!("{left_val} {op} {right}"), &scalar_locals)?;
                    Ok(Some(r))
                };
                // 第 249 轮：链式解引用表达式（`(*p + 1)`、`*p + 1 + *q`、`*p + 2 * 3`、
                // `*p + (*pp).x`）：先尝试展开成标量常量再按标量表达式求值；失败/非标量
                // 返回 None，交回下方既有按形状处理。
                let expanded = expand_dap_derefs(
                    &expr,
                    &locals,
                    &scalar_locals,
                    self.debugger.as_ref(),
                    &self.aggregates,
                    &self.enums,
                )?;
                // 第 228 轮：支持多层解引用 `**pp`（连续 `*` 前缀逐层解引用；`*pp` 仍单层）。
                // 第 231 轮：复合表达式——`(*pp).x`/`(**pp).x`（括号解引用后接成员/下标）、
                // `*p + 1`（解引用结果参与标量表达式）、`p.x`/`*h.p.x`（路径中指针自动解一层，见 eval_path）。
                let paren_deref = if expr.starts_with('(') {
                    expr.find(')').and_then(|close| {
                        let inner = expr[1..close].trim();
                        let pstars = inner.chars().take_while(|c| *c == '*').count();
                        let target = inner[pstars..].trim();
                        if pstars == 0
                            || pstars > 8
                            || target.is_empty()
                            || target.contains(char::is_whitespace)
                        {
                            return None;
                        }
                        let suffix = expr[close + 1..].trim();
                        // 第 235 轮：允许括号解引用/后续成员之后再接标量运算（`(*pp).x + 1`、
                        // `(*pp).x * 2`、`(*pp).x + *q`）；后缀拆成“路径 + 尾表达式”。
                        let (path_suffix, tail) = if suffix.is_empty() {
                            ("", "")
                        } else if "+-*/%<>=!&|".contains(suffix.chars().next()?) {
                            ("", suffix)
                        } else {
                            match suffix.find(char::is_whitespace) {
                                Some(i) => {
                                    let (p, t) = (suffix[..i].trim(), suffix[i..].trim());
                                    let tail_ok = t.is_empty()
                                        || t.chars()
                                            .next()
                                            .is_some_and(|c| "+-*/%<>=!&|".contains(c));
                                    if !tail_ok {
                                        return None;
                                    }
                                    (p, t)
                                }
                                None => (suffix, ""),
                            }
                        };
                        let segs = if path_suffix.is_empty() {
                            Some(Vec::new())
                        } else {
                            parse_eval_path(&format!("x{path_suffix}")).map(|(_, s)| s)
                        };
                        segs.map(|s| (pstars, target.to_string(), s, tail.to_string()))
                    })
                } else {
                    None
                };
                let stars = expr.chars().take_while(|c| *c == '*').count();
                let (path, deref): (Option<EvalVal>, Option<EvalVal>) =
                    if let Some((pstars, target, segs, tail)) = paren_deref {
                        let base = if let Some(e) = locals.get(&target) {
                            Some((e.value.clone(), e.ty.clone()))
                        } else {
                            match self.debugger.as_ref() {
                                Some(d) => {
                                    d.eval_path(&target, &locals, &self.aggregates, &self.enums)?
                                }
                                None => None,
                            }
                        };
                        let mut cur = base;
                        let mut cur_addr: Option<u64> = None;
                        for _ in 0..pstars {
                            cur = match cur {
                                Some((val, ty)) => {
                                    if !is_pointer_type(&ty) {
                                        return Err(format!(
                                            "`{target}` 不是指针（类型 `{ty}`），不能解引用"
                                        ));
                                    }
                                    let Some(pointee) = pointee_type_of(&ty) else {
                                        return Err(format!("`{ty}` 没有具体被指类型，不能解引用"));
                                    };
                                    let Some(p) = parse_hex_value(&val) else {
                                        return Err(format!("无法解析指针值 `{val}`"));
                                    };
                                    let Some(d) = self.debugger.as_ref() else {
                                        return Err("没有调试上下文，无法解引用".to_string());
                                    };
                                    let v = d.typed_value_at(
                                        p,
                                        &pointee,
                                        &self.aggregates,
                                        &self.enums,
                                    )?;
                                    cur_addr = Some(p);
                                    Some((v, pointee))
                                }
                                None => None,
                            };
                        }
                        let out = match cur {
                            Some((val, ty)) if segs.is_empty() => Some((val, ty)),
                            Some((val, ty)) => {
                                let Some(addr) = cur_addr else {
                                    return Err("没有可继续取成员/下标的地址".to_string());
                                };
                                let Some(d) = self.debugger.as_ref() else {
                                    return Err("没有调试上下文，无法求值".to_string());
                                };
                                Some(d.walk_segs(
                                    addr,
                                    ty,
                                    val,
                                    &segs,
                                    &self.aggregates,
                                    &self.enums,
                                )?)
                            }
                            None => None,
                        };
                        if tail.is_empty() {
                            (None, out)
                        } else {
                            match out {
                                Some((val, ty)) => (None, eval_tail(&val, &ty, &tail, &target)?),
                                None => (None, None),
                            }
                        }
                    } else if stars > 0 {
                        let rest = expr[stars..].trim();
                        if rest.is_empty() || stars > 8 {
                            (None, None)
                        } else {
                            let (target, tail) = match rest.find(char::is_whitespace) {
                                Some(i) => (rest[..i].trim(), rest[i..].trim()),
                                None => (rest, ""),
                            };
                            let tail_ok = !tail.is_empty()
                                && tail
                                    .chars()
                                    .next()
                                    .is_some_and(|c| "+-*/%<>=!&|".contains(c));
                            if !tail.is_empty() && !tail_ok {
                                (None, None)
                            } else {
                                // 基目标：局部名或成员/下标路径（`*p`、`*h.p`、`*node.next`、`**pp`）。
                                let base = if let Some(e) = locals.get(target) {
                                    Some((e.value.clone(), e.ty.clone()))
                                } else {
                                    match self.debugger.as_ref() {
                                        Some(d) => d.eval_path(
                                            target,
                                            &locals,
                                            &self.aggregates,
                                            &self.enums,
                                        )?,
                                        None => None,
                                    }
                                };
                                let mut cur = base;
                                for _ in 0..stars {
                                    cur = match cur {
                                        Some(b) => deref_value(b, target)?,
                                        None => None,
                                    };
                                }
                                if tail_ok {
                                    match cur {
                                        Some((val, ty)) => {
                                            (None, eval_tail(&val, &ty, tail, target)?)
                                        }
                                        None => (None, None),
                                    }
                                } else {
                                    (None, cur)
                                }
                            }
                        }
                    } else {
                        let p = match self.debugger.as_ref() {
                            Some(d) => {
                                d.eval_path(&expr, &locals, &self.aggregates, &self.enums)?
                            }
                            None => None,
                        };
                        (p, None)
                    };
                let (value, ty) = if let Some(dv) = deref {
                    dv
                } else if let Some(x) = expanded {
                    x
                } else if let Some(lit) = eval_literal(&expr) {
                    lit
                } else if let Some(e) = locals.get(&expr) {
                    (e.value.clone(), e.ty.clone())
                } else if let Some(p) = path {
                    p
                } else {
                    // 第 268 轮：寄存器求值——`$rax`/`$rip`/`$rsp`/…（17 个通用寄存器）。
                    // 顶层 `$reg` 按 Registers 面板同格式；表达式内按整数参与运算/`as`。
                    // GL-11e 切片 2：调用者帧用 PE 展开恢复出的非 volatile 寄存器；volatile 不在 map 中
                    // → 明确报错并解释不可恢复（不返回当前帧值）。
                    let regs: std::collections::BTreeMap<String, u64> = self
                        .debugger
                        .as_ref()
                        .map(|d| {
                            d.frame_register_values(frame)
                                .into_iter()
                                .filter_map(|(k, v)| v.map(|v| (k.to_string(), v)))
                                .collect()
                        })
                        .unwrap_or_default();
                    match eval_expression_regs(&expr, &scalar_locals, &regs) {
                        Ok(v) => v,
                        Err(e) if frame > 1 && e.starts_with("未知寄存器：") => {
                            return Err(format!(
                                "{e}；调用者帧（frameId={frame}）只恢复非 volatile 寄存器（rip/rsp/rbp/rbx/rsi/rdi/r12..r15），volatile（rax/rcx/rdx/r8..r11）不随调用栈恢复，也不返回当前帧值"
                            ));
                        }
                        Err(e) => return Err(e),
                    }
                };
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![
                        ("result", js(&value)),
                        ("type", js(&ty)),
                        ("variablesReference", jn(0)),
                    ])),
                    None,
                );
                Ok(())
            }

            // 第 334 轮：`exceptionInfo`——reason=exception 停住时给客户端异常码/描述/breakMode/details。
            "exceptionInfo" => {
                let Some(dbg) = &self.debugger else {
                    return Err("exceptionInfo：尚未开始调试（无调试会话）".to_string());
                };
                // GL-11e：panic 故障帧（`l.panic` 入口隐藏断点命中）——不是 Win32 异常码，单独回
                // `exceptionId="panic"`；与硬件异常的 `last_exception` 互斥（resume 时两者都清空）。
                if dbg.last_panic {
                    let msg = "panic 故障帧：程序进入 panic handler（l.panic）；调用者帧为 panic 发生处；continue 继续执行 handler（loop 或 exit 型均可）";
                    self.respond(
                        out,
                        seq,
                        command,
                        true,
                        Some(jobj(vec![
                            ("exceptionId", js("panic")),
                            ("description", js("Man panic（panic 故障帧）")),
                            ("breakMode", js("always")),
                            (
                                "details",
                                jobj(vec![
                                    ("message", js(msg)),
                                    ("typeName", js("ManPanic")),
                                    ("fullTypeName", js("ManPanic")),
                                ]),
                            ),
                        ])),
                        None,
                    );
                    return Ok(());
                }
                let Some(code) = dbg.last_exception else {
                    return Err(
                        "exceptionInfo：当前未停在异常上（只有 reason=exception 停住时可用）"
                            .to_string(),
                    );
                };
                let (name, desc) = match code {
                    0xC0000005 => (
                        "访问冲突（Access Violation）",
                        "程序解引用了无效/空指针或不可访问内存",
                    ),
                    0xC0000094 => ("整数除零（Integer Division by Zero）", "整数除以零"),
                    0xC00000FD => ("栈溢出（Stack Overflow）", "线程栈耗尽"),
                    0x80000003 => ("断点异常（Breakpoint）", "断点指令 0xCC"),
                    _ => ("Win32 异常", "非断点/非单步的调试异常（第一次机会停住）"),
                };
                let msg = format!(
                    "异常 0x{code:08x}：{name}——{desc}；continue 会以 DBG_EXCEPTION_NOT_HANDLED 交回程序"
                );
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![
                        ("exceptionId", js(format!("0x{code:08x}"))),
                        ("description", js(name)),
                        ("breakMode", js("always")),
                        (
                            "details",
                            jobj(vec![
                                ("message", js(&msg)),
                                ("typeName", js("Win32Exception")),
                                ("fullTypeName", js("Win32Exception")),
                            ]),
                        ),
                    ])),
                    None,
                );
                Ok(())
            }
            "locations" => {
                // GL-11e（ISS-06 ②b）：DAP 1.68 `locations`——把 `declarationLocationReference`
                // 解析成 `{source:{path},line,column}`（当前只登记全局/静态变量的声明位置）。
                let Some(reference) = args.get("locationReference").and_then(as_usize) else {
                    return Err("locations 缺少 locationReference（整数）".to_string());
                };
                let Some((path, line)) = self.location_refs.get(&(reference as u64)) else {
                    return Err(format!(
                        "locations 的 locationReference={reference} 无效或已过期（声明位置引用随 variablesReference 生命周期）"
                    ));
                };
                self.respond(
                    out,
                    seq,
                    command,
                    true,
                    Some(jobj(vec![
                        (
                            "source",
                            jobj(vec![("path", js(path.display().to_string()))]),
                        ),
                        ("line", jn(*line as u64)),
                        ("column", jn(1)),
                    ])),
                    None,
                );
                Ok(())
            }
            _ => Err(format!("不支持的 DAP 请求：{command}")),
        }
    }

    fn resume(&mut self, out: &mut impl Write, mode: ResumeMode) {
        // 第 289 轮：resume 期间把通道/排队交给 wait_loop 轮询（pause 立即处理，其余排队）。
        // 第 331 轮：运行中 setBreakpoints 也立即处理——Preempted::SetBreakpoints → handle 应用+应答 → wait_more
        // 继续等调试事件（循环处理）。
        let mut pending = self.pending.take();
        let mut deferred = std::mem::take(&mut self.deferred);
        let mut pause_reqs: Vec<i64> = Vec::new();
        let mut outcome = match self.debugger.as_mut() {
            Some(dbg) => dbg.resume(mode, pending.as_ref(), &mut deferred, &mut pause_reqs),
            None => {
                self.pending = pending;
                self.deferred = deferred;
                return;
            }
        };
        loop {
            self.pending = pending;
            self.deferred = deferred;
            // 先应答 pause 请求，再发 stopped 事件（请求应答先于由此产生的事件）。
            for seq in pause_reqs.drain(..) {
                self.respond(out, seq, "pause", true, None, None);
            }
            match outcome {
                // 第 331 轮：运行中改断点立即应用并应答；随后继续等调试事件（目标仍在跑）。
                Ok(StopOutcome::Preempted(PreemptRequest::SetBreakpoints { seq, args })) => {
                    if let Err(e) = self.handle(out, "setBreakpoints", seq, &args) {
                        self.respond(out, seq, "setBreakpoints", false, None, Some(&e));
                    }
                    if self.quit {
                        return;
                    }
                    pending = self.pending.take();
                    deferred = std::mem::take(&mut self.deferred);
                    pause_reqs = Vec::new();
                    outcome = match self.debugger.as_mut() {
                        Some(dbg) => {
                            dbg.wait_more(pending.as_ref(), &mut deferred, &mut pause_reqs)
                        }
                        None => return,
                    };
                }
                Ok(StopOutcome::Stopped(info)) => {
                    // 第 423 轮：停点前先把调试目标已打印的 stdout/stderr 以 `output` 事件送出。
                    self.drain_debuggee_output(out, false);
                    self.event(out, "stopped", stopped_body(&info));
                    return;
                }
                Ok(StopOutcome::Exited(code)) => {
                    // 第 423 轮：退出前把剩余输出（含未换行尾巴）送出，再发 `exited`/`terminated`。
                    self.drain_debuggee_output(out, true);
                    self.event(out, "exited", jobj(vec![("exitCode", jn(code as u64))]));
                    self.event(out, "terminated", Json::Obj(Vec::new()));
                    self.quit = true;
                    return;
                }
                // 第 333 轮：运行中查询立即应答；随后继续等调试事件（目标仍在跑）。
                Ok(StopOutcome::Preempted(PreemptRequest::RunningRequest {
                    seq,
                    command,
                    args,
                })) => {
                    if command == "threads" {
                        if let Err(e) = self.handle(out, "threads", seq, &args) {
                            self.respond(out, seq, "threads", false, None, Some(&e));
                        }
                    } else {
                        self.respond(
                            out,
                            seq,
                            &command,
                            false,
                            None,
                            Some("目标正在运行：请先 pause（或等停下）再查询"),
                        );
                    }
                    if self.quit {
                        return;
                    }
                    pending = self.pending.take();
                    deferred = std::mem::take(&mut self.deferred);
                    pause_reqs = Vec::new();
                    outcome = match self.debugger.as_mut() {
                        Some(dbg) => {
                            dbg.wait_more(pending.as_ref(), &mut deferred, &mut pause_reqs)
                        }
                        None => return,
                    };
                }
                // 第 329 轮：运行中 terminate/disconnect 的立即应答（旧代码排队到 stop → 卡死）。
                Ok(StopOutcome::Preempted(p)) => {
                    match p {
                        PreemptRequest::Terminate(seq) => {
                            self.respond(out, seq, "terminate", true, None, None);
                        }
                        PreemptRequest::Disconnect { seq, keep } => {
                            if keep {
                                self.keep_debuggee = true;
                            }
                            self.respond(out, seq, "disconnect", true, None, None);
                        }
                        PreemptRequest::SetBreakpoints { .. } => {}
                        PreemptRequest::RunningRequest { .. } => {}
                    }
                    self.quit = true;
                    return;
                }
                Err(e) => {
                    self.event(
                        out,
                        "output",
                        jobj(vec![
                            ("category", js("stderr")),
                            ("output", js(format!("调试器错误：{e}\n"))),
                        ]),
                    );
                    self.event(out, "terminated", Json::Obj(Vec::new()));
                    self.quit = true;
                    return;
                }
            }
        }
    }

    fn compile_source(&self, source: &Path) -> Result<PathBuf, String> {
        let dir = std::env::temp_dir().join(format!("lanc-dap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| format!("建不了 DAP 临时目录：{e}"))?;
        let exe = dir
            .join(source.file_name().unwrap_or_default())
            .with_extension("exe");
        // 第 299 轮：编译失败（或起不了 lanc）时立即回收临时目录；成功时由 Adapter Drop 回收。
        let built = (|| -> Result<PathBuf, String> {
            let lanc = std::env::current_exe().map_err(|e| format!("找不到 lanc 自身：{e}"))?;
            let out = std::process::Command::new(lanc)
                .arg("-g")
                .arg("-o")
                .arg(&exe)
                .arg(source)
                .output()
                .map_err(|e| format!("编译 {} 失败：{e}", source.display()))?;
            if !out.status.success() {
                return Err(format!(
                    "编译失败：\n{}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            Ok(exe.clone())
        })();
        if built.is_err() {
            let _ = std::fs::remove_dir_all(&dir);
        }
        built
    }
}

#[cfg(windows)]
impl Drop for Adapter {
    fn drop(&mut self) {
        // 第 303 轮：`disconnect {"terminateDebuggee":false}` 保活——detach（放行挂起事件 + 脱离调试），
        // 不 kill；源码启动场景下临时程序目录里是目标 exe（目标仍在运行），不回收、留给目标退出后清理。
        if self.keep_debuggee {
            if let Some(dbg) = &mut self.debugger {
                dbg.detach();
            }
            return;
        }
        // 第 299 轮：会话结束/异常退出时回收 DAP 自己编出的临时程序目录，并确保调试目标被结束
        //（此前 `%TEMP%\lanc-dap-<pid>` 每次源码启动都泄漏；207 个目录实测）。
        if let Some(dbg) = &mut self.debugger {
            dbg.kill();
        }
        if let Some(dir) = self.temp_program_dir.take() {
            // 调试目标被 `TerminateProcess` 后，其 exe 可能短暂仍被系统占用：重试回收（最多约 2s），
            // 不因一次共享冲突就把整个目录留下。
            for _ in 0..40 {
                if std::fs::remove_dir_all(&dir).is_ok() || !dir.exists() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        // 第 423 轮：删除调试输出捕获日志（`disconnect keepDebuggee` 时走上面的 early return，日志留给
        // 目标继续写；死 PID 的 `.stdout.log`/`.stderr.log` 由 403 清扫兜底回收）。
        for name in ["stdout.log", "stderr.log"] {
            let log = std::env::temp_dir().join(format!("lanc-dap-{}.{name}", std::process::id()));
            for _ in 0..40 {
                if !log.exists() || std::fs::remove_file(&log).is_ok() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
}

#[cfg(windows)]
fn capabilities() -> Json {
    jobj(vec![
        ("supportsConfigurationDoneRequest", Json::Bool(true)),
        ("supportsFunctionBreakpoints", Json::Bool(false)),
        ("supportsConditionalBreakpoints", Json::Bool(false)),
        ("supportsHitConditionalBreakpoints", Json::Bool(false)),
        ("supportsEvaluateForHovers", Json::Bool(false)),
        ("supportsStepBack", Json::Bool(false)),
        ("supportsSetVariable", Json::Bool(false)),
        ("supportsRestartFrame", Json::Bool(false)),
        ("supportsGotoTargetsRequest", Json::Bool(false)),
        ("supportsCompletionsRequest", Json::Bool(false)),
        ("supportsModulesRequest", Json::Bool(false)),
        ("supportsRestartRequest", Json::Bool(false)),
        ("supportsExceptionOptions", Json::Bool(false)),
        ("supportsValueFormattingOptions", Json::Bool(false)),
        // 第 342 轮：334 已实现 `exceptionInfo`；此前能力位仍 false → 合规客户端（VS Code 等）按能力位不会发
        // `exceptionInfo`，该请求形同虚设。这里改为 true（与已实现请求一致）。
        ("supportsExceptionInfoRequest", Json::Bool(true)),
        ("supportTerminateDebuggee", Json::Bool(true)),
        ("supportsDelayedStackTraceLoading", Json::Bool(false)),
        ("supportsLoadedSourcesRequest", Json::Bool(false)),
        ("supportsLogPoints", Json::Bool(false)),
        ("supportsTerminateRequest", Json::Bool(true)),
        ("supportsDataBreakpoints", Json::Bool(false)),
        ("supportsReadMemoryRequest", Json::Bool(false)),
        ("supportsWriteMemoryRequest", Json::Bool(false)),
        ("supportsDisassembleRequest", Json::Bool(false)),
        ("supportsSteppingGranularity", Json::Bool(false)),
    ])
}

fn source_json(path: &Path) -> Json {
    jobj(vec![
        (
            "name",
            js(path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("source.man")),
        ),
        ("path", js(path.to_string_lossy().to_string())),
    ])
}

#[cfg(windows)]
fn stopped_body(info: &StopInfo) -> Json {
    let mut body = vec![
        ("reason".to_string(), js(info.reason.clone())),
        ("threadId".to_string(), jn(info.tid as u64)),
        ("allThreadsStopped".to_string(), Json::Bool(true)),
    ];
    if let Some(line) = info.line {
        body.push(("line".to_string(), jn(line as u64)));
    }
    if !info.message.is_empty() {
        body.push(("text".to_string(), js(info.message.clone())));
    }
    Json::Obj(body)
}

/// PE 文件里写死的优先加载基址（x64 通常是 0x140000000）。
/// 实际加载基址会因 ASLR 不同；行表地址要加上 `实际基址 - 优先基址`。
fn preferred_image_base(exe: &Path) -> Option<u64> {
    let bytes = std::fs::read(exe).ok()?;
    if bytes.len() < 0x40 {
        return None;
    }
    let pe = u32::from_le_bytes(bytes[0x3C..0x40].try_into().ok()?) as usize;
    if bytes.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let opt = pe + 24;
    let magic = u16::from_le_bytes(bytes.get(opt..opt + 2)?.try_into().ok()?);
    match magic {
        0x20B => {
            let off = opt + 24;
            Some(u64::from_le_bytes(
                bytes.get(off..off + 8)?.try_into().ok()?,
            ))
        }
        0x10B => {
            let off = opt + 28;
            Some(u32::from_le_bytes(bytes.get(off..off + 4)?.try_into().ok()?) as u64)
        }
        _ => None,
    }
}

/// 第 359 轮：DWARF `--debug-info` 里 compile unit 的主源文件路径（`DW_AT_comp_dir` + `DW_AT_name`）。
/// 解析失败/缺字段返回 `None`（调用方保持既有宽松行为）。
///
/// 第 364 轮：**必须 `#[cfg(windows)]`**——359 漏了门控，Linux 构建（`PathBuf` 只在 `cfg(windows)` 导入）
/// 直接编译失败（release linux-full `Build lanc (linux host)` E0425/E0433，362/363 release 因此 failure）。
/// 这四个函数只被 Windows 的 DAP `Adapter` 使用，Linux 上不需要存在。
#[cfg(windows)]
fn load_compiled_source(exe: &Path) -> Option<PathBuf> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let out = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_compiled_source(&String::from_utf8_lossy(&out.stdout))
}

/// 从 `llvm-dwarfdump --debug-info` 文本里取第一个 compile unit 的 name/comp_dir：
/// `DW_AT_name ("src.man")` + `DW_AT_comp_dir ("C:\\tmp\\probe")` → `C:\\tmp\\probe\\src.man`。
#[cfg(windows)]
pub fn parse_compiled_source(text: &str) -> Option<PathBuf> {
    let mut in_cu = false;
    let mut name: Option<String> = None;
    let mut dir: Option<String> = None;
    for line in text.lines() {
        let t = line.trim();
        if t.contains("DW_TAG_compile_unit") {
            if in_cu && name.is_some() {
                break;
            }
            in_cu = true;
            continue;
        }
        if !in_cu {
            continue;
        }
        if t.contains("DW_TAG_") && !t.contains("DW_TAG_compile_unit") {
            break;
        }
        if t.starts_with("DW_AT_name") {
            name = quoted(t).map(|v| unescape_dwarf(&v));
        } else if t.starts_with("DW_AT_comp_dir") {
            dir = quoted(t).map(|v| unescape_dwarf(&v));
        }
    }
    let name = name?;
    let p = PathBuf::from(&name);
    if p.is_absolute() {
        Some(p)
    } else if let Some(d) = dir {
        Some(PathBuf::from(d).join(p))
    } else {
        Some(p)
    }
}

/// DWARF 字符串里的路径转义：`\\` → `\`（`\"` → `"`）；其它字符原样。
#[cfg(windows)]
fn unescape_dwarf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// 第 359 轮：两个源路径是否指同一文件。优先 `canonicalize`（Windows 下统一大小写/短名/分隔符）；
/// 请求路径不存在（如编辑器里的未保存/别处文件）时回退到「规范化字符串忽略大小写」比较。
#[cfg(windows)]
fn same_source(a: &Path, b: &Path) -> bool {
    if let (Ok(ca), Ok(cb)) = (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        return ca == cb;
    }
    let norm = |p: &Path| -> String {
        let s = p.to_string_lossy().replace('/', "\\");
        let s = s.strip_prefix("\\\\?\\").unwrap_or(&s).to_string();
        s.to_ascii_lowercase()
    };
    norm(a) == norm(b)
}

fn load_line_table(exe: &Path) -> LineTable {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-line")
        .arg(exe)
        .output()
    else {
        return LineTable::default();
    };
    if !out.status.success() {
        return LineTable::default();
    }
    LineTable::parse_dump(&String::from_utf8_lossy(&out.stdout))
}

fn load_functions(exe: &Path) -> Vec<FunctionRange> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_functions(&String::from_utf8_lossy(&out.stdout))
}

/// 第 162 轮：读 `.debug_info` 的变量表（DAP 局部变量/参数）。
fn load_variables(exe: &Path) -> Vec<VarScope> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_variables(&String::from_utf8_lossy(&out.stdout))
}

/// GL-11e（ISS-06 ②b）：把 DWARF `DW_AT_decl_file` 解析成客户端可打开的源路径。
/// 主源同名 → 主源路径；其它文件按主源同目录同名解析（库 `.mans` 与主源同目录的常见情形）；
/// 解析不到退回 DWARF 原字符串（不伪造）。
fn resolve_global_decl_source(base: Option<&Path>, decl_file: Option<&str>) -> PathBuf {
    let Some(base) = base else {
        return PathBuf::from(decl_file.unwrap_or("<unknown>"));
    };
    let Some(df) = decl_file else {
        return base.to_path_buf();
    };
    let norm = df.replace('\\', "/");
    let trimmed = norm.trim_start_matches("./");
    let name = trimmed.rsplit('/').next().unwrap_or(trimmed);
    if base.file_name().and_then(|s| s.to_str()) == Some(name) {
        return base.to_path_buf();
    }
    if let Some(parent) = base.parent() {
        let cand = parent.join(name);
        if cand.is_file() {
            return cand;
        }
    }
    PathBuf::from(df)
}

/// GL-11e：读 `.debug_info` 的全局/静态变量表（`-g` emit 的 CU 级 `DW_TAG_variable` + `DW_OP_addr`）。
fn load_globals(exe: &Path) -> Vec<GlobalVar> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_globals(&String::from_utf8_lossy(&out.stdout))
}

/// 第 178 轮：读 `.debug_info` 的结构体类型表（聚合变量摘要显示）。
fn load_struct_types(exe: &Path) -> std::collections::BTreeMap<String, StructType> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
    else {
        return std::collections::BTreeMap::new();
    };
    if !out.status.success() {
        return std::collections::BTreeMap::new();
    }
    parse_struct_types(&String::from_utf8_lossy(&out.stdout))
}

/// 第 185 轮：读 `.debug_info` 的单位变体枚举表（DAP 枚举局部变量显示）。
fn load_enum_types(exe: &Path) -> std::collections::BTreeMap<String, EnumType> {
    let tool = crate::find_tool("llvm-dwarfdump");
    let Ok(out) = std::process::Command::new(tool)
        .arg("--debug-info")
        .arg(exe)
        .output()
    else {
        return std::collections::BTreeMap::new();
    };
    if !out.status.success() {
        return std::collections::BTreeMap::new();
    }
    parse_enum_types(&String::from_utf8_lossy(&out.stdout))
}

/// 标量类型的字节宽度（DAP 局部变量读值用；名字来自我们发的 `DIBasicType`）。
/// 第 177 轮：DWARF 指针类型（`T *`/`void *`/`*T`）——8 字节、按地址显示。
fn is_pointer_type(ty: &str) -> bool {
    let t = ty.trim();
    t.ends_with('*') || t.starts_with('*') || t == "void *"
}

/// 第 274 轮：函数指针类型名（`fn(i64) -> i64` / `fn()`）——8 字节地址，不按聚合展开；
/// 与 `-g` 发出的 fn 合成结构体同名（DAP 在 `parse_struct_types` 里跳过该名字，避免当聚合）。
/// 注意：`&fn(...)` 的类型名是 `fn(...) *`（`is_pointer_type` 已覆盖）。
fn is_fn_ptr_type(ty: &str) -> bool {
    let t = ty.trim();
    t.starts_with("fn(") || t.starts_with("fn (")
}

/// 第 231 轮：把 `0x…` 文本解析成地址（指针值/空指针检查共用）。
fn parse_hex_value(val: &str) -> Option<u64> {
    let hex = val.trim().trim_start_matches("0x");
    if hex.is_empty() {
        return None;
    }
    u64::from_str_radix(hex, 16).ok()
}

/// 第 216 轮：`evaluate` 解引用 `*p` 时从指针类型名推出被指类型（`i64 *` → `i64`、`*Point` → `Point`）。
/// `void *`/`*void` 没有具体被指类型，返回 `None`（不可解引用）。
fn pointee_type_of(ty: &str) -> Option<String> {
    let t = ty.trim();
    if t == "void *" || t == "*void" || t == "void*" || t == "* void" {
        return None;
    }
    if let Some(base) = t.strip_suffix('*') {
        let b = base.trim();
        if !b.is_empty() {
            return Some(b.to_string());
        }
    }
    if let Some(base) = t.strip_prefix('*') {
        let b = base.trim();
        if !b.is_empty() {
            return Some(b.to_string());
        }
    }
    None
}

/// 第 220 轮：`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 的元素类型是指向聚合/枚举的指针
/// （`String *`/`Point *`/`Msg *`）；返回被指类型名（仅当该类型在 `aggregates`/`enums` 里）。
/// `Vec<i64 *>` 等指向标量的指针元素不走这里（仍显示地址）。
/// 仅 Windows 调试后端调用（`BTreeMap` 导入也是 `#[cfg(windows)]`），非 Windows 不编译。
#[cfg(windows)]
fn pointee_aggregate_name(
    ty: &str,
    aggregates: &BTreeMap<String, StructType>,
    enums: &BTreeMap<String, EnumType>,
) -> Option<String> {
    let base = pointee_type_of(ty)?;
    if aggregates.contains_key(&base) || enums.contains_key(&base) {
        Some(base)
    } else {
        None
    }
}

/// 第 238 轮：`*const T`/`&T` 指向**标量**时返回 T 的类型名（`i64 *` → `i64`；
/// 聚合/枚举 pointee 不走这里——它们由 `pointee_aggregate_name` 分支格式化）。
/// 仅 Windows 调试后端调用（`BTreeMap` 导入也是 `#[cfg(windows)]`），非 Windows 不编译。
#[cfg(windows)]
fn scalar_pointee_name(
    ty: &str,
    aggregates: &BTreeMap<String, StructType>,
    enums: &BTreeMap<String, EnumType>,
) -> Option<String> {
    let base = pointee_type_of(ty)?;
    if aggregates.contains_key(&base) || enums.contains_key(&base) {
        return None;
    }
    if var_size(&base).is_some() {
        Some(base)
    } else {
        None
    }
}

fn var_size(ty: &str) -> Option<usize> {
    if is_pointer_type(ty) || is_fn_ptr_type(ty) {
        return Some(8);
    }
    match ty {
        "bool" | "i8" | "u8" => Some(1),
        "i16" | "u16" => Some(2),
        "i32" | "u32" | "f32" | "char" => Some(4),
        "i64" | "u64" | "f64" => Some(8),
        _ => None,
    }
}

/// 把读到的字节按标量类型格式化（小端）。未知类型返回 `None`（调用方跳过，不显示假值）。
fn format_scalar(ty: &str, bytes: &[u8]) -> Option<String> {
    let raw = || -> u64 {
        let mut b = [0u8; 8];
        let n = bytes.len().min(8);
        b[..n].copy_from_slice(&bytes[..n]);
        u64::from_le_bytes(b)
    };
    if is_pointer_type(ty) || is_fn_ptr_type(ty) {
        return Some(format!("0x{:016x}", raw()));
    }
    match ty {
        "i8" | "i16" | "i32" | "i64" => {
            let bits = match ty {
                "i8" => 8,
                "i16" => 16,
                "i32" => 32,
                _ => 64,
            };
            let v = raw() as i64;
            let v = if bits == 64 {
                v
            } else {
                (v << (64 - bits)) >> (64 - bits)
            };
            Some(v.to_string())
        }
        "u8" | "u16" | "u32" | "u64" => Some(raw().to_string()),
        "bool" => Some(if bytes.first().copied().unwrap_or(0) != 0 {
            "true".to_string()
        } else {
            "false".to_string()
        }),
        "char" => {
            let code = raw() as u32;
            Some(match char::from_u32(code) {
                Some(c) if !c.is_control() => format!("'{c}'"),
                Some(c) => format!("'\\u{{{:x}}}'", c as u32),
                None => format!("\\u{{{code:x}}}"),
            })
        }
        "f32" => {
            if bytes.len() < 4 {
                return None;
            }
            let mut b = [0u8; 4];
            b.copy_from_slice(&bytes[..4]);
            Some(format!("{}", f32::from_le_bytes(b)))
        }
        "f64" => {
            if bytes.len() < 8 {
                return None;
            }
            let mut b = [0u8; 8];
            b.copy_from_slice(&bytes[..8]);
            Some(format!("{}", f64::from_le_bytes(b)))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- Win32 调试器

#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
type Handle = *mut c_void;

#[cfg(windows)]
const DEBUG_ONLY_THIS_PROCESS: u32 = 0x0000_0002;
#[cfg(windows)]
const PROCESS_VM_READ: u32 = 0x0010;
#[cfg(windows)]
const PROCESS_VM_WRITE: u32 = 0x0020;
#[cfg(windows)]
const PROCESS_VM_OPERATION: u32 = 0x0008;
#[cfg(windows)]
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
#[cfg(windows)]
const PROCESS_TERMINATE: u32 = 0x0001;
/// `DebugBreakProcess` 要求 `PROCESS_ALL_ACCESS`（第 289 轮：运行中 pause）。
#[cfg(windows)]
const PROCESS_ALL_ACCESS: u32 = 0x001F_0FFF;
#[cfg(windows)]
const THREAD_GET_CONTEXT: u32 = 0x0008;
#[cfg(windows)]
const THREAD_SET_CONTEXT: u32 = 0x0010;
#[cfg(windows)]
const THREAD_QUERY_INFORMATION: u32 = 0x0040;
/// 第 289 轮：运行中 pause 冻结/放行目标线程。
#[cfg(windows)]
const THREAD_SUSPEND_RESUME: u32 = 0x0002;
#[cfg(windows)]
const DBG_CONTINUE: u32 = 0x0001_0002;
#[cfg(windows)]
const DBG_EXCEPTION_NOT_HANDLED: u32 = 0x8001_0001;
#[cfg(windows)]
const INFINITE: u32 = 0xFFFF_FFFF;
#[cfg(windows)]
const EXCEPTION_DEBUG_EVENT: u32 = 1;
#[cfg(windows)]
const CREATE_THREAD_DEBUG_EVENT: u32 = 2;
#[cfg(windows)]
const CREATE_PROCESS_DEBUG_EVENT: u32 = 3;
#[cfg(windows)]
const EXIT_THREAD_DEBUG_EVENT: u32 = 4;
#[cfg(windows)]
const EXIT_PROCESS_DEBUG_EVENT: u32 = 5;
#[cfg(windows)]
const LOAD_DLL_DEBUG_EVENT: u32 = 6;
#[cfg(windows)]
const UNLOAD_DLL_DEBUG_EVENT: u32 = 7;
#[cfg(windows)]
const OUTPUT_DEBUG_STRING_EVENT: u32 = 8;
#[cfg(windows)]
const EXCEPTION_BREAKPOINT: u32 = 0x8000_0003;
#[cfg(windows)]
const EXCEPTION_SINGLE_STEP: u32 = 0x8000_0004;
#[cfg(windows)]
const CONTEXT_CONTROL: u32 = 0x0010_0001;
#[cfg(windows)]
const CONTEXT_INTEGER: u32 = 0x0010_0002;
#[cfg(windows)]
const TF: u32 = 0x100;

#[cfg(windows)]
#[repr(C)]
struct DebugEvent {
    code: u32,
    pid: u32,
    tid: u32,
    _pad: u32,
    data: [u8; 160],
}

#[cfg(windows)]
#[repr(C, align(16))]
struct Context {
    p1_home: u64,
    p2_home: u64,
    p3_home: u64,
    p4_home: u64,
    p5_home: u64,
    p6_home: u64,
    context_flags: u32,
    mx_csr: u32,
    seg_cs: u16,
    seg_ds: u16,
    seg_es: u16,
    seg_fs: u16,
    seg_gs: u16,
    seg_ss: u16,
    eflags: u32,
    dr0: u64,
    dr1: u64,
    dr2: u64,
    dr3: u64,
    dr6: u64,
    dr7: u64,
    rax: u64,
    rcx: u64,
    rdx: u64,
    rbx: u64,
    rsp: u64,
    rbp: u64,
    rsi: u64,
    rdi: u64,
    r8: u64,
    r9: u64,
    r10: u64,
    r11: u64,
    r12: u64,
    r13: u64,
    r14: u64,
    r15: u64,
    rip: u64,
    flt_save: [u8; 512],
    vector_register: [u8; 416],
    vector_control: u64,
    debug_control: u64,
    last_branch_to_rip: u64,
    last_branch_from_rip: u64,
    last_exception_to_rip: u64,
    last_exception_from_rip: u64,
}

#[cfg(windows)]
impl Context {
    fn new() -> Self {
        // SAFETY: CONTEXT 是纯 POD；全零 + flags 是 Win32 文档允许的初始值。
        let mut c: Self = unsafe { std::mem::zeroed() };
        c.context_flags = CONTEXT_CONTROL | CONTEXT_INTEGER;
        c
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn WaitForDebugEvent(event: *mut DebugEvent, timeout: u32) -> i32;
    fn ContinueDebugEvent(pid: u32, tid: u32, status: u32) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn OpenThread(access: u32, inherit: i32, tid: u32) -> Handle;
    fn CloseHandle(handle: Handle) -> i32;
    fn ReadProcessMemory(
        process: Handle,
        base: *const c_void,
        buf: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        process: Handle,
        base: *const c_void,
        buf: *const c_void,
        size: usize,
        written: *mut usize,
    ) -> i32;
    fn FlushInstructionCache(process: Handle, base: *const c_void, size: usize) -> i32;
    fn GetThreadContext(thread: Handle, context: *mut Context) -> i32;
    fn SetThreadContext(thread: Handle, context: *const Context) -> i32;
    fn SuspendThread(thread: Handle) -> u32;
    fn ResumeThread(thread: Handle) -> u32;
    fn TerminateProcess(process: Handle, code: u32) -> i32;
    fn DebugBreakProcess(process: Handle) -> i32;
    fn DebugActiveProcessStop(pid: u32) -> i32;
    fn GetLastError() -> u32;
}

#[cfg(windows)]
fn last_error() -> u32 {
    // SAFETY: 无参数调用。
    unsafe { GetLastError() }
}

#[cfg(windows)]
fn read_u16(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(data[off..off + 2].try_into().unwrap())
}

#[cfg(windows)]
fn read_u32(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
}

#[cfg(windows)]
fn read_u64(data: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(data[off..off + 8].try_into().unwrap())
}

/// GL-11e：把 PE `.xdata` 的 unwind codes 应用到「当前帧 → 调用者」的寄存器状态（纯逻辑，无进程读写；
/// 内存读取由 `read` 提供；`Debugger::unwind_step` 与单测共用）。
///
/// - `codes`：UNWIND_CODE 数组（`count` 个 2 字节槽；部分操作后跟立即数槽）；`off`：当前 pc 相对函数
///   起始的偏移（只应用 `off >= CodeOffset` 的已执行操作）；`frame_off`：`UNWIND_INFO.FrameOffset`。
/// - `sp`/`bp`：当前帧 RSP/RBP；`regs`：当前帧已知寄存器值（索引见 `FrameRegs`；只读已知的非 volatile
///   起点），成功时就地更新为调用者寄存器值：PUSH_NONVOL / SAVE_NONVOL / SAVE_NONVOL_FAR 恢复对应寄存器
///   （含 RBP 帧基）；未被本帧保存的寄存器保持传入值（非 volatile 传播给调用者；volatile 起点为 None
///   则保持 None）。RSP 由 ALLOC/SET_FPREG/PUSH 累加得出；**不**读返回地址（调用方在返回的 sp 处读）。
/// - 返回 `Some((调用者 RSP 前的展开后 sp, 调用者 RBP))`；RBP 帧基读取失败/未知操作忽略（按旧行为）。
///   注意：返回的第一项是展开后的 sp（尚未 +8 跳过返回地址），调用方负责 `read_u64_at(sp)` 取返回地址、
///   `sp + 8` 为调用者 RSP 并写回 `regs[4]`/`regs[5]`。
#[cfg(windows)]
#[allow(clippy::too_many_arguments)]
fn apply_unwind_codes(
    codes: &[u8],
    count: usize,
    off: u64,
    frame_off: u64,
    sp_init: u64,
    bp_init: u64,
    regs: &mut [Option<u64>; 16],
    read: &mut dyn FnMut(u64) -> Option<u64>,
) -> Option<(u64, u64)> {
    let mut sp = sp_init;
    let mut bp = bp_init;
    let mut idx = 0usize;
    while idx < count {
        let code_off = codes[idx * 2] as u64;
        let b = codes[idx * 2 + 1];
        let op = b & 0x0f;
        let info = b >> 4;
        let executed = off >= code_off;
        match op {
            0 => {
                // PUSH_NONVOL：展开=弹出（RSP += 8）并恢复该寄存器；RBP 被压栈时同时更新帧基。
                if executed {
                    if (info as usize) < 16 && info != 4 {
                        match read(sp) {
                            Some(v) => {
                                regs[info as usize] = Some(v);
                                if info == 5 {
                                    bp = v;
                                }
                            }
                            // RBP 是帧基：读失败必须中止展开（保持旧语义）；其它寄存器读失败
                            // 只丢该寄存器恢复，不阻断栈展开。
                            None if info == 5 => return None,
                            None => {}
                        }
                    }
                    sp = sp.wrapping_add(8);
                }
                idx += 1;
            }
            1 => {
                // ALLOC_LARGE：info=0 → 下一槽 size/8；info=1 → 下两槽 size。
                let size = if info == 0 {
                    let v = read_u16(codes, (idx + 1) * 2) as u64 * 8;
                    idx += 2;
                    v
                } else {
                    let v = read_u32(codes, (idx + 1) * 2) as u64;
                    idx += 3;
                    v
                };
                if executed {
                    sp = sp.wrapping_add(size);
                }
            }
            2 => {
                // ALLOC_SMALL：size = info * 8 + 8。
                let size = (info as u64 + 1) * 8;
                if executed {
                    sp = sp.wrapping_add(size);
                }
                idx += 1;
            }
            3 => {
                // SET_FPREG：RSP = 帧寄存器 - FrameOffset*16（帧指针帧恢复 RSP 用）。
                if executed {
                    sp = bp.wrapping_sub(frame_off.wrapping_mul(16));
                }
                idx += 1;
            }
            4 => {
                // SAVE_NONVOL：从 [RSP + offset*8] 恢复该寄存器；RBP 被保存时同时更新帧基。
                let offset = read_u16(codes, (idx + 1) * 2) as u64 * 8;
                if executed {
                    match read(sp.wrapping_add(offset)) {
                        Some(v) => {
                            if (info as usize) < 16 && info != 4 {
                                regs[info as usize] = Some(v);
                            }
                            if info == 5 {
                                bp = v;
                            }
                        }
                        None if info == 5 => return None,
                        None => {}
                    }
                }
                idx += 2;
            }
            5 => {
                // SAVE_NONVOL_FAR：offset 为 32 位；同样恢复寄存器（RBP 同时更新帧基）。
                let offset = read_u32(codes, (idx + 1) * 2) as u64;
                if executed {
                    match read(sp.wrapping_add(offset)) {
                        Some(v) => {
                            if (info as usize) < 16 && info != 4 {
                                regs[info as usize] = Some(v);
                            }
                            if info == 5 {
                                bp = v;
                            }
                        }
                        None if info == 5 => return None,
                        None => {}
                    }
                }
                idx += 3;
            }
            8 => idx += 2, // SAVE_XMM128
            9 => idx += 3, // SAVE_XMM128_FAR
            10 => {
                // PUSH_MACHFRAME。
                if executed {
                    sp = sp.wrapping_add(if info == 0 { 40 } else { 48 });
                }
                idx += 1;
            }
            _ => idx += 1,
        }
    }
    Some((sp, bp))
}

#[cfg(windows)]
#[derive(Clone, Copy)]
struct Breakpoint {
    addr: u64,
    original: u8,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
struct StepState {
    from_line: Option<u32>,
    from_rip: u64,
    /// 第 302 轮：`true` = `stepIn`（**必须进入**被调函数，调用指令处不设临时断点、不越过）；
    /// `false` = `next`（越过调用：在返回地址设临时断点）。此前未区分 → `stepIn` 在调用指令处
    /// 也走「越过调用」逻辑而退化成 `next`（从行首非 call 指令单步到 call 时必现）。
    step_in: bool,
}

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum ResumeMode {
    Continue,
    Next,
    StepIn,
    StepOut,
}

#[cfg(windows)]
#[derive(Clone)]
struct StopInfo {
    tid: u32,
    reason: String,
    line: Option<u32>,
    message: String,
}

#[cfg(windows)]
enum StopOutcome {
    Stopped(StopInfo),
    Exited(u32),
    /// 第 329 轮：运行中立即处理的 terminate/disconnect（不产生 stopped；由 `Adapter::resume` 应答并退出）。
    Preempted(PreemptRequest),
}

/// 第 329 轮：运行中需要**立即**处理的会话结束请求——此前 `terminate`/`disconnect` 在 `resume` 期间一律排队到
/// 「停下后」，死循环/长跑目标永不停 → 请求无响应、DAP 卡死（Stop 按钮无反应）。`keep` = disconnect(false)：不杀目标、
/// 脱离调试放它继续跑；`terminate`/disconnect(true) 立即 `TerminateProcess`。
#[cfg(windows)]
enum PreemptRequest {
    Terminate(i64),
    Disconnect {
        seq: i64,
        keep: bool,
    },
    /// 第 331 轮：运行中 `setBreakpoints`——不排队到停下；由 `Adapter::resume` 立即调用 handler 应用+应答后，
    /// 用 `Debugger::wait_more` 继续等调试事件（目标仍在运行）。
    SetBreakpoints {
        seq: i64,
        args: Json,
    },
    /// 第 333 轮：运行中查询请求——`threads` 立即由 handler 返回当前线程列表；`stackTrace`/`scopes`/`variables`/
    /// `evaluate` 立即 failure「目标正在运行」（不读上次停点的陈旧数据）；随后 `wait_more` 继续等事件。
    RunningRequest {
        seq: i64,
        command: String,
        args: Json,
    },
}

#[cfg(windows)]
struct Frame {
    name: String,
    line: u32,
    source: Option<PathBuf>,
}

/// 第 292 轮：展开出的一个栈帧（top→callers；仅 Man 函数；`rsp` 为帧基——Man 用 `DW_OP_reg7 RSP`）。
#[cfg(windows)]
#[derive(Clone)]
struct FrameInfo {
    name: String,
    line: u32,
    /// 帧基寄存器值：`RSP`（`DW_OP_reg7 RSP` 帧）或恢复出的 `RBP`（`DW_OP_reg6 RBP` 帧）。
    rsp: u64,
    rbp: u64,
    /// GL-11e：调用者帧恢复出的寄存器（top 帧为 `None`，直接用当前线程 Context）。
    regs: Option<FrameRegs>,
}

/// GL-11e：调用者帧的寄存器状态（PE `.pdata`/`.xdata` 展开得到）。
/// `regs` 按 x64 寄存器编码索引：0=rax,1=rcx,2=rdx,3=rbx,4=rsp,5=rbp,6=rsi,7=rdi,8..=15=r8..r15；
/// `None` = volatile 寄存器不可恢复（被调函数可任意覆盖，unwind 信息无法还原；仅当前帧 Context 有值）。
/// 非 volatile（rbx/rbp/rsi/rdi/r12..r15）由 unwind 操作恢复；rsp/rbp/rip 由展开结果单独给出。
#[cfg(windows)]
#[derive(Clone, Copy)]
struct FrameRegs {
    /// 调用者帧的 RIP：调用指令地址（`call_pc`，与该帧显示源码行一致）。
    rip: u64,
    regs: [Option<u64>; 16],
}

#[cfg(windows)]
struct Debugger {
    _child: std::process::Child,
    pid: u32,
    process: Handle,
    main_tid: u32,
    threads: Vec<u32>,
    breakpoints: BTreeMap<u64, Breakpoint>,
    temp_break: Option<Breakpoint>,
    /// 第 329 轮：运行中收到的 terminate/disconnect（`drain_pending_requests` 设置，`wait_loop` 立即返回）。
    preempt: Option<PreemptRequest>,
    initial_seen: bool,
    stop_tid: Option<u32>,
    stop_addr: Option<u64>,
    pending_reinsert: Option<u64>,
    step: Option<StepState>,
    /// 停在"非断点异常"上：继续时要把异常交回程序（DBG_EXCEPTION_NOT_HANDLED），
    /// 不能谎称已处理（那会原地重试/掩盖崩溃）。
    pending_exception: bool,
    /// 第 334 轮：最近一次「非断点/非单步」异常的 Win32 异常码（`reason=exception` 停住时供 `exceptionInfo` 使用；
    /// 任何 `resume` 开始时清空，仅异常停住分支写入）。
    last_exception: Option<u32>,
    /// 第 334 轮：上一次 `continue` 是否以 `DBG_EXCEPTION_NOT_HANDLED` 把异常交回程序 → 下一个同异常事件是
    /// **第二次机会**（未处理），message 标「第二次机会：程序未处理」；`continue` 后进程终止。
    exception_passed: bool,
    /// `stopOnEntry`：下一个临时断点命中要报成 `entry` 而不是 `step`
    entry_stop: bool,
    hold_event: Option<(u32, u32)>,
    exited: bool,
    table: LineTable,
    functions: Vec<FunctionRange>,
    /// `实际加载基址 - PE 优先基址`；行表/函数表已平移到实际地址。
    image_delta: u64,
    source: PathBuf,
    /// 第 179 轮：结构体子变量展开——ref → (基地址, 类型名)；从 1000 起分配。
    aggregate_refs: BTreeMap<u64, (u64, String)>,
    next_agg_ref: u64,
    /// 第 289 轮：运行中 pause 被显式冻结的目标线程（resume 时放行）。
    paused_threads: Vec<u32>,
    /// 第 424 轮：运行中 `pause` 已注入 `DebugBreakProcess`、但对应断点事件尚未消费的个数。
    pause_pending: u32,
    /// 第 424 轮：对应停点已由别的路径（单步 / 用户断点 / 异常 / 退出）报告、因而**已过时**的 DebugBreak
    /// 断点事件个数；`wait_loop` 收到时吞掉（继续运行、不报 pause），否则会在下一次 continue 被误当成新 pause。
    stale_pause: u32,
    /// 第 292 轮：映像运行时基址与 `.pdata` RUNTIME_FUNCTION 表（RVA），用于多帧展开。
    image_base: u64,
    pdata: Vec<(u32, u32, u32)>,
    /// 第 292 轮：当前停点的栈帧（top→callers；仅 Man 函数；在 `stop_info` 里展开）。
    frames: Vec<FrameInfo>,
    /// GL-11e：`l.panic` 入口的隐藏断点（panic 故障帧；与用户断点分开保存，`setBreakpoints` 不撤销它）。
    panic_bp: Option<Breakpoint>,
    /// GL-11e：本次停点是 panic 故障帧（`exceptionInfo` 用；`resume` 时清空，与 `last_exception` 同生命周期）。
    last_panic: bool,
    /// 第 423 轮：调试目标 stdout/stderr 捕获文件（`%TEMP%\lanc-dap-<adapter-pid>.{stdout,stderr}.log`）
    /// 与已转发偏移；`take_new_output` 按行增量读成 `output` 事件。
    out_log: PathBuf,
    err_log: PathBuf,
    out_off: u64,
    err_off: u64,
}

#[cfg(windows)]
impl Debugger {
    /// 第 423 轮：写出自上次调用以来调试目标新写的 stdout/stderr（供 DAP `output` 事件）。
    /// `flush=true`（退出/异常）把未换行的尾巴也送出；否则只送完整行（不把多字节字符截半）。
    /// 两流各自顺序保留；跨流在停点合并时 stdout 先（文件分开，无法还原逐字节交错）。
    fn take_new_output(&mut self, flush: bool) -> Vec<(String, String)> {
        fn read_from(path: &std::path::Path, off: &mut u64, flush: bool) -> Option<String> {
            let bytes = std::fs::read(path).ok()?;
            let start = *off as usize;
            if start >= bytes.len() {
                return None;
            }
            let mut end = bytes.len();
            if !flush {
                let nl = bytes[start..].iter().rposition(|b| *b == b'\n')?;
                end = start + nl + 1;
            }
            if end <= start {
                return None;
            }
            let text = String::from_utf8_lossy(&bytes[start..end]).to_string();
            *off = end as u64;
            Some(text)
        }
        let mut out = Vec::new();
        if let Some(t) = read_from(&self.out_log, &mut self.out_off, flush) {
            out.push(("stdout".to_string(), t));
        }
        if let Some(t) = read_from(&self.err_log, &mut self.err_off, flush) {
            out.push(("stderr".to_string(), t));
        }
        out
    }

    fn new(
        cfg: &LaunchConfig,
        table: LineTable,
        functions: Vec<FunctionRange>,
        source: PathBuf,
    ) -> Result<Self, String> {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new(&cfg.exe);
        cmd.args(&cfg.args);
        cmd.creation_flags(DEBUG_ONLY_THIS_PROCESS);
        // 第 288 轮：调试目标的 stdout/stderr 不能继承 DAP 协议管道——程序里的 print
        // 会写进父进程 stdout，破坏 Content-Length 帧（表现为会话中途 Disconnected）。
        // 第 423 轮：改重定向到临时日志文件（仍不继承协议管道）→ 停点/退出时读成 `output` 事件。
        let base = std::env::temp_dir().join(format!("lanc-dap-{}", std::process::id()));
        let out_log = base.with_extension("stdout.log");
        let err_log = base.with_extension("stderr.log");
        let out_file = std::fs::File::create(&out_log)
            .map_err(|e| format!("建不了调试输出日志 {}：{e}", out_log.display()))?;
        let err_file = std::fs::File::create(&err_log)
            .map_err(|e| format!("建不了调试错误日志 {}：{e}", err_log.display()))?;
        cmd.stdout(std::process::Stdio::from(out_file));
        cmd.stderr(std::process::Stdio::from(err_file));
        let child = cmd
            .spawn()
            .map_err(|e| format!("启动 {} 失败：{e}", cfg.exe.display()))?;
        let pid = child.id();
        // SAFETY: OpenProcess 只读进程句柄；pid 来自刚 spawn 的子进程。
        let process = unsafe {
            OpenProcess(
                PROCESS_VM_READ
                    | PROCESS_VM_WRITE
                    | PROCESS_VM_OPERATION
                    | PROCESS_QUERY_INFORMATION
                    | PROCESS_TERMINATE
                    // 第 289 轮：运行中 pause 用 DebugBreakProcess（要求 PROCESS_ALL_ACCESS）。
                    | PROCESS_ALL_ACCESS,
                0,
                pid,
            )
        };
        if process.is_null() {
            return Err(format!("OpenProcess 失败（错误 {}）", last_error()));
        }

        let mut dbg = Self {
            _child: child,
            pid,
            process,
            main_tid: 0,
            threads: Vec::new(),
            breakpoints: BTreeMap::new(),
            temp_break: None,
            preempt: None,
            initial_seen: false,
            stop_tid: None,
            stop_addr: None,
            pending_reinsert: None,
            step: None,
            pending_exception: false,
            last_exception: None,
            exception_passed: false,
            entry_stop: false,
            hold_event: None,
            exited: false,
            table,
            functions,
            image_delta: 0,
            source,
            aggregate_refs: BTreeMap::new(),
            next_agg_ref: 1000,
            paused_threads: Vec::new(),
            pause_pending: 0,
            stale_pause: 0,
            image_base: 0,
            pdata: Vec::new(),
            frames: Vec::new(),
            panic_bp: None,
            last_panic: false,
            out_log,
            err_log,
            out_off: 0,
            err_off: 0,
        };

        // 等 CREATE_PROCESS 与加载器初始断点；不把加载器断点报给用户。
        let mut actual_base = 0u64;
        loop {
            let ev = dbg
                .wait_raw(INFINITE)?
                .ok_or_else(|| "WaitForDebugEvent 超时".to_string())?;
            match ev.code {
                CREATE_PROCESS_DEBUG_EVENT => {
                    dbg.main_tid = ev.tid;
                    // lpBaseOfImage 在 CREATE_PROCESS_DEBUG_INFO 的偏移 24。
                    actual_base = read_u64(&ev.data, 24);
                    if !dbg.threads.contains(&ev.tid) {
                        dbg.threads.push(ev.tid);
                    }
                    dbg.continue_event(DBG_CONTINUE)?;
                }
                LOAD_DLL_DEBUG_EVENT => {
                    // 第一个 8 字节是 hFile；必须关掉，否则句柄泄漏。
                    let h = read_u64(&ev.data, 0) as Handle;
                    if !h.is_null() {
                        // SAFETY: 句柄来自调试事件，关闭一次。
                        unsafe {
                            CloseHandle(h);
                        }
                    }
                    dbg.continue_event(DBG_CONTINUE)?;
                }
                EXCEPTION_DEBUG_EVENT => {
                    let code = read_u32(&ev.data, 0);
                    if code == EXCEPTION_BREAKPOINT && !dbg.initial_seen {
                        dbg.initial_seen = true;
                        // 停在加载器断点上，**不继续**：给 configurationDone 设用户断点、
                        // 再决定是直接跑还是先停在入口。此时线程是挂起的，可以安全改内存。
                        dbg.stop_tid = Some(ev.tid);
                        dbg.hold_event = Some((ev.pid, ev.tid));
                        break;
                    }
                    // 还没到初始断点就出现别的异常：先继续，等初始断点。
                    dbg.continue_event(DBG_CONTINUE)?;
                }
                EXIT_PROCESS_DEBUG_EVENT => {
                    dbg.exited = true;
                    dbg.continue_event(DBG_CONTINUE)?;
                    return Err("程序在调试器就绪前退出".to_string());
                }
                _ => {
                    dbg.continue_event(DBG_CONTINUE)?;
                }
            }
        }
        // ASLR：行表和函数表里的地址是**链接期**虚拟地址，运行时基址可能不同。
        let preferred = preferred_image_base(&cfg.exe).unwrap_or(0x1_4000_0000);
        let delta = actual_base.wrapping_sub(preferred);
        dbg.image_delta = delta;
        dbg.table.shift(delta);
        for f in &mut dbg.functions {
            f.low = f.low.wrapping_add(delta);
            f.high = f.high.wrapping_add(delta);
        }
        // 第 292 轮：多帧栈回溯——读被调试映像的 `.pdata`（RUNTIME_FUNCTION 表）。
        dbg.image_base = actual_base;
        dbg.pdata = dbg.load_pdata();
        dbg.arm_panic_breakpoint();
        Ok(dbg)
    }

    /// 第 289 轮：带超时的等待。超时（ERROR_SEM_TIMEOUT=121）返回 `Ok(None)`，供
    /// `wait_loop` 在运行中轮询通道（pause/其它挂起请求）；`INFINITE` 时不会超时。
    fn wait_raw(&mut self, timeout: u32) -> Result<Option<DebugEvent>, String> {
        let mut ev = DebugEvent {
            code: 0,
            pid: 0,
            tid: 0,
            _pad: 0,
            data: [0u8; 160],
        };
        // SAFETY: 结构体布局按 Win32 DEBUG_EVENT（x64）定义。
        let ok = unsafe { WaitForDebugEvent(&mut ev, timeout) };
        if ok == 0 {
            let err = last_error();
            if timeout != INFINITE && err == 121 {
                return Ok(None);
            }
            return Err(format!("WaitForDebugEvent 失败（错误 {}）", err));
        }
        Ok(Some(ev))
    }

    /// 第 289 轮：非阻塞取走读请求线程送来的请求。`pause` → 立即 `DebugBreakProcess`
    /// （随后 wait_loop 收到断点事件，按 `reason=pause` 停住），seq 记入 `pause_reqs`
    /// 供 resume 应答；其它请求原样进 `deferred`（停下后由主循环处理）。
    fn drain_pending_requests(
        &mut self,
        pending: Option<&std::sync::mpsc::Receiver<String>>,
        deferred: &mut VecDeque<String>,
        pause_reqs: &mut Vec<i64>,
    ) {
        let Some(rx) = pending else {
            return;
        };
        let mut asked = false;
        loop {
            match rx.try_recv() {
                Ok(body) => {
                    let msg = parse_json(&body);
                    let cmd = msg
                        .as_ref()
                        .and_then(|m| m.get("command"))
                        .and_then(as_str)
                        .unwrap_or("");
                    if cmd == "pause" {
                        let seq = msg
                            .as_ref()
                            .and_then(|m| m.get("seq"))
                            .and_then(as_i64)
                            .unwrap_or(0);
                        pause_reqs.push(seq);
                        if !asked {
                            asked = true;
                            // 第 424 轮：记下已注入的 DebugBreak 数——对应断点事件可能晚于单步/用户断点停住才到。
                            self.pause_pending += 1;
                            self.pause();
                        }
                    } else if matches!(
                        cmd,
                        "threads" | "stackTrace" | "scopes" | "variables" | "evaluate"
                    ) {
                        // 第 333 轮：运行中查询立即应答（不再排队到停下）：`threads` 立即回当前线程列表；
                        // `stackTrace`/`scopes`/`variables`/`evaluate` 立即 failure「目标正在运行」（不读陈旧停点数据）。
                        let seq = msg
                            .as_ref()
                            .and_then(|m| m.get("seq"))
                            .and_then(as_i64)
                            .unwrap_or(0);
                        let args = msg
                            .as_ref()
                            .and_then(|m| m.get("arguments"))
                            .cloned()
                            .unwrap_or_else(|| Json::Obj(Vec::new()));
                        if self.preempt.is_none() {
                            self.preempt = Some(PreemptRequest::RunningRequest {
                                seq,
                                command: cmd.to_string(),
                                args,
                            });
                            break;
                        }
                        deferred.push_back(body);
                    } else if cmd == "setBreakpoints" {
                        // 第 331 轮：运行中 setBreakpoints 立即处理（不排队到停下）：由 Adapter 应用+应答后继续等事件；
                        // 剩余请求留在通道，下一轮 drain 再处理（`break`）。
                        let seq = msg
                            .as_ref()
                            .and_then(|m| m.get("seq"))
                            .and_then(as_i64)
                            .unwrap_or(0);
                        let args = msg
                            .as_ref()
                            .and_then(|m| m.get("arguments"))
                            .cloned()
                            .unwrap_or_else(|| Json::Obj(Vec::new()));
                        if self.preempt.is_none() {
                            self.preempt = Some(PreemptRequest::SetBreakpoints { seq, args });
                            break;
                        }
                        deferred.push_back(body);
                    } else if cmd == "terminate" || cmd == "disconnect" {
                        // 第 329 轮：运行中 terminate/disconnect 立即处理（不再排队等 stop）：terminate/disconnect(true)
                        // 立刻结束目标；disconnect(false) 不杀目标、返回 Preempted 后由 Adapter 应答 + keep_debuggee
                        // → Drop detach 放目标自由运行。`wait_loop` 见 `self.preempt` 立即返回（不等待调试事件）。
                        let seq = msg
                            .as_ref()
                            .and_then(|m| m.get("seq"))
                            .and_then(as_i64)
                            .unwrap_or(0);
                        if self.preempt.is_none() {
                            if cmd == "terminate" {
                                self.kill();
                                self.preempt = Some(PreemptRequest::Terminate(seq));
                            } else {
                                let terminate = msg
                                    .as_ref()
                                    .and_then(|m| m.get("arguments"))
                                    .and_then(|a| a.get("terminateDebuggee"))
                                    .and_then(as_bool)
                                    .unwrap_or(true);
                                if terminate {
                                    self.kill();
                                }
                                self.preempt = Some(PreemptRequest::Disconnect {
                                    seq,
                                    keep: !terminate,
                                });
                            }
                            break;
                        }
                        deferred.push_back(body);
                    } else {
                        deferred.push_back(body);
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            }
        }
    }

    fn continue_event(&mut self, status: u32) -> Result<(), String> {
        // SAFETY: pid/tid 来自刚收到的调试事件。
        let ok = unsafe { ContinueDebugEvent(self.pid, self.current_event_tid(), status) };
        if ok == 0 {
            return Err(format!("ContinueDebugEvent 失败（错误 {}）", last_error()));
        }
        Ok(())
    }

    /// 当前正在处理的调试事件线程；`continue_event` 必须用它。
    fn current_event_tid(&self) -> u32 {
        self.hold_event.map(|(_, tid)| tid).unwrap_or(self.main_tid)
    }

    fn thread_ids(&self) -> Vec<u32> {
        self.threads.clone()
    }

    fn set_breakpoints(&mut self, by_line: &BTreeMap<u32, u64>) -> Result<(), String> {
        // 先撤销旧断点
        let old: Vec<Breakpoint> = self.breakpoints.values().copied().collect();
        for bp in old {
            self.write_u8(bp.addr, bp.original)?;
        }
        self.breakpoints.clear();
        for addr in by_line.values() {
            let actual = addr.wrapping_add(self.image_delta);
            if self.breakpoints.contains_key(&actual) {
                continue;
            }
            let original = self.read_u8(actual)?;
            if original == 0xCC {
                continue;
            }
            self.write_u8(actual, 0xCC)?;
            self.breakpoints.insert(
                actual,
                Breakpoint {
                    addr: actual,
                    original,
                },
            );
        }
        Ok(())
    }

    fn read_u8(&self, addr: u64) -> Result<u8, String> {
        let mut buf = [0u8; 1];
        let mut read = 0usize;
        // SAFETY: 目标地址来自行表；缓冲区长度正确。
        let ok = unsafe {
            ReadProcessMemory(
                self.process,
                addr as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                1,
                &mut read,
            )
        };
        if ok == 0 || read != 1 {
            return Err(format!("读内存 0x{addr:x} 失败（错误 {}）", last_error()));
        }
        Ok(buf[0])
    }

    fn read_bytes(&self, addr: u64, len: usize) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; len];
        let mut read = 0usize;
        // SAFETY: 调用方保证地址可读；失败会报错而不是用垃圾值。
        let ok = unsafe {
            ReadProcessMemory(
                self.process,
                addr as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                len,
                &mut read,
            )
        };
        if ok == 0 || read != len {
            return Err(format!("读内存 0x{addr:x} 失败（错误 {}）", last_error()));
        }
        Ok(buf)
    }

    fn write_u8(&self, addr: u64, value: u8) -> Result<(), String> {
        let buf = [value];
        let mut written = 0usize;
        // SAFETY: 目标页来自可执行文件；长度 1。
        let ok = unsafe {
            WriteProcessMemory(
                self.process,
                addr as *const c_void,
                buf.as_ptr() as *const c_void,
                1,
                &mut written,
            )
        };
        if ok == 0 || written != 1 {
            return Err(format!("写内存 0x{addr:x} 失败（错误 {}）", last_error()));
        }
        // SAFETY: 代码页已改，刷新指令缓存。
        unsafe {
            FlushInstructionCache(self.process, addr as *const c_void, 1);
        }
        Ok(())
    }

    fn context(&self, tid: u32) -> Result<Context, String> {
        // SAFETY: OpenThread 取当前事件线程；句柄立即关闭。
        let h = unsafe {
            OpenThread(
                THREAD_GET_CONTEXT | THREAD_SET_CONTEXT | THREAD_QUERY_INFORMATION,
                0,
                tid,
            )
        };
        if h.is_null() {
            return Err(format!("OpenThread({tid}) 失败（错误 {}）", last_error()));
        }
        let mut ctx = Context::new();
        // SAFETY: ctx 是正确布局的 CONTEXT。
        let ok = unsafe { GetThreadContext(h, &mut ctx) };
        // SAFETY: 句柄来自 OpenThread。
        unsafe {
            CloseHandle(h);
        }
        if ok == 0 {
            return Err(format!("GetThreadContext 失败（错误 {}）", last_error()));
        }
        Ok(ctx)
    }

    fn set_context(&self, tid: u32, ctx: &Context) -> Result<(), String> {
        // SAFETY: 同 `context`。
        let h = unsafe {
            OpenThread(
                THREAD_GET_CONTEXT | THREAD_SET_CONTEXT | THREAD_QUERY_INFORMATION,
                0,
                tid,
            )
        };
        if h.is_null() {
            return Err(format!("OpenThread({tid}) 失败（错误 {}）", last_error()));
        }
        // SAFETY: ctx 是正确布局的 CONTEXT。
        let ok = unsafe { SetThreadContext(h, ctx) };
        // SAFETY: 句柄来自 OpenThread。
        unsafe {
            CloseHandle(h);
        }
        if ok == 0 {
            return Err(format!("SetThreadContext 失败（错误 {}）", last_error()));
        }
        Ok(())
    }

    fn set_tf(&self, tid: u32, on: bool) -> Result<(), String> {
        let mut ctx = self.context(tid)?;
        if on {
            ctx.eflags |= TF;
        } else {
            ctx.eflags &= !TF;
        }
        self.set_context(tid, &ctx)
    }

    fn pause(&self) {
        // SAFETY: 进程句柄来自 OpenProcess（第 289 轮起带 PROCESS_ALL_ACCESS）。
        unsafe {
            DebugBreakProcess(self.process);
        }
    }

    /// 第 289 轮：冻结一个目标线程（返回是否成功）。`DebugBreakProcess` 的断点落在它注入的
    /// 辅助线程上，因此暂停时还要显式冻结目标线程，停点/行号/寄存器/Locals 才属于目标。
    fn suspend_thread(&self, tid: u32) -> bool {
        // SAFETY: OpenThread 取目标线程句柄；句柄立即关闭。
        let h = unsafe {
            OpenThread(
                THREAD_SUSPEND_RESUME
                    | THREAD_GET_CONTEXT
                    | THREAD_SET_CONTEXT
                    | THREAD_QUERY_INFORMATION,
                0,
                tid,
            )
        };
        if h.is_null() {
            return false;
        }
        // SAFETY: 句柄有效。
        let prev = unsafe { SuspendThread(h) };
        // SAFETY: 句柄来自 OpenThread。
        unsafe {
            CloseHandle(h);
        }
        prev != u32::MAX
    }

    /// 第 289 轮：放行一个被 `suspend_thread` 冻结的线程。
    fn resume_thread(&self, tid: u32) -> bool {
        // SAFETY: OpenThread 只取挂起权限；句柄立即关闭。
        let h = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, tid) };
        if h.is_null() {
            return false;
        }
        // SAFETY: 句柄有效。
        let prev = unsafe { ResumeThread(h) };
        // SAFETY: 句柄来自 OpenThread。
        unsafe {
            CloseHandle(h);
        }
        prev != u32::MAX
    }

    /// 第 289 轮：resume 前放行 pause 时冻结的目标线程（主线程等）。
    fn release_paused(&mut self) {
        for t in std::mem::take(&mut self.paused_threads) {
            self.resume_thread(t);
        }
    }

    fn kill(&mut self) {
        if self.exited {
            return;
        }
        // SAFETY: 句柄有效；终止失败也不 panic。
        unsafe {
            TerminateProcess(self.process, 0);
            DebugActiveProcessStop(self.pid);
        }
        self.paused_threads.clear();
        self.pause_pending = 0;
        self.stale_pause = 0;
        self.exited = true;
    }

    /// 第 303 轮：`disconnect {"terminateDebuggee":false}`——放行挂起调试事件 + 解开 pause 冻结 + 脱离调试，
    /// **不终止目标**（目标从断点/暂停处继续运行）；已退出时幂等。
    fn detach(&mut self) {
        if self.exited {
            return;
        }
        // GL-11e：脱离前还原 panic 隐藏断点的原字节——否则目标继续跑到 `l.panic` 入口会撞上裸 0xCC
        //（无调试器接管的断点异常）。停在 panic 故障帧时入口原字节已在命中时恢复，这里幂等重写。
        if let Some(pb) = self.panic_bp.take() {
            let _ = self.write_u8(pb.addr, pb.original);
        }
        // 1) pause 冻结的线程先放行（否则目标保持挂起）。
        self.release_paused();
        // 2) 放行最后挂起的调试事件（断点/单步/暂停）：调试事件期间目标线程被系统挂起，
        //    必须 ContinueDebugEvent 才会继续；否则脱离后仍停在断点处。
        if self.hold_event.is_some() {
            let _ = self.continue_event(DBG_CONTINUE);
        }
        // 3) 脱离调试（不 TerminateProcess）。
        // SAFETY: pid 有效；脱离后目标自由运行。
        unsafe {
            DebugActiveProcessStop(self.pid);
        }
        self.hold_event = None;
        self.pause_pending = 0;
        self.stale_pause = 0;
        self.exited = true;
    }

    fn stop_info(&mut self, reason: &str) -> StopInfo {
        let (tid, line) = self
            .stop_tid
            .and_then(|tid| {
                self.context(tid)
                    .ok()
                    .map(|c| (tid, self.table.line_for_address(c.rip)))
            })
            .unwrap_or((self.main_tid, None));
        // 第 292 轮：停点处展开调用栈（top→callers；PE `.pdata`/`.xdata`；RSP 帧；仅 Man 函数）。
        self.frames = self.unwind_frames();
        StopInfo {
            tid,
            reason: reason.to_string(),
            line,
            message: String::new(),
        }
    }

    fn current_frame(&self) -> Option<Frame> {
        let tid = self.stop_tid?;
        let ctx = self.context(tid).ok()?;
        let addr = ctx.rip;
        let line = self.table.line_for_address(addr).unwrap_or(0).max(1);
        let name = function_at(&self.functions, addr)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("0x{addr:x}"));
        Some(Frame {
            name,
            line,
            source: Some(self.source.clone()),
        })
    }

    /// 第 292 轮：多帧 `stackTrace`（停点处展开；`frames` 为空时退回当前帧）。
    fn stack_frames(&self) -> Vec<Frame> {
        if self.frames.is_empty() {
            return self.current_frame().into_iter().collect();
        }
        self.frames
            .iter()
            .map(|f| Frame {
                name: f.name.clone(),
                line: f.line.max(1),
                source: Some(self.source.clone()),
            })
            .collect()
    }

    /// 第 292 轮：从被调试映像读 PE 节表并加载 `.pdata` 的 RUNTIME_FUNCTION 表
    ///（BeginAddress / EndAddress / UnwindInfoAddress，均为 RVA）；失败返回空表
    ///（空表 → 不做多帧展开，只显示当前帧）。
    fn load_pdata(&self) -> Vec<(u32, u32, u32)> {
        let base = self.image_base;
        let Ok(dos) = self.read_bytes(base, 0x40) else {
            return Vec::new();
        };
        let lfanew = read_u32(&dos, 0x3C) as u64;
        let Ok(nt) = self.read_bytes(base + lfanew, 0x18) else {
            return Vec::new();
        };
        if &nt[0..4] != b"PE\0\0" {
            return Vec::new();
        }
        let num_sections = read_u16(&nt, 6) as usize;
        let opt_size = read_u16(&nt, 0x14) as usize;
        let Ok(opt) = self.read_bytes(base + lfanew + 0x18, opt_size.min(0x100)) else {
            return Vec::new();
        };
        if opt.len() < 2 || read_u16(&opt, 0) != 0x20b {
            return Vec::new(); // 仅 PE32+（x86_64）
        }
        let Ok(secs) = self.read_bytes(
            base + lfanew + 0x18 + opt_size as u64,
            num_sections.saturating_mul(40),
        ) else {
            return Vec::new();
        };
        if secs.len() < num_sections * 40 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for i in 0..num_sections {
            let sec = &secs[i * 40..i * 40 + 40];
            if !sec[0..8].starts_with(b".pdata") {
                continue;
            }
            let vsize = read_u32(sec, 8);
            let va = read_u32(sec, 12);
            let raw = read_u32(sec, 16);
            let size = if vsize > 0 { vsize } else { raw };
            let Ok(data) = self.read_bytes(base + va as u64, size as usize) else {
                return Vec::new();
            };
            let mut i = 0usize;
            while i + 12 <= data.len() {
                out.push((
                    read_u32(&data, i),
                    read_u32(&data, i + 4),
                    read_u32(&data, i + 8),
                ));
                i += 12;
            }
        }
        out
    }

    /// 第 292 轮：按 PE `.pdata`/`.xdata` 展开一步（支持 RSP 帧与 RBP 帧寄存器；跟踪 RSP/RBP）。
    /// `pc`：top=当前 RIP；caller=返回地址-1（函数/序言内位置）。返回（返回地址, 调用者 RSP, 调用者 RBP）。
    /// GL-11e：`regs` 为当前帧已知寄存器值（索引见 `FrameRegs`）；成功后就地更新为调用者寄存器值
    /// （PUSH_NONVOL/SAVE_NONVOL 恢复的寄存器；未被本帧保存的非 volatile 值原样传给调用者；volatile
    /// 若未被本帧保存则保持 `None`）。RSP/RBP 在末尾按展开结果写回。
    /// 无 `.pdata` 条目按叶子函数处理（返回地址在 `[RSP]`）；链式 unwind（CHAININFO）返回 None。
    fn unwind_step(
        &self,
        pc: u64,
        rsp: u64,
        rbp: u64,
        regs: &mut [Option<u64>; 16],
    ) -> Option<(u64, u64, u64)> {
        let rva = pc.checked_sub(self.image_base)?;
        let entry = self
            .pdata
            .iter()
            .find(|(b, e, _)| rva >= *b as u64 && rva < *e as u64)
            .copied();
        let mut sp = rsp;
        let mut bp = rbp;
        if let Some((begin, _end, unwind_rva)) = entry {
            let hdr = self
                .read_bytes(self.image_base + unwind_rva as u64, 4)
                .ok()?;
            let version = hdr[0] & 7;
            let flags = hdr[0] >> 3;
            if version != 1 || flags & 4 != 0 {
                return None; // 非 v1 或链式 unwind（CHAININFO）不支持
            }
            let count = hdr[2] as usize;
            let frame_off = (hdr[3] >> 4) as u64;
            let codes = self
                .read_bytes(self.image_base + unwind_rva as u64 + 4, count * 2)
                .ok()?;
            if codes.len() < count * 2 {
                return None;
            }
            // 在序言中时只应用“已执行完”的操作（CodeOffset 是操作结束处的函数内偏移）。
            let off = rva.saturating_sub(begin as u64);
            let (sp_out, bp_out) =
                apply_unwind_codes(&codes, count, off, frame_off, sp, bp, regs, &mut |addr| {
                    self.read_u64_at(addr)
                })?;
            sp = sp_out;
            bp = bp_out;
        }
        let ret = self.read_u64_at(sp)?;
        let caller_rsp = sp.wrapping_add(8);
        regs[4] = Some(caller_rsp);
        regs[5] = Some(bp);
        Some((ret, caller_rsp, bp))
    }

    /// 第 292 轮：在当前停点展开栈帧（top→callers）。只保留 Man 函数帧（返回地址落在
    /// `.debug_info` 的函数范围内）；到 CRT/未知地址即停。最多 16 帧。
    fn unwind_frames(&self) -> Vec<FrameInfo> {
        let Some(tid) = self.stop_tid else {
            return Vec::new();
        };
        let Ok(ctx) = self.context(tid) else {
            return Vec::new();
        };
        let top_line = self.table.line_for_address(ctx.rip).unwrap_or(0).max(1);
        let top_name = function_at(&self.functions, ctx.rip)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("0x{:x}", ctx.rip));
        let mut out = vec![FrameInfo {
            name: top_name,
            line: top_line,
            rsp: ctx.rsp,
            rbp: ctx.rbp,
            regs: None,
        }];
        if self.pdata.is_empty() {
            return out;
        }
        // GL-11e：把当前帧的非 volatile 寄存器（含 RSP/RBP）作为传播起点；volatile 不传给调用者帧
        // （被调函数可任意覆盖它；只有本帧 unwind 信息显式保存了某个 volatile 寄存器时才从栈恢复）。
        let mut regs: [Option<u64>; 16] = [None; 16];
        regs[3] = Some(ctx.rbx);
        regs[4] = Some(ctx.rsp);
        regs[5] = Some(ctx.rbp);
        regs[6] = Some(ctx.rsi);
        regs[7] = Some(ctx.rdi);
        regs[12] = Some(ctx.r12);
        regs[13] = Some(ctx.r13);
        regs[14] = Some(ctx.r14);
        regs[15] = Some(ctx.r15);
        let mut pc = ctx.rip;
        let mut rsp = ctx.rsp;
        let mut rbp = ctx.rbp;
        for _ in 0..15 {
            let Some((ret, caller_rsp, caller_rbp)) = self.unwind_step(pc, rsp, rbp, &mut regs)
            else {
                break;
            };
            if ret == 0 {
                break;
            }
            let call_pc = ret.saturating_sub(1);
            let Some(name) = function_at(&self.functions, call_pc) else {
                break;
            };
            let line = self.table.line_for_address(call_pc).unwrap_or(0).max(1);
            out.push(FrameInfo {
                name: name.to_string(),
                line,
                rsp: caller_rsp,
                rbp: caller_rbp,
                regs: Some(FrameRegs { rip: call_pc, regs }),
            });
            pc = call_pc;
            rsp = caller_rsp;
            rbp = caller_rbp;
        }
        out
    }

    /// 第 268 轮：当前停止线程的通用寄存器值（与 Registers 面板同一集合/顺序；
    /// `evaluate` 的 `$reg` 也用它，保证与面板显示一致）。无停止线程/取上下文失败返回空。
    fn register_values(&self) -> Vec<(&'static str, u64)> {
        let Some(tid) = self.stop_tid else {
            return Vec::new();
        };
        let Ok(ctx) = self.context(tid) else {
            return Vec::new();
        };
        vec![
            ("rip", ctx.rip),
            ("rsp", ctx.rsp),
            ("rbp", ctx.rbp),
            ("rax", ctx.rax),
            ("rbx", ctx.rbx),
            ("rcx", ctx.rcx),
            ("rdx", ctx.rdx),
            ("rsi", ctx.rsi),
            ("rdi", ctx.rdi),
            ("r8", ctx.r8),
            ("r9", ctx.r9),
            ("r10", ctx.r10),
            ("r11", ctx.r11),
            ("r12", ctx.r12),
            ("r13", ctx.r13),
            ("r14", ctx.r14),
            ("r15", ctx.r15),
        ]
    }

    /// GL-11e：指定帧的寄存器值（与 Registers 面板同集合/顺序）。帧 1 = 当前线程 17 个寄存器；
    /// 帧 ≥2 = PE 展开恢复出的调用者帧寄存器：`Some` 为已恢复值，`None` = volatile 不可用。
    /// 帧越界/无展开信息返回空。
    fn frame_register_values(&self, frame: usize) -> Vec<(&'static str, Option<u64>)> {
        if frame <= 1 {
            return self
                .register_values()
                .into_iter()
                .map(|(name, value)| (name, Some(value)))
                .collect();
        }
        let Some(fi) = self.frames.get(frame - 1) else {
            return Vec::new();
        };
        let Some(fr) = fi.regs else {
            return Vec::new();
        };
        vec![
            ("rip", Some(fr.rip)),
            ("rsp", Some(fi.rsp)),
            ("rbp", Some(fi.rbp)),
            ("rax", None),
            ("rbx", fr.regs[3]),
            ("rcx", None),
            ("rdx", None),
            ("rsi", fr.regs[6]),
            ("rdi", fr.regs[7]),
            ("r8", None),
            ("r9", None),
            ("r10", None),
            ("r11", None),
            ("r12", fr.regs[12]),
            ("r13", fr.regs[13]),
            ("r14", fr.regs[14]),
            ("r15", fr.regs[15]),
        ]
    }

    /// GL-11e：指定帧的 Registers 变量列表（当前帧/调用者帧共用格式；调用者帧 volatile 显示「不可用」）。
    fn register_variables_for_frame(&self, frame: usize) -> Vec<Json> {
        self.frame_register_values(frame)
            .into_iter()
            .map(|(name, value)| {
                let value = match value {
                    Some(v) => format!("0x{v:016x}"),
                    None => "不可用（调用者帧 volatile 寄存器未恢复）".to_string(),
                };
                jobj(vec![
                    ("name", js(name)),
                    ("value", js(value)),
                    ("type", js("u64")),
                    ("variablesReference", jn(0)),
                ])
            })
            .collect()
    }

    fn register_variables(&self) -> Vec<Json> {
        self.register_variables_for_frame(1)
    }

    /// 第 174 轮：当前帧可见标量局部变量/参数 → `name -> (value, type)`。
    /// 位置来自 DWARF `DW_AT_location`：`-O0` 下 LLVM 对 alloca 变量发
    /// `DW_OP_fbreg ±N`，frame base（`DW_AT_frame_base`）是 RSP（或 RBP）。
    /// 可见性按声明行近似：参数（声明行 == 函数声明行）从函数入口可见；
    /// 局部变量从**声明行之后**可见（停在声明行时不显示，避免读未初始化的栈垃圾），
    /// 同名取声明行最大的（内层遮蔽外层）。**不做**词法块结束隐藏（无词法块 DWARF）。
    /// DAP `variables`（Locals）与 `evaluate`（变量名）共用本函数。
    /// 第 186 轮：按类型读取并格式化一个地址处的值（标量/指针/结构体/序列/枚举）。
    fn typed_value_at(
        &self,
        addr: u64,
        ty: &str,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Result<String, String> {
        if let Some(st) = aggregates.get(ty) {
            return self
                .format_aggregate(addr, st, aggregates, enums, 0)
                .ok_or_else(|| format!("读取类型 `{ty}` 失败"));
        }
        if let Some(et) = enums.get(ty) {
            return self
                .format_enum_at(addr, et, aggregates, enums)
                .ok_or_else(|| format!("读取枚举 `{ty}` 失败"));
        }
        let size = var_size(ty).ok_or_else(|| format!("类型 `{ty}` 暂不支持路径求值"))?;
        let bytes = self.read_bytes(addr, size)?;
        format_scalar(ty, &bytes).ok_or_else(|| format!("无法格式化类型 `{ty}`"))
    }

    /// 第 197 轮：枚举值格式化；带载荷变体若 DWARF 有 `Enum::Variant` 合成结构体，
    /// 按位置显示 payload（`Msg::Move(9)` / `Shape::Line(3, 4)`），否则只显示变体名。
    fn format_enum_at(
        &self,
        addr: u64,
        et: &EnumType,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Option<String> {
        let bytes = self.read_bytes(addr, 4).ok()?;
        let mut b = [0u8; 4];
        b.copy_from_slice(&bytes);
        let tag = u32::from_le_bytes(b) as i64;
        let Some((vname, _)) = et.variants.iter().find(|(_, v)| *v == tag) else {
            return Some(format!("{}({tag})", et.name));
        };
        let pty = format!("{}::{vname}", et.name);
        let Some(st) = aggregates.get(&pty) else {
            return Some(format!("{}::{vname}", et.name));
        };
        if st.fields.is_empty() {
            return Some(format!("{}::{vname}", et.name));
        }
        let mut vals = Vec::new();
        for f in &st.fields {
            let faddr = addr.wrapping_add(f.offset);
            let v = self
                .typed_value_at(faddr, &f.ty, aggregates, enums)
                .unwrap_or_else(|_| "?".to_string());
            vals.push(v);
        }
        Some(format!("{}::{vname}({})", et.name, vals.join(", ")))
    }

    /// 第 205 轮：当前枚举值若有载荷（payload）且合成结构体 DIE 存在，返回 `Enum::Variant` 名；
    /// 用于给结构体字段/`Vec` 元素里的枚举分配子 ref（payload 字段展开）。unit 变体/无 DIE 返回 None。
    fn enum_payload_type(
        &self,
        addr: u64,
        et: &EnumType,
        aggregates: &BTreeMap<String, StructType>,
    ) -> Option<String> {
        let bytes = self.read_bytes(addr, 4).ok()?;
        let mut b = [0u8; 4];
        b.copy_from_slice(&bytes);
        let tag = u32::from_le_bytes(b) as i64;
        let (vname, _) = et.variants.iter().find(|(_, v)| *v == tag)?;
        let pty = format!("{}::{vname}", et.name);
        aggregates
            .get(&pty)
            .filter(|st| !st.fields.is_empty())
            .map(|_| pty)
    }

    /// 第 186 轮：`evaluate` 的成员/下标路径；非路径返回 `Ok(None)` 交给标量表达式求值。
    fn eval_path(
        &self,
        expr: &str,
        locals: &BTreeMap<String, LocalEntry>,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Result<Option<(String, String)>, String> {
        let Some((base, segs)) = parse_eval_path(expr) else {
            return Ok(None);
        };
        let Some(entry) = locals.get(&base) else {
            return Ok(None);
        };
        // 第 231 轮：指针局部也可作为路径起点（`p.x`、`pp.x`）；先取指针值当地址，后续按需解引用。
        let (addr, ty, value) = if let Some((a, agg_ty)) = entry.aggregate.clone() {
            (a, agg_ty, entry.value.clone())
        } else if is_pointer_type(&entry.ty) {
            let Some(p) = parse_hex_value(&entry.value) else {
                return Err(format!("无法解析指针值 `{}`", entry.value));
            };
            (p, entry.ty.clone(), entry.value.clone())
        } else {
            return Err(format!("`{base}` 不是聚合/序列，不能取成员或下标"));
        };
        let (value, ty) = self.walk_segs(addr, ty, value, &segs, aggregates, enums)?;
        Ok(Some((value, ty)))
    }

    /// 第 231 轮：从 `(addr, ty, value)` 出发走成员/下标路径；每段前若当前类型是指针（字段或局部）
    /// 自动解一层（`p.x`、`h.p.x`、`*h.p.x`、`(*pp).x` 都复用这里）。最多 8 层，空指针/void* 明确报错。
    fn walk_segs(
        &self,
        mut addr: u64,
        mut ty: String,
        mut value: String,
        segs: &[PathSeg],
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Result<(String, String), String> {
        for seg in segs.iter().cloned() {
            let mut derefs = 0usize;
            while is_pointer_type(&ty) {
                derefs += 1;
                if derefs > 8 {
                    return Err("指针链过深（最多 8 层）".to_string());
                }
                let Some(pointee) = pointee_type_of(&ty) else {
                    return Err(format!("`{ty}` 没有具体被指类型，不能取成员或下标"));
                };
                let Some(p) = parse_hex_value(&value) else {
                    return Err(format!("无法解析指针值 `{value}`"));
                };
                if p == 0 {
                    return Err("空指针，不能取成员或下标".to_string());
                }
                value = self.typed_value_at(p, &pointee, aggregates, enums)?;
                ty = pointee;
                addr = p;
            }
            match seg {
                PathSeg::Field(name) => {
                    // 第 206 轮：`h.msg.0` —— 结构体字段/元素是带载荷枚举时，继续按合成结构体
                    // `Enum::Variant` 的 payload 字段（`0`/`1`…）解析。
                    if let Some(et) = enums.get(&ty) {
                        if let Some(pty) = self.enum_payload_type(addr, et, aggregates) {
                            if let Some(st) = aggregates.get(&pty) {
                                if let Some(f) = st.fields.iter().find(|f| f.name == name) {
                                    let faddr = addr.wrapping_add(f.offset);
                                    value = self.typed_value_at(faddr, &f.ty, aggregates, enums)?;
                                    addr = faddr;
                                    ty = f.ty.clone();
                                    continue;
                                }
                            }
                        }
                    }
                    if let Some(st) = aggregates.get(&ty) {
                        if let Some(f) = st.fields.iter().find(|f| f.name == name) {
                            let faddr = addr.wrapping_add(f.offset);
                            value = self.typed_value_at(faddr, &f.ty, aggregates, enums)?;
                            addr = faddr;
                            ty = f.ty.clone();
                        } else if name == "len" {
                            let Some(n) = array_len_of(&ty) else {
                                return Err(format!("类型 `{ty}` 没有字段 `{name}`"));
                            };
                            value = n.to_string();
                            ty = "usize".to_string();
                            addr = 0;
                        } else {
                            return Err(format!("类型 `{ty}` 没有字段 `{name}`"));
                        }
                    } else if name == "len" {
                        let Some(n) = array_len_of(&ty) else {
                            return Err(format!("类型 `{ty}` 没有字段 `{name}`"));
                        };
                        value = n.to_string();
                        ty = "usize".to_string();
                        addr = 0;
                    } else {
                        return Err(format!("类型 `{ty}` 没有字段 `{name}`"));
                    }
                }
                PathSeg::Index(idx) => {
                    // 第 206 轮：`v[0].0` —— 下标结果是带载荷枚举时，按 payload 合成结构体位置字段解析。
                    if let Some(et) = enums.get(&ty) {
                        if let Some(pty) = self.enum_payload_type(addr, et, aggregates) {
                            if let Some(st) = aggregates.get(&pty) {
                                if let Some(f) =
                                    st.fields.iter().find(|f| f.name == idx.to_string())
                                {
                                    let faddr = addr.wrapping_add(f.offset);
                                    value = self.typed_value_at(faddr, &f.ty, aggregates, enums)?;
                                    addr = faddr;
                                    ty = f.ty.clone();
                                    continue;
                                }
                            }
                        }
                    }
                    // 第 274 轮：指向数组/`Vec`/切片的引用或指针（`&[T; N]`/`*const [T; N]`/`*const Vec<T>`）：
                    // 下标前自动解一层（与字段路径 `p.x` 自动解引用一致）；`r[2]`/`(*r)[2]`/`pr[1]` 均可用。
                    if is_pointer_type(&ty) && !is_fn_ptr_type(&ty) {
                        if let Some(base) = pointee_type_of(&ty) {
                            if array_len_of(&base).is_some() || seq_elem_of(&base).is_some() {
                                addr = self
                                    .read_u64_at(addr)
                                    .ok_or_else(|| format!("读取 `{ty}` 的指针失败"))?;
                                ty = base;
                            }
                        }
                    }
                    // 第 269 轮：固定数组下标不再受 DWARF 合成字段“仅前 32 个”限制——
                    // 元素地址 = 基址 + idx * 元素大小（元素类型从 `[T; N]` 解析；支持标量/指针/
                    // 结构体/String/枚举/嵌套数组）；`a[32]`/`a[39]` 可求值，越界照旧报错。
                    if let Some(n) = array_len_of(&ty) {
                        if idx >= n {
                            return Err(format!("下标 {idx} 越界（数组长度 {n}）"));
                        }
                        let elem_ty = array_elem_of(&ty)
                            .ok_or_else(|| format!("类型 `{ty}` 解析元素类型失败"))?;
                        let elem_size = var_size(elem_ty)
                            .map(|s| s as u64)
                            .or_else(|| aggregates.get(elem_ty).map(|s| s.size))
                            .or_else(|| enums.get(elem_ty).map(|e| e.size))
                            .ok_or_else(|| format!("元素类型 `{elem_ty}` 大小未知"))?;
                        let faddr = addr.wrapping_add((idx as u64).wrapping_mul(elem_size));
                        value = self.typed_value_at(faddr, elem_ty, aggregates, enums)?;
                        addr = faddr;
                        ty = elem_ty.to_string();
                    } else {
                        let Some(st) = aggregates.get(&ty) else {
                            return Err(format!("类型 `{ty}` 不支持下标"));
                        };
                        if let Some(elem_ty) = seq_elem_of(&ty) {
                            let ptr_f = st
                                .fields
                                .iter()
                                .find(|f| f.name == "ptr")
                                .ok_or_else(|| format!("类型 `{ty}` 缺少 ptr"))?;
                            let len_f = st
                                .fields
                                .iter()
                                .find(|f| f.name == "len")
                                .ok_or_else(|| format!("类型 `{ty}` 缺少 len"))?;
                            let ptr = self
                                .read_u64_at(addr.wrapping_add(ptr_f.offset))
                                .ok_or_else(|| format!("读取 `{ty}` 的 ptr 失败"))?;
                            let len = self
                                .read_u64_at(addr.wrapping_add(len_f.offset))
                                .ok_or_else(|| format!("读取 `{ty}` 的 len 失败"))?;
                            if idx as u64 >= len {
                                return Err(format!("下标 {idx} 越界（长度 {len}）"));
                            }
                            // 第 199 轮：`Vec<Enum>`/`&[Enum]` 下标；步长取枚举 DIE 的 byte_size。
                            // 第 201 轮：`Vec<Struct>`/`Vec<String>` 下标用结构体 DIE 的 byte_size。
                            let elem_size = var_size(elem_ty)
                                .or_else(|| {
                                    enums
                                        .get(elem_ty)
                                        .map(|e| e.size as usize)
                                        .filter(|s| *s > 0)
                                })
                                .or_else(|| {
                                    aggregates
                                        .get(elem_ty)
                                        .map(|s| s.size as usize)
                                        .filter(|s| *s > 0)
                                })
                                .ok_or_else(|| format!("元素类型 `{elem_ty}` 暂不支持下标求值"))?;
                            let eaddr =
                                ptr.wrapping_add((idx as u64).wrapping_mul(elem_size as u64));
                            // 第 220 轮：`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` 下标先解引用元素指针，
                            // 再按被指聚合/枚举格式化（`vp[0]` → `Point { … }`、`vp[0].x` 继续可用）。
                            if let Some(base) = pointee_aggregate_name(elem_ty, aggregates, enums) {
                                let p = self
                                    .read_u64_at(eaddr)
                                    .ok_or_else(|| format!("读取元素 {idx} 的指针失败"))?;
                                value = if p == 0 {
                                    "0x0000000000000000".to_string()
                                } else {
                                    self.typed_value_at(p, &base, aggregates, enums)?
                                };
                                addr = p;
                                ty = base;
                            } else {
                                value = self.typed_value_at(eaddr, elem_ty, aggregates, enums)?;
                                addr = eaddr;
                                ty = elem_ty.to_string();
                            }
                        } else if let Some(f) = st.fields.iter().find(|f| f.name == idx.to_string())
                        {
                            // 第 197 轮：带载荷枚举的 payload 合成结构体（字段名 "0"..）也支持 `m[0]`。
                            let faddr = addr.wrapping_add(f.offset);
                            value = self.typed_value_at(faddr, &f.ty, aggregates, enums)?;
                            addr = faddr;
                            ty = f.ty.clone();
                        } else {
                            return Err(format!("类型 `{ty}` 不支持下标"));
                        }
                    }
                }
            }
        }
        Ok((value, ty))
    }

    /// 第 288 轮：读当前源文件文本（供词法块隐藏）；`source` 可能是 exe，回退到同名 `.man`。
    fn source_text(&self) -> Option<String> {
        if let Ok(s) = std::fs::read_to_string(&self.source) {
            return Some(s);
        }
        std::fs::read_to_string(self.source.with_extension("man")).ok()
    }

    /// 第 292 轮：`frame` = DAP frameId（1=当前帧；2..=调用者帧）。调用者帧用栈展开得到的
    /// `RSP`（调用点帧基）/恢复出的 `RBP` 与返回地址所在源码行；`DW_OP_reg7 RSP` 与
    /// `DW_OP_reg6 RBP` 两种帧基都支持。块结束隐藏/遮蔽规则同当前帧。
    fn visible_locals(
        &self,
        scopes: &[VarScope],
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
        frame: usize,
    ) -> BTreeMap<String, LocalEntry> {
        let mut out = BTreeMap::new();
        let frame = frame.max(1);
        let (fn_name, line, rsp, rbp) = if let Some(fi) = self.frames.get(frame - 1) {
            (fi.name.clone(), fi.line.max(1), fi.rsp, fi.rbp)
        } else if frame == 1 {
            // 尚未展开（无停点帧）：退回当前上下文。
            let Some(tid) = self.stop_tid else {
                return out;
            };
            let Ok(ctx) = self.context(tid) else {
                return out;
            };
            let addr = ctx.rip;
            let line = self.table.line_for_address(addr).unwrap_or(0).max(1);
            let Some(fn_name) = function_at(&self.functions, addr) else {
                return out;
            };
            (fn_name.to_string(), line, ctx.rsp, ctx.rbp)
        } else {
            return out;
        };
        let Some(scope) = scopes.iter().find(|s| s.name == fn_name) else {
            return out;
        };
        let base = match scope.frame_base.as_deref() {
            Some("RSP") => rsp,
            Some("RBP") => rbp,
            _ => return out,
        };
        let fn_line = scope.decl_line.max(1);
        // 第 288 轮：词法块结束隐藏——声明所在块已结束（当前行 > 块结束行）时不再显示该变量。
        // GL-11e：局部变量按声明名在源码行的字节位置取**最内层**块（修「声明行同时开块」如
        // `if c { let inner = ...` 误取外层块、出块后仍显示）；参数与找不到声明位置时回退按行启发式。
        let src = self.source_text();
        let block_ends = src.as_deref().map(block_ends).unwrap_or_default();
        let block_spans = src.as_deref().map(block_spans).unwrap_or_default();
        let mut chosen: BTreeMap<&str, &VarInfo> = BTreeMap::new();
        for v in &scope.vars {
            if !matches!(v.loc, VarLoc::Fbreg(_)) {
                continue;
            }
            let visible = if v.decl_line <= fn_line {
                line >= fn_line
            } else {
                line > v.decl_line
            };
            if !visible {
                continue;
            }
            let block_end = if v.decl_line > fn_line {
                src.as_deref()
                    .and_then(|s| decl_pos_on_line(s, v.decl_line, &v.name))
                    .and_then(|pos| innermost_block_end(&block_spans, pos))
                    .unwrap_or_else(|| {
                        block_ends
                            .get((v.decl_line.max(1) - 1) as usize)
                            .copied()
                            .unwrap_or(0)
                    })
            } else {
                // 参数（声明行 = 函数声明行）：沿用按行启发式（函数体内可见性由 line >= fn_line 管）。
                block_ends
                    .get((v.decl_line.max(1) - 1) as usize)
                    .copied()
                    .unwrap_or(0)
            };
            if block_end > 0 && line > block_end {
                continue;
            }
            match chosen.get(v.name.as_str()) {
                Some(old) if old.decl_line >= v.decl_line => {}
                _ => {
                    chosen.insert(v.name.as_str(), v);
                }
            }
        }
        for (_, v) in chosen {
            let VarLoc::Fbreg(off) = v.loc else {
                continue;
            };
            let var_addr = base.wrapping_add(off as u64);
            if let Some(size) = var_size(&v.ty) {
                let Ok(bytes) = self.read_bytes(var_addr, size) else {
                    continue;
                };
                let Some(value) = format_scalar(&v.ty, &bytes) else {
                    continue;
                };
                out.insert(
                    v.name.clone(),
                    LocalEntry {
                        value,
                        ty: v.ty.clone(),
                        aggregate: None,
                    },
                );
            } else if let Some(st) = aggregates.get(&v.ty) {
                if let Some(value) = self.format_aggregate(var_addr, st, aggregates, enums, 0) {
                    out.insert(
                        v.name.clone(),
                        LocalEntry {
                            value,
                            ty: v.ty.clone(),
                            aggregate: Some((var_addr, v.ty.clone())),
                        },
                    );
                }
            } else if let Some(et) = enums.get(&v.ty) {
                if let Ok(bytes) = self.read_bytes(var_addr, 4) {
                    let mut b = [0u8; 4];
                    b.copy_from_slice(&bytes);
                    let tag = u32::from_le_bytes(b) as i64;
                    // 第 197 轮：带载荷变体走 `Enum::Variant` 合成结构体；有 payload 时
                    // 分配 variablesReference 让 Locals 可展开位置字段（无 payload 保持 0）。
                    let payload_ty = et
                        .variants
                        .iter()
                        .find(|(_, tv)| *tv == tag)
                        .map(|(name, _)| format!("{}::{name}", et.name))
                        .filter(|name| aggregates.contains_key(name));
                    if let Some(value) = self.format_enum_at(var_addr, et, aggregates, enums) {
                        out.insert(
                            v.name.clone(),
                            LocalEntry {
                                value,
                                ty: v.ty.clone(),
                                aggregate: payload_ty.map(|t| (var_addr, t)),
                            },
                        );
                    }
                }
            }
        }
        out
    }

    /// GL-11e：格式化一个全局/静态变量的值（`addr` 已是运行时地址；类型名来自 `-g` DIE）。
    /// 与 Locals 同规则：标量/指针（`var_size`+`format_scalar`）、聚合（`format_aggregate`，带子 ref）、
    /// 枚举（`format_enum_at`，带载荷子 ref）；读取失败/未知类型返回 None（调用方跳过，不显示假值）。
    fn format_global_entry(
        &self,
        addr: u64,
        ty: &str,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Option<LocalEntry> {
        if let Some(size) = var_size(ty) {
            let bytes = self.read_bytes(addr, size).ok()?;
            let value = format_scalar(ty, &bytes)?;
            return Some(LocalEntry {
                value,
                ty: ty.to_string(),
                aggregate: None,
            });
        }
        if let Some(st) = aggregates.get(ty) {
            let value = self.format_aggregate(addr, st, aggregates, enums, 0)?;
            return Some(LocalEntry {
                value,
                ty: ty.to_string(),
                aggregate: Some((addr, ty.to_string())),
            });
        }
        if let Some(et) = enums.get(ty) {
            let bytes = self.read_bytes(addr, 4).ok()?;
            let mut b = [0u8; 4];
            b.copy_from_slice(&bytes);
            let tag = u32::from_le_bytes(b) as i64;
            let payload_ty = et
                .variants
                .iter()
                .find(|(_, tv)| *tv == tag)
                .map(|(name, _)| format!("{}::{name}", et.name))
                .filter(|name| aggregates.contains_key(name));
            let value = self.format_enum_at(addr, et, aggregates, enums)?;
            return Some(LocalEntry {
                value,
                ty: ty.to_string(),
                aggregate: payload_ty.map(|t| (addr, t)),
            });
        }
        None
    }

    /// GL-11e：全局/静态变量名 → 值/类型（供 `evaluate` 合并；本地/参数在调用方优先遮蔽）。
    fn global_entries(
        &self,
        globals: &[GlobalVar],
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> BTreeMap<String, LocalEntry> {
        let mut out = BTreeMap::new();
        for g in globals {
            let addr = g.addr.wrapping_add(self.image_delta);
            if let Some(e) = self.format_global_entry(addr, &g.ty, aggregates, enums) {
                out.insert(g.name.clone(), e);
            }
        }
        out
    }

    /// GL-11e：`Globals` scope（ref=3）的变量列表；聚合/载荷枚举分配子 ref（与 Locals 同一 ref 空间）。
    fn global_variables(
        &mut self,
        globals: &[GlobalVar],
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Vec<Json> {
        let mut out = Vec::new();
        for g in globals {
            let addr = g.addr.wrapping_add(self.image_delta);
            let Some(e) = self.format_global_entry(addr, &g.ty, aggregates, enums) else {
                continue;
            };
            let reference = if let Some((a, t)) = e.aggregate {
                let r = self.next_agg_ref;
                self.next_agg_ref += 1;
                self.aggregate_refs.insert(r, (a, t));
                r
            } else {
                0
            };
            let mut fields = vec![
                ("name", js(&g.name)),
                ("value", js(&e.value)),
                ("type", js(&e.ty)),
                ("variablesReference", jn(reference)),
            ];
            // GL-11e（ISS-06 ②b）：带声明行的全局给 DAP 1.68 `declarationLocationReference`
            // （客户端用它发 `locations` 请求跳到声明行；无声明行不发，不伪造）。
            if g.decl_location_ref > 0 {
                fields.push(("declarationLocationReference", jn(g.decl_location_ref)));
            }
            out.push(jobj(fields));
        }
        out
    }

    /// 第 181 轮：读 `String`/`str`/`&str` 聚合的 `ptr`+`len` 并显示内容（最多 4096 字节）。
    /// 指针为空/读取失败/超长返回 `None`，调用方退回元数据摘要（不显示假值）。
    fn format_string_value(&self, addr: u64, st: &StructType) -> Option<String> {
        let ptr_f = st.fields.iter().find(|f| f.name == "ptr")?;
        let len_f = st.fields.iter().find(|f| f.name == "len")?;
        let ptr = self.read_u64_at(addr.wrapping_add(ptr_f.offset))?;
        let len = self.read_u64_at(addr.wrapping_add(len_f.offset))?;
        if len > 4096 {
            return None;
        }
        if len == 0 {
            return Some("\"\"".to_string());
        }
        if ptr == 0 {
            return None;
        }
        let bytes = self.read_bytes(ptr, len as usize).ok()?;
        let text = String::from_utf8_lossy(&bytes);
        let mut out = String::new();
        for c in text.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
                c => out.push(c),
            }
        }
        Some(format!("\"{out}\""))
    }

    fn read_u64_at(&self, addr: u64) -> Option<u64> {
        let bytes = self.read_bytes(addr, 8).ok()?;
        let mut buf = [0u8; 8];
        buf.copy_from_slice(&bytes);
        Some(u64::from_le_bytes(buf))
    }

    /// 第 182 轮：读 `Vec<T>`/`&[T]` 的前 8 个元素值（`elems: [1, 2]`）；元素支持标量/指针。
    /// 第 199 轮：元素也支持枚举（`Vec<Msg>`/`&[Msg]` → `elems: [Msg::Move(9), Msg::Quit]`；
    /// 步长取枚举 DIE 的 `DW_AT_byte_size`，payload 偏移由 `format_enum_at` 处理）。
    /// 第 201 轮：元素也支持**结构体/String**（`Vec<Point>` → `elems: [Point { x: 1, y: 2 }, ...]`；
    /// `Vec<String>` → `elems: ["hi", "yo"]`；步长取结构体 DIE 的 `DW_AT_byte_size`，值走 `format_aggregate`）。
    /// 不支持的元素类型（如嵌套 `Vec`）/空指针/读取失败返回 `None`（调用方只显示 ptr/len/cap 元数据）。
    fn format_vec_elements(
        &self,
        addr: u64,
        st: &StructType,
        elem_ty: &str,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Option<String> {
        let ptr_f = st.fields.iter().find(|f| f.name == "ptr")?;
        let len_f = st.fields.iter().find(|f| f.name == "len")?;
        let ptr = self.read_u64_at(addr.wrapping_add(ptr_f.offset))?;
        let len = self.read_u64_at(addr.wrapping_add(len_f.offset))?;
        let enum_et = enums.get(elem_ty);
        let agg_st = aggregates.get(elem_ty);
        let elem_size = var_size(elem_ty)
            .or_else(|| enum_et.map(|e| e.size as usize).filter(|s| *s > 0))
            .or_else(|| agg_st.map(|s| s.size as usize).filter(|s| *s > 0))?;
        let show = (len as usize).min(8);
        if show == 0 {
            return Some("[]".to_string());
        }
        if ptr == 0 {
            return None;
        }
        let mut items = Vec::new();
        if let Some(et) = enum_et {
            for i in 0..show {
                let eaddr = ptr.wrapping_add((i as u64).wrapping_mul(elem_size as u64));
                items.push(self.format_enum_at(eaddr, et, aggregates, enums)?);
            }
        } else if let Some(es) = agg_st {
            // 第 201 轮：结构体/String 元素（String 的内容由 format_aggregate 的字符串分支读取）。
            for i in 0..show {
                let eaddr = ptr.wrapping_add((i as u64).wrapping_mul(elem_size as u64));
                items.push(self.format_aggregate(eaddr, es, aggregates, enums, 0)?);
            }
        } else if let Some(base) = pointee_aggregate_name(elem_ty, aggregates, enums) {
            // 第 220 轮：`Vec<&String>`/`Vec<&Point>`/`Vec<&Enum>` —— 元素是 8 字节指针，
            // 解引用后格式化被指聚合/枚举（`String` → 内容；`Point` → 摘要；`Enum` → 变体/payload）。
            for i in 0..show {
                let eaddr = ptr.wrapping_add((i as u64).wrapping_mul(elem_size as u64));
                let p = self.read_u64_at(eaddr)?;
                let item = if p == 0 {
                    "0x0000000000000000".to_string()
                } else {
                    self.typed_value_at(p, &base, aggregates, enums).ok()?
                };
                items.push(item);
            }
        } else if let Some(base) = scalar_pointee_name(elem_ty, aggregates, enums) {
            // 第 238 轮：`Vec<*const T>`/`Vec<&T>`（标量 pointee）元素自动解引用显示被指值；
            // 空指针仍显示地址 `0x0000000000000000`；读失败显示 `?`（不猜）。
            for i in 0..show {
                let eaddr = ptr.wrapping_add((i as u64).wrapping_mul(elem_size as u64));
                items.push(
                    self.format_ptr_scalar_elem(eaddr, &base)
                        .unwrap_or_else(|| "?".to_string()),
                );
            }
        } else {
            let bytes = self.read_bytes(ptr, show * elem_size).ok()?;
            for i in 0..show {
                let b = &bytes[i * elem_size..(i + 1) * elem_size];
                items.push(format_scalar(elem_ty, b)?);
            }
        }
        let mut out = format!("[{}]", items.join(", "));
        if len > show as u64 {
            out.push_str(&format!(", ... ({} total)", len));
        }
        Some(out)
    }

    /// 第 238 轮：读一个指针元素并按被指标量解引用（`Vec<*const T>`/`Vec<&T>` 显示用）；
    /// 空指针返回地址文本；读失败/格式化失败返回 `None`（调用方显示 `?`）。
    fn format_ptr_scalar_elem(&self, eaddr: u64, base: &str) -> Option<String> {
        let p = self.read_u64_at(eaddr)?;
        if p == 0 {
            return Some("0x0000000000000000".to_string());
        }
        let sz = var_size(base)?;
        Some(
            self.read_bytes(p, sz)
                .ok()
                .and_then(|b| format_scalar(base, &b))
                .unwrap_or_else(|| "?".to_string()),
        )
    }

    /// 第 178 轮：结构体局部变量的摘要（`Point { x: 1, y: 2 }`；嵌套最多 2 层）。
    /// 第 181 轮起 `String`/`str`/`&str` 优先显示字符串内容；字段读失败/未知类型显示 `?`。
    /// 第 199 轮：字段类型也支持枚举（`Holder { color: Color::Green, msg: Msg::Move(7) }`）
    /// 与枚举元素（数组/Vec/切片）；`Vec<Enum>` 元素见 `format_vec_elements`。
    fn format_aggregate(
        &self,
        addr: u64,
        st: &StructType,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
        depth: u32,
    ) -> Option<String> {
        if matches!(st.name.as_str(), "String" | "str" | "&str") {
            if let Some(value) = self.format_string_value(addr, st) {
                return Some(value);
            }
        }
        if depth > 2 {
            return Some(format!("{} {{ ... }}", st.name));
        }
        let mut parts = Vec::new();
        for f in &st.fields {
            let faddr = addr.wrapping_add(f.offset);
            if let Some(sz) = var_size(&f.ty) {
                let val = self
                    .read_bytes(faddr, sz)
                    .ok()
                    .and_then(|bytes| format_scalar(&f.ty, &bytes))
                    .unwrap_or_else(|| "?".to_string());
                parts.push(format!("{}: {val}", f.name));
            } else if let Some(nested) = aggregates.get(&f.ty) {
                let val = self
                    .format_aggregate(faddr, nested, aggregates, enums, depth + 1)
                    .unwrap_or_else(|| "?".to_string());
                parts.push(format!("{}: {val}", f.name));
            } else if let Some(et) = enums.get(&f.ty) {
                let val = self
                    .format_enum_at(faddr, et, aggregates, enums)
                    .unwrap_or_else(|| "?".to_string());
                parts.push(format!("{}: {val}", f.name));
            } else {
                parts.push(format!("{}: ?", f.name));
            }
        }
        let joined = parts.join(", ");
        let seq_elem = st
            .name
            .strip_prefix("Vec<")
            .and_then(|s| s.strip_suffix('>'))
            .or_else(|| st.name.strip_prefix("&[").and_then(|s| s.strip_suffix(']')));
        if let Some(elem_ty) = seq_elem {
            if let Some(elems) = self.format_vec_elements(addr, st, elem_ty, aggregates, enums) {
                return Some(format!("{} {{ {joined}, elems: {elems} }}", st.name));
            }
        }
        let trunc = array_len_of(&st.name)
            .filter(|n| *n > st.fields.len())
            .map(|n| format!(", ... ({n} total)"))
            .unwrap_or_default();
        Some(format!("{} {{ {joined}{trunc} }}", st.name))
    }

    /// 第 162/178/179 轮：当前帧的标量/指针/结构体局部变量/参数（DAP Locals）。
    /// 结构体分配 `variablesReference`（>=1000），由 `aggregate_variables` 展开子字段。
    fn locals_variables(
        &mut self,
        frame: usize,
        scopes: &[VarScope],
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Vec<Json> {
        self.visible_locals(scopes, aggregates, enums, frame)
            .into_iter()
            .map(|(name, e)| {
                let reference = if let Some((addr, ty)) = e.aggregate {
                    let r = self.next_agg_ref;
                    self.next_agg_ref += 1;
                    self.aggregate_refs.insert(r, (addr, ty));
                    r
                } else {
                    0
                };
                jobj(vec![
                    ("name", js(&name)),
                    ("value", js(&e.value)),
                    ("type", js(&e.ty)),
                    ("variablesReference", jn(reference)),
                ])
            })
            .collect()
    }

    /// 第 179 轮：展开一个结构体的字段（一层；嵌套结构体继续分配引用）。
    fn aggregate_variables(
        &mut self,
        reference: u64,
        aggregates: &BTreeMap<String, StructType>,
        enums: &BTreeMap<String, EnumType>,
    ) -> Vec<Json> {
        let Some((addr, ty)) = self.aggregate_refs.get(&reference).cloned() else {
            return Vec::new();
        };
        let Some(st) = aggregates.get(&ty) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for f in &st.fields {
            let faddr = addr.wrapping_add(f.offset);
            let (value, nested) = if let Some(sz) = var_size(&f.ty) {
                let v = self
                    .read_bytes(faddr, sz)
                    .ok()
                    .and_then(|bytes| format_scalar(&f.ty, &bytes))
                    .unwrap_or_else(|| "?".to_string());
                (v, None)
            } else if let Some(nested_st) = aggregates.get(&f.ty) {
                let v = self
                    .format_aggregate(faddr, nested_st, aggregates, enums, 0)
                    .unwrap_or_else(|| "?".to_string());
                (v, Some((faddr, f.ty.clone())))
            } else if let Some(et) = enums.get(&f.ty) {
                // 第 199 轮：结构体/数组字段是枚举时显示枚举值；
                // 第 205 轮：带载荷变体再分配子 ref，可展开 payload 字段。
                let v = self
                    .format_enum_at(faddr, et, aggregates, enums)
                    .unwrap_or_else(|| "?".to_string());
                let nested = self
                    .enum_payload_type(faddr, et, aggregates)
                    .map(|t| (faddr, t));
                (v, nested)
            } else {
                ("?".to_string(), None)
            };
            let vr = if let Some((a, t)) = nested {
                let r = self.next_agg_ref;
                self.next_agg_ref += 1;
                self.aggregate_refs.insert(r, (a, t));
                r
            } else {
                0
            };
            out.push(jobj(vec![
                ("name", js(&f.name)),
                ("value", js(&value)),
                ("type", js(&f.ty)),
                ("variablesReference", jn(vr)),
            ]));
        }
        // 第 204 轮：展开 `Vec<T>`/`&[T]` 时追加元素子项（`[0]`…）；结构体/String 元素带子 ref
        // （可继续展开字段）；枚举/标量元素只显示值；与 Locals 摘要里的 `elems:` 一致。
        // 第 270 轮：展开上限 8 → 32（嵌套 `Vec<Vec<T>>` 各层同规则）；超过 32 追加
        // `... (N total)` 占位子项（摘要 `elems:` 仍前 8 + total；完整访问用 `evaluate v[i]`）。
        let seq_elem = ty
            .strip_prefix("Vec<")
            .and_then(|s| s.strip_suffix('>'))
            .or_else(|| ty.strip_prefix("&[").and_then(|s| s.strip_suffix(']')));
        if let Some(elem_ty) = seq_elem {
            let ptr = st
                .fields
                .iter()
                .find(|f| f.name == "ptr")
                .and_then(|f| self.read_u64_at(addr.wrapping_add(f.offset)));
            let len = st
                .fields
                .iter()
                .find(|f| f.name == "len")
                .and_then(|f| self.read_u64_at(addr.wrapping_add(f.offset)));
            let elem_size = var_size(elem_ty)
                .or_else(|| {
                    enums
                        .get(elem_ty)
                        .map(|e| e.size as usize)
                        .filter(|s| *s > 0)
                })
                .or_else(|| {
                    aggregates
                        .get(elem_ty)
                        .map(|s| s.size as usize)
                        .filter(|s| *s > 0)
                });
            if let (Some(ptr), Some(len), Some(elem_size)) = (ptr, len, elem_size) {
                let show = (len as usize).min(32);
                if ptr != 0 {
                    for i in 0..show {
                        let eaddr = ptr.wrapping_add((i as u64).wrapping_mul(elem_size as u64));
                        let (value, nested) = if let Some(et) = enums.get(elem_ty) {
                            // 第 205 轮：带载荷的枚举元素也带子 ref（payload 字段可展开）；unit 变体无子 ref。
                            let value = self
                                .format_enum_at(eaddr, et, aggregates, enums)
                                .unwrap_or_else(|| "?".to_string());
                            let nested = self
                                .enum_payload_type(eaddr, et, aggregates)
                                .map(|t| (eaddr, t));
                            (value, nested)
                        } else if let Some(es) = aggregates.get(elem_ty) {
                            match self.format_aggregate(eaddr, es, aggregates, enums, 0) {
                                Some(v) => (v, Some((eaddr, elem_ty.to_string()))),
                                None => ("?".to_string(), None),
                            }
                        } else if let Some(base) = scalar_pointee_name(elem_ty, aggregates, enums) {
                            // 第 238 轮：标量指针元素解引用显示值（与摘要 `elems:` 一致）。
                            (
                                self.format_ptr_scalar_elem(eaddr, &base)
                                    .unwrap_or_else(|| "?".to_string()),
                                None,
                            )
                        } else {
                            (
                                self.read_bytes(eaddr, elem_size)
                                    .ok()
                                    .and_then(|b| format_scalar(elem_ty, &b))
                                    .unwrap_or_else(|| "?".to_string()),
                                None,
                            )
                        };
                        let vr = if let Some((a, t)) = nested {
                            let r = self.next_agg_ref;
                            self.next_agg_ref += 1;
                            self.aggregate_refs.insert(r, (a, t));
                            r
                        } else {
                            0
                        };
                        out.push(jobj(vec![
                            ("name", js(format!("[{i}]"))),
                            ("value", js(&value)),
                            ("type", js(elem_ty)),
                            ("variablesReference", jn(vr)),
                        ]));
                    }
                }
                // 第 270 轮：超过 32 个元素时追加占位子项（与固定数组 `... (N total)` 同形）。
                if (len as usize) > show {
                    out.push(jobj(vec![
                        ("name", js(format!("... ({len} total)"))),
                        ("value", js("")),
                        ("type", js("")),
                        ("variablesReference", jn(0)),
                    ]));
                }
            }
        }
        // 第 269 轮：固定数组 >32 字段——DWARF 合成结构体只发前 32 个字段（0..31 已在上方）；
        // 其余 32.. 按 `[T; N]` 的元素类型/步长直接读内存补出（最多共 128 个）；超过 128 追加
        // `... (N total)` 占位子项（完整访问仍可用 `evaluate a[idx]`，任意合法下标）。
        if let Some(n) = array_len_of(&ty) {
            let elem_ty = array_elem_of(&ty);
            let elem_size = elem_ty.and_then(|et| {
                var_size(et)
                    .map(|s| s as u64)
                    .or_else(|| aggregates.get(et).map(|s| s.size))
                    .or_else(|| enums.get(et).map(|e| e.size))
                    .filter(|s| *s > 0)
            });
            if let (Some(elem_ty), Some(elem_size)) = (elem_ty, elem_size) {
                let limit = 128usize;
                let show = n.min(limit);
                for idx in st.fields.len()..show {
                    let eaddr = addr.wrapping_add((idx as u64).wrapping_mul(elem_size));
                    let (value, nested) = if let Some(sz) = var_size(elem_ty) {
                        (
                            self.read_bytes(eaddr, sz)
                                .ok()
                                .and_then(|b| format_scalar(elem_ty, &b))
                                .unwrap_or_else(|| "?".to_string()),
                            None,
                        )
                    } else if let Some(es) = aggregates.get(elem_ty) {
                        match self.format_aggregate(eaddr, es, aggregates, enums, 0) {
                            Some(v) => (v, Some((eaddr, elem_ty.to_string()))),
                            None => ("?".to_string(), None),
                        }
                    } else if let Some(et) = enums.get(elem_ty) {
                        let v = self
                            .format_enum_at(eaddr, et, aggregates, enums)
                            .unwrap_or_else(|| "?".to_string());
                        let nested = self
                            .enum_payload_type(eaddr, et, aggregates)
                            .map(|t| (eaddr, t));
                        (v, nested)
                    } else {
                        ("?".to_string(), None)
                    };
                    let vr = if let Some((a, t)) = nested {
                        let r = self.next_agg_ref;
                        self.next_agg_ref += 1;
                        self.aggregate_refs.insert(r, (a, t));
                        r
                    } else {
                        0
                    };
                    out.push(jobj(vec![
                        ("name", js(idx.to_string())),
                        ("value", js(&value)),
                        ("type", js(elem_ty)),
                        ("variablesReference", jn(vr)),
                    ]));
                }
                if n > show {
                    out.push(jobj(vec![
                        ("name", js(format!("... ({n} total)"))),
                        ("value", js("")),
                        ("type", js("")),
                        ("variablesReference", jn(0)),
                    ]));
                }
            }
        }
        out
    }

    fn resume(
        &mut self,
        mode: ResumeMode,
        pending: Option<&std::sync::mpsc::Receiver<String>>,
        deferred: &mut VecDeque<String>,
        pause_reqs: &mut Vec<i64>,
    ) -> Result<StopOutcome, String> {
        // 第 334 轮：离开停点后旧异常信息作废（`exceptionInfo` 只在 reason=exception 停住时有效）。
        self.last_exception = None;
        self.exception_passed = false;
        // GL-11e：panic 故障帧信息同样只在本次停点有效（`exceptionInfo` 在 resume 后失效）。
        self.last_panic = false;
        let tid = self.stop_tid.unwrap_or(self.main_tid);
        let ctx = self.context(tid)?;
        let rip = ctx.rip;
        let from_line = self.table.line_for_address(rip);

        // 停在断点上：原字节已恢复；先单步越过 0xCC，再按模式决定后续。
        if let Some(addr) = self.stop_addr.take() {
            self.pending_reinsert = Some(addr);
            self.set_tf(tid, true)?;
            self.step = match mode {
                ResumeMode::Continue => None,
                ResumeMode::StepIn => Some(StepState {
                    from_line,
                    from_rip: rip,
                    step_in: true,
                }),
                ResumeMode::Next => {
                    if let Some(ret) = self.call_return(addr)? {
                        // 第 291 轮：断点正好落在 call 上——必须关掉前面统一打开的 TF，否则
                        // 单步会进入被调函数、在其首行（`fn` 行）就按 step 停住（next 退化成
                        // stepIn）。与 on_single_step 的 call 分支一致：临时断点打到返回地址、
                        // TF 关；返回地址若仍在同一源码行则由 temp 断点的行判断继续单步。
                        self.set_tf(tid, false)?;
                        // 断点正好落在 call 上：临时断点打到返回地址，别跟进函数。
                        // 第 273 轮：保留 StepState，返回地址若仍在同一源码行则继续单步直到行变化。
                        if !self.breakpoints.contains_key(&ret) {
                            self.temp_break = Some(self.make_temp(ret)?);
                        }
                        Some(StepState {
                            from_line,
                            from_rip: rip,
                            step_in: false,
                        })
                    } else {
                        Some(StepState {
                            from_line,
                            from_rip: rip,
                            step_in: false,
                        })
                    }
                }
                ResumeMode::StepOut => {
                    // 第 293 轮：步出到当前帧的真实返回地址（PE 展开；有 Man 调用者才设临时断点）；
                    // 顶层 main（返回 CRT）没有可停的调用者 → 直接跑到退出。TF 关。
                    self.set_tf(tid, false)?;
                    if let Some(ret) = self.step_out_target(&ctx)? {
                        // 第 426 轮：返回地址已有用户断点 → 不装临时断点（与 `next`/`entry` 的
                        // `!breakpoints.contains_key(&ret)` 守护一致）；用户断点自己会停住。否则 make_temp
                        // 会报「临时断点与已有断点重叠」→ resume Err → 调试器错误 + terminated。
                        if !self.breakpoints.contains_key(&ret) {
                            self.temp_break = Some(self.make_temp(ret)?);
                        }
                    }
                    None
                }
            };
            self.hold_event = Some((self.pid, tid));
            self.release_paused();
            self.continue_event(DBG_CONTINUE)?;
            return self.wait_loop(pending, deferred, pause_reqs);
        }

        // 非断点异常：继续要把异常交回程序，不能假装已处理。
        let status = if self.pending_exception {
            self.pending_exception = false;
            // 第 334 轮：异常交回程序未处理 → 下一个异常事件是第二次机会。
            self.exception_passed = true;
            DBG_EXCEPTION_NOT_HANDLED
        } else {
            DBG_CONTINUE
        };

        match mode {
            ResumeMode::Continue => {
                self.step = None;
                self.set_tf(tid, false)?;
                self.release_paused();
                self.continue_event(status)?;
                self.wait_loop(pending, deferred, pause_reqs)
            }
            ResumeMode::StepIn => {
                self.step = Some(StepState {
                    from_line,
                    from_rip: rip,
                    step_in: true,
                });
                self.set_tf(tid, true)?;
                self.release_paused();
                self.continue_event(status)?;
                self.wait_loop(pending, deferred, pause_reqs)
            }
            ResumeMode::Next => {
                if let Some(ret) = self.call_return(rip)? {
                    // 第 273 轮：与断点分支一致——保留 StepState（返回地址同一行时继续单步）。
                    self.step = Some(StepState {
                        from_line,
                        from_rip: rip,
                        step_in: false,
                    });
                    if !self.breakpoints.contains_key(&ret) {
                        self.temp_break = Some(self.make_temp(ret)?);
                    }
                    self.release_paused();
                    self.continue_event(status)?;
                } else {
                    self.step = Some(StepState {
                        from_line,
                        from_rip: rip,
                        step_in: false,
                    });
                    self.set_tf(tid, true)?;
                    self.release_paused();
                    self.continue_event(status)?;
                }
                self.wait_loop(pending, deferred, pause_reqs)
            }
            ResumeMode::StepOut => {
                // 第 293 轮：同断点分支——有 Man 调用者则临时断点到返回地址；否则（顶层 main）
                // 直接跑到退出（不再用 TF 单步在 CRT/未知地址上停住）。
                self.set_tf(tid, false)?;
                self.step = None;
                if let Some(ret) = self.step_out_target(&ctx)? {
                    // 第 426 轮：返回地址已有用户断点 → 不装临时断点（同断点分支 / `next` 守护一致）。
                    if !self.breakpoints.contains_key(&ret) {
                        self.temp_break = Some(self.make_temp(ret)?);
                    }
                }
                self.release_paused();
                self.continue_event(status)?;
                self.wait_loop(pending, deferred, pause_reqs)
            }
        }
    }

    /// GL-11e：在 panic handler（`l.panic`）入口装隐藏断点（best-effort；不改变用户/临时断点表）。
    /// 只在 `Debugger::new` 拿到初始加载器断点后调用一次——此时线程挂起、内存可写；失败/找不到 handler
    /// 就保持不装（旧行为）。`set_breakpoints` 只维护用户断点表，不会撤销这里写入的 0xCC。
    fn arm_panic_breakpoint(&mut self) {
        if self.panic_bp.is_some() {
            return;
        }
        let Some(f) = self
            .functions
            .iter()
            .find(|f| f.name == "l.panic" || f.name.ends_with(".panic"))
        else {
            return;
        };
        let addr = f.low;
        let Ok(original) = self.read_u8(addr) else {
            return;
        };
        if original == 0xCC {
            return; // 入口已有外部 0xCC：不覆盖、不接管
        }
        if self.write_u8(addr, 0xCC).is_err() {
            return;
        }
        self.panic_bp = Some(Breakpoint { addr, original });
    }

    /// GL-11e：单步越过断点后按「该地址是否仍有断点占位」补回 0xCC（用户断点或 panic 隐藏断点）。
    fn reinsert_breakpoint(&mut self, addr: u64) -> Result<(), String> {
        if self.breakpoints.contains_key(&addr) || self.panic_bp.is_some_and(|b| b.addr == addr) {
            self.write_u8(addr, 0xCC)?;
        }
        Ok(())
    }

    fn set_entry_breakpoint(&mut self) -> Result<(), String> {
        // 优先 main / _start；否则第一个非 panic 的子程序。
        let entry = self
            .functions
            .iter()
            .find(|f| f.name == "main" || f.name == "_start" || f.name.ends_with(".main"))
            .or_else(|| {
                self.functions
                    .iter()
                    .find(|f| !f.name.starts_with("l.panic"))
            })
            .map(|f| self.after_prologue(f.low, f.high))
            .or_else(|| self.table.first_address());
        if let Some(addr) = entry {
            self.entry_stop = true;
            if !self.breakpoints.contains_key(&addr) {
                self.temp_break = Some(self.make_temp(addr)?);
            }
        }
        Ok(())
    }

    /// 第 175 轮：`stopOnEntry` 停在函数入口的**第一条语句**（prologue 之后）。
    ///
    /// 直接在函数 low（函数声明行、prologue 之前）停下时，RSP 还没调整，
    /// `DW_OP_fbreg`（以 RSP 为 frame base）会按未调整的栈顶读变量，可能读到
    /// 垃圾/未初始化值。行表里第一条 `addr > low && line > decl_line` 的记录
    /// 就是 prologue 之后的第一条语句；找不到（单行函数等）时退回 low。
    fn after_prologue(&self, low: u64, high: u64) -> u64 {
        let Some(decl) = self.table.line_for_address(low) else {
            return low;
        };
        self.table
            .rows
            .iter()
            .find(|(addr, line)| *addr > low && *addr < high && *line > decl)
            .map(|(addr, _)| *addr)
            .unwrap_or(low)
    }

    fn make_temp(&mut self, addr: u64) -> Result<Breakpoint, String> {
        let original = self.read_u8(addr)?;
        if original == 0xCC {
            return Err(format!("临时断点与已有断点重叠：0x{addr:x}"));
        }
        self.write_u8(addr, 0xCC)?;
        Ok(Breakpoint { addr, original })
    }

    /// 第 273 轮：`next` 越过调用——识别当前 RIP 处是否为调用指令（直接 `E8`/间接 `FF /2`，
    /// 含 REX/66/67/段前缀），返回**调用返回地址**；非调用返回 `None`。
    fn call_return(&mut self, addr: u64) -> Result<Option<u64>, String> {
        let bytes = match self.read_bytes(addr, 12) {
            Ok(b) => b,
            Err(_) => match self.read_bytes(addr, 8) {
                Ok(b) => b,
                Err(_) => return Ok(None),
            },
        };
        Ok(call_return_offset(&bytes).map(|len| addr.wrapping_add(len as u64)))
    }

    /// 第 293 轮：当前帧的返回地址——用 PE `.pdata`/`.xdata` 展开（Man 函数用 RSP 帧；旧实现在
    /// RBP 非 0 时读 `[RBP+8]` 会拿到错误地址 → `stepOut` 的临时断点永不命中、程序直接跑完）。
    fn return_address(&self, ctx: &Context) -> Result<Option<u64>, String> {
        let mut regs = [None; 16];
        if let Some((ret, _caller_rsp, _caller_rbp)) =
            self.unwind_step(ctx.rip, ctx.rsp, ctx.rbp, &mut regs)
        {
            if ret != 0 {
                return Ok(Some(ret));
            }
        }
        // 兜底（无 `.pdata`/展开失败）：函数入口约定 `[RSP]` 为返回地址。
        if ctx.rsp != 0 {
            let bytes = self.read_bytes(ctx.rsp, 8)?;
            let addr = u64::from_le_bytes(bytes.try_into().unwrap());
            if addr != 0 {
                return Ok(Some(addr));
            }
        }
        Ok(None)
    }

    /// 第 293 轮：`stepOut` 的目标——当前帧的返回地址，且返回地址落在 Man 函数内（有调用者可停）；
    /// 顶层 `main`（返回到 CRT）返回 `None`（调用方据此直接跑到退出，不停在 CRT/未知地址）。
    fn step_out_target(&self, ctx: &Context) -> Result<Option<u64>, String> {
        let Some(ret) = self.return_address(ctx)? else {
            return Ok(None);
        };
        if function_at(&self.functions, ret.saturating_sub(1)).is_some() {
            Ok(Some(ret))
        } else {
            Ok(None)
        }
    }

    fn wait_loop(
        &mut self,
        pending: Option<&std::sync::mpsc::Receiver<String>>,
        deferred: &mut VecDeque<String>,
        pause_reqs: &mut Vec<i64>,
    ) -> Result<StopOutcome, String> {
        loop {
            // 第 289 轮：运行中轮询通道——pause 立刻 DebugBreakProcess；其它请求排队。
            self.drain_pending_requests(pending, deferred, pause_reqs);
            // 第 329 轮：运行中 terminate/disconnect 已由 drain 立即处理 → 直接返回 Preempted（不等调试事件）。
            if let Some(p) = self.preempt.take() {
                return Ok(StopOutcome::Preempted(p));
            }
            let Some(ev) = self.wait_raw(20)? else {
                continue;
            };
            match ev.code {
                EXIT_PROCESS_DEBUG_EVENT => {
                    let code = read_u32(&ev.data, 0);
                    self.hold_event = Some((ev.pid, ev.tid));
                    self.continue_event(DBG_CONTINUE)?;
                    self.exited = true;
                    // 第 424 轮：进程已退出——不会再来的 DebugBreak 事件不再计数。
                    self.pause_pending = 0;
                    self.stale_pause = 0;
                    return Ok(StopOutcome::Exited(code));
                }
                CREATE_PROCESS_DEBUG_EVENT => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    if !self.threads.contains(&ev.tid) {
                        self.threads.push(ev.tid);
                    }
                    self.continue_event(DBG_CONTINUE)?;
                }
                CREATE_THREAD_DEBUG_EVENT => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    if !self.threads.contains(&ev.tid) {
                        self.threads.push(ev.tid);
                    }
                    self.continue_event(DBG_CONTINUE)?;
                }
                EXIT_THREAD_DEBUG_EVENT => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    self.threads.retain(|t| *t != ev.tid);
                    self.continue_event(DBG_CONTINUE)?;
                }
                LOAD_DLL_DEBUG_EVENT => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    let h = read_u64(&ev.data, 0) as Handle;
                    if !h.is_null() {
                        // SAFETY: 调试事件拥有的文件句柄。
                        unsafe {
                            CloseHandle(h);
                        }
                    }
                    self.continue_event(DBG_CONTINUE)?;
                }
                OUTPUT_DEBUG_STRING_EVENT | UNLOAD_DLL_DEBUG_EVENT => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    self.continue_event(DBG_CONTINUE)?;
                }
                EXCEPTION_DEBUG_EVENT => {
                    let code = read_u32(&ev.data, 0);
                    let addr = read_u64(&ev.data, 16);
                    self.hold_event = Some((ev.pid, ev.tid));

                    if code == EXCEPTION_BREAKPOINT {
                        if let Some(out) = self.on_breakpoint(addr, ev.tid)? {
                            return Ok(out);
                        }
                        // on_breakpoint 返回 None 表示这是加载器断点：继续。
                        self.continue_event(DBG_CONTINUE)?;
                    } else if code == EXCEPTION_SINGLE_STEP {
                        if let Some(out) = self.on_single_step(ev.tid)? {
                            return Ok(out);
                        }
                    } else {
                        // 其他异常：停住，让用户决定是否继续（第一次机会）。
                        self.stop_tid = Some(ev.tid);
                        self.pending_exception = true;
                        self.last_exception = Some(code);
                        // 第 334 轮：区分第一次机会 / 第二次机会（上次 continue 以 NOT_HANDLED 交回程序后再次命中）。
                        let second = self.exception_passed;
                        self.exception_passed = false;
                        // 第 424 轮：异常停点不是 pause 触发 → 迟到的 DebugBreak 事件记为过时（吞掉）。
                        self.mark_stale_pause();
                        let info = StopInfo {
                            tid: ev.tid,
                            reason: "exception".to_string(),
                            line: self.table.line_for_address(addr),
                            message: if second {
                                format!("异常 0x{code:08x}（第二次机会：程序未处理）")
                            } else {
                                format!("异常 0x{code:08x}")
                            },
                        };
                        return Ok(StopOutcome::Stopped(info));
                    }
                }
                _ => {
                    self.hold_event = Some((ev.pid, ev.tid));
                    self.continue_event(DBG_CONTINUE)?;
                }
            }
        }
    }

    /// 第 331 轮：运行中处理完立即请求（setBreakpoints）后继续等调试事件——目标仍在运行，不重发
    /// `ContinueDebugEvent`、不碰 TF/停住状态，只是重新进入 `wait_loop`。
    fn wait_more(
        &mut self,
        pending: Option<&std::sync::mpsc::Receiver<String>>,
        deferred: &mut VecDeque<String>,
        pause_reqs: &mut Vec<i64>,
    ) -> Result<StopOutcome, String> {
        self.wait_loop(pending, deferred, pause_reqs)
    }

    /// 第 424 轮：本次停点不是 pause 触发的，但仍有 `pause` 注入的 DebugBreak 事件未到——记为「过时」，
    /// 下次 `wait_loop` 收到时吞掉（不报 pause）。否则 stepIn/单步/用户断点抢在 DebugBreak 事件之前停住后，
    /// 下一次 continue 会把迟到的 DebugBreak 当成一次新的 pause 停住（实测：`stepIn` 进入长调用 + `pause`，
    /// 第一次停 reason=step/pause 后 continue 又在 callee `fn` 行假停 reason=pause）。
    fn mark_stale_pause(&mut self) {
        self.stale_pause += self.pause_pending;
        self.pause_pending = 0;
    }

    /// 命中 0xCC。返回 `None` 表示"这是加载器断点，已继续"。
    fn on_breakpoint(&mut self, addr: u64, tid: u32) -> Result<Option<StopOutcome>, String> {
        // GL-11e：panic 故障帧——隐藏断点命中 `l.panic` 入口。先于临时/用户断点处理（若同址恰有临时
        // 断点则让 temp 分支先走，保持 `stopOnEntry` 等既有语义）；恢复原字节 + RIP 回退到入口，
        // 与普通断点一样经 `stop_addr` → `pending_reinsert` 单步越过后补回 0xCC。
        if self.temp_break.map(|t| t.addr) != Some(addr) {
            if let Some(pb) = self.panic_bp {
                if pb.addr == addr {
                    self.write_u8(addr, pb.original)?;
                    let mut ctx = self.context(tid)?;
                    ctx.rip = addr;
                    self.set_context(tid, &ctx)?;
                    // 打断中的步进（`next`/`stepOut` 的返回地址临时断点、TF/StepState）一并清理。
                    if let Some(temp) = self.temp_break.take() {
                        if temp.addr != addr {
                            self.write_u8(temp.addr, temp.original)?;
                        }
                    }
                    self.step = None;
                    self.set_tf(tid, false)?;
                    self.stop_tid = Some(tid);
                    self.stop_addr = Some(addr);
                    // 不是 pause 停点：迟到的 DebugBreak 记为过时（与单步/用户断点一致）。
                    self.mark_stale_pause();
                    // 这是软件断点、不是硬件异常：continue 必须以 DBG_CONTINUE 处理（不能再交回程序
                    // 触发第二次机会异常）。
                    self.pending_exception = false;
                    self.last_exception = None;
                    self.last_panic = true;
                    let mut info = self.stop_info("exception");
                    info.message = match self.frames.get(1) {
                        Some(site) => format!(
                            "panic 故障帧：程序进入 panic handler（l.panic）；调用者帧 {}:{} 为 panic 发生处；continue 继续执行 handler",
                            site.name, site.line
                        ),
                        None => "panic 故障帧：程序进入 panic handler（l.panic）；continue 继续执行 handler"
                            .to_string(),
                    };
                    return Ok(Some(StopOutcome::Stopped(info)));
                }
            }
        }
        if let Some(temp) = self.temp_break.take() {
            if temp.addr == addr {
                self.write_u8(addr, temp.original)?;
                // int3 命中后 RIP 在断点之后；执行的是原指令，RIP 必须回到地址本身。
                let mut ctx = self.context(tid)?;
                ctx.rip = addr;
                self.set_context(tid, &ctx)?;
                // 第 273 轮：越过调用后返回地址仍在同一源码行（call 后还有本行指令）→ 不报停，
                // 继续单步直到行变化（与 `next` 的“下一行”语义一致）。
                if let Some(step) = self.step {
                    if step.from_line.is_some()
                        && self.table.line_for_address(addr) == step.from_line
                    {
                        self.set_tf(tid, true)?;
                        return Ok(None);
                    }
                    self.step = None;
                }
                self.stop_tid = Some(tid);
                self.stop_addr = None;
                let reason = if self.entry_stop {
                    self.entry_stop = false;
                    "entry"
                } else {
                    "step"
                };
                // 第 424 轮：非 pause 停点（temp 断点 = step/entry）→ 迟到的 DebugBreak 事件记为过时。
                self.mark_stale_pause();
                let info = self.stop_info(reason);
                return Ok(Some(StopOutcome::Stopped(info)));
            }
            self.temp_break = Some(temp);
        }
        if let Some(bp) = self.breakpoints.get(&addr).copied() {
            self.write_u8(addr, bp.original)?;
            // int3 的异常地址指向断点本身；RIP 在 0xCC 之后，改回去。
            let mut ctx = self.context(tid)?;
            ctx.rip = addr;
            self.set_context(tid, &ctx)?;
            // 第 326 轮：若此用户断点是在 `next`/`stepOut` 越过调用或单步途中命中的（`temp_break`/`StepState`/TF 未决），
            // 步进已被断点打断：恢复 temp_break 原字节、清 StepState 与 TF。否则随后 `continue` 回到返回地址时会
            // 撞上残留临时断点 0xCC → 假停 `reason=step`（旧 bug：continue 后多一次 stopped、不直接跑到退出）。
            if let Some(temp) = self.temp_break.take() {
                if temp.addr != addr {
                    self.write_u8(temp.addr, temp.original)?;
                }
            }
            self.step = None;
            self.set_tf(tid, false)?;
            self.stop_tid = Some(tid);
            self.stop_addr = Some(addr);
            // 第 424 轮：用户断点抢在 pause 的 DebugBreak 事件之前停住 → 迟到的 DebugBreak 记为过时（吞掉）。
            self.mark_stale_pause();
            let info = self.stop_info("breakpoint");
            return Ok(Some(StopOutcome::Stopped(info)));
        }
        // 不是我们设的断点：加载器初始断点，或外部 DebugBreak。
        if !self.initial_seen {
            self.initial_seen = true;
            return Ok(None);
        }
        // 第 424 轮：过时的 DebugBreak（其 pause 请求对应的停点已由单步/用户断点/异常/退出报告）——
        // 直接吞掉继续运行（wait_loop 对 None 会 continue_event），不得再报一次 reason=pause。
        if self.stale_pause > 0 {
            self.stale_pause -= 1;
            return Ok(None);
        }
        // 本次 DebugBreak 就是 pause 的停点：消费一个待处理计数；若还有多个（连发 pause 注入多次）则余下记过时。
        self.pause_pending = self.pause_pending.saturating_sub(1);
        if self.pause_pending > 0 {
            self.mark_stale_pause();
        }
        // 第 289 轮：运行中 pause。——DebugBreakProcess 的断点事件落在它注入的辅助线程上
        // （tid 不是目标线程），行号/寄存器/Locals 都会是辅助线程的；这里显式冻结所有目标线程、
        // 把停点切到主线程（线程表里去掉辅助线程），resume 时由 release_paused 放行。
        let mut paused = Vec::new();
        for t in self.threads.clone() {
            if t == tid {
                continue;
            }
            if self.suspend_thread(t) {
                paused.push(t);
            }
        }
        self.paused_threads = paused;
        if tid != self.main_tid {
            self.threads.retain(|t| *t != tid);
        }
        // 第 298 轮：运行中 pause 可能打断 `next`/`stepOut` 的「越过调用」或 `stepIn`/`next` 的单步：
        // 暂停时必须清掉这些未决步进状态，否则后续 resume 会假停/失步：
        //  - 残留 `temp_break`：`continue` 会在返回地址假停（reason=step）；被下一次 step 覆盖时
        //    还会留下无人恢复的 0xCC（后续执行撞成未知断点 → 误判 pause）；
        //  - 残留 `StepState` / 目标线程 TF：暂停后继续会多走一次单步；
        //  - `pending_reinsert`（刚越过断点、单步事件未到）：对应断点立即补回 0xCC（宁可多停一次
        //    断点，也不丢断点；随后 continue 会从断点处正常续跑）。
        if let Some(temp) = self.temp_break.take() {
            self.write_u8(temp.addr, temp.original)?;
        }
        self.step = None;
        if let Some(addr) = self.pending_reinsert.take() {
            self.reinsert_breakpoint(addr)?;
        }
        for t in self.paused_threads.clone() {
            self.set_tf(t, false)?;
        }
        self.stop_tid = Some(self.main_tid);
        self.stop_addr = None;
        let info = self.stop_info("pause");
        Ok(Some(StopOutcome::Stopped(info)))
    }

    /// 单步事件。返回 `None` 表示"同一条源码行，继续单步"。
    fn on_single_step(&mut self, tid: u32) -> Result<Option<StopOutcome>, String> {
        if let Some(addr) = self.pending_reinsert.take() {
            self.reinsert_breakpoint(addr)?;
        }
        if self.step.is_some() {
            let ctx = self.context(tid)?;
            // 第 302 轮：只有 `next` 才在 `call` 指令处「越过调用」（返回地址临时断点）；
            // `stepIn` 必须让 TF 单步真正执行 call、停进被调函数（此前不区分 → stepIn 退化 next）。
            let step_in = self.step.as_ref().is_some_and(|s| s.step_in);
            // 第 273 轮：`next` 越过调用——TF 单步走到 `call` 指令上时，不执行它再进被调函数，
            // 而是在返回地址下临时断点（命中即 `step`；若返回地址已有断点则直接命中该断点）。
            // 修复：此前只有“断点正好落在 call 上”才识别，从行首指令 `next` 会 stepIn 被调函数。
            if !step_in {
                if let Some(ret) = self.call_return(ctx.rip)? {
                    // 保留 StepState：返回地址若仍在同一源码行，命中临时断点后继续单步直到行变化。
                    self.set_tf(tid, false)?;
                    if !self.breakpoints.contains_key(&ret) {
                        self.temp_break = Some(self.make_temp(ret)?);
                    }
                    self.continue_event(DBG_CONTINUE)?;
                    return Ok(None);
                }
            }
            let new_line = self.table.line_for_address(ctx.rip);
            // 第 305 轮：`next` 越过调用后可能「返回」到非 Man 区（顶层 main → CRT）；此时没有
            // 「下一行」可停，继续 TF 会在 CRT 地址上假停（此前 frame 名 `0x...`、行号错报）。
            // 关 TF/清 StepState 后继续跑到退出（与 293 顶层 main `stepOut` 一致）；`stepIn` 进入
            // 外部/运行时函数仍按原样停（边界）。
            let step = *self.step.as_ref().unwrap();
            let from_fn = function_at(&self.functions, step.from_rip);
            let new_fn = function_at(&self.functions, ctx.rip);
            if !step.step_in && new_fn.is_none() {
                self.set_tf(tid, false)?;
                self.step = None;
                self.continue_event(DBG_CONTINUE)?;
                return Ok(None);
            }
            // 第 328 轮：单步落到**已有用户断点的地址**（如 `stepIn` 进入 callee 入口行、该行设了断点）——
            // 单步陷阱在 0xCC 执行前到达（RIP 正指向断点地址、字节仍是 0xCC）：应直接报 reason=breakpoint
            // （恢复断点原字节、记 stop_addr 供 resume 单步越过再补回 0xCC）。否则先假停 reason=step，
            // 随后 continue 在同一地址再停一次 reason=breakpoint（stepIn 落在入口断点 = 同址双停）。
            if let Some(bp) = self.breakpoints.get(&ctx.rip).copied() {
                self.write_u8(ctx.rip, bp.original)?;
                self.set_tf(tid, false)?;
                self.step = None;
                self.stop_tid = Some(tid);
                self.stop_addr = Some(ctx.rip);
                // 第 424 轮：单步停在已有用户断点处 → 迟到的 DebugBreak 记为过时（吞掉）。
                self.mark_stale_pause();
                let info = self.stop_info("breakpoint");
                return Ok(Some(StopOutcome::Stopped(info)));
            }
            if new_line != step.from_line || from_fn != new_fn {
                self.set_tf(tid, false)?;
                self.step = None;
                self.stop_tid = Some(tid);
                // 第 424 轮：单步停点 → 迟到的 DebugBreak 记为过时（吞掉），避免下一步 continue 假停 reason=pause。
                self.mark_stale_pause();
                let info = self.stop_info("step");
                return Ok(Some(StopOutcome::Stopped(info)));
            }
            self.set_tf(tid, true)?;
            self.continue_event(DBG_CONTINUE)?;
            return Ok(None);
        }
        // 只是越过断点的单步：恢复 TF 后继续跑。
        self.set_tf(tid, false)?;
        self.continue_event(DBG_CONTINUE)?;
        Ok(None)
    }
}

/// 第 273 轮：识别 `bytes[0..]` 是否为 x86-64 调用指令并返回其长度。
///
/// 支持：
/// - 直接调用 `E8 rel32`（5 字节）；
/// - 间接调用 `FF /2`（`call r/m64`）、`FF /3`（far call），含 ModRM + SIB + disp8/disp32；
/// - 前缀：REX（`0x40..=0x4F`，如 `41 FF D0` = `call r8`、`41 FF 50 10` = `call [r8+0x10]`）、
///   操作数/地址大小（`66`/`67`）、段前缀（`26/2E/36/3E/64/65`）。
///
/// 非调用（`FF /4` = `jmp`、`ret`、`nop`、普通指令等）返回 `None`。
/// 纯函数（无 Win32 依赖）：`call_return` 调用它；单元测试在非 Windows 也能验证。
#[cfg(any(windows, test))]
fn call_return_offset(bytes: &[u8]) -> Option<usize> {
    let mut pos = 0usize;
    while pos < bytes.len()
        && matches!(
            bytes[pos],
            0x40..=0x4F | 0x66 | 0x67 | 0x26 | 0x2E | 0x36 | 0x3E | 0x64 | 0x65
        )
    {
        pos += 1;
    }
    let op = *bytes.get(pos)?;
    if op == 0xE8 {
        return Some(pos + 5);
    }
    if op == 0xFF {
        let modrm = *bytes.get(pos + 1)?;
        let reg = (modrm >> 3) & 7;
        if reg == 2 || reg == 3 {
            return x86_call_len(bytes, pos).ok();
        }
    }
    None
}

/// FF /2、FF /3 从 `pos` 起的指令总长度（前缀 + ModRM + SIB + disp；`pos` 指向 `0xFF`）。
#[cfg(any(windows, test))]
fn x86_call_len(bytes: &[u8], pos: usize) -> Result<usize, String> {
    let modrm = *bytes
        .get(pos + 1)
        .ok_or_else(|| "call 指令缺 ModRM".to_string())?;
    let md = modrm >> 6;
    let rm = modrm & 7;
    let mut len = pos + 2;
    if md != 3 && rm == 4 {
        let sib = *bytes
            .get(pos + 2)
            .ok_or_else(|| "call 指令缺 SIB".to_string())?;
        len += 1;
        let base = sib & 7;
        if md == 0 && base == 5 {
            len += 4;
        } else if md == 1 {
            len += 1;
        } else if md == 2 {
            len += 4;
        }
    } else if md == 0 && rm == 5 {
        len += 4;
    } else if md == 1 {
        len += 1;
    } else if md == 2 {
        len += 4;
    }
    Ok(len)
}

// ---------------------------------------------------------------- 测试

#[cfg(test)]
mod tests {
    use super::*;

    /// 第 174 轮：DAP `evaluate` 字面量（整数/布尔、后缀/范围/进制）。
    /// 第 186 轮：evaluate 成员/下标路径解析（仅整段是路径时才接管）。
    #[test]
    fn parses_eval_paths() {
        assert_eq!(
            parse_eval_path("p.x"),
            Some(("p".to_string(), vec![PathSeg::Field("x".to_string())]))
        );
        assert_eq!(
            parse_eval_path("a[1]"),
            Some(("a".to_string(), vec![PathSeg::Index(1)]))
        );
        assert_eq!(
            parse_eval_path("v.len"),
            Some(("v".to_string(), vec![PathSeg::Field("len".to_string())]))
        );
        assert_eq!(
            parse_eval_path("p.x[0].y"),
            Some((
                "p".to_string(),
                vec![
                    PathSeg::Field("x".to_string()),
                    PathSeg::Index(0),
                    PathSeg::Field("y".to_string()),
                ]
            ))
        );
        assert_eq!(parse_eval_path("x"), None);
        assert_eq!(parse_eval_path("p.x + 1"), None);
        assert_eq!(parse_eval_path("a["), None);
        assert_eq!(parse_eval_path("a[-1]"), None);
        assert_eq!(parse_eval_path("a[1]x"), None);
    }

    #[test]
    fn evaluates_scalar_literals_with_suffixes_and_ranges() {
        assert_eq!(
            eval_literal("42"),
            Some(("42".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_literal("0x2a"),
            Some(("42".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_literal("-0b101"),
            Some(("-5".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_literal("7u32"),
            Some(("7".to_string(), "u32".to_string()))
        );
        assert_eq!(eval_literal("300u8"), None, "u8 越界不能当字面量");
        assert_eq!(
            eval_literal("1i8"),
            Some(("1".to_string(), "i8".to_string()))
        );
        assert_eq!(
            eval_literal("true"),
            Some(("true".to_string(), "bool".to_string()))
        );
        assert_eq!(eval_literal("missing"), None);
    }

    /// 第 176 轮：DAP `evaluate` 标量表达式（优先级、括号、比较、逻辑短路、错误）。
    #[test]
    fn evaluates_scalar_expressions_with_short_circuit_and_errors() {
        let mut locals = std::collections::BTreeMap::new();
        locals.insert("x".to_string(), ("3".to_string(), "i64".to_string()));
        locals.insert("y".to_string(), ("8".to_string(), "i64".to_string()));
        locals.insert("flag".to_string(), ("true".to_string(), "bool".to_string()));
        assert_eq!(
            eval_expression("x + 3 * 2", &locals),
            Ok(("9".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_expression("(x + 3) * 2", &locals),
            Ok(("12".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_expression("-x + 1", &locals),
            Ok(("-2".to_string(), "i64".to_string()))
        );
        assert_eq!(
            eval_expression("y > x", &locals),
            Ok(("true".to_string(), "bool".to_string()))
        );
        assert_eq!(
            eval_expression("!flag || x == 9", &locals),
            Ok(("false".to_string(), "bool".to_string()))
        );
        assert_eq!(
            eval_expression("false && (1 / 0 == 0)", &locals),
            Ok(("false".to_string(), "bool".to_string())),
            "&& 必须短路，不能触发右边除零"
        );
        assert_eq!(
            eval_expression("true || (1 / 0 == 0)", &locals),
            Ok(("true".to_string(), "bool".to_string())),
            "|| 必须短路，不能触发右边除零"
        );
        assert!(eval_expression("x / 0", &locals).is_err());
        assert!(eval_expression("missing + 1", &locals).is_err());
        assert!(eval_expression("x +", &locals).is_err());
        assert!(eval_expression("x && flag", &locals).is_err());
        assert!(eval_expression("x < y < 9", &locals).is_err());
        // 第 199 轮 P1：非 ASCII 输入必须返回错误，不能因 &str 字节切片 panic（UTF-8 字符边界）。
        assert!(eval_expression("你", &locals).is_err());
        assert!(eval_expression("x + 你", &locals).is_err());
        assert!(eval_expression("😀 == 1", &locals).is_err());
    }

    /// 第 254 轮：DAP `evaluate` 浮点表达式（字面量/变量/混合整浮/比较/错误；观察用统一 f64 结果）。
    #[test]
    fn evaluates_float_expressions_and_errors() {
        let mut locals = std::collections::BTreeMap::new();
        locals.insert("f".to_string(), ("1.5".to_string(), "f64".to_string()));
        locals.insert("g".to_string(), ("2.5".to_string(), "f64".to_string()));
        locals.insert("h".to_string(), ("1.5".to_string(), "f32".to_string()));
        locals.insert("x".to_string(), ("7".to_string(), "i64".to_string()));
        let ok = |e: &str, want: (&str, &str)| {
            assert_eq!(
                eval_expression(e, &locals),
                Ok((want.0.to_string(), want.1.to_string())),
                "{e}"
            );
        };
        ok("1.5", ("1.5", "f64"));
        ok("1.5 + 1.5", ("3", "f64"));
        ok("f + g", ("4", "f64"));
        ok("f * 2", ("3", "f64"));
        ok("f - 1", ("0.5", "f64"));
        ok("4 / 2.0", ("2", "f64"));
        ok("x + f", ("8.5", "f64"));
        ok("h + 0.5", ("2", "f64"));
        ok("1e3 + 1", ("1001", "f64"));
        ok("1.5 + 2 * 2", ("5.5", "f64"));
        ok("-1.5 + 2", ("0.5", "f64"));
        ok("2.5 % 2", ("0.5", "f64"));
        ok("1.5f64 * 2", ("3", "f64"));
        ok("1.5f32 * 2", ("3", "f64"));
        ok("7 / 2", ("3", "i64"));
        ok("3 / 2.0", ("1.5", "f64"));
        ok("f + 1.5 == 3", ("true", "bool"));
        ok("f < g", ("true", "bool"));
        ok("g > x", ("false", "bool"));
        for bad in [
            "1.0 / 0.0",
            "f / 0",
            "f % 0",
            "1.5 && true",
            "1.5 +",
            "1.5f16",
        ] {
            assert!(eval_expression(bad, &locals).is_err(), "{bad} 应报错");
        }
    }

    /// 第 267 轮：DAP `evaluate` 的 `as` 转换（与 Man `as` 白名单一致：整数↔整数、整数↔浮点、
    /// 浮点↔浮点、bool/char→整数；`as char`/`as bool`/指针拒绝；观察用饱和/截断；优先级与 Man 一致）。
    #[test]
    fn evaluates_as_casts() {
        let mut locals = std::collections::BTreeMap::new();
        locals.insert("x".to_string(), ("300".to_string(), "i64".to_string()));
        locals.insert("neg".to_string(), ("-1".to_string(), "i64".to_string()));
        locals.insert("c".to_string(), ("'A'".to_string(), "char".to_string()));
        locals.insert("e".to_string(), ("'é'".to_string(), "char".to_string()));
        locals.insert("flag".to_string(), ("true".to_string(), "bool".to_string()));
        locals.insert("off".to_string(), ("false".to_string(), "bool".to_string()));
        locals.insert("f".to_string(), ("3.9".to_string(), "f64".to_string()));
        locals.insert("nf".to_string(), ("-2.7".to_string(), "f64".to_string()));
        let ok = |expr: &str, want: (&str, &str)| {
            assert_eq!(
                eval_expression(expr, &locals),
                Ok((want.0.to_string(), want.1.to_string())),
                "{expr}"
            );
        };
        // 整数 ↔ 整数（截断/符号扩展；无符号宽值）。
        ok("x as u8", ("44", "u8"));
        ok("x as i8", ("44", "i8"));
        ok("300 as u8", ("44", "u8"));
        ok("-1 as u8", ("255", "u8"));
        ok("neg as u8", ("255", "u8"));
        ok("neg as u16", ("65535", "u16"));
        ok("neg as u32", ("4294967295", "u32"));
        ok("neg as i64", ("-1", "i64"));
        ok("x as i64", ("300", "i64"));
        ok("x as i32", ("300", "i32"));
        ok("x as u8 as u16", ("44", "u16"));
        // bool/char → 整数。
        ok("c as i64", ("65", "i64"));
        ok("'é' as u32", ("233", "u32"));
        ok("'😀' as i32", ("128512", "i32"));
        ok("flag as i64", ("1", "i64"));
        ok("off as i64", ("0", "i64"));
        ok("(!flag) as i64", ("0", "i64"));
        // 浮点 ↔ 整数（向零截断；越界饱和；NaN→0）。
        ok("f as i64", ("3", "i64"));
        ok("nf as i64", ("-2", "i64"));
        ok("3.9 as u8", ("3", "u8"));
        ok("-2.7 as i32", ("-2", "i32"));
        ok("1e30 as i32", ("2147483647", "i32"));
        ok("-1e30 as i32", ("-2147483648", "i32"));
        ok("1e30 as u64", ("18446744073709551615", "u64"));
        // 整数/浮点 → 浮点；f32 按最短表示显示。
        ok("1 as f64", ("1", "f64"));
        ok("7 as f32", ("7", "f32"));
        ok("f as f32", ("3.9", "f32"));
        ok("0.1 as f32", ("0.1", "f32"));
        ok("f as f64", ("3.9", "f64"));
        // 优先级与 Man 一致：`as` 紧于 `* / %`、松于一元；可链式；与算术/比较组合。
        ok("c as i64 + 1", ("66", "i64"));
        ok("1 + c as i64", ("66", "i64"));
        ok("-(c as i64)", ("-65", "i64"));
        ok("-1 as i64", ("-1", "i64"));
        ok("2 * 3 as i64", ("6", "i64"));
        ok("(c as i64) * 2", ("130", "i64"));
        ok("flag as i64 + off as i64", ("1", "i64"));
        ok("x as u8 == 44", ("true", "bool"));
        ok("c as i64 > 'B' as i64", ("false", "bool"));
        // 非法目标/非法转换/语法错误。
        for (bad, needle) in [
            ("c as char", "`bool`/`char` 不能 `as` 成 `char`"),
            ("flag as bool", "`as` 目标类型 `bool` 不支持"),
            ("x as nope", "`as` 目标类型 `nope` 不支持"),
            ("c as f64", "不能 `as` 成浮点"),
            ("flag as f32", "不能 `as` 成浮点"),
            ("x as", "`as` 后需要目标类型名"),
            ("x as 1", "`as` 后需要目标类型名"),
            ("x as *mut u8", "`as` 后需要目标类型名"),
            ("x as u8 as", "`as` 后需要目标类型名"),
            ("as i64", "期望变量"),
        ] {
            let err = eval_expression(bad, &locals).unwrap_err();
            assert!(err.contains(needle), "{bad} 应报 `{needle}`：{err}");
        }
    }

    /// 第 268 轮：DAP `evaluate` 寄存器求值——顶层 `$reg` 按 Registers 面板同格式（`0x…`/u64），
    /// 大小写不敏感；表达式内按整数参与运算/`as`；无寄存器上下文/未知寄存器/`$` 缺名/非法目标明确报错。
    #[test]
    fn evaluates_registers_and_register_expressions() {
        let mut locals = std::collections::BTreeMap::new();
        locals.insert("x".to_string(), ("7".to_string(), "i64".to_string()));
        let rsp = 0x7ff0_1234u64;
        let rip = 0x1_4000_1000u64;
        let mut regs = std::collections::BTreeMap::new();
        regs.insert("rax".to_string(), 42u64);
        regs.insert("rbx".to_string(), 12345u64);
        regs.insert("rsp".to_string(), rsp);
        regs.insert("rip".to_string(), rip);
        regs.insert("r8".to_string(), u64::MAX);
        let hex = |v: u64| format!("0x{v:016x}");
        let ok = |expr: &str, want: (String, String)| {
            assert_eq!(
                eval_expression_regs(expr, &locals, &regs),
                Ok(want),
                "{expr}"
            );
        };
        // 顶层寄存器：与 Registers 面板同格式；名字大小写不敏感。
        ok("$rax", (hex(42), "u64".to_string()));
        ok("$RAX", (hex(42), "u64".to_string()));
        ok("$Rax", (hex(42), "u64".to_string()));
        ok("$rbx", (hex(12345), "u64".to_string()));
        ok("$rsp", (hex(rsp), "u64".to_string()));
        ok("$rip", (hex(rip), "u64".to_string()));
        ok("$r8", (hex(u64::MAX), "u64".to_string()));
        // 表达式内按整数参与运算 / `as`。
        ok("$rax as i64", ("42".to_string(), "i64".to_string()));
        ok("$rax as u8", ("42".to_string(), "u8".to_string()));
        ok("$RAX as u8", ("42".to_string(), "u8".to_string()));
        ok("$rax as f64", ("42".to_string(), "f64".to_string()));
        ok("$rax as f32", ("42".to_string(), "f32".to_string()));
        ok("$rax + 1", ("43".to_string(), "i64".to_string()));
        ok("1 + $rax", ("43".to_string(), "i64".to_string()));
        ok("$rax + x", ("49".to_string(), "i64".to_string()));
        ok("$rax * 2", ("84".to_string(), "i64".to_string()));
        ok("$rax == 42", ("true".to_string(), "bool".to_string()));
        ok("$rax == $rax", ("true".to_string(), "bool".to_string()));
        ok("$r8 - $r8", ("0".to_string(), "i64".to_string()));
        ok(
            "$rbx - $rax",
            ((12345i128 - 42i128).to_string(), "i64".to_string()),
        );
        ok(
            "$rsp + $rax",
            ((rsp as i128 + 42).to_string(), "i64".to_string()),
        );
        ok(
            "$rsp - $rax",
            ((rsp as i128 - 42).to_string(), "i64".to_string()),
        );
        ok("$rsp as u64", (rsp.to_string(), "u64".to_string()));
        ok("$rsp as i64", ((rsp as i64).to_string(), "i64".to_string()));
        ok("$rip as u64", (rip.to_string(), "u64".to_string()));
        ok("$r8 as u64", (u64::MAX.to_string(), "u64".to_string()));
        ok("$r8 as i64", ("-1".to_string(), "i64".to_string()));
        ok("$r8 as u8", ("255".to_string(), "u8".to_string()));
        // 2027-01-01 GL-04f：整数→char（42 = `'*'`）；非法/超范围标量报错误（DAP 不求值 panic）。
        ok("$rax as char", ("'*'".to_string(), "char".to_string()));
        // 旧 `eval_expression`（无寄存器上下文）里的 `$reg` 报“未知寄存器”。
        let err = eval_expression("$rax", &locals).unwrap_err();
        assert!(err.contains("未知寄存器：$rax"), "{err}");
        // 未知寄存器。
        for bad in ["$foo", "$x1", "$rip2"] {
            let err = eval_expression_regs(bad, &locals, &regs).unwrap_err();
            assert!(err.contains(&format!("未知寄存器：{bad}")), "{bad}: {err}");
        }
        // `$` 缺名 / 语法错误 / 不支持目标。
        for (bad, needle) in [
            ("$", "`$` 后需要寄存器名"),
            ("$ + 1", "`$` 后需要寄存器名"),
            ("$$rax", "`$` 后需要寄存器名"),
            ("$rax +", "语法错误"),
            ("$rax as", "`as` 后需要目标类型名"),
            ("$rsp as char", "不是合法 Unicode 标量值"),
            ("$rax as bool", "目标类型 `bool` 不支持"),
            ("$rax.x", "不支持的字符"),
        ] {
            let err = eval_expression_regs(bad, &locals, &regs).unwrap_err();
            assert!(err.contains(needle), "{bad} 应报 `{needle}`：{err}");
        }
    }

    /// 第 274 轮：函数指针类型名（`fn(...) -> ...`）按 8 字节地址处理；`&fn(...)` 仍是指针（`... *`）；
    /// 与 DWARF fn 合成结构体（同名）区分：`parse_struct_types` 不把它登记为聚合。
    #[test]
    fn fn_pointer_type_helpers() {
        assert!(is_fn_ptr_type("fn(i64) -> i64"));
        assert!(is_fn_ptr_type("fn()"));
        assert!(is_fn_ptr_type("fn(i64, bool) -> ()"));
        assert!(!is_fn_ptr_type("i64 *"));
        assert!(!is_fn_ptr_type("i64"));
        assert!(!is_fn_ptr_type("Point"));
        assert_eq!(var_size("fn(i64) -> i64"), Some(8));
        assert_eq!(var_size("fn()"), Some(8));
        assert_eq!(var_size("fn(i64) -> i64 *"), Some(8));
        assert_eq!(
            format_scalar("fn(i64) -> i64", &[0x10, 0x20, 0, 0, 0, 0, 0, 0]),
            Some("0x0000000000002010".to_string())
        );
        // `fn(...)` 不是可解引用指针（`*f` 报“不是指针”）；`&fn`（`fn(...) *`）才是指针。
        assert_eq!(pointee_type_of("fn(i64) -> i64"), None);
        assert_eq!(
            pointee_type_of("fn(i64) -> i64 *"),
            Some("fn(i64) -> i64".to_string())
        );
        assert_eq!(pointee_type_of("[i64; 3] *"), Some("[i64; 3]".to_string()));
        // `parse_struct_types` 跳过 fn 合成结构体（不登记为聚合）。
        let dump = "0x0000002a: DW_TAG_structure_type\n  DW_AT_name (\"fn(i64) -> i64\")\n  DW_AT_byte_size (0x08)\n0x00000030: DW_TAG_structure_type\n  DW_AT_name (\"Point\")\n  DW_AT_byte_size (0x10)\n";
        let m = parse_struct_types(dump);
        assert!(!m.contains_key("fn(i64) -> i64"));
        assert!(m.contains_key("Point"));
    }

    /// 第 278 轮：`&dyn Op`/`&dyn Named` 具体 trait 名合成结构体（`{data, vtable}` 16 字节）被正常解析为聚合；
    /// `pointee_type_of("&dyn Op *")` = `&dyn Op`（指向胖引用）；`&dyn Op` 自身不是可解引用指针。
    #[test]
    fn dyn_trait_aggregate_names() {
        assert_eq!(format_scalar("&dyn Op", &[1, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(var_size("&dyn Op"), None);
        assert!(!is_pointer_type("&dyn Op"));
        assert_eq!(pointee_type_of("&dyn Op *"), Some("&dyn Op".to_string()));
        let dump = "0x00000060: DW_TAG_structure_type\n  DW_AT_name (\"&dyn Op\")\n  DW_AT_byte_size (0x10)\n  0x00000061: DW_TAG_member\n    DW_AT_name (\"data\")\n    DW_AT_type (0x00000030 \"void *\")\n    DW_AT_data_member_location (0x00)\n  0x00000062: DW_TAG_member\n    DW_AT_name (\"vtable\")\n    DW_AT_type (0x00000030 \"void *\")\n    DW_AT_data_member_location (0x08)\n0x00000070: DW_TAG_structure_type\n  DW_AT_name (\"&dyn Named\")\n  DW_AT_byte_size (0x10)\n";
        let m = parse_struct_types(dump);
        let op = m
            .get("&dyn Op")
            .unwrap_or_else(|| panic!("应解析 &dyn Op：{m:?}"));
        assert_eq!(op.size, 16);
        assert_eq!(op.fields.len(), 2);
        assert_eq!(op.fields[0].name, "data");
        assert_eq!(op.fields[1].name, "vtable");
        assert_eq!(op.fields[1].offset, 8);
        assert!(m.contains_key("&dyn Named"), "应解析 &dyn Named：{m:?}");
    }

    /// 第 273 轮：`next` 越过调用的调用指令识别（`call_return_offset`）——直接 `E8`、间接 `FF /2`
    ///（含 REX/66/67/段前缀、SIB/disp）；`FF /4`=`jmp` 等非调用不误判。
    #[test]
    fn decodes_call_instruction_lengths() {
        // 直接调用 E8 rel32。
        assert_eq!(call_return_offset(&[0xE8, 0, 0, 0, 0]), Some(5));
        // 间接调用 FF /2：call rax / call [rax+0x10] / call [rip+0]。
        assert_eq!(call_return_offset(&[0xFF, 0xD0]), Some(2));
        assert_eq!(call_return_offset(&[0xFF, 0x50, 0x10]), Some(3));
        assert_eq!(call_return_offset(&[0xFF, 0x15, 0, 0, 0, 0]), Some(6));
        // SIB：call [rsp+8] = FF 54 24 08；call [rsp] = FF 14 24。
        assert_eq!(call_return_offset(&[0xFF, 0x54, 0x24, 0x08]), Some(4));
        assert_eq!(call_return_offset(&[0xFF, 0x14, 0x24]), Some(3));
        // REX：call r8 = 41 FF D0；call [r8+0x10] = 41 FF 50 10；REX.W call [rax] = 48 FF 10。
        assert_eq!(call_return_offset(&[0x41, 0xFF, 0xD0]), Some(3));
        assert_eq!(call_return_offset(&[0x41, 0xFF, 0x50, 0x10]), Some(4));
        assert_eq!(call_return_offset(&[0x49, 0xFF, 0xD2]), Some(3));
        assert_eq!(call_return_offset(&[0x48, 0xFF, 0x10]), Some(3));
        // 多前缀：67（地址大小）+ REX + FF /2。
        assert_eq!(call_return_offset(&[0x67, 0x41, 0xFF, 0x50, 0x10]), Some(5));
        // 非调用：FF /4 = jmp rax、FF /0 = inc、ret、nop、mov；缺字节。
        assert_eq!(call_return_offset(&[0xFF, 0xE0]), None);
        assert_eq!(call_return_offset(&[0xFF, 0xC0]), None);
        assert_eq!(call_return_offset(&[0xC3]), None);
        assert_eq!(call_return_offset(&[0x90]), None);
        assert_eq!(call_return_offset(&[0x48, 0x89, 0xE5]), None);
        assert_eq!(call_return_offset(&[0xFF]), None);
        assert_eq!(call_return_offset(&[0xFF, 0x54]), None);
        assert_eq!(call_return_offset(&[]), None);
    }

    /// 第 269 轮：`[T; N]` 类型名解析（长度/元素类型；支持嵌套数组；非数组类型返回 None）。
    #[test]
    fn array_type_name_helpers() {
        assert_eq!(array_len_of("[i64; 40]"), Some(40));
        assert_eq!(array_len_of("[[i64; 2]; 3]"), Some(3));
        assert_eq!(array_len_of("Vec<i64>"), None);
        assert_eq!(array_len_of("[i64]"), None);
        assert_eq!(array_len_of("[i64; x]"), None);
        assert_eq!(array_elem_of("[i64; 40]"), Some("i64"));
        assert_eq!(array_elem_of("[[i64; 2]; 3]"), Some("[i64; 2]"));
        assert_eq!(array_elem_of("[Point; 40]"), Some("Point"));
        assert_eq!(array_elem_of("Vec<i64>"), None);
        assert_eq!(array_elem_of("[; 3]"), None);
        assert_eq!(array_elem_of("[i64; x]"), None);
    }

    /// 第 271 轮：DAP `evaluate` 位运算（`& | ^ << >>`，整数；优先级与 Man parser 一致；
    /// 移位量 0..=127、负值补码/算术右移；float/bool/char 拒绝；`~` 不存在（Man 无位非））。
    #[test]
    fn evaluates_bitwise_operators() {
        let mut locals = std::collections::BTreeMap::new();
        locals.insert("x".to_string(), ("12".to_string(), "i64".to_string()));
        locals.insert("y".to_string(), ("10".to_string(), "i64".to_string()));
        locals.insert("neg".to_string(), ("-1".to_string(), "i64".to_string()));
        locals.insert("m".to_string(), ("255".to_string(), "i64".to_string()));
        locals.insert("c".to_string(), ("'A'".to_string(), "char".to_string()));
        locals.insert("f".to_string(), ("1.5".to_string(), "f64".to_string()));
        locals.insert("flag".to_string(), ("true".to_string(), "bool".to_string()));
        let ok = |expr: &str, want: (&str, &str)| {
            assert_eq!(
                eval_expression(expr, &locals),
                Ok((want.0.to_string(), want.1.to_string())),
                "{expr}"
            );
        };
        // 基本位运算。
        ok("x & y", ("8", "i64"));
        ok("x | y", ("14", "i64"));
        ok("x ^ y", ("6", "i64"));
        ok("m & 15", ("15", "i64"));
        ok("m & 0x0f", ("15", "i64"));
        ok("m | 0", ("255", "i64"));
        ok("neg & 0xff", ("255", "i64"));
        ok("neg ^ neg", ("0", "i64"));
        // 移位。
        ok("1 << 4", ("16", "i64"));
        ok("256 >> 4", ("16", "i64"));
        ok("1 << 0", ("1", "i64"));
        ok("0 >> 7", ("0", "i64"));
        ok("1 << 63", ("9223372036854775808", "u64"));
        ok("neg >> 1", ("-1", "i64"));
        // 优先级（与 Man parser 一致）：`+ *` > `<< >>` > `^` > `&` > 比较/`|`；`as` 最高之一。
        ok("1 << 4 + 1", ("32", "i64"));
        ok("1 + 2 << 1", ("6", "i64"));
        ok("2 * 3 << 1", ("12", "i64"));
        ok("1 ^ 2 | 4", ("7", "i64"));
        ok("x | y & 3", ("14", "i64"));
        ok("x & y | 1", ("9", "i64"));
        ok("x & y == 8", ("true", "bool"));
        ok("7 & 3 == 3", ("true", "bool"));
        ok("c as i64 & 0xFF", ("65", "i64"));
        // 错误：非整数操作数、移位量范围、`~`/语法。
        for (bad, needle) in [
            ("1.5 & 2", "两边必须是整数"),
            ("1 & 2.5", "两边必须是整数"),
            ("flag & 1", "两边必须是整数"),
            ("c & 1", "两边必须是整数"),
            ("f << 2", "两边必须是整数"),
            ("1 << -1", "移位量必须在 0..=127"),
            ("1 >> 128", "移位量必须在 0..=127"),
            ("1 << 128", "移位量必须在 0..=127"),
            ("~1", "不支持的字符"),
            ("x &", "语法错误"),
        ] {
            let err = eval_expression(bad, &locals).unwrap_err();
            assert!(err.contains(needle), "{bad} 应报 `{needle}`：{err}");
        }
    }

    /// 第 177 轮：DAP 指针局部变量（`T *`）显示为 16 位十六进制地址。
    #[test]
    fn formats_pointer_addresses() {
        assert_eq!(var_size("i64 *"), Some(8));
        assert_eq!(var_size("void *"), Some(8));
        // 第 216 轮：`*p` 的被指类型推导。
        assert_eq!(pointee_type_of("i64 *"), Some("i64".to_string()));
        assert_eq!(pointee_type_of("*Point"), Some("Point".to_string()));
        // 第 221 轮：聚合/枚举/String 指针（真实 baseType）也推得出被指类型。
        assert_eq!(pointee_type_of("Point *"), Some("Point".to_string()));
        assert_eq!(pointee_type_of("Msg *"), Some("Msg".to_string()));
        assert_eq!(pointee_type_of("String *"), Some("String".to_string()));
        assert_eq!(pointee_type_of("void *"), None);
        assert_eq!(pointee_type_of("i64"), None);
        assert_eq!(
            format_scalar("i64 *", &0x1234u64.to_le_bytes()),
            Some("0x0000000000001234".to_string())
        );
        assert_eq!(var_size("i64"), Some(8));
        assert_eq!(
            format_scalar("i64", &7i64.to_le_bytes()),
            Some("7".to_string())
        );
    }

    /// 第 178 轮：解析 DWARF 结构体类型（字段名/类型/偏移/总大小）。
    #[test]
    fn parses_struct_types() {
        let dump = "\
0x00000071:   DW_TAG_structure_type
                DW_AT_name\t(\"Point\")
                DW_AT_byte_size\t(0x10)
0x00000077:     DW_TAG_member
                  DW_AT_name\t(\"x\")
                  DW_AT_type\t(0x0000008c \"i64\")
                  DW_AT_data_member_location\t(0x00)
0x00000081:     DW_TAG_member
                  DW_AT_name\t(\"y\")
                  DW_AT_type\t(0x0000008c \"i64\")
                  DW_AT_data_member_location\t(0x08)
0x0000008c:   DW_TAG_base_type
                DW_AT_name\t(\"i64\")
";
        let map = parse_struct_types(dump);
        let st = map.get("Point").expect("Point 应被解析");
        assert_eq!(st.size, 16);
        assert_eq!(st.fields.len(), 2);
        assert_eq!(st.fields[0].name, "x");
        assert_eq!(st.fields[0].ty, "i64");
        assert_eq!(st.fields[0].offset, 0);
        assert_eq!(st.fields[1].name, "y");
        assert_eq!(st.fields[1].offset, 8);
    }

    /// 第 185 轮：解析 DWARF 枚举类型（单位变体名/值）。
    #[test]
    fn parses_enum_types() {
        let dump = "\
0x00000060:   DW_TAG_enumeration_type
                DW_AT_name\t(\"Color\")
                DW_AT_byte_size\t(0x04)
0x00000066:     DW_TAG_enumerator
                  DW_AT_name\t(\"Red\")
                  DW_AT_const_value\t(0)
0x00000070:     DW_TAG_enumerator
                  DW_AT_name\t(\"Green\")
                  DW_AT_const_value\t(1)
0x0000007a:     DW_TAG_enumerator
                  DW_AT_name\t(\"Blue\")
                  DW_AT_const_value\t(2)
0x00000084:   DW_TAG_base_type
                DW_AT_name\t(\"i64\")
";
        let map = parse_enum_types(dump);
        let et = map.get("Color").expect("Color 应被解析");
        assert_eq!(et.variants.len(), 3);
        assert_eq!(et.variants[0], ("Red".to_string(), 0));
        assert_eq!(et.variants[1], ("Green".to_string(), 1));
        assert_eq!(et.variants[2], ("Blue".to_string(), 2));
    }

    #[test]
    fn parses_line_table_rows() {
        let dump = "\
Address            Line   Column File   ISA Discriminator OpIndex Flags
------------------ ------ ------ ------ --- ------------- ------- -------------
0x0000000140001000      2      0      1   0             0       0  is_stmt
0x0000000140001010      7      0      1   0             0       0  is_stmt
0x0000000140001018      8      0      1   0             0       0  is_stmt
";
        let t = LineTable::parse_dump(dump);
        assert_eq!(t.address_for_line(7), Some(0x140001010));
        assert_eq!(t.address_for_line(9), None);
        assert_eq!(t.line_for_address(0x140001014), Some(7));
        assert_eq!(t.line_for_address(0x140001018), Some(8));
        assert_eq!(t.line_for_address(0x1000), None);
    }

    #[test]
    fn parses_function_ranges() {
        let dump = "\
0x0000000000000000: DW_TAG_subprogram
              DW_AT_low_pc\t(0x0000000140001000)
              DW_AT_high_pc\t(0x0000000000000010)
              DW_AT_name\t(\"l.add\")
0x0000000000000000: DW_TAG_subprogram
              DW_AT_low_pc\t(0x0000000140001010)
              DW_AT_high_pc\t(0x0000000000000020)
              DW_AT_name\t(\"main\")
";
        let fns = parse_functions(dump);
        assert_eq!(fns.len(), 2);
        assert_eq!(fns[0].name, "l.add");
        assert!(fns[0].contains(0x140001000));
        assert_eq!(fns[1].name, "main");
        assert_eq!(function_at(&fns, 0x140001020), Some("main"));
    }

    /// 第 162 轮：子程序里夹着 `DW_TAG_variable` 时，函数名不能被变量名覆盖
    /// （原实现用 `starts_with("DW_TAG_")`，带地址前缀的行永远不匹配 → 名字被后出现的变量覆盖）。
    #[test]
    fn function_ranges_survive_interleaved_variables_and_base_types() {
        let dump = "\
0x0000000000000000:   DW_TAG_subprogram
                DW_AT_low_pc\t(0x0000000140001010)
                DW_AT_high_pc\t(0x00000000000000e0)
                DW_AT_name\t(\"l.add\")
0x0000000000000010:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +128)
                  DW_AT_name\t(\"a\")
0x0000000000000020:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +48)
                  DW_AT_name\t(\"d\")
0x0000000000000030:   NULL
0x0000000000000031:   DW_TAG_base_type
                DW_AT_name\t(\"i64\")
";
        let fns = parse_functions(dump);
        assert_eq!(fns.len(), 1);
        assert_eq!(fns[0].name, "l.add", "变量名不能覆盖函数名");
    }

    /// 第 162 轮：解析 `DW_AT_frame_base` + `DW_AT_location` + 变量名/类型/声明行。
    #[test]
    fn parses_variables_and_frame_base() {
        let dump = "\
0x000000000000003f:   DW_TAG_subprogram
                DW_AT_frame_base\t(DW_OP_reg7 RSP)
                DW_AT_name\t(\"l.add\")
                DW_AT_decl_line\t(3)
0x0000000000000054:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +128)
                  DW_AT_name\t(\"a\")
                  DW_AT_decl_line\t(3)
                  DW_AT_type\t(0x00000000000000b4 \"i64\")
0x0000000000000063:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg -8)
                  DW_AT_name\t(\"n\")
                  DW_AT_decl_line\t(6)
                  DW_AT_type\t(0x00000000000000c0 \"u32\")
0x0000000000000072:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_reg5 RDI)
                  DW_AT_name\t(\"opt\")
                  DW_AT_decl_line\t(7)
                  DW_AT_type\t(0x00000000000000b4 \"i64\")
0x0000000000000081:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +16)
                  DW_AT_name\t(\"agg\")
                  DW_AT_decl_line\t(8)
0x000000000000008f:   NULL
0x0000000000000090:   DW_TAG_subprogram
                DW_AT_frame_base\t(DW_OP_reg6 RBP)
                DW_AT_name\t(\"main\")
                DW_AT_decl_line\t(10)
0x00000000000000a5:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +40)
                  DW_AT_name\t(\"x\")
                  DW_AT_decl_line\t(11)
                  DW_AT_type\t(0x00000000000000b4 \"i64\")
";
        let scopes = parse_variables(dump);
        assert_eq!(scopes.len(), 2);
        let add = &scopes[0];
        assert_eq!(add.name, "l.add");
        assert_eq!(add.frame_base.as_deref(), Some("RSP"));
        assert_eq!(add.decl_line, 3);
        // a（i64 fbreg+128）、n（u32 fbreg-8）；opt 是 DW_OP_reg（v1 不显示）；
        // agg 没有 DW_AT_type（聚合类型，不发）→ 被过滤。
        assert_eq!(add.vars.len(), 2);
        assert_eq!(add.vars[0].name, "a");
        assert_eq!(add.vars[0].loc, VarLoc::Fbreg(128));
        assert_eq!(add.vars[0].ty, "i64");
        assert_eq!(add.vars[0].decl_line, 3);
        assert_eq!(add.vars[1].name, "n");
        assert_eq!(add.vars[1].loc, VarLoc::Fbreg(-8));
        assert_eq!(add.vars[1].ty, "u32");
        assert_eq!(add.vars[1].decl_line, 6);
        let main = &scopes[1];
        assert_eq!(main.name, "main");
        assert_eq!(main.frame_base.as_deref(), Some("RBP"));
        assert_eq!(main.vars.len(), 1);
        assert_eq!(main.vars[0].name, "x");
    }

    /// 第 162 轮：标量读值格式化（小端；有符号按位宽符号扩展）。
    #[test]
    fn formats_scalar_local_values() {
        assert_eq!(
            format_scalar("i64", &7i64.to_le_bytes()).as_deref(),
            Some("7")
        );
        assert_eq!(
            format_scalar("i64", &(-5i64).to_le_bytes()).as_deref(),
            Some("-5")
        );
        assert_eq!(format_scalar("i8", &[0xff]).as_deref(), Some("-1"));
        assert_eq!(format_scalar("u8", &[0xff]).as_deref(), Some("255"));
        assert_eq!(
            format_scalar("u32", &0xdead_beefu32.to_le_bytes()).as_deref(),
            Some("3735928559")
        );
        assert_eq!(format_scalar("bool", &[1]).as_deref(), Some("true"));
        assert_eq!(format_scalar("bool", &[0]).as_deref(), Some("false"));
        assert_eq!(
            format_scalar("f32", &1.5f32.to_le_bytes()).as_deref(),
            Some("1.5")
        );
        assert_eq!(
            format_scalar("f64", &(-2.25f64).to_le_bytes()).as_deref(),
            Some("-2.25")
        );
        assert_eq!(
            format_scalar("char", &(b'A' as u32).to_le_bytes()).as_deref(),
            Some("'A'")
        );
        assert_eq!(format_scalar("String", &[0u8; 8]), None);
        assert_eq!(format_scalar("ptr", &[0u8; 8]), None);
    }

    /// GL-11e：PUSH_NONVOL 恢复调用者寄存器（含 RBP 帧基）；unwind codes 按倒序处理。
    /// 序言 `push rbx (off 1)` → `push rbp (off 2)`；codes = [PUSH rbp, PUSH rbx]。
    #[cfg(windows)]
    #[test]
    fn unwind_codes_restore_pushed_nonvol_registers() {
        // b = (info << 4) | op：PUSH rbp = 0x50，PUSH rbx = 0x30。
        let codes = vec![2, 0x50, 1, 0x30];
        let mut regs: [Option<u64>; 16] = [None; 16];
        regs[4] = Some(0x1000);
        regs[5] = Some(0x9999);
        let mut mem = std::collections::BTreeMap::new();
        mem.insert(0x1000u64, 0xaaaa_0000_0000_0001u64); // saved rbp
        mem.insert(0x1008u64, 0xbbbb_0000_0000_0002u64); // saved rbx
        let mut read = |addr: u64| mem.get(&addr).copied();
        let (sp, bp) =
            apply_unwind_codes(&codes, 2, 2, 0, 0x1000, 0x9999, &mut regs, &mut read).unwrap();
        assert_eq!(sp, 0x1010);
        assert_eq!(bp, 0xaaaa_0000_0000_0001);
        assert_eq!(regs[5], Some(bp));
        assert_eq!(regs[3], Some(0xbbbb_0000_0000_0002));
        assert_eq!(regs[0], None); // 起点 None 的 volatile 不被编造
    }

    /// GL-11e：SAVE_NONVOL 相对「序言结束后的 RSP」读取（codes 倒序：先 SAVE 再 ALLOC）。
    /// 序言 `sub rsp, 0x20 (ALLOC_SMALL info=3)` → `mov [rsp+0x10], rbx (SAVE_NONVOL info=3, offset=2*8)`。
    #[cfg(windows)]
    #[test]
    fn unwind_codes_restore_saved_nonvol_relative_to_frame_rsp() {
        let codes = vec![4, 0x34, 2, 0, 3, 0x32];
        let mut regs: [Option<u64>; 16] = [None; 16];
        regs[3] = Some(0x1111);
        let mut mem = std::collections::BTreeMap::new();
        mem.insert(0x1010u64, 0xcccc_dddd_eeee_ffffu64);
        let mut read = |addr: u64| mem.get(&addr).copied();
        let (sp, bp) =
            apply_unwind_codes(&codes, 3, 4, 0, 0x1000, 0x2000, &mut regs, &mut read).unwrap();
        assert_eq!(sp, 0x1020);
        assert_eq!(bp, 0x2000);
        assert_eq!(regs[3], Some(0xcccc_dddd_eeee_ffff));
    }

    /// GL-11e：SAVE_NONVOL_FAR（32 位 offset）与 SET_FPREG。
    #[cfg(windows)]
    #[test]
    fn unwind_codes_restore_save_nonvol_far_and_set_fpreg() {
        // SAVE_NONVOL_FAR rsi（info=6; op=5; offset=0x20）——3 槽（code + u32 两槽）。
        let codes = vec![4, 0x65, 0x20, 0x00, 0x00, 0x00];
        let mut regs: [Option<u64>; 16] = [None; 16];
        let mut mem = std::collections::BTreeMap::new();
        mem.insert(0x1020u64, 0xdddd_0000_0000_0006u64);
        let mut read = |addr: u64| mem.get(&addr).copied();
        let (sp, bp) =
            apply_unwind_codes(&codes, 3, 4, 0, 0x1000, 0x2000, &mut regs, &mut read).unwrap();
        assert_eq!((sp, bp), (0x1000, 0x2000));
        assert_eq!(regs[6], Some(0xdddd_0000_0000_0006));
        // SET_FPREG（op=3）：RSP = RBP - FrameOffset*16。
        let codes_set = vec![4, 0x03];
        let mut regs2: [Option<u64>; 16] = [None; 16];
        let mut no_mem = |_addr: u64| -> Option<u64> { None };
        let (sp2, bp2) =
            apply_unwind_codes(&codes_set, 1, 4, 2, 0x1000, 0x2000, &mut regs2, &mut no_mem)
                .unwrap();
        assert_eq!((sp2, bp2), (0x1fe0, 0x2000));
    }

    /// GL-11e：序言未执行的操作跳过；非 RBP 寄存器读失败不中止展开；RBP 读失败返回 None。
    #[cfg(windows)]
    #[test]
    fn unwind_codes_skip_unexecuted_and_missing_reads() {
        let codes = vec![1, 0x30]; // PUSH rbx（info=3, op=0）, code_off=1
        let mut regs: [Option<u64>; 16] = [None; 16];
        regs[3] = Some(0x77);
        let mut no_mem = |_addr: u64| -> Option<u64> { None };
        // off=0：未执行 → sp/regs 原样。
        let (sp, bp) =
            apply_unwind_codes(&codes, 1, 0, 0, 0x1000, 0x2000, &mut regs, &mut no_mem).unwrap();
        assert_eq!((sp, bp), (0x1000, 0x2000));
        assert_eq!(regs[3], Some(0x77));
        // off=1：已执行但读失败 → 非 RBP 丢恢复（保留当前值），sp 仍 += 8。
        let mut regs2: [Option<u64>; 16] = [None; 16];
        regs2[3] = Some(0x77);
        let (sp2, _bp2) =
            apply_unwind_codes(&codes, 1, 1, 0, 0x1000, 0x2000, &mut regs2, &mut no_mem).unwrap();
        assert_eq!(sp2, 0x1008);
        assert_eq!(regs2[3], Some(0x77));
        // RBP 帧基读失败 → 展开失败（None）。
        let codes_rbp = vec![1, 0x50]; // PUSH rbp（info=5, op=0）
        let mut regs3: [Option<u64>; 16] = [None; 16];
        assert!(
            apply_unwind_codes(&codes_rbp, 1, 1, 0, 0x1000, 0x2000, &mut regs3, &mut no_mem)
                .is_none()
        );
    }

    /// GL-11e：源码花括号位置启发式——同一行开块（`if c { let inner = ...`）/同行开闭块取最内层块。
    #[test]
    fn block_spans_find_innermost_block_for_same_line_opens() {
        let src = "\
fn main() {
    let outer = 1i64
    if outer == 1i64 { let inner = 99i64
        let used = inner + 1i64
    }
    let after = 2i64
    if after == 2i64 { let only = 5i64 }
    let tail = 3i64
}
";
        let spans = block_spans(src);
        assert!(
            spans.iter().any(|b| b.open_line == 3 && b.close_line == 5),
            "应有 if-inner 块 (3,5)：{spans:?}"
        );
        assert!(
            spans.iter().any(|b| b.open_line == 7 && b.close_line == 7),
            "应有单行 if-only 块 (7,7)：{spans:?}"
        );
        // inner 声明在 `if ... { let inner`（同行开块）：最内层块结束行=5（旧按行启发式取外层 main=9）。
        let p_inner = decl_pos_on_line(src, 3, "inner").expect("应找到 inner 声明");
        assert_eq!(innermost_block_end(&spans, p_inner), Some(5));
        let p_after = decl_pos_on_line(src, 6, "after").expect("应找到 after 声明");
        assert_eq!(innermost_block_end(&spans, p_after), Some(9));
        // tail 在单行 if 之后（同行、块外）：不应落入单行块 (7,7)。
        let p_tail = decl_pos_on_line(src, 8, "tail").expect("应找到 tail 声明");
        assert_eq!(innermost_block_end(&spans, p_tail), Some(9));
        // only 在单行块内：最内层块结束行=7（块内可见性仍由 line > decl_line 规则管）。
        let p_only = decl_pos_on_line(src, 7, "only").expect("应找到 only 声明");
        assert_eq!(innermost_block_end(&spans, p_only), Some(7));
    }

    /// GL-11e：`decl_pos_on_line` 的声明优先（遮蔽 `let x` / 模式绑定 / 闭包块不吞外层变量）与
    /// 字符串/字符字面量/注释里的花括号不产生块。
    #[test]
    fn decl_pos_on_line_prefers_bindings_and_block_spans_skip_literals() {
        let src = "\
fn main() {
    if x == 1i64 { let x = 2i64 }
    let (a, b) = pair
    let g = |v| { let w = v }
    let s = \"{ not a block }\" // { comment }
    /* { } */
    let t = '{'
}
";
        let spans = block_spans(src);
        let p = decl_pos_on_line(src, 2, "x").expect("应找到 x");
        let let_pos = src.find("let x = 2i64").expect("源码应有 let x = 2i64");
        assert!(
            p > let_pos,
            "应取 let 后的 x 声明位置（实际 {p}，let x 在 {let_pos}）"
        );
        assert_eq!(
            innermost_block_end(&spans, p),
            Some(2),
            "同行开闭块 → 结束行 2"
        );
        let pa = decl_pos_on_line(src, 3, "a").expect("应找到 a");
        let pb = decl_pos_on_line(src, 3, "b").expect("应找到 b");
        assert_eq!(innermost_block_end(&spans, pa), Some(8));
        assert_eq!(innermost_block_end(&spans, pb), Some(8));
        // g 在闭包块之前 → main；w 在闭包块内 → 闭包块结束行 4；不把 g 吞进闭包块。
        let pg = decl_pos_on_line(src, 4, "g").expect("应找到 g");
        let pw = decl_pos_on_line(src, 4, "w").expect("应找到 w");
        assert_eq!(innermost_block_end(&spans, pg), Some(8));
        assert_eq!(innermost_block_end(&spans, pw), Some(4));
        assert_eq!(
            spans.len(),
            3,
            "花括号块数应为 3（main/单行 if/闭包），实际：{spans:?}"
        );
        assert!(
            decl_pos_on_line(src, 1, "x").is_none(),
            "fn main() 行没有 x → None（回退按行启发式）"
        );
    }

    /// GL-11e：`parse_globals` —— 只收带 `DW_OP_addr` 的 `DW_TAG_variable`（CU 级全局/静态）；函数内
    /// `DW_OP_fbreg` 局部、类型 DIE、无地址变量均不进 Globals；保持出现顺序/名字/地址/类型。
    #[test]
    fn parses_global_variables_from_debug_info() {
        let dump = "\
0x0000000b: DW_TAG_compile_unit
              DW_AT_name\t(\"globals.man\")
0x0000002a:   DW_TAG_variable
                DW_AT_name\t(\"G\")
                DW_AT_decl_file\t(\".\\globals.man\")
                DW_AT_decl_line\t(6)
                DW_AT_type\t(0x00000045 \"i64\")
                DW_AT_location\t(DW_OP_addr 0x140075000)
0x0000003f:   DW_TAG_variable
                DW_AT_name\t(\"COUNT\")
                DW_AT_decl_file\t(\".\\globals.man\")
                DW_AT_decl_line\t(7)
                DW_AT_type\t(0x000000b4 \"u32\")
                DW_AT_location\t(DW_OP_addr 0x140062000)
0x0000004a:   DW_TAG_variable
                DW_AT_name\t(\"P\")
                DW_AT_decl_file\t(\".\\globals.man\")
                DW_AT_decl_line\t(8)
                DW_AT_type\t(0x0000002a \"Pair\")
                DW_AT_location\t(DW_OP_addr 0x140075008)
0x00000054:   DW_TAG_subprogram
                DW_AT_name\t(\"main\")
0x00000063:     DW_TAG_variable
                  DW_AT_location\t(DW_OP_fbreg +40)
                  DW_AT_name\t(\"y\")
                  DW_AT_type\t(0x00000045 \"i64\")
0x00000070:   DW_TAG_base_type
                DW_AT_name\t(\"i64\")
";
        let globals = parse_globals(dump);
        assert_eq!(
            globals.len(),
            3,
            "应只解析 3 个 DW_OP_addr 全局：{globals:?}"
        );
        assert_eq!(
            (
                globals[0].name.as_str(),
                globals[0].addr,
                globals[0].ty.as_str()
            ),
            ("G", 0x140075000, "i64")
        );
        assert_eq!(
            (
                globals[1].name.as_str(),
                globals[1].addr,
                globals[1].ty.as_str()
            ),
            ("COUNT", 0x140062000, "u32")
        );
        assert_eq!(
            (
                globals[2].name.as_str(),
                globals[2].addr,
                globals[2].ty.as_str()
            ),
            ("P", 0x140075008, "Pair")
        );
        assert!(
            globals.iter().all(|g| g.name != "y"),
            "函数内 DW_OP_fbreg 局部 y 不应进 Globals"
        );
        assert!(globals.iter().all(|g| g.name != "i64"), "类型 DIE 不是变量");
        // GL-11e（ISS-06 ②b）：DW_AT_decl_line/DW_AT_decl_file 进 GlobalVar（1 基行；file 原样）。
        assert_eq!(
            (
                globals[0].decl_line,
                globals[0].decl_file.as_deref(),
                globals[1].decl_line,
                globals[2].decl_line
            ),
            (Some(6), Some(".\\globals.man"), Some(7), Some(8)),
            "G/COUNT/P 声明行/文件应解析：{globals:?}"
        );
        assert!(
            globals.iter().all(|g| g.decl_location_ref == 0),
            "parse_globals 不分配 declarationLocationReference（载入后由 Adapter 分配）"
        );
    }
}
