# Man 语言开发 · 滚动交接清单（每轮结束覆盖本文件）

> **规则：每轮结束都必须把“当前进行到哪一步 / 下一步做什么”直接覆盖写入本文件（不保留旧内容）。**
> 本文件是滚动摘要；数字与门禁以 `HANDOFF.md` + `status/manifest.json` 为准。
> 当前更新：**2026-12-19 主线 40 轮 · R1/40（GL-11a 常量表达式运算）**：提交 `c0b6087`；官方门 **1353 / 503.8s / 门后孤儿 0**；下一轮 R2 自动开始。40 轮台账：`docs/l9.5/mainline-40-rounds-2026-12-19.md`。HANDOFF 只保留当前（旧稿归档 `Man本地文件\HANDOFF-archive-20261219.md`）。
> 文件名：`C:\Users\20823\Desktop\Man交接清单.md`（镜像 `workspace/planning/Man交接清单.md`；已加入 `workspace/restore/workspace-manifest.json`）。
> **双 AI 协作（用户 2026-12-19；`Man语言-待修清单.md` 顶部「双 AI 简化规则」+ `AGENTS.md`）**：同仓库/同路径、**不拆 worktree、不新建交接文件**；**主线 AI 把“需要修”的功能直接写进 `Man语言-待修清单.md` 原位置**（写前抢 `C:\Users\20823\Desktop\Man本地文件\ai-write.lock` 目录锁 → 重读 → 改 → 原子写 → 释放）；修复 AI 直接读、认领、修复、删除；**主线自己继续的留 evidence**；共享文件/提交/全量门同一时间只一个 AI；禁 `git add -A`、WIP 未清零禁 `github-sync.ps1`。

## 一、当前进行到哪一步

- **主线 40 轮（用户 2026-12-19：“继续。每轮结束后自动下一轮。直接开40轮”）**：当前 **R1/40**（完成状态/提交见下）。
  - **R1：GL-11a 常量表达式运算**：整数 `+ - * / % & | ^ << >>` 与比较、一元 `-`（按位宽回绕）；`bool` `&&`/`||` 短路、`!`、`==`/`!=`；`char` 码点比较；溢出/无符号下溢/除零/`MIN÷-1`/移位越界 → 编译期 `E-UNSUPPORTED`；常量运算可用于 `const`/`static`/数组/结构体/重复初值、`const` 引用链与读取。浮点常量运算/`as` 转换留 R2。
  - 测试：新 `crates/lanc/tests/const_eval_ops.rs` **3 项** + `const_static.rs` 6 + `const_static_repair.rs` 5 = **14/14**；`checks` 363 等不变；诊断码 **99** 不变；无新关键字/属性/BI/EBNF。
  - 全量：`1348 → 1353`（修复 AI 267 的 dap/bin +2；R1 +3；官方门结果/CI/孤儿见下与 21 §251）。
  - 证据：`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`、21 §251、台账；门/CI/孤儿：**官方门 exit 0 / 1353 passed / 0 failed / 6 ignored / 96 行 / 503.8s / 门后孤儿 0**（fmt/clippy/Linux musl 过；QEMU boot smoke 1 + H1 fuzz 1；首跑 1351 但 clippy 失败——`eval_const_binary` 8 参数 > 7，已修重跑）；**CI 推送后触发（pending；R2 回填）**。
  - 提交：**`c0b6087`**（feature/docs；状态提交紧随其后）。
- **修复支线（均已提交，main）**：
  - **266 `94f56a6`**：GL-11a 首刀遗留 3 项——二元/一元纯字面量期望类型传播；`static`/`const` 初值 `infer None` 兜底 `E-TYPE-MISMATCH`（零初始化指针/原子/浮点放行）；未读 `const` 声明处常量性校验 + 读取去重；新 `const_static_repair.rs` 5 项；`1343→1348`。
  - **267 `d1e5128`**：DAP `evaluate` 的 `as` 转换（整数截断/符号扩展、整数↔浮点、bool/char→整数；`as char`/`as bool`/指针等拒绝）；`dap 34→35`、`bin 单测 55→56`；`+2 → 1350`。
  - 修复 AI 下一轮继续待修（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口等）。
- **待修清单**：GL-11a 首刀遗留 3 项已由修复 AI 266 修完；主线继续项（浮点常量运算/`as`/数组长度/嵌套聚合读/枚举/字符串/指针/const fn/fuel/const 泛型/位域/编译期断言）留 evidence，**不写待修清单**。镜像与桌面一致（`sync-workspace -Check` 通过）。
- **当前工作树**：主线 R1 已提交（`c0b6087` + 状态提交）；工作树干净；修复 AI 267 已提交；无 worktree、无 `feature/gate-l` 分支。
- **边界**：**Gate-L 未过、无发布**；剩余 P0 = GAP-03/07/25；GAP-28 🟡 部分。

## 二、下一步

- **主线 AI（自动下一轮）**：**R2/40**——浮点常量运算/比较/负号（f32/f64 精度、`fneg`、IEEE/NaN）+ `as` 常量转换（整数截断/符号扩展、char↔int、bool↔int、float↔int；先核对 `cast_allowed` 与运行期语义）；之后 R3 `const` 作数组长度；按台账 40 轮计划推进（GL-11a 收尾 → P0 GAP-03/07/25 → GL-11b → GL-11c → GL-11d/GL-11f–k → GL-08/09/10/手册/契约）。
- **修复 AI**：继续待修清单（DAP 剩余、`lanc test` 剩余、Vec/String 小缺口、rpm/CI/§18.8 等）；只修支线，不碰主线 core。
- **Lead/用户**：合并/统一门以 GitHub 为准；对外只写“开发中 / Gate-L 未过 / 未发布”。
- **注意**：同一时间只一个全量门；跑前看进程（修复 AI 可能在构建/定向测试）。

## 三、本轮（主线 R1）新增/改动文件

- 代码：`crates/l-mir/src/lower.rs`（常量运算求值 `eval_const_unary`/`eval_const_binary`/`eval_const_compare`/`const_int_binop` 等）。
- 测试：`crates/lanc/tests/const_eval_ops.rs`（新，3 项）；`const_static.rs`（旧“算术/负号不支持”负例→浮点/`as` R2 边界）；`const_static_repair.rs`（R266 的算术边界断言按 R1 新能力更新）。
- 文档：`docs/l9.5/gl-11a-const-eval-ops-2026-12-19.md`（新）、`docs/l9.5/mainline-40-rounds-2026-12-19.md`（新台账）、`docs/l9.5/gl-11a-const-static-2026-12-19.md`（§6.2 更新）；设计文档 05/08/17/21/22、三环、手册 §2.7（+桌面 HTML）；`HANDOFF.md`、`status/manifest.json`、`workspace/` 镜像。
- 修复 AI 本时段：266 `94f56a6`、267 `d1e5128`（不属本轮主线文件）。
