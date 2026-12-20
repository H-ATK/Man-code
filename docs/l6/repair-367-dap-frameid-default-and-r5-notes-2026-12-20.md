# 待修专项第 367 轮：DAP `frameId` 0/负数/缺省 → 当前帧默认语义（`dap` 101→102）+ R5 落盘见闻 + 全量 dap 后 16 个临时目录泄漏清理（2026-12-20）

> 修复 AI 新窗口（用户 2026-12-20 “继续。每轮结束后自动下一轮。直接开40轮”：额度 200→240（+40），窗口 40 轮：342–381）。
> 轮次：第 367 轮 = 项目 **225/240**（窗口 26/40）。
> 范围：`crates/lanc/tests/dap.rs`（+1 端到端；提交 `31108e3`）；不改产品代码。

## A. DAP `frameId` 默认语义（`dap` 101→**102**）

`dap_frame_id_zero_negative_and_missing_default_to_current_frame`（3 帧 inner/outer/main，停 inner `let y` 行；x=10，a=5）：
- `evaluate`：`frameId=0` / `-7` / 缺省 → 当前帧 `x`=10；`$rip` 同（当前帧可用）；对照 `frameId=2` → 调用者 `a`=5；
- `scopes`：`frameId=0` / `-3` / 缺省 → 当前帧 `Locals` ref=2 + `Registers` ref=1；`frameId=2` → 调用者 `Locals` ref=102；
- `variables`：ref=2 含当前帧 `x` 且不含调用者 `a`；ref=102 含调用者 `a`/`b`；
- `continue` → `exited exitCode=11`。
- **意义**：源码语义 `.unwrap_or(1).max(1)`——客户端传 0（旧式/1 基混淆）或漏字段时按当前帧处理、不报错/不越界；295 只测了帧 1/2/9。
- **验证**：当前代码 **PASS（1.14s）** → 纯补覆盖、无产品改动；全量 `dap` **102/102**（19.13s）；`cli` 33/33；`bin` 63/63；fmt/clippy 0；`musl` 跨目标 check 0；落盘 `31108e3`（`tests/dap.rs` +174；base `043d5fd`）。

## B. 全量 dap 后 16 个 `man-dap-*` 临时目录泄漏（已清；观察项）

- 本轮全量 dap 跑完发现 `%TEMP%` 残留 **16 个 `man-dap-*-15596`**（pid=该次 dap 测试进程；每个 ~1.2MB，共 ~19MB；mtime 10:03:09 = **364 轮全量 dap** 那次）。
- **无孤儿进程**（核对 `bit/cast/chain/disc/dynparam/dynstorage/edge/enumpl/framescope/free-run/keep/keep-bp-callee/keep-pause/keep-pause-next/keep-pause-stepout/nonascii` 等进程均不存在）→ 目标已退出，仅目录没删掉。
- 已全部清理（`man-dap-*` 归零）。`TempDir::drop` 已有 2s 重试（310 轮）；推测全量并行（102 测试同时起 lanc/LLVM/目标）时 Windows 文件锁/Defender 扫描使删除失败超过 2s；`keep`/`free-run` 类测试结束时目标尚未完全释放 exe 是高风险组。
- **下一步（368）**：给 dap 测试加「启动/结束清扫陈旧 `man-dap-*`（带 mtime 阈值）」或在 keep/free-run 类测试结尾显式等目标退出+杀净；并把 `man-dap-*` 纳入轮末清理核对（本轮已清）。

## C. 主线 R5 落盘（本轮见闻；锁定 10:13:29）

- **R5 代码 `043d5fd`**（GAP-03 第三刀：闭包捕获 owned 值——move 进 env + 体只读 `&T` + env 析构（Fn 可重复）；`&dyn Fn`/`&dyn Trait` data 借用跟踪（悬垂修复）；14 文件 +919/−27；新 `crates/lanc/tests/closure_owned_capture.rs` +502 行 / **3 测试**；设计文档 06/10/17/21/22 + 三环 + KNOWN_PITFALLS + gap 证据）。
- **R5 门**（主线 `5347fba` 收口说明）：尝试 1 失败（09:56–10:03，HEAD `d211c84`：**修复 AI 359 漏 `#[cfg(windows)]` 致 Linux musl check 失败**——与 R5 无关；364 P0 `6ad8b2c` 修复后 musl exit 0）；尝试 2 10:03:25–10:11:37 开跑 `6ad8b2c`+R5、窗内 365/366 仅测试 → 门末 `6dcdf6f`：**exit 0 / 1552 passed / 0 failed / 6 ignored / 127 行 / 492.3s / QUALITY GATE PASSED / 门后孤儿 0**（=基线 1549 + R5 3；cargo workspace 1549 + 2 显式 ignored）；P-51 `cli 33 + lsp 5`；**最终 1554**（=门 1552 + 365 lsp 1 + 366 cli 1）。
- **R5 收口 `5347fba`** 已在本地提交（mainline 持锁 `mainline R5 10:13:29`；尚未 push；origin=31108e3）；本 AI 的 `31108e3`（367 测试）父提交即 `043d5fd`，push 时带上了 R5 代码提交（mainline 收口提交会再 rebase/合并上去；未改/未回滚任何主线内容）。
- **计数**：**当前 1554**（R5 最终）；367 `dap` +1 → **下一门预期 1555**；`dap` **102**、`cli` **33**、`lsp` **5**、`fmt` **7**、`closure_owned_capture` **3**、`test_cmd` 24、`checks` 365/1 ignored、`enum_drop` **3**、bin 63、audit_cap 2、`user_rw_checked` 2；**诊断码 101**。
- **发布**：`6ad8b2c`（364 P0 修）release `50568203442` 仍 `in_progress`（linux 02:09:44 已传；windows 排队）；`4b4515d` release pending；`91c4ae2`/`bb0e099` cancelled；**dev-latest 中间态**（`02:09:44Z`：linux=6ad8b2c；windows/SHA256SUMS=01:57:27=358；3/3 True；5/5 False）→ 下轮核终态；R5 `5347fba` 推送后将再次触发 release。
- **待修 367 回填**：因 mainline R5 收口持锁暂未写入（`Man语言-待修清单.md` 仍 366 状态）；下轮取锁后补 367+368 并更新 R5 已落/计数 1554→1555。
- 口径：**Gate-L 未过、无发布**。
