# B18-R26（B18 第二十六轮；GAP-25 / GL-11j 批 153）——**HashMap 排序/去重/Top-K（词频/众数/键排序/两数和/最长连续序列）4 O 级**（9 形状：D1、D2、D3、D4、D5、D6、D7、D8、D9）；`miscompile_probes` 170/170；tests 2096；B18 26/40——2026-12-29

> **状态（B18-R26，2026-12-29）**：**B18 第二十六轮**（Lead D431 派 `b18-mainline` 接 B17 40/40；唯一 core writer）；**B17 40/40 收口 `cfc68bc3`（D430；clean 0/40；tests 2070；miscompile 144/144）**；**B17 CI 37/37 runs 全绿（att1 R11/R12/R22 保留、att2 success）；B17 clean 仍 0/40（全量门未跑）**；**B18 CI：success 14 轮（R5–R17、R19）；R1–R4 failure @ Format 保留；R18、R20–R25 in_progress；R26 queued**；**P-462：B17-R35 已修 l-mir + V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）**；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；**IR-83 [P0] OPEN**；**GL-07 CLOSED（F1）**；**GL-04a/GL-04c 🟡**；**§9-7 未完成 → M1 未达退出标准**；无付费；无发布；P0 不 waiver；L2；1.0 未完成；不预判 v57。

## 1. 本轮增量（GAP-25/GL-11j 批 153：HashMap 排序/去重/Top-K（词频/众数/键排序/两数和/最长连续序列））
- **新探针目录 `docs/l9.5/p36-rust-diff-probes/b18r26/`**（9 `.man` + README）；新测试 `miscompile_probes::b18_r26_hashmap_algorithms_opt_levels`（每形 4 O 级，stderr 空，exit code=返回值低 8 位）：
  | 用例 | 说明 | run |
  |---|---|---|
  | D1_word_count | 词频 [1,2,1,3,2,1]：c1*10+c3 | **31** |
  | D2_dedup | HashMap 去重（len 前后比较）→ 4 | **4** |
  | D3_max_freq | 最大频次（3 出现 3 次） | **3** |
  | D4_majority | 众数 1（4 次）→ bk*10+bc | **14** |
  | D5_top2_sum | Top-2 键和（3+1）→ 4 | **4** |
  | D6_sort_keys | 键集 Vec + vec_sort：ks0*10+ks4=1*10+5 | **15** |
  | D7_char_freq | 字符频次（`char as i64` 键；a=5） | **5** |
  | D8_two_sum_hash | 两数和哈希（2+7=9）→ i*10+j=0*10+1 | **1** |
  | D9_longest_consecutive | 最长连续序列 [100,4,200,1,3,2] → 4 | **4** |
- **可用**：`HashMap<i64,i64>`：`hashmap_insert`/`hashmap_get`/`hashmap_contains`/`hashmap_len`/`hashmap_keys`/`hashmap_values`/`hashmap_remove`；**`hashmap_contains(m,k)` 先判存在再 `get`**（`hashmap_get` 缺键 = panic，旧已知）；去重：`hashmap_len` 前后比较；Top-2：keys 遍历 + best/second；键集 `Vec<i64>` + `vec_sort`；`char as i64` 作 HashMap 键（HashMap 仅支持 i64,i64）；`char as i64` 可用；两数和哈希（存 index+1 避开 0 哨兵）；最长连续序列（contains 邻居 + 扩张）
- **注意**：**`hashmap_get` 缺键 = panic（旧已知）** → 首版 5 形全 O 级 timeout；必须 `hashmap_contains` 或保证键存在；**`HashMap` 仅支持 `<i64,i64>`**（char 键 → E-UNSUPPORTED；`char as i64` 作键可行）；键序不保证（本批对 keys 显式 `vec_sort`；Top-2 只依赖计数，与键序无关）
- **⚠ R26 观察（已知边界，非错编译）**：首版 `hashmap_get(m, x)` 对未插入键 → runtime panic（panic_handler loop）→ 4 O 级 timeout；改用 `hashmap_contains` 后全部一致。另 `HashMap<char,i64>` → **E-UNSUPPORTED**（仅 `<i64,i64>`）；`char as i64` 可作 i64 键。
- **fmt**：`cargo fmt` 后 `cargo fmt --check` 0。
- **测试/静态**：`cargo test -p lanc --test miscompile_probes b18_r26` → 1 passed（169 filtered out）；`cargo clippy --all-targets -- -D warnings` 0；`scripts/contract-bi.ps1 -CheckOnly` PASS（`58cd568f…` 未变）；`scripts/evidence-counts.ps1 -Update` → 131/2100/6/2094/2096。
- **矩阵**：JSON `summary.r224` + MD `批 153`；**行数 129 不变**；**`miscompile_probes` **170/170**（169→170）（新测试 1 passed；`--list` 计数 170）；tests 2095→**2096**；evidence OK（**131/2100/6/2094/2096**）；clippy **0**；contract-bi **PASS**（sha `58cd568f…` 未变）；borrow 179；R-12 11/11。

## 2. CI / 门 / 锁（本轮查询，带读数时间）
- **读数**：`local 02:26–02:28`（Asia/Shanghai）。
- **B18 CI**：**success 14 轮（R5–R17、R19）**（R17/R19 本轮新 success；R18 windows 慢 runner）；R1–R4 failure @ Format 保留；**R18、R20–R25 in_progress**；R26 提交后 queued。
- **B17 CI**：**37/37 runs success（全绿）**（att1 failure 保留 R11/R12/R22、att2 success；R2/R4 无独立 run；R40 skip）；**B17 clean 仍 0/40**（全量门未跑）→ 不称 clean。
- **其他**：B16 6/6 success；B15 success 33 轮；B13 产品轮 32/32 success；Lead docs 提交 `8093565b` run 52339743922 success（非 B18）。
- **锁/全量门**：`ai-write.lock` 存在（目录；旧句柄被占；D407 不回收）→ **全量门未跑**；B14 0/40、B15 0/40、B16 0/6、B17 0/40、B18 0/26；不称 clean。
- **并行 Lead**：唯一 core writer `b18-mainline`；`设计文档/19` Lead 决策不改；D398 待用户；不关 GL-01/GL-10；不改 B17 终稿历史。

## 3. 未做 / 边界
- **B18 CI 记录**：success 14 轮（R5–R17、R19）；R1–R4 failure @ Format 保留；R18、R20–R25 in_progress；R26 queued；R5 起 push 前 `cargo fmt --check` 0；**B18 0/26 clean**。
- **R26 观察**：`hashmap_get` 缺键 = panic（旧已知）；`HashMap` 仅 `<i64,i64>`（char 键 E-UNSUPPORTED）；`char as i64` 可作 i64 键——非错编译，已记 limits。
- P-462：B17-R35 已修 l-mir+V1–V7（`c2f4d960`）；D434：task-175 verify + task-176 accepted（FIXED 限定；不关 P-462/IR-83；未 waiver）；B18 不重开 P0/IR；本轮未重跑 V1–V7。
- GL-04c M1：§9-7 verify + independent + 全量门 + CI 4/4 未完成 → M1 未达退出标准；不关闭 GL-04c。
- 批 153 边界：HashMap 排序/去重/Top-K（词频/众数/键排序/字符频次/两数和/最长连续）；未新增语言特性。
- 全量门未跑 → **B18 不称 clean**；IR-83 OPEN；不关闭 GL-04c；不称安全/多核；不新开 IR/P0；不预判 v57。

## 4. 边界/记录
- 本轮为**测试/探针轮**；改动：`crates/lanc/tests/miscompile_probes.rs`（新 `b18_r26_hashmap_algorithms_opt_levels`）、`docs/l9.5/p36-rust-diff-probes/b18r26/`（9 `.man` + README）、矩阵（r224/批 153）、B18 台账、报告、P-518、21 §753、17/三环、AGENTS/HANDOFF/manifest/evidence；单次推送（含测试）；D363/D365；D367 public 免费；BI 未变（CheckOnly PASS）；**未改 `设计文档/19` Lead 决策记录**。
- 本轮 `--only` 显式列表**含全部 9 个 `.man` + README**（`git show --stat` 核）。
- 不动 IR-83（OPEN）；矩阵行 129 不变；borrow 179（B17 终稿计数，未变，未重跑）；R-12 11/11 引自 D433/task-175 重跑（当前 sha `A663570B97F1AF14`；B17 终稿 `AADCC…` 为旧值；本轮未重跑）。
- **下一步（B18-R27+）**：GL-11j 批 154+（进制转换/大数 i64 算法）；跟踪 B18-R18–R26 CI；R30 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B18 40/40 后停手报 Lead（不自行开 B19）**。
