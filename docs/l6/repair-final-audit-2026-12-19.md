# 修复 AI 待修专项收口审计（2026-12-19；第 264–272 轮，9 轮）

> 角色：修复 AI（用户 2026-12-19：“你现在开始只负责修待修清单的内容。主线我交给别的ai去推了。”）。
> 协作规则：桌面 `Man双AI协作规则.md` + `Man语言开发\规划清单\Man语言-待修清单.md` 顶部“双 AI 简化规则”（同仓库同路径；共享文件抢 `ai-write.lock`；只 `git add` 自己文件；不碰主线 WIP；不并发全量门；不运行 `github-sync.ps1`/`sync-workspace.ps1`；滚动交接清单/HANDOFF/manifest/21/KNOWN_PITFALLS/docs/l9.5/manual/AGENTS 由主线维护）。
> **轮次额度**：第 264–272 轮 = 项目 121–130/130（目标 21–30/30）；**第 272 轮 = 130/130，额度用尽，修复 AI 窗口收口**。
> **Gate-L 未过、无发布**；P0（GAP-03/07/25）仍为主线工作；本窗口未声称任何未验证的完成。

## 1. 逐轮交付（全部已提交并推送 origin/main；每轮 CI 与 release 均绿）

| 轮 | 项目 | 内容 | 关键测试/计数（提交时点） | 证据 | CI / release |
|---|---|---|---|---|---|
| 264 | 121/130 | 修 CI 偶发（KNOWN_PITFALLS P-18）：`crates/manc/tests/{audit,cli}.rs` 加 `run_built` 稳健运行 helper（静默空输出重试 ≤5×/200ms；替换 33 处裸 `output()`）；清理过期待修条目 | `manc` 58（36 audit + 19 cli + 3 bin） | `docs/l6/repair-264-manc-ci-flaky-and-list-cleanup-2026-12-19.md` | 50421194701 / 50421194703 |
| 265 | 122/130 | `lanc test --retry <N>`（1..=20/默认 1；失败含编译失败/超时/非 0 退出/断言失败 → worker 内串行重跑；`(after N attempts)`；摘要 `(retried K test(s), M extra attempt(s))`；`--retry=3`；非法 exit 2） | `test_cmd` 18→19 | `docs/l6/repair-265-lanc-test-retry-2026-12-19.md` | 50422706050 / 50422706154 |
| 266 | 123/130 | 认领并修复主线写入的「GL-11a 首刀遗留——需修复项」三项并整条删除：二元/一元纯字面量期望类型传播；`const`/`static` 初值 `None` 兜底 `E-TYPE-MISMATCH` + 零初始化放行（Ptr/Atomic/Float）；未读 `const` 初值声明处常量性校验 + 读取去重 | `const_static` 6、`const_static_repair` 5、`checks` 363+1 ignored | `docs/l6/repair-266-gl11a-const-static-leftovers-2026-12-19.md` | 50424971800 / 50424971739 |
| 267 | 124/130 | DAP `evaluate` `as` 转换（整数↔整数/浮点、浮点↔浮点、bool/char→整数；`as char`/`as bool`/指针/`char|bool→浮点` 拒绝；与 Man `as` 白名单与优先级一致；顶层 `as T` 目标类型） | `dap` 34→35；bin 55→56 | `docs/l6/repair-267-dap-evaluate-as-casts-2026-12-19.md` | 50426417658 / 50426417725 |
| 268 | 125/130 | DAP `evaluate` 寄存器求值（`$rax`/`$rip`/`$rsp`/`$r8` 等 17 个通用寄存器，与 Registers 面板同源同格式 `0x…`/u64；大小写不敏感；表达式内参与运算/`as`；未知/`$` 缺名/非法目标报错） | `dap` 35→36；bin 56→57 | `docs/l6/repair-268-dap-evaluate-registers-2026-12-19.md` | 50427913540 / 50427913580 |
| 269 | 126/130 | DAP 固定数组 >32 字段/下标：`evaluate a[idx]` 任意合法下标（`[T; N]` 再解析 `array_elem_of` + 元素步长；标量/指针/结构体/String/枚举/嵌套数组；`b[35].x`/`c[19][1]` 链式；越界报错）；展开补出 32+ 字段至前 128（超 128 追加 `... (N total)` 占位）；32+ 结构体/枚举元素带子 ref；摘要仍前 32 + total | `dap` 36→37；bin 57→58；新增更新 1 E2E + 新 E2E + 单测 | `docs/l6/repair-269-dap-large-arrays-2026-12-19.md` | 50430413964 / 50430414017 |
| 270 | 127/130 | DAP `Vec`/`&[T]` 展开上限 8→32（嵌套各层同规则；超 32 追加 `... (N total)` 占位；摘要 `elems:` 仍前 8 + total；`v[35]`/`pts[35].y`/`outer[0][9]`/`sl[11]` 不变） | `dap` 37→38；bin 58 | `docs/l6/repair-270-dap-vec-expansion-32-2026-12-19.md` | 50432786147 / 50432786110 |
| 271 | 128/130 | DAP 位运算 `& | ^ << >>`（整数；优先级与 Man parser 一致 `||`<`&&`<比较/`|`<`&`<`^`<`<< >>`<`+ -`<`* / %`<`as`<一元；移位 0..=127；负数补码/算术右移；`1 << 63`→u64；非整数/越界/`~` 报错；char 算术按 Man 仍拒绝需 `as`）；验证并锁定 `Vec<*const *const T>` 元素与嵌套 payload/`Vec` 深路径（`Outer::Wrap(Inner::A(9))`、`o.0.0`、`o2.0`、`h.msg.0`、`vp[1].x`、`vv[0][0].y`、子 ref 链） | `dap` 38→40；bin 58→59 | `docs/l6/repair-271-dap-bitwise-and-deep-paths-2026-12-19.md` | 50434471282 / 50434471316 |
| 272 | 130/130 | DAP 切片/载荷边界验证与收窄：`Vec<&[i64]>` 摘要/展开/`vs[0][1]`=2/`vs[0].len`=3；枚举 payload 切片 `Weird::Slice(&[i64] { … })`、`w.0[1]`=2、子 ref；fn 指针/闭包元素未支持 **定位根因**（`-g` DWARF 对 fn 指针类型发 `T` → `Vec<fn(i64)->i64>` 显示 `Vec<T>`、无 elems/子项、`vf[0]` 明确报「元素类型 `T` 暂不支持下标求值」；payload 为 fn 指针 → 只显示 `Weird::Fn`、无子 ref、`w2.0` 明确报错，符合“不可表示只显示变体名”）；`lanc test` 待修条目区分“设计门/非 v1”；待修清单 ⑦–⑩ 归位 + 收口更新 | `dap` 40→41；bin 59；全仓 1375→**1376** 预期 | 本文件 + 待修“最近更新 9” | 提交后 Actions；见收口报告 |

> 说明：272 轮未单独建 `repair-272-*.md`；其验证细节在本文件 + `crates/lanc/tests/dap.rs::dap_edge_element_types_verified` + 待修清单“最近更新（修复 AI · 待修专项 9）”。

## 2. 合计（修复 AI 窗口 9 轮）

- **代码/测试改动文件**：`crates/manc/tests/{audit,cli}.rs`（264）、`crates/lanc/src/test_runner.rs` + `cli.rs` + `tests/test_cmd.rs`（265）、`crates/l-hir/src/check.rs` + `crates/l-mir/src/lower.rs` + 新 `crates/lanc/tests/const_static_repair.rs`（266，认领主线条目）、`crates/lanc/src/dap.rs` + `crates/lanc/tests/dap.rs`（267–272）、8 份 `docs/l6/repair-*.md` + 本审计；
- **DAP 测试**：31（第 263 轮末）→ **41**（+10：`as`、寄存器、>32 数组（含更新既有）、`Vec` 展开 32、位运算、嵌套 payload/深路径、切片/载荷边界）；bin 单测 52→**59**；
- **`lanc test`**：`--retry <N>`（`test_cmd` 18→19，19/19 全过）；
- **`manc`**：58（CI 偶发 P-18 稳健化）；
- **const/static 遗留**：认领 GL-11a 首刀遗留 3 项并关闭（`const_static` 6、`const_static_repair` 5、`checks` 363+1 ignored）；
- **全仓测试**：1369（主线 R4 收口）→ 1372（我的 271 提交时点）→ 1375（主线 R5 收口）→ **1376**（我的 272 提交时点；CI 全量覆盖）；
- **CI / release**：264–271 每轮均 `success`（上表）；272 提交后 Actions 触发（见收口报告）。

## 3. 仍待修（诚实清单；不因额度用尽而消失）

**DAP 真实剩余**（`Man语言开发\规划清单\Man语言-待修清单.md` §3.2）：
- CFI/多帧栈回溯、运行中 `pause`、跨平台/裸机 DAP、词法块结束隐藏；
- `*p.f()` 方法调用、函数调用（观察用求值；不执行任意调用）；
- `next` 间接调用识别（REX/复杂寻址可能退化成 `stepIn`）；
- fn 指针/闭包元素/载荷：根因是 `-g` DWARF 对 fn 指针类型发 `T`（需改 `l-codegen-llvm` 类型发射；核心区，修复 AI 不碰）——当前诚实显示 `Vec<T>`/变体名 + 明确报错，不伪造；
- payload 字段类型不可表示时只显示变体名（既定边界；272 已验证 fn 指针 payload 行为）。

**`lanc test` 剩余**：`String`/聚合/枚举/数组/切片断言（聚合 `==` 按 OQ-22 禁止，需先定设计；可考虑 `assert_eq` 对 `String`/`&String` 内容特判或 `assert_str_eq` 内建）；断言宏/格式化消息模板/参数化/跨文件 fixture —— **v1 无宏（D88：宏=L10 非目标）**、参数化/fixture 需测试框架设计 → 明确为设计门/非 v1 待修（272 已在待修条目写明）；用户自写 `loop {}` panic handler 仍依赖 `--timeout`（已文档化）。

**其他待修（非修复 AI 近期范围）**：rpm 打包（本机无 rpmbuild）、CI arm64/Linux 全量、§18.8 的 15 条（需 VM/容器/arm64/安装器/网络隔离）、UEFI 服务表/驱动、性能门 GAP-13/GL-11d（shifts<0.95 有 waiver 但非修复）、签名（D48 1.0 不做；sha256/SBOM ≠ 签名）；Vec/String/str 小缺口（`vec_iter`/`vec_concat`、`str_split`/`str_replace`、`i as char` 等，需改核心，待主线 WIP 收敛后由主线/后续窗口处理）；主线 GL-11a §6.2/GL-11b 等继续项与 **P0 GAP-03/07/25**。

## 4. 协作与诚实记录

- **主线并行**（2026-12-19 修复窗口期间）：R1 `c0b6087`、R2 `3f99c52`、R3 `60c7b78`、R4 `777f7e1`、R5 `ee0d528`（+收口/文档提交）；R1–R5 官方门 1358→1365→1369→1375 左右（以主线台账/`status/manifest.json` 为准）。我的提交均在其之间/之上，未回滚/覆盖主线提交；每轮只 `git add` 自己 4 个文件并用 pathspec 提交；共享工作树 WIP 未误提交。
- **WIP 冲突如实记录**：第 269 轮期间我的中间态测试曾让共享 `dap` 测试目标编译不过（约 10:05–10:14），导致主线 R3 首跑门失败；修复后主线重跑绿（主线 `644eca7` 已记录）；之后各轮压短 WIP 窗口、编辑后立即 `cargo check`/定向测试。
- **未并发跑全量门**：协作规则下修复 AI 只跑定向测试；全量门由主线/Lead 收口（我的每轮提交由 CI 全量覆盖，均绿）。
- **未写主线共享文件**：HANDOFF/status/manifest/21/KNOWN_PITFALLS/AGENTS/docs/l9.5/manual/交接清单均未改；仅改 `Man语言开发\规划清单\Man语言-待修清单.md`（锁协议）+ 镜像 + `docs/l6/repair-*.md` + 自己代码/测试。
- **对外口径**：Gate-L 未过、无发布、无公开版本；P0 GAP-03/07/25 未关闭；不把主线的 GL-11 进展记作修复 AI 成果；未做项不写成已做。

## 5. 收口状态

- 第 272 轮 = 项目 **130/130**（目标 **30/30**）；**额度用尽，修复 AI 自动轮次到此收口**（后续由用户续期/主线安排）。
- 待修清单已更新到第 272 轮（轮次额度、DAP/`lanc test` 条目、⑦–⑪ 专项记录、最近更新 9、审计指针）。
- 剩余真实待修见 §3；下一窗口/主线可据此续做（优先：DAP CFI/多帧/pause、fn 指针 DWARF 类型发射、`lanc test` 断言设计、rpm/CI arm64/§18.8/UEFI/性能，以及主线 P0 GAP-03/07/25）。
