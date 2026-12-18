# GAP-25 conformance 扩面到 226 例（2026-12-18，第 229 轮）

> 第 223–228 轮新增了 `Vec` 下标/`&Vec` 下标/owned 元素所有权/`vec_insert`/`vec_remove`/DAP 指针链；
> 但 GAP-25 的常驻 conformance 矩阵上次扩面在第 164 轮（100 正 + 111 负），新能力没有进入
> “五优化级 stdout/退出码一致”与“负例必须报预期诊断码”的常驻回归。本轮补上：**+8 正例、+7 负例 → 226 例**。
> GAP-25 **仍未关闭**（不是“收尾完成”）；这是扩面/加证据。

## 1. 规模与分组

- 正例 **108**（核心 47 = 原 39 + 本轮 8；`extra_a` 31；`extra_b` 30）；负例 **118**（核心 41 = 原 34 + 本轮 7；`extra` 77）；合计 **226**。
- 五优化级：正例每个 `-O0/-O1/-O2/-O3/-Os` 各跑一次，stdout 与期望完全一致、退出码 0、五档两两相同；负例 `--check` 必须失败且 stderr 含预期诊断码。
- 分组（`docs/l9.5/conformance-groups.json`，9 类前缀税则）：`226/226`，`min_total_met=True`；计数 `capability=10 concurrency=39 borrow=20 abi=4 pattern=6 control=23 aggregate=49 tooling=19 type=56`。
- 报告：`positive=108 negative=118`、`conformance_groups: total=226 expected=226 min_total_met=True`。

## 2. 本轮新增正例（8，全部 `vec_*` → aggregate 类）

| 名称 | 覆盖 | 期望 stdout |
|---|---|---|
| `vec_index_rw` | `v[i]` 读（动态 `usize`）+ `v[2]=7` 写 + `v[0]` 读 | `37`（20+7+10） |
| `vec_ref_index` | `fn sum(v: &Vec<i64>)` 读 `v[0]/v[1]`；`fn bump(v: &mut Vec<i64>)` 写 `v[0]=10`、`v[1]+=5`；调用方可见 | `20`（3+10+7） |
| `vec_insert_remove_copy` | push 1,3 → `insert(1,2)` → `remove(1)=2`、`remove(0)=1`、`vec_get(0)=3` | `213` |
| `vec_insert_remove_owned` | `Vec<String>` push bb,dd → `insert(1,"cc")` → remove 三次（bb/cc/dd）+ `vec_len`=0 | `6`（2+2+2+0） |
| `vec_insert_growth` | `while` 8 次 `vec_insert(v,0,i)`（触发倍增）+ `while j < vec_len(v)` 用 `v[j]` 求和 | `28` |
| `vec_clear_owned_free` | `Vec<String>` push 2 → `vec_clear`（len 0）→ push "z"（len 1）→ `unsafe { vec_free(v) }` | `0 1` |
| `vec_set_owned` | `Vec<String>` aaa/bb → `vec_set(0,"longer")`（析构旧 aaa）→ `vec_pop` 两次（bb 2、longer 6） | `26` |
| `vec_insert_str_coerce` | `Vec<&str>`：`vec_insert(v,1,&c)` 隐式 `&String`→`&str`；pop 三次长度和（bb 2 + cccc 4 + aaa 3） | `9` |

## 3. 本轮新增负例（7）

| 名称 | 期望诊断码 | 覆盖 |
|---|---|---|
| `vec_get_owned` | `E-UNSUPPORTED` | `Vec<String>` 的 `vec_get`（第 225 轮双 free 修复） |
| `vec_index_owned` | `E-UNSUPPORTED` | `Vec<String>` 的 `v[0]`（223 仅 Copy 元素） |
| `vec_index_bad_index` | `E-UNSUPPORTED` | `Vec<i64>` 用 `i64` 下标（须 `usize`） |
| `vec_insert_immut` | `E-TYPE-MISMATCH` | 不可变 `Vec` 的 `vec_insert` |
| `vec_remove_bad_index` | `E-TYPE-MISMATCH` | `vec_remove` 的 `i64` 下标 |
| `cs_vec_insert_effect` | `E-CS-EFFECT` | CS 内 `vec_insert`（可能分配；`vec_remove` 允许） |
| `use_after_vec_insert` | `E-USE-AFTER-MOVE` | `vec_insert` 后源 owned 值不可再用 |

分类：前 5 个 `vec_*` → aggregate（+5）；`cs_vec_insert_effect` → concurrency（+1）；`use_after_vec_insert` → borrow（+1）。

## 4. 本地门 / 报告 / CI

- **本地门**：exit 0 / **1297** / 93 行 / 诊断码 99 / 全门 **353.6s**（含 Linux musl 交叉 check）；conformance 13 / 63.98s（226 例 × 五档 + 差异/确定性/多目标/QEMU）；探针 8 / 2.60s；DAP 28 / 6.23s；test_cmd 14 / 4.31s；checks 335 + 1 ignored / 159.01s；**门后孤儿 0**。
- **报告**：首跑（`efa199d`）13 / 62.4s / 探针 2.85s / wall 67.21s / positive=108 negative=118 / groups 226/226；**收口重跑（`223ca65`）13 / 63.09s / 探针 3.1s / wall 69.36s** / groups 226/226；见 `docs/l9.5/conformance-report.json`。
- **CI/release**：`223ca65` → release run `50225372188` **success**（`dev-latest` Linux full **173,537,328 B**，digest `sha256:0e69fd1b...` 与 `SHA256SUMS-linux` 一致）；CI run `50225372008` **success**（Windows 1297 项全过 + Ubuntu 绿）。
- 测试函数数不变（conformance 13；全仓 1297）；`docs/l9.5/conformance-groups.json` 说明由 211 更新为 226；`gap-25` 计划表补“第 229 轮扩面”行。

## 5. 仍没做（不假装）

- **GAP-25 未关闭**：parser 完整等价性、Linux 全量测试（OQ-U-01 仍 Windows oracle）、真机、独立评审、H2 长跑扩量、跨架构运行（仅 aarch64/riscv64/riscv32 QEMU smoke）等仍缺；
- 负例只查诊断码包含，不查完整消息/位置；正例不覆盖 trap/panic 路径（如 Vec 越界、OOM、`assert_eq` 失败消息）——这些由 `checks.rs` 单测覆盖；
- 新增正例未覆盖 `&&Vec<T>`/`Vec` 切片/`vec_iter`/`vec_reserve`（功能未实现，不写假正例）；conformance 不含 DAP（DAP 在 `tests/dap.rs` 28 个端到端）；
- 其它待修（DAP 复合表达式、`lanc test` 参数化/跨文件 fixture、聚合 `==`、`&mut str`、P0 GAP-03/07/25、GL-11、Windows 资产）不变；**Gate-L 未过、无发布**。
