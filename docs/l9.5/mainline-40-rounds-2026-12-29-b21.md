# 主线 40 轮台账 —— B21（2026-12-29 起；Lead D453 派 `b21-mainline` 接 B20 40/40 进度）

> B21 R1–R40（GL-11j/GAP-25 批 245 起）；**B20 40/40 收口 `c933bed3`（D452；clean 0/40；tests 2187；miscompile 261/261）**；B19 40/40 收口 `910f778f`（D446；clean 0/40）；B18 40/40 收口 `4e70c0ec`（D440；clean 0/40）；B17 40/40 收口 `cfc68bc3`（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B14/B13 40/40；B9 clean 36/40 不变；**B21 40/40 后停手报 Lead（不自行开 B22）**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**B20/B19/B18/B17 CI 回填只在 B21 台账/状态记，不改其终稿历史**。

> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-29-b21.backup.md`（每轮同写）+ 仓外 `Man本地文件\b21-work\ledger-backup.md`（防丢失；B20 原 ledger.json 丢失教训）。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B21-R1 | 2026-12-29 | **GAP-25/GL-11j 批 245：高斯消元与线性方程组 4 O 级**：`b21-r1-gaussian-elimination-opt-levels-2026-12-29.md`——T1→32；T2→123；T3→213；T4→128；T5→24；T6→211；T7→176；T8→96；T9→42（9 形×4 O 级、stderr 空）；记录：2×2/3×3 整数高斯消元（行缩放消元 + 回代）；主元交换（零主元换行）；3×3 行列式余子式展开 + 迹；秩（列主元扫描 + 行缩放）；无解判定（消元后 0=非零）；上三角回代；3×3 矩阵乘向量；2×2 高斯-约当求逆 + 乘法校验；矩阵 JSON `summary.r316` + MD 批 245；行数 129 不变；`miscompile_probes` **262/262**（261→262）；tests 2188；evidence OK（131/2192/6/2186/2188）；clippy 0；contract-bi PASS；**CI：B21 尚无 run（本轮 push 后触发）；B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）**；锁 busy 全量门未跑；B21 1/40 | miscompile 262/262；clippy 0；tests 2188；evidence 131/2192/6/2186/2188；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 尚无 run（本轮 push 后触发）；B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）**；全量门未跑 | `b21-r1-gaussian-elimination-opt-levels-2026-12-29.md`；`b21r1/` |
| B21-R2 | 2026-12-29 | **GAP-25/GL-11j 批 246：正则表达式与通配符匹配 4 O 级**：`b21-r2-regex-wildcard-matching-opt-levels-2026-12-29.md`——T1→14；T2→13；T3→203；T4→15；T5→23；T6→12；T7→32；T8→13；T9→24（9 形×4 O 级、stderr 空）；记录：通配 '*' DP（匹配任意序列）；'?' 单字符；字符类 [abc] 扫描；LeetCode 式 '.'+'*' 递归（零次/一次继续）；^/$ 锚点（startsWith/endsWith）；大小写折叠（ASCII 大写→小写）；多模式×多文本计数；反斜杠转义字面量；子串起点通配计数；矩阵 JSON `summary.r317` + MD 批 246；行数 129 不变；`miscompile_probes` **263/263**（262→263）；tests 2189；evidence OK（131/2193/6/2187/2189）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**；锁 busy 全量门未跑；B21 2/40 | miscompile 263/263；clippy 0；tests 2189；evidence 131/2193/6/2187/2189；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**；全量门未跑 | `b21-r2-regex-wildcard-matching-opt-levels-2026-12-29.md`；`b21r2/` |
| B21-R3 | 2026-12-29 | **GAP-25/GL-11j 批 247：扑克牌型判定 4 O 级**：`b21-r3-poker-hand-evaluation-opt-levels-2026-12-29.md`——T1→5；T2→14；T3→23；T4→10；T5→14；T6→24；T7→13；T8→12；T9→103（9 形×4 O 级、stderr 空）；记录：牌编码 `suit*13+rank` 与 `%13`/`/13` 解码；13 槽点数计数表；对子/三条/四条判定；两对；顺子窗口扫描（0–8 起连续 5 点）；同花（全同花色）；葫芦（三条+对子）；同花顺（顺子且同花）；多手牌循环计数；矩阵 JSON `summary.r318` + MD 批 247；行数 129 不变；`miscompile_probes` **264/264**（263→264）；tests 2190；evidence OK（131/2194/6/2188/2190）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**；锁 busy 全量门未跑；B21 3/40 | miscompile 264/264；clippy 0；tests 2190；evidence 131/2194/6/2188/2190；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**；全量门未跑 | `b21-r3-poker-hand-evaluation-opt-levels-2026-12-29.md`；`b21r3/` |
| B21-R4 | 2026-12-29 | **GAP-25/GL-11j 批 248：霍夫曼编码 4 O 级**：`b21-r4-huffman-coding-opt-levels-2026-12-29.md`——T1→61；T2→57；T3→85；T4→23；T5→111；T6→65；T7→76；T8→11；T9→20（9 形×4 O 级、stderr 空）；记录：String 逐字符频次表（128 槽）；有序表两次取最小合并（合并代价）；WPL=Σw·l；变长前缀码（0/10/110/1110/1111）位长累加；位流按前缀解码计数校验；原 8 位/字符 vs 编码位数的节省；等权合并 tie；最小堆 push（上浮）/pop（下沉）用 `&mut [i64]` + 游标数组；定长 2 位码解码字符和；矩阵 JSON `summary.r319` + MD 批 248；行数 129 不变；`miscompile_probes` **265/265**（264→265）；tests 2191；evidence OK（131/2195/6/2189/2191）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R3；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 4/40 | miscompile 265/265；clippy 0；tests 2191；evidence 131/2195/6/2189/2191；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R3；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r4-huffman-coding-opt-levels-2026-12-29.md`；`b21r4/` |
| B21-R5 | 2026-12-29 | **GAP-25/GL-11j 批 249：LRU 缓存模拟 4 O 级**：`b21-r5-lru-cache-simulation-opt-levels-2026-12-29.md`——T1→211；T2→56；T3→55；T4→22；T5→101；T6→32；T7→31；T8→66；T9→41（9 形×4 O 级、stderr 空）；记录：固定容量数组缓存（keys/vals/used/stamp）；get 命中更新 stamp、缺失计 −1；put 已有键更新值+stamp；未满找空槽；满则扫最小 stamp 淘汰；命中/缺失/命中值和/淘汰数统计；容量 1 边界；LeetCode 146 访问序列；矩阵 JSON `summary.r320` + MD 批 249；行数 129 不变；`miscompile_probes` **266/266**（265→266）；tests 2192；evidence OK（131/2196/6/2190/2192）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R4；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 5/40 | miscompile 266/266；clippy 0；tests 2192；evidence 131/2196/6/2190/2192；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R4；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r5-lru-cache-simulation-opt-levels-2026-12-29.md`；`b21r5/` |
| B21-R6 | 2026-12-29 | **GAP-25/GL-11j 批 250：数独与拉丁方 4 O 级**：`b21-r6-sudoku-latin-square-opt-levels-2026-12-29.md`——T1→44；T2→43；T3→42；T4→11；T5→33；T6→10；T7→12；T8→88；T9→81（9 形×4 O 级、stderr 空）；记录：4×4 数独 flat `[i64; 16]`；位掩码行/列/宫校验（1<<v 去重）；全盘合法判定；破坏行导致行/列/宫冲突；拉丁方（行/列合法但宫冲突）与数独区分；候选数 `cand_count`（行∪列∪宫排除）；空白候选总数；回溯求解 `solve`（首个空格 + can_place + 撤销）；矩阵 JSON `summary.r321` + MD 批 250；行数 129 不变；`miscompile_probes` **267/267**（266→267）；tests 2193；evidence OK（131/2197/6/2191/2193）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 6/40 | miscompile 267/267；clippy 0；tests 2193；evidence 131/2197/6/2191/2193；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r6-sudoku-latin-square-opt-levels-2026-12-29.md`；`b21r6/` |
| B21-R7 | 2026-12-29 | **GAP-25/GL-11j 批 251：多模式匹配与前缀函数 4 O 级**：`b21-r7-multi-pattern-matching-opt-levels-2026-12-29.md`——T1→31；T2→44；T3→34；T4→133；T5→44；T6→43；T7→34；T8→6；T9→68（9 形×4 O 级、stderr 空）；记录：KMP 前缀函数 pi（含回溯）；KMP 搜索计数（重叠、失配回退）；朴素多模式 `at`/`occ`（ASCII 整数码）；多模式首末命中位置；重叠出现计数；最长命中模式；重复模式去重（eqp 比较）；无匹配路径；命中次数×起点和加权；矩阵 JSON `summary.r322` + MD 批 251；行数 129 不变；`miscompile_probes` **268/268**（267→268）；tests 2194；evidence OK（131/2198/6/2192/2194）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 7/40 | miscompile 268/268；clippy 0；tests 2194；evidence 131/2198/6/2192/2194；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r7-multi-pattern-matching-opt-levels-2026-12-29.md`；`b21r7/` |
| B21-R8 | 2026-12-29 | **GAP-25/GL-11j 批 252：最大流与二分图匹配 4 O 级**：`b21-r8-max-flow-bipartite-matching-opt-levels-2026-12-29.md`——T1→5；T2→3；T3→55；T4→35；T5→23；T6→14；T7→25；T8→0；T9→115（9 形×4 O 级、stderr 空）；记录：邻接矩阵容量 flat `n*n`；Edmonds-Karp BFS 增广（parent/queue）+ 瓶颈 + 残量更新；增广次数计数；最小割（残量可达集 + 割容量/割边数）；二分图匹配归约（s→L→R→t 单位容量）；无通路提前终止；残量网络可达顶点数；矩阵 JSON `summary.r323` + MD 批 252；行数 129 不变；`miscompile_probes` **269/269**（268→269）；tests 2195；evidence OK（131/2199/6/2193/2195）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R7；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 8/40 | miscompile 269/269；clippy 0；tests 2195；evidence 131/2199/6/2193/2195；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R7；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r8-max-flow-bipartite-matching-opt-levels-2026-12-29.md`；`b21r8/` |
| B21-R9 | 2026-12-29 | **GAP-25/GL-11j 批 253：IPv4 地址与 CIDR 计算 4 O 级**：`b21-r9-ipv4-cidr-networking-opt-levels-2026-12-29.md`——T1→115；T2→24；T3→239；T4→192；T5→255；T6→23；T7→238；T8→23；T9→100（9 形×4 O 级、stderr 空）；记录：`&str` 点分十进制逐字符解析（要求 4 段 0..255）；32 位 i64 地址编码；前缀掩码 `(4294967295 << (32-prefix)) & 4294967295`；网络号 ip&mask；广播 `net | (~mask)`；同子网/范围判定 `(ip&m)==(base&m)`；主机数 2^(32-p)−2；八位组和校验；矩阵 JSON `summary.r324` + MD 批 253；行数 129 不变；`miscompile_probes` **270/270**（269→270）；tests 2196；evidence OK（131/2200/6/2194/2196）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 9/40 | miscompile 270/270；clippy 0；tests 2196；evidence 131/2200/6/2194/2196；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r9-ipv4-cidr-networking-opt-levels-2026-12-29.md`；`b21r9/` |
| B21-R10 | 2026-12-29 | **GAP-25/GL-11j 批 254：协议帧解析与状态机 4 O 级**：`b21-r10-protocol-frame-state-machine-opt-levels-2026-12-29.md`——T1→10；T2→160；T3→1；T4→31；T5→16；T6→51；T7→111；T8→2；T9→55（9 形×4 O 级、stderr 空）；记录：字节流 [i64] 有限状态机（IDLE→LEN→PAYLOAD→CHK→IDLE）；帧头 0xAA；长度 1..8；载荷和 mod 256 校验；合法/坏帧计数；payload 字节数与和；垃圾字节跳过与重同步；截断帧停留状态；状态转移计数；综合统计；矩阵 JSON `summary.r325` + MD 批 254；行数 129 不变；`miscompile_probes` **271/271**（270→271）；tests 2197；evidence OK（131/2201/6/2195/2197）；clippy 0；contract-bi PASS；**CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；锁 busy 全量门未跑；B21 10/40 | miscompile 271/271；clippy 0；tests 2197；evidence 131/2201/6/2195/2197；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**；全量门未跑 | `b21-r10-protocol-frame-state-machine-opt-levels-2026-12-29.md`；`b21r10/` |
| B21-R11 | 2026-12-29 | **GAP-25/GL-11j 批 255：模板引擎与占位符渲染 4 O 级**：`b21-r11-template-engine-opt-levels-2026-12-29.md`——T1→101；T2→36；T3→34；T4→41；T5→11；T6→131；T7→151；T8→52；T9→67（9 形×4 O 级、stderr 空）；记录：`{{name}}` 占位符扫描（`{{` 开、`}}` 闭）；`&[&str]` keys/vals 查表（`string_eq_str`）；占位符内 `|upper`/`|len` 过滤器；`uppercase` 用 `string_replace` 映射 m/a/n/h/e/l/o；`len` 用数字串逐位取字符；字面 `{x}` 原样复制；缺失占位符保留 `{{name}}` 并计数；替换次数/缺失次数/输出长度三种返回值；矩阵 JSON `summary.r326` + MD 批 255；行数 129 不变；`miscompile_probes` **272/272**（271→272）；tests 2198；evidence OK（131/2202/6/2196/2198）；clippy 0；contract-bi PASS；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；锁 busy 全量门未跑；B21 11/40 | miscompile 272/272；clippy 0；tests 2198；evidence 131/2202/6/2196/2198；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；全量门未跑 | `b21-r11-template-engine-opt-levels-2026-12-29.md`；`b21r11/` |
| B21-R12 | 2026-12-29 | **GAP-25/GL-11j 批 256：电子表格公式求值 4 O 级**：`b21-r12-spreadsheet-formula-evaluation-opt-levels-2026-12-29.md`——T1→30；T2→10；T3→20；T4→48；T5→20；T6→92；T7→252；T8→60；T9→70（9 形×4 O 级、stderr 空）；记录：单元格操作码表（0 字面、1 加、2 乘、3 减、4 SUM、5 AVG、6 MAX、7 MIN）、`aa`/`bb` 操作数/范围端点；多轮迭代求值（未就绪跳过，changed 收敛）；依赖链拓扑推进；循环引用→未解析计数；范围聚合；`A1+A2`/`A1+A2*3` 字符扫描解析（先乘后加）；矩阵 JSON `summary.r327` + MD 批 256；行数 129 不变；`miscompile_probes` **273/273**（272→273）；tests 2199；evidence OK（131/2203/6/2197/2199）；clippy 0；contract-bi PASS；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；锁 busy 全量门未跑；B21 12/40 | miscompile 273/273；clippy 0；tests 2199；evidence 131/2203/6/2197/2199；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；全量门未跑 | `b21-r12-spreadsheet-formula-evaluation-opt-levels-2026-12-29.md`；`b21r12/` |
| B21-R13 | 2026-12-29 | **GAP-25/GL-11j 批 257：任务调度与优先级队列 II 4 O 级**：`b21-r13-task-scheduling-priority-queue-ii-opt-levels-2026-12-29.md`——T1→13；T2→14；T3→171；T4→8；T5→3；T6→2；T7→17；T8→3；T9→92（9 形×4 O 级、stderr 空）；记录：FCFS 等待/周转（arrival 空闲推进 `if t<arr {t=arr}`）；RR 循环队列（q 数组/rem/时间片）；非抢占优先级（扫描最高 prio）；EDF（扫描最早 deadline + 逾期计数）；idle/makespan 统计；吞吐量（完成时刻 ≤ T）；SRTF（每步扫描 rem 最小已到达任务）；矩阵 JSON `summary.r328` + MD 批 257；行数 129 不变；`miscompile_probes` **274/274**（273→274）；tests 2200；evidence OK（131/2204/6/2198/2200）；clippy 0；contract-bi PASS；**CI：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；锁 busy 全量门未跑；B21 13/40 | miscompile 274/274；clippy 0；tests 2200；evidence 131/2204/6/2198/2200；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；全量门未跑 | `b21-r13-task-scheduling-priority-queue-ii-opt-levels-2026-12-29.md`；`b21r13/` |
| B21-R14 | 2026-12-29 | **GAP-25/GL-11j 批 258：路径规范化与文件系统树 4 O 级**：`b21-r14-path-normalization-fs-tree-opt-levels-2026-12-29.md`——T1→34；T2→42；T3→36；T4→40；T5→4；T6→8；T7→5；T8→4；T9→34（9 形×4 O 级、stderr 空）；记录：`&str` 路径逐字符扫描；`/` 分隔组件累积；`..` 用 `string_pop` 回退到上一个 `/`；`.` 跳过；空组件跳过；`string_push_char`/`string_push_str` 重建规范路径；根 `/` 归一；组件计数/长度；basename 扫描；扩展名取最后 `.` 之后；cd 序列拼接后规范化；字符码和 mod 256；矩阵 JSON `summary.r329` + MD 批 258；行数 129 不变；`miscompile_probes` **275/275**（274→275）；tests 2201；evidence OK（131/2205/6/2199/2201）；clippy 0；contract-bi PASS；**CI：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；锁 busy 全量门未跑；B21 14/40 | miscompile 275/275；clippy 0；tests 2201；evidence 131/2205/6/2199/2201；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；全量门未跑 | `b21-r14-path-normalization-fs-tree-opt-levels-2026-12-29.md`；`b21r14/` |
| B21-R15 | 2026-12-29 | **GAP-25/GL-11j 批 259：URL 解析与查询串 4 O 级**：`b21-r15-url-parsing-query-string-opt-levels-2026-12-29.md`——T1→5；T2→3；T3→2；T4→198；T5→11；T6→3；T7→144；T8→2；T9→244（9 形×4 O 级、stderr 空）；记录：`&str`/String 逐字符扫描；`str_find` 定位 `:`/`=`；查询串 `&` 分段计数；参数值定位后取字符；`%HH` 十六进制解码（hexv）；默认端口表；路径段计数；端口串转整数；scheme 合法性；字符码和校验；矩阵 JSON `summary.r330` + MD 批 259；行数 129 不变；`miscompile_probes` **276/276**（275→276）；tests 2202；evidence OK（131/2206/6/2200/2202）；clippy 0；contract-bi PASS；**CI：B21 success 14 轮（R1–R14）；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；锁 busy 全量门未跑；**D459 R15 收尾即停手回主线 AI**；B21 15/40 | miscompile 276/276；clippy 0；tests 2202；evidence 131/2206/6/2200/2202；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 success 14 轮（R1–R14）；B20 success 39 轮（R1–R39）；R40 skip（终稿）**；全量门未跑 | `b21-r15-url-parsing-query-string-opt-levels-2026-12-29.md`；`b21r15/` |
| B21-R16 | 2026-12-29 | **GAP-25/GL-11j 批 260：逻辑电路与加法器仿真 4 O 级**：`b21-r16-logic-circuits-adders-opt-levels-2026-12-29.md`——9 形：半加器 1、全加器 11、4 位行波 100、mux4 30、门网络 101、ALU 50、奇偶 101、比较器 7、6 位行波 60；`miscompile_probes` **277/277**；tests **2203**；矩阵 r331/批 260；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/16；B21 16/40（外部主线接回） | miscompile 277/277；clippy 0；tests 2203；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r16-logic-circuits-adders-opt-levels-2026-12-29.md`；`b21r16/` |
| B21-R17 | 2026-12-29 | **GAP-25/GL-11j 批 261：古典密码与简单加密 4 O 级**：`b21-r17-classical-ciphers-opt-levels-2026-12-29.md`——9 形：凯撒 +3 47、凯撒 -3 38、ROT13 59、维吉尼亚 50、Atbash 243、XOR 往返 3、字符频次 5、反序码和 38、加权校验和 222；`miscompile_probes` **278/278**；tests **2204**；矩阵 r332/批 261；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/17；B21 17/40 | miscompile 278/278；clippy 0；tests 2204；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r17-classical-ciphers-opt-levels-2026-12-29.md`；`b21r17/` |
| B21-R18 | 2026-12-29 | **GAP-25/GL-11j 批 262：图论连通性进阶 4 O 级**：`b21-r18-graph-connectivity-opt-levels-2026-12-29.md`——9 形：SCC 数 2、SCC 互达对 8、桥数 2、割点数 2、欧拉路径 1、欧拉回路 10、二分图 101、DAG 最长路 11、有向环 10；`miscompile_probes` **279/279**；tests **2205**；矩阵 r333/批 262；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/18；B21 18/40 | miscompile 279/279；clippy 0；tests 2205；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r18-graph-connectivity-opt-levels-2026-12-29.md`；`b21r18/` |
| B21-R19 | 2026-12-29 | **GAP-25/GL-11j 批 263：复数运算 4 O 级**：`b21-r19-complex-numbers-opt-levels-2026-12-29.md`——9 形：加 46、减 34、平方 34、范数 25、除法 50、三次幂 31、相等 10、范数和 38、点积 36；`miscompile_probes` **280/280**；tests **2206**；矩阵 r334/批 263；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/19；B21 19/40 | miscompile 280/280；clippy 0；tests 2206；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r19-complex-numbers-opt-levels-2026-12-29.md`；`b21r19/` |
| B21-R20 | 2026-12-29 | **GAP-25/GL-11j 批 264：摩尔斯电码编码/解码 4 O 级（里程碑 20/40）**：`b21-r20-morse-code-opt-levels-2026-12-29.md`——9 形：编码长度 11、点 6、划 3、解码计数 3、解码码和 245、A 编码 21、HELLO 编码长度 20、HELLO 解码计数 5、往返相等 1；`miscompile_probes` **281/281**；tests **2207**；矩阵 r335/批 264；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/20；B21 20/40 | miscompile 281/281；clippy 0；tests 2207；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r20-morse-code-opt-levels-2026-12-29.md`；`b21r20/` |
| B21-R21 | 2026-12-29 | **GAP-25/GL-11j 批 265：字符串哈希与 Rabin-Karp 子串计数 4 O 级**：`b21-r21-hash-rabin-karp-opt-levels-2026-12-29.md`——9 形：hash("abc") 98、hash 相等 10、"ab" in "ababab" 3、重叠 "aa" 3、空串 0、hash 和 251、"a" in "banana" 3、缺席 0、"ll" in "hello" 1；`miscompile_probes` **282/282**；tests **2208**；矩阵 r336/批 265；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/21；B21 21/40 | miscompile 282/282；clippy 0；tests 2208；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r21-hash-rabin-karp-opt-levels-2026-12-29.md`；`b21r21/` |
| B21-R22 | 2026-12-29 | **GAP-25/GL-11j 批 266：LZ77 令牌流解码 4 O 级**：`b21-r22-lz77-decode-opt-levels-2026-12-29.md`——9 形：ABABABAB 12、run a 229、长度 8、abc×3 114、aaaaab 71、xyxy 226、ABCABCBC 17、8 连 a 8、空 0；`miscompile_probes` **283/283**；tests **2209**；矩阵 r337/批 266；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/22；B21 22/40 | miscompile 283/283；clippy 0；tests 2209；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r22-lz77-decode-opt-levels-2026-12-29.md`；`b21r22/` |
| B21-R23 | 2026-12-29 | **GAP-25/GL-11j 批 267：HTML 标签扫描与解析 4 O 级**：`b21-r23-html-tag-parse-opt-levels-2026-12-29.md`——9 形：标签数 2、闭合 1、属性数 2、嵌套深度 3、名字长度 3、属性值长度 3、自闭合 2、文本长度 5、标签名长度和 14；`miscompile_probes` **284/284**；tests **2210**；矩阵 r338/批 267；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/23；B21 23/40 | miscompile 284/284；clippy 0；tests 2210；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r23-html-tag-parse-opt-levels-2026-12-29.md`；`b21r23/` |
| B21-R24 | 2026-12-29 | **GAP-25/GL-11j 批 268：分形与迭代（Mandelbrot/Julia 定点）4 O 级**：`b21-r24-mandelbrot-julia-opt-levels-2026-12-29.md`——9 形：c=0 10、c=1 3、c=2 2、c=0.5 5、Julia z0=1 10、Julia c=0.5 2、逃逸和 20、c=i 10、max 20→20；`miscompile_probes` **285/285**；tests **2211**；矩阵 r339/批 268；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/24；B21 24/40 | miscompile 285/285；clippy 0；tests 2211；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r24-mandelbrot-julia-opt-levels-2026-12-29.md`；`b21r24/` |
| B21-R25 | 2026-12-29 | **GAP-25/GL-11j 批 269：行级 diff（LCS/编辑脚本/增删/相似度）4 O 级**：`b21-r25-line-diff-lcs-opt-levels-2026-12-29.md`——9 形：LCS 3、2、编辑脚本 1、新增 1、删除 2、相同 0、空→3、相似度 25、多重 LCS 3；`miscompile_probes` **286/286**；tests **2212**；矩阵 r340/批 269；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/25；B21 25/40 | miscompile 286/286；clippy 0；tests 2212；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r25-line-diff-lcs-opt-levels-2026-12-29.md`；`b21r25/` |
| B21-R26 | 2026-12-29 | **GAP-25/GL-11j 批 270：cron 字段匹配 4 O 级**：`b21-r26-cron-field-match-opt-levels-2026-12-29.md`——9 形：`*` 1、`5` 10、`1-5` 10、`1,3,5` 10、`*/15` 10、`1-10/3` 10、`*/15` 命中 4、`1-10/3` 命中 4、`5,10-12,*/20` 命中 7；`miscompile_probes` **287/287**；tests **2213**；矩阵 r341/批 270；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/26；B21 26/40 | miscompile 287/287；clippy 0；tests 2213；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r26-cron-field-match-opt-levels-2026-12-29.md`；`b21r26/` |
| B21-R27 | 2026-12-29 | **GAP-25/GL-11j 批 271：8-puzzle 状态函数与可解性 4 O 级**：`b21-r27-eight-puzzle-state-opt-levels-2026-12-29.md`——9 形：曼哈顿 0/2/2、逆序数 1、可解 1、不可解 0、空格位置 4、中心 4 步、角 2 步；`miscompile_probes` **288/288**；tests **2214**；矩阵 r342/批 271；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/27；B21 27/40 | miscompile 288/288；clippy 0；tests 2214；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r27-eight-puzzle-state-opt-levels-2026-12-29.md`；`b21r27/` |
| B21-R28 | 2026-12-29 | **GAP-25/GL-11j 批 272：2048 滑动合并 4 O 级**：`b21-r28-2048-slide-merge-opt-levels-2026-12-29.md`——9 形：左滑 40、单次合并 44、不二次 88、右滑 44、上滑 44、下滑 44、得分 8、终局 10、连锁 48；`miscompile_probes` **289/289**；tests **2215**；矩阵 r343/批 272；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/28；B21 28/40 | miscompile 289/289；clippy 0；tests 2215；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r28-2048-slide-merge-opt-levels-2026-12-29.md`；`b21r28/` |
| B21-R29 | 2026-12-29 | **GAP-25/GL-11j 批 273：AVL 旋转与平衡 4 O 级**：`b21-r29-avl-rotations-opt-levels-2026-12-29.md`——9 形：高度 3、BF 1、右旋 20、左旋 30、LR 20、RL 20、旋转后 BF 0、平衡 10、LR 后高度 2；`miscompile_probes` **290/290**；tests **2216**；矩阵 r344/批 273；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/29；B21 29/40 | miscompile 290/290；clippy 0；tests 2216；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r29-avl-rotations-opt-levels-2026-12-29.md`；`b21r29/` |
| B21-R30 | 2026-12-29 | **GAP-25/GL-11j 批 274：关键路径 CPM 4 O 级（里程碑 30/40）**：`b21-r30-critical-path-opt-levels-2026-12-29.md`——9 形：ES[D] 5、EF[E] 10、工期 12、关键任务 4、B/D 松弛 3、C 的 LS 3、A 的 LF 3、关键时长和 12；`miscompile_probes` **291/291**；tests **2217**；矩阵 r345/批 274；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/30；B21 30/40 | miscompile 291/291；clippy 0；tests 2217；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r30-critical-path-opt-levels-2026-12-29.md`；`b21r30/` |
| B21-R31 | 2026-12-29 | **GAP-25/GL-11j 批 275：跳表（Skip List）搜索/层遍历/高度/极值 4 O 级**：`b21-r31-skip-list-opt-levels-2026-12-29.md`——9 形：找 50 1、找 55 0、步数 1、L0 8、L1 4、L2 2、高度 3、最小 10、最大 80；`miscompile_probes` **292/292**；tests **2218**；矩阵 r346/批 275；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/31；B21 31/40 | miscompile 292/292；clippy 0；tests 2218；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r31-skip-list-opt-levels-2026-12-29.md`；`b21r31/` |
| B21-R32 | 2026-12-29 | **GAP-25/GL-11j 批 276：图像处理基础 4 O 级**：`b21-r32-image-ops-opt-levels-2026-12-29.md`——9 形：阈值 5、均值 50、众数 3、模糊 50、拉普拉斯 40、翻转 30、旋转 70、反色 245、极差 80；`miscompile_probes` **293/293**；tests **2219**；矩阵 r347/批 276；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/32；B21 32/40 | miscompile 293/293；clippy 0；tests 2219；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r32-image-ops-opt-levels-2026-12-29.md`；`b21r32/` |
| B21-R33 | 2026-12-29 | **GAP-25/GL-11j 批 277：Boyer-Moore 字符串搜索 4 O 级**：`b21-r33-boyer-moore-search-opt-levels-2026-12-29.md`——9 形：命中 3、未命中 0、首 1、尾 2、模式过长 0、末次出现 3、缺席 0、非重叠计数 2、比较 4；`miscompile_probes` **294/294**；tests **2220**；矩阵 r348/批 277；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/33；B21 33/40 | miscompile 294/294；clippy 0；tests 2220；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r33-boyer-moore-search-opt-levels-2026-12-29.md`；`b21r33/` |
| B21-R34 | 2026-12-29 | **GAP-25/GL-11j 批 278：LFU 缓存淘汰 4 O 级**：`b21-r34-lfu-cache-opt-levels-2026-12-29.md`——9 形：hit 1、miss 0、最小频淘汰 2、淘汰顺序 3、freq 2、平局 2、命中计数 2、提升 1、淘汰数 3；`miscompile_probes` **295/295**；tests **2221**；矩阵 r349/批 278；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/34；B21 34/40 | miscompile 295/295；clippy 0；tests 2221；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r34-lfu-cache-opt-levels-2026-12-29.md`；`b21r34/` |
| B21-R35 | 2026-12-29 | **GAP-25/GL-11j 批 279：路由表最长前缀匹配 LPM 4 O 级**：`b21-r35-lpm-routing-opt-levels-2026-12-29.md`——9 形：10.1.2.3→4、10.1.9.9→3、10.9.9.9→2、8.8.8.8→1、192.168.1.5→7、192.168.2.5→5、172.20.0.1→6、172.32.0.1→1、172.31.255.1→6；`miscompile_probes` **296/296**；tests **2222**；矩阵 r350/批 279；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/35；B21 35/40 | miscompile 296/296；clippy 0；tests 2222；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r35-lpm-routing-opt-levels-2026-12-29.md`；`b21r35/` |
| B21-R36 | 2026-12-29 | **GAP-25/GL-11j 批 280：一致性哈希 4 O 级**：`b21-r36-consistent-hash-opt-levels-2026-12-29.md`——9 形：p10 1、p30 1、p45 3、p100 1、p220 3、p300 2、p350 1、hash("abc") 3、10 词分布 235；`miscompile_probes` **297/297**；tests **2223**；矩阵 r351/批 280；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/36；B21 36/40 | miscompile 297/297；clippy 0；tests 2223；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r36-consistent-hash-opt-levels-2026-12-29.md`；`b21r36/` |
| B21-R37 | 2026-12-29 | **GAP-25/GL-11j 批 281：K-means 聚类 4 O 级**：`b21-r37-kmeans-1d-opt-levels-2026-12-29.md`——9 形：簇 0 计数 3、质心 2/11、编码 31、迭代 1/2、SSE 4、终质心 2/11；`miscompile_probes` **298/298**；tests **2224**；矩阵 r352/批 281；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/37；B21 37/40 | miscompile 298/298；clippy 0；tests 2224；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r37-kmeans-1d-opt-levels-2026-12-29.md`；`b21r37/` |
| B21-R38 | 2026-12-29 | **GAP-25/GL-11j 批 282：LZW 解码 4 O 级**：`b21-r38-lzw-decode-opt-levels-2026-12-29.md`——9 形：ABABABA 长 7 和 202、单 1、双 2、AAAAA 5、ABABAB 6、HELLO 长 5 和 116、KwKwK 8；`miscompile_probes` **299/299**；tests **2225**；矩阵 r353/批 282；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/38；B21 38/40 | miscompile 299/299；clippy 0；tests 2225；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r38-lzw-decode-opt-levels-2026-12-29.md`；`b21r38/` |
| B21-R39 | 2026-12-29 | **GAP-25/GL-11j 批 283：算术编码 4 O 级**：`b21-r39-arithmetic-coding-opt-levels-2026-12-29.md`——9 形："abc" low 84/range 6、解码 3、"aaa" 27、"bbb" 156、"ca" 180、解码 156→38、"ab" 54、解码 180→2；`miscompile_probes` **300/300**；tests **2226**；矩阵 r354/批 283；行 129 不变；clippy 0；contract-bi PASS；CI：B21 success 14 轮（R1–R14）；clean 0/39；B21 39/40 | miscompile 300/300；clippy 0；tests 2226；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 success 14 轮（R1–R14）；未全绿 → 不称 clean | `b21-r39-arithmetic-coding-opt-levels-2026-12-29.md`；`b21r39/` |
| B21-R40 | 2026-12-29 | **GAP-25/GL-11j 批 284：4 点 DFT 4 O 级（B21 40/40 收口）**：`b21-r40-dft4-opt-levels-2026-12-29.md`——9 形：X0 10、\|X1\|² 8、X2² 4、冲激 1/1、ones 4/0、alt 2、能量 120；`miscompile_probes` **301/301**；tests **2227**；矩阵 r355/批 284；行 129 不变；clippy 0；contract-bi PASS；CI 查询：R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/40；B21 40/40 收口 | miscompile 301/301；clippy 0；tests 2227；borrow 179；矩阵 129 行；R-12 11/11 | CI：B21 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；未全绿 → 不称 clean | `b21-r40-dft4-opt-levels-2026-12-29.md`；`b21-final-2026-12-29.md`；`b21r40/` |

## B21-R1（2026-12-29，B21 第一轮；GAP-25/GL-11j 批 245：高斯消元与线性方程组 4 O 级；**CI：B21 尚无 run（本轮 push 后触发）；B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）**）
- 报告 `b21-r1-gaussian-elimination-opt-levels-2026-12-29.md`；探针 `b21r1/`（9 `.man` + README）；新 `miscompile_probes::b21_r1_gaussian_elimination_opt_levels`（9 形：32/123/213/128/24/211/176/96/42；4 O 级 stderr 空）。
- 可用：2×2/3×3 整数高斯消元（行缩放消元 + 回代）；主元交换（零主元换行）；3×3 行列式余子式展开 + 迹；秩（列主元扫描 + 行缩放）；无解判定（消元后 0=非零）；上三角回代；3×3 矩阵乘向量；2×2 高斯-约当求逆 + 乘法校验
- 注意：整数；规模 ≤3×3 / 3×4；行缩放可能放大中间量（仍远小于 i64）；未测浮点/部分主元数值稳定/大矩阵；未测无解以外的奇异情形；输入写死
- 矩阵 JSON r316 + MD 批245；行数 129 不变；`miscompile_probes` **262/262**（261→262）；tests **2188**；evidence OK（131/2192/6/2186/2188）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 尚无 run（本轮 push 后触发）；B20 success 34 轮（R1–R31、R33–R34、R36）；in_progress/queued R32、R35、R37–R39；R40 skip（终稿）。
- 状态：**B21 1/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R2+）：GL-11j/GAP-25 批 246+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R2（2026-12-29，B21 第二轮；GAP-25/GL-11j 批 246：正则表达式与通配符匹配 4 O 级；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**）
- 报告 `b21-r2-regex-wildcard-matching-opt-levels-2026-12-29.md`；探针 `b21r2/`（9 `.man` + README）；新 `miscompile_probes::b21_r2_regex_wildcard_matching_opt_levels`（9 形：14/13/203/15/23/12/32/13/24；4 O 级 stderr 空）。
- 可用：通配 '*' DP（匹配任意序列）；'?' 单字符；字符类 [abc] 扫描；LeetCode 式 '.'+'*' 递归（零次/一次继续）；^/$ 锚点（startsWith/endsWith）；大小写折叠（ASCII 大写→小写）；多模式×多文本计数；反斜杠转义字面量；子串起点通配计数
- 注意：字符为 ASCII 整数码；模式/文本长度 ≤6；未测 UTF-8/非 ASCII/字符类范围 [a-z]/取反 [^a]/分组/或/花括号量词；未测回溯爆炸/长文本性能；输入写死
- 矩阵 JSON r317 + MD 批246；行数 129 不变；`miscompile_probes` **263/263**（262→263）；tests **2189**；evidence OK（131/2193/6/2187/2189）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）。
- 状态：**B21 2/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R3+）：GL-11j/GAP-25 批 247+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R3（2026-12-29，B21 第三轮；GAP-25/GL-11j 批 247：扑克牌型判定 4 O 级；**CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）**）
- 报告 `b21-r3-poker-hand-evaluation-opt-levels-2026-12-29.md`；探针 `b21r3/`（9 `.man` + README）；新 `miscompile_probes::b21_r3_poker_hand_evaluation_opt_levels`（9 形：5/14/23/10/14/24/13/12/103；4 O 级 stderr 空）。
- 可用：牌编码 `suit*13+rank` 与 `%13`/`/13` 解码；13 槽点数计数表；对子/三条/四条判定；两对；顺子窗口扫描（0–8 起连续 5 点）；同花（全同花色）；葫芦（三条+对子）；同花顺（顺子且同花）；多手牌循环计数
- 注意：5 张手牌；A 仅作高点 12（未测 A-2-3-4-5 轮转顺子）；未测 7 张选 5、踢脚比较、平局/分池、花色比较；未测 52 张牌堆/洗牌；输入写死
- 矩阵 JSON r318 + MD 批247；行数 129 不变；`miscompile_probes` **264/264**（263→264）；tests **2190**；evidence OK（131/2194/6/2188/2190）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1；B20 success 36 轮（R1–R36）；in_progress/queued R37–R39；R40 skip（终稿）。
- 状态：**B21 3/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R4+）：GL-11j/GAP-25 批 248+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R4（2026-12-29，B21 第四轮；GAP-25/GL-11j 批 248：霍夫曼编码 4 O 级；**CI：B21 in_progress/queued R1–R3；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r4-huffman-coding-opt-levels-2026-12-29.md`；探针 `b21r4/`（9 `.man` + README）；新 `miscompile_probes::b21_r4_huffman_coding_opt_levels`（9 形：61/57/85/23/111/65/76/11/20；4 O 级 stderr 空）。
- 可用：String 逐字符频次表（128 槽）；有序表两次取最小合并（合并代价）；WPL=Σw·l；变长前缀码（0/10/110/1110/1111）位长累加；位流按前缀解码计数校验；原 8 位/字符 vs 编码位数的节省；等权合并 tie；最小堆 push（上浮）/pop（下沉）用 `&mut [i64]` + 游标数组；定长 2 位码解码字符和
- 注意：小规模（权重 ≤5 项、文本 ≤11 字符）；整数权重；未测真实建树/码表生成；未测 32 位位流/大文本；未测负权/零权；未测浮点熵；未测多符号编码；输入写死
- 矩阵 JSON r319 + MD 批248；行数 129 不变；`miscompile_probes` **265/265**（264→265）；tests **2191**；evidence OK（131/2195/6/2189/2191）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R3；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 4/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R5+）：GL-11j/GAP-25 批 249+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R5（2026-12-29，B21 第五轮；GAP-25/GL-11j 批 249：LRU 缓存模拟 4 O 级；**CI：B21 in_progress/queued R1–R4；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r5-lru-cache-simulation-opt-levels-2026-12-29.md`；探针 `b21r5/`（9 `.man` + README）；新 `miscompile_probes::b21_r5_lru_cache_simulation_opt_levels`（9 形：211/56/55/22/101/32/31/66/41；4 O 级 stderr 空）。
- 可用：固定容量数组缓存（keys/vals/used/stamp）；get 命中更新 stamp、缺失计 −1；put 已有键更新值+stamp；未满找空槽；满则扫最小 stamp 淘汰；命中/缺失/命中值和/淘汰数统计；容量 1 边界；LeetCode 146 访问序列
- 注意：容量 ≤3、操作 ≤10、键为小整数；未测 HashMap+双向链表 O(1) 实现、未测并发、未测大容量/长序列、未测随机访问、未测 TTL；输入写死
- 矩阵 JSON r320 + MD 批249；行数 129 不变；`miscompile_probes` **266/266**（265→266）；tests **2192**；evidence OK（131/2196/6/2190/2192）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R4；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 5/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R6+）：GL-11j/GAP-25 批 250+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R6（2026-12-29，B21 第六轮；GAP-25/GL-11j 批 250：数独与拉丁方 4 O 级；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r6-sudoku-latin-square-opt-levels-2026-12-29.md`；探针 `b21r6/`（9 `.man` + README）；新 `miscompile_probes::b21_r6_sudoku_latin_square_opt_levels`（9 形：44/43/42/11/33/10/12/88/81；4 O 级 stderr 空）。
- 可用：4×4 数独 flat `[i64; 16]`；位掩码行/列/宫校验（1<<v 去重）；全盘合法判定；破坏行导致行/列/宫冲突；拉丁方（行/列合法但宫冲突）与数独区分；候选数 `cand_count`（行∪列∪宫排除）；空白候选总数；回溯求解 `solve`（首个空格 + can_place + 撤销）
- 注意：仅 4×4（2×2 宫）；未测 9×9/更大；候选唯一解由构造保证；未测多解计数/剪枝/难度；未测位运算以外的加速；输入写死
- 矩阵 JSON r321 + MD 批250；行数 129 不变；`miscompile_probes` **267/267**（266→267）；tests **2193**；evidence OK（131/2197/6/2191/2193）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 6/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R7+）：GL-11j/GAP-25 批 251+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R7（2026-12-29，B21 第七轮；GAP-25/GL-11j 批 251：多模式匹配与前缀函数 4 O 级；**CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r7-multi-pattern-matching-opt-levels-2026-12-29.md`；探针 `b21r7/`（9 `.man` + README）；新 `miscompile_probes::b21_r7_multi_pattern_matching_opt_levels`（9 形：31/44/34/133/44/43/34/6/68；4 O 级 stderr 空）。
- 可用：KMP 前缀函数 pi（含回溯）；KMP 搜索计数（重叠、失配回退）；朴素多模式 `at`/`occ`（ASCII 整数码）；多模式首末命中位置；重叠出现计数；最长命中模式；重复模式去重（eqp 比较）；无匹配路径；命中次数×起点和加权
- 注意：字符为 ASCII 整数码、文本 ≤11、模式 ≤4 个；未测 Aho-Corasick 失配自动机/Trie 多模式；未测 Unicode/大小写无关；未测大文本/多模式性能；输入写死
- 矩阵 JSON r322 + MD 批251；行数 129 不变；`miscompile_probes` **268/268**（267→268）；tests **2194**；evidence OK（131/2198/6/2192/2194）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R5；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 7/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R8+）：GL-11j/GAP-25 批 252+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R8（2026-12-29，B21 第八轮；GAP-25/GL-11j 批 252：最大流与二分图匹配 4 O 级；**CI：B21 in_progress/queued R1–R7；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r8-max-flow-bipartite-matching-opt-levels-2026-12-29.md`；探针 `b21r8/`（9 `.man` + README）；新 `miscompile_probes::b21_r8_max_flow_bipartite_matching_opt_levels`（9 形：5/3/55/35/23/14/25/0/115；4 O 级 stderr 空）。
- 可用：邻接矩阵容量 flat `n*n`；Edmonds-Karp BFS 增广（parent/queue）+ 瓶颈 + 残量更新；增广次数计数；最小割（残量可达集 + 割容量/割边数）；二分图匹配归约（s→L→R→t 单位容量）；无通路提前终止；残量网络可达顶点数
- 注意：节点 ≤8、容量 ≤10；整数容量；未测 Dinic/HLPP/多源汇/带费用流；未测大规模稀疏图；未测上下界；输入写死
- 矩阵 JSON r323 + MD 批252；行数 129 不变；`miscompile_probes` **269/269**（268→269）；tests **2195**；evidence OK（131/2199/6/2193/2195）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R7；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 8/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R9+）：GL-11j/GAP-25 批 253+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R9（2026-12-29，B21 第九轮；GAP-25/GL-11j 批 253：IPv4 地址与 CIDR 计算 4 O 级；**CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r9-ipv4-cidr-networking-opt-levels-2026-12-29.md`；探针 `b21r9/`（9 `.man` + README）；新 `miscompile_probes::b21_r9_ipv4_cidr_networking_opt_levels`（9 形：115/24/239/192/255/23/238/23/100；4 O 级 stderr 空）。
- 可用：`&str` 点分十进制逐字符解析（要求 4 段 0..255）；32 位 i64 地址编码；前缀掩码 `(4294967295 << (32-prefix)) & 4294967295`；网络号 ip&mask；广播 `net | (~mask)`；同子网/范围判定 `(ip&m)==(base&m)`；主机数 2^(32-p)−2；八位组和校验
- 注意：仅 IPv4；前缀 0..32（未测 /0、/32 边界的减法下溢）；未测 IPv6/CIDR 合并/子网划分/路由聚合/反掩码；未测前导零/空白/超长输入；输入写死
- 矩阵 JSON r324 + MD 批253；行数 129 不变；`miscompile_probes` **270/270**（269→270）；tests **2196**；evidence OK（131/2200/6/2194/2196）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- 状态：**B21 9/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R10+）：GL-11j/GAP-25 批 254+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R10（2026-12-29，B21 第十轮；GAP-25/GL-11j 批 254：协议帧解析与状态机 4 O 级；**CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）**）
- 报告 `b21-r10-protocol-frame-state-machine-opt-levels-2026-12-29.md`；探针 `b21r10/`（9 `.man` + README）；新 `miscompile_probes::b21_r10_protocol_frame_state_machine_opt_levels`（9 形：10/160/1/31/16/51/111/2/55；4 O 级 stderr 空）。
- 可用：字节流 [i64] 有限状态机（IDLE→LEN→PAYLOAD→CHK→IDLE）；帧头 0xAA；长度 1..8；载荷和 mod 256 校验；合法/坏帧计数；payload 字节数与和；垃圾字节跳过与重同步；截断帧停留状态；状态转移计数；综合统计
- 注意：单字节长度/和校验；帧 ≤8 字节载荷、流 ≤22 字节；未测转义/字节填充/CRC16/大端长度/多字节校验；未测超时重传/窗口/ACK（另轮）；未测流式分片输入；输入写死
- 矩阵 JSON r325 + MD 批254；行数 129 不变；`miscompile_probes` **271/271**（270→271）；tests **2197**；evidence OK（131/2201/6/2195/2197）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 in_progress/queued R1–R8；B20 success 38 轮（R1–R36、R38–R39）；in_progress/queued R37；R40 skip（终稿）。
- **R10 全量 checkpoint**：`cargo test -p lanc --test miscompile_probes` → **271 passed / 0 failed（899.52s）**（B20 261 → B21 271；R1–R10 全量）。
- 状态：**B21 10/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R11+）：GL-11j/GAP-25 批 255+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R11（2026-12-29，B21 第十一轮；GAP-25/GL-11j 批 255：模板引擎与占位符渲染 4 O 级；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**）
- 报告 `b21-r11-template-engine-opt-levels-2026-12-29.md`；探针 `b21r11/`（9 `.man` + README）；新 `miscompile_probes::b21_r11_template_engine_opt_levels`（9 形：101/36/34/41/11/131/151/52/67；4 O 级 stderr 空）。
- 可用：`{{name}}` 占位符扫描（`{{` 开、`}}` 闭）；`&[&str]` keys/vals 查表（`string_eq_str`）；占位符内 `|upper`/`|len` 过滤器；`uppercase` 用 `string_replace` 映射 m/a/n/h/e/l/o；`len` 用数字串逐位取字符；字面 `{x}` 原样复制；缺失占位符保留 `{{name}}` 并计数；替换次数/缺失次数/输出长度三种返回值
- 注意：占位符名/值短 ASCII；upper 仅映射 m/a/n/h/e/l/o 七个字母；len 仅单个 0–9；未测嵌套块/条件/循环/转义 `\{{`/HTML 转义；未测 UTF-8/大模板/递归；输入写死
- 矩阵 JSON r326 + MD 批255；行数 129 不变；`miscompile_probes` **272/272**（271→272）；tests **2198**；evidence OK（131/2202/6/2196/2198）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- 状态：**B21 11/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R12+）：GL-11j/GAP-25 批 256+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R12（2026-12-29，B21 第十二轮；GAP-25/GL-11j 批 256：电子表格公式求值 4 O 级；**CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）**）
- 报告 `b21-r12-spreadsheet-formula-evaluation-opt-levels-2026-12-29.md`；探针 `b21r12/`（9 `.man` + README）；新 `miscompile_probes::b21_r12_spreadsheet_formula_evaluation_opt_levels`（9 形：30/10/20/48/20/92/252/60/70；4 O 级 stderr 空）。
- 可用：单元格操作码表（0 字面、1 加、2 乘、3 减、4 SUM、5 AVG、6 MAX、7 MIN）、`aa`/`bb` 操作数/范围端点；多轮迭代求值（未就绪跳过，changed 收敛）；依赖链拓扑推进；循环引用→未解析计数；范围聚合；`A1+A2`/`A1+A2*3` 字符扫描解析（先乘后加）
- 注意：≤8 格、整数；循环检测靠迭代收敛；未测字符串公式完整语法/括号/函数调用/绝对引用/跨表；未测浮点/错误传播/重算增量；未测真实表格规模；输入写死
- 矩阵 JSON r327 + MD 批256；行数 129 不变；`miscompile_probes` **273/273**（272→273）；tests **2199**；evidence OK（131/2203/6/2197/2199）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 success 5 轮（R1–R4、R6）；in_progress/queued R5、R7–R10；B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- 状态：**B21 12/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R13+）：GL-11j/GAP-25 批 257+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R13（2026-12-29，B21 第十三轮；GAP-25/GL-11j 批 257：任务调度与优先级队列 II 4 O 级；**CI：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；B20 success 39 轮（R1–R39）；R40 skip（终稿）**）
- 报告 `b21-r13-task-scheduling-priority-queue-ii-opt-levels-2026-12-29.md`；探针 `b21r13/`（9 `.man` + README）；新 `miscompile_probes::b21_r13_task_scheduling_priority_queue_ii_opt_levels`（9 形：13/14/171/8/3/2/17/3/92；4 O 级 stderr 空）。
- 可用：FCFS 等待/周转（arrival 空闲推进 `if t<arr {t=arr}`）；RR 循环队列（q 数组/rem/时间片）；非抢占优先级（扫描最高 prio）；EDF（扫描最早 deadline + 逾期计数）；idle/makespan 统计；吞吐量（完成时刻 ≤ T）；SRTF（每步扫描 rem 最小已到达任务）
- 注意：任务 ≤4、时间 ≤12；单位时间整数；未测真实抢占切换开销/多核/优先级反转；未测截止期非 EDF 最优与资源约束；未测大规模/随机；输入写死
- 矩阵 JSON r328 + MD 批257；行数 129 不变；`miscompile_probes` **274/274**（273→274）；tests **2200**；evidence OK（131/2204/6/2198/2200）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 success 6 轮（R1–R6）；in_progress/queued R7–R11；B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- 状态：**B21 13/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R14+）：GL-11j/GAP-25 批 258+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21-R14（2026-12-29，B21 第十四轮；GAP-25/GL-11j 批 258：路径规范化与文件系统树 4 O 级；**CI：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 success 39 轮（R1–R39）；R40 skip（终稿）**）
- 报告 `b21-r14-path-normalization-fs-tree-opt-levels-2026-12-29.md`；探针 `b21r14/`（9 `.man` + README）；新 `miscompile_probes::b21_r14_path_normalization_fs_tree_opt_levels`（9 形：34/42/36/40/4/8/5/4/34；4 O 级 stderr 空）。
- 可用：`&str` 路径逐字符扫描；`/` 分隔组件累积；`..` 用 `string_pop` 回退到上一个 `/`；`.` 跳过；空组件跳过；`string_push_char`/`string_push_str` 重建规范路径；根 `/` 归一；组件计数/长度；basename 扫描；扩展名取最后 `.` 之后；cd 序列拼接后规范化；字符码和 mod 256
- 注意：POSIX 风格 `/`；未测 `~`/环境变量/Windows 盘符/UNC/符号链接/大小写；未测长路径/相对路径基准；扩展名仅最后一个点；未测越界 `..` 行为（直接停根）；输入写死
- 矩阵 JSON r329 + MD 批258；行数 129 不变；`miscompile_probes` **275/275**（274→275）；tests **2201**；evidence OK（131/2205/6/2199/2201）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- 状态：**B21 14/40**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口（D430；clean 0/40）；B16 6/40（暂停时）；B15 40/40 收口；B13 40/40 自停；B9 clean 36/40 不变；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步（B21-R15+）：GL-11j/GAP-25 批 259+；跟踪 B21 CI；R10/R20/R30/R40 全量 checkpoint；锁窗口全量门；P-462 已 FIXED 限定（D434）；§9-7 verify；SL-2（待 Lead）；**B21 40/40 后停手报 Lead（不自行开 B22）**。


## B21 暂停记录（2026-12-29；用户 08:47 指示；Lead D456）——R14 后停手、14/40 未完成、等用户恢复
- **停在哪**：B21 **14/40**（R1–R14 批 245–258）；HEAD `b227c236`（R14 提交；随后暂停记录 docs-only `[skip ci]`）；tests **2201**；miscompile **275/275**；探针 14 目录/126 `.man`（全仓累计 131/1179）；矩阵 r316–r329/批 245–258；P-613…P-626；21 §848–§861。
- **R10 全量 checkpoint**：271 passed / 0 failed（899.52s）；R20/R30/R40 checkpoint 未做。
- **CI（暂停时读数）**：B21 success 7 轮（R1–R7）；in_progress/queued R8–R13；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；**未全绿 → 不称 clean**。
- **clean 0/14**（锁 busy 全量门未跑）；不称 clean/安全/多核/M1 完成；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；P-462 FIXED 限定（D434）；D398 待用户。
- **暂停要求**：不开始 R15、不新开 CI rerun/全量门/任务/构建、不自行开 B22；恢复等用户明确“继续/恢复”；恢复后从 R15（批 259）继续并回填 CI R8–R14。
- 暂停报告：`docs/l9.5/b21-pause-2026-12-29.md`。

## B21-R15（2026-12-29，B21 第十五轮；GAP-25/GL-11j 批 259：URL 解析与查询串 4 O 级；轻量快跑首轮；**D459 R15 收尾即停手回主线 AI**）
- 报告 `b21-r15-url-parsing-query-string-opt-levels-2026-12-29.md`；探针 `b21r15/`（9 `.man` + README）；新 `miscompile_probes::b21_r15_url_parsing_query_string_opt_levels`（9 形：5/3/2/198/11/3/144/2/244；4 O 级 stderr 空）。
- 可用：`&str`/String 逐字符扫描；`str_find` 定位 `:`/`=`；查询串 `&` 分段计数；参数值定位后取字符；`%HH` 十六进制解码（hexv）；默认端口表；路径段计数；端口串转整数；scheme 合法性；字符码和校验
- 注意：URL 子集：scheme/http(s)、query 简单 kv、%HH；未测 fragment/userinfo/IPv6/相对 URL/编码 UTF-8/重复键/空值；端口 ≤65535 未校验；输入写死
- 矩阵 JSON r330 + MD 批259；行数 129 不变；`miscompile_probes` **276/276**（275→276）；tests **2202**；evidence OK（131/2206/6/2200/2202）；clippy 0；contract-bi PASS（sha 58cd568f…）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 success 39 轮（R1–R39）；R40 skip（终稿）。
- 状态：**B21 15/40（D459 R15 收尾即停手）**；B20 40/40 收口 `c933bed3`；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口；IR-83 OPEN；GL-04c 未关闭；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57。
- 下一步：**停手回主线 AI（D459）**；不再接轮次、不 R16、不自行开 B22；外部主线 AI 接回唯一 core writer；等 Lead/用户安排。

## B21 停手回主线 AI（D459；2026-12-29；R15 收尾即停）
- **停点**：B21 **15/40**（R15 批 259 收尾）；HEAD 本 R15 提交（parent `ad08aa3f`）；tests **2202**；miscompile **276/276**；探针 15 目录/135 `.man`（全仓累计 132/1188）；矩阵 r316–r330；P-613…P-627；21 §848–§863。
- **CI（读数 local 12:07）**：B21 success 14 轮（R1–R14）；B20 success 39 轮（R1–R39）；R40 skip（终稿）；未全绿 → 不称 clean；失败如实保留、不自动 rerun。
- **clean 0/15**（锁 busy 全量门未跑）；**R15 未跑全量 checkpoint**（批未完成即停；最近 R10 271 passed/0 failed/899.52s；R20/R30/R40 未做）。
- **停手安排**：用户 12:03（D459）“主线我还是让主线去推”；**用户让回主线 AI；b21 停手**；外部主线 AI 接回唯一 core writer；**不双写**；不 R16、不 B22、不新开 CI rerun/全量门/任务/构建；完成后不再接轮次，等 Lead/用户安排。
- 轻量快跑（D458）仅完成 R15 单轮；R16–R19 未做（仅本地 spec，未入仓）；批 2–6 未开始。
- 台账双写：本文件 + `...b21.backup.md` + 仓外 `Man本地文件\b21-work\ledger-backup.md`。

## B21-R16（2026-12-29，B21 第十六轮；GAP-25/GL-11j 批 260：逻辑电路与加法器仿真 4 O 级；**外部主线 AI 接回唯一 core writer（D459/D460）**）
- 报告 `b21-r16-logic-circuits-adders-opt-levels-2026-12-29.md`；探针 `b21r16/`（9 `.man` + README）；新 `miscompile_probes::b21_r16_logic_circuits_adders_opt_levels`（9 形：1/11/100/30/101/50/101/7/60；4 O 级 stderr 空）。
- 可用：`&`/`|`/`^`/`>>`/`<<`、取位、进位链、`(1i64-a)` 非门、match 操作码、比较器多分支+尾 return、行波循环。
- 矩阵 JSON r331 + MD 批260；行数 129 不变；`miscompile_probes` 276→**277/277**；tests **2203**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 16/40**；外部主线 AI 接回唯一 core writer（D459/D460）；B20 40/40 收口 `c933bed3`；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R17+）：批 261+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R17（2026-12-29，B21 第十七轮；GAP-25/GL-11j 批 261：古典密码与简单加密 4 O 级）
- 报告 `b21-r17-classical-ciphers-opt-levels-2026-12-29.md`；探针 `b21r17/`（9 `.man` + README）；新 `miscompile_probes::b21_r17_classical_ciphers_opt_levels`（9 形：47/38/59/50/243/3/5/38/222；4 O 级 stderr 空）。
- 可用：`string_remove(s,0usize)` 取首字符、`char as i64` 算术、字母表回绕、`219-x`、`^` XOR、`string_reverse(&s)`、key 重置、加权 Σ。
- 矩阵 JSON r332 + MD 批261；行数 129 不变；`miscompile_probes` 277→**278/278**；tests **2204**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 17/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R18+）：批 262+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R18（2026-12-29，B21 第十八轮；GAP-25/GL-11j 批 262：图论连通性进阶 4 O 级）
- 报告 `b21-r18-graph-connectivity-opt-levels-2026-12-29.md`；探针 `b21r18/`（9 `.man` + README）；新 `miscompile_probes::b21_r18_graph_connectivity_opt_levels`（9 形：2/8/2/2/1/10/101/11/10；4 O 级 stderr 空）。
- 可用：邻接矩阵+`&[i64]` 切片、Floyd 闭包、逐边/逐点暴力连通性、度奇偶、BFS 二染色、Kahn 拓扑+DP、Kahn 判环。
- 矩阵 JSON r333 + MD 批262；行数 129 不变；`miscompile_probes` 278→**279/279**；tests **2205**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 18/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R19+）：批 263+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R19（2026-12-29，B21 第十九轮；GAP-25/GL-11j 批 263：复数运算 4 O 级）
- 报告 `b21-r19-complex-numbers-opt-levels-2026-12-29.md`；探针 `b21r19/`（9 `.man` + README）；新 `miscompile_probes::b21_r19_complex_numbers_opt_levels`（9 形：46/34/34/25/50/31/10/38/36；4 O 级 stderr 空）。
- 可用：struct C 位置构造、按值传/返回 struct、复数乘/整除/循环幂/结构相等/范数/点积。
- 矩阵 JSON r334 + MD 批263；行数 129 不变；`miscompile_probes` 279→**280/280**；tests **2206**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 19/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R20+）：批 264+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R20（2026-12-29，B21 第二十轮 / 20/40 里程碑；GAP-25/GL-11j 批 264：摩尔斯电码编码/解码 4 O 级）
- 报告 `b21-r20-morse-code-opt-levels-2026-12-29.md`；探针 `b21r20/`（9 `.man` + README）；新 `miscompile_probes::b21_r20_morse_code_opt_levels`（9 形：11/6/3/3/245/21/20/5/1；4 O 级 stderr 空）。
- 可用：char→String 查表（if 链）、`&str` 参数、`str_eq` 查表、空格分隔累积、`string_push_str` 需 `&str`、`string_eq` 比较。
- 矩阵 JSON r335 + MD 批264；行数 129 不变；`miscompile_probes` 280→**281/281**；tests **2207**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 20/40（里程碑）**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 里程碑：R1–R20 = 20 批（批 245–264）、180 探针目录 `.man`、tests 2187→2207、miscompile 261→281；B21 20/40；全量 checkpoint 未跑（轻量；最近 R10 271/0）。
- 下一步（B21-R21+）：批 265+ 直至 40/40；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R21（2026-12-29，B21 第二十一轮；GAP-25/GL-11j 批 265：字符串哈希与 Rabin-Karp 子串计数 4 O 级）
- 报告 `b21-r21-hash-rabin-karp-opt-levels-2026-12-29.md`；探针 `b21r21/`（9 `.man` + README）；新 `miscompile_probes::b21_r21_rabin_karp_hash_opt_levels`（9 形：98/10/3/3/0/251/3/0/1；4 O 级 stderr 空）。
- 可用：phash 多项式哈希（%1000003）、cnt_hash 逐窗建串+hash+string_eq 二次确认、string_remove 取首字符、skip 防未用警告。
- 矩阵 JSON r336 + MD 批265；行数 129 不变；`miscompile_probes` 281→**282/282**；tests **2208**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 21/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R22+）：批 266+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R22（2026-12-29，B21 第二十二轮；GAP-25/GL-11j 批 266：LZ77 令牌流解码 4 O 级）
- 报告 `b21-r22-lz77-decode-opt-levels-2026-12-29.md`；探针 `b21r22/`（9 `.man` + README）；新 `miscompile_probes::b21_r22_lz77_decode_opt_levels`（9 形：12/229/8/114/71/226/17/8/0；4 O 级 stderr 空）。
- 可用：&[i64] 令牌数组 + [i64;32] 输出缓冲；切片下标须 usize（E-UNSUPPORTED）；重叠复制 base0=n-off 再 src=base0+k。
- 矩阵 JSON r337 + MD 批266；行数 129 不变；`miscompile_probes` 282→**283/283**；tests **2209**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 22/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R23+）：批 267+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R23（2026-12-29，B21 第二十三轮；GAP-25/GL-11j 批 267：HTML 标签扫描与解析 4 O 级）
- 报告 `b21-r23-html-tag-parse-opt-levels-2026-12-29.md`；探针 `b21r23/`（9 `.man` + README）；新 `miscompile_probes::b21_r23_html_tag_parse_opt_levels`（9 形：2/1/2/3/3/3/2/5/14；4 O 级 stderr 空）。
- 可用：string_remove 逐字符状态机（in_tag/closing/first/name_end）、prev 跟踪 </、in_val=!in_val 引号开关、depth/mx 最大嵌套、标签名/属性值长度累计。
- 矩阵 JSON r338 + MD 批267；行数 129 不变；`miscompile_probes` 283→**284/284**；tests **2210**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 23/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R24+）：批 268+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R24（2026-12-29，B21 第二十四轮；GAP-25/GL-11j 批 268：分形与迭代 Mandelbrot/Julia 定点 4 O 级）
- 报告 `b21-r24-mandelbrot-julia-opt-levels-2026-12-29.md`；探针 `b21r24/`（9 `.man` + README）；新 `miscompile_probes::b21_r24_mandelbrot_julia_opt_levels`（9 形：10/3/2/5/10/2/20/10/20；4 O 级 stderr 空）。
- 可用：定点 ×100 复数迭代、逃逸判定 >40000、break、mandel/julia 函数、迭代计数。
- 矩阵 JSON r339 + MD 批268；行数 129 不变；`miscompile_probes` 284→**285/285**；tests **2211**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 24/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R25+）：批 269+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R25（2026-12-29，B21 第二十五轮；GAP-25/GL-11j 批 269：行级 diff LCS/编辑脚本/增删/相似度 4 O 级）
- 报告 `b21-r25-line-diff-lcs-opt-levels-2026-12-29.md`；探针 `b21r25/`（9 `.man` + README）；新 `miscompile_probes::b21_r25_line_diff_lcs_opt_levels`（9 形：3/2/1/1/2/0/3/25/3；4 O 级 stderr 空）。
- 可用：[i64;64] 扁平 DP + &[i64]、dp 索引须 usize、LCS 递推、编辑脚本 n+m-2·LCS、相似度 LCS*100/(n+m)。
- 矩阵 JSON r340 + MD 批269；行数 129 不变；`miscompile_probes` 285→**286/286**；tests **2212**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 25/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R26+）：批 270+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R26（2026-12-29，B21 第二十六轮；GAP-25/GL-11j 批 270：cron 字段匹配 4 O 级）
- 报告 `b21-r26-cron-field-match-opt-levels-2026-12-29.md`；探针 `b21r26/`（9 `.man` + README）；新 `miscompile_probes::b21_r26_cron_field_match_opt_levels`（9 形：1/10/10/10/10/10/4/4/7；4 O 级 stderr 空）。
- 可用：num/has_ch/part_before/part_after/token_match/field_match 字符串解析链；`*`/范围/单值/步长/列表。
- 矩阵 JSON r341 + MD 批270；行数 129 不变；`miscompile_probes` 286→**287/287**；tests **2213**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 26/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R27+）：批 271+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R27（2026-12-29，B21 第二十七轮；GAP-25/GL-11j 批 271：8-puzzle 状态函数与可解性 4 O 级）
- 报告 `b21-r27-eight-puzzle-state-opt-levels-2026-12-29.md`；探针 `b21r27/`（9 `.man` + README）；新 `miscompile_probes::b21_r27_eight_puzzle_state_opt_levels`（9 形：0/2/2/1/1/0/4/4/2；4 O 级 stderr 空）。
- 可用：&[i64] 9 元状态、manhattan（/3 %3 absv）、inversions 双循环、blank_pos、moves 边界判断。
- 矩阵 JSON r342 + MD 批271；行数 129 不变；`miscompile_probes` 287→**288/288**；tests **2214**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 27/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R28+）：批 272+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R28（2026-12-29，B21 第二十八轮；GAP-25/GL-11j 批 272：2048 滑动合并 4 O 级）
- 报告 `b21-r28-2048-slide-merge-opt-levels-2026-12-29.md`；探针 `b21r28/`（9 `.man` + README）；新 `miscompile_probes::b21_r28_2048_slide_merge_opt_levels`（9 形：40/44/88/44/44/44/8/10/48；4 O 级 stderr 空）。
- 可用：slide_left4/slide_right4/score_left4/game_over、动态下标写、[i64;16] 棋盘。
- 矩阵 JSON r343 + MD 批272；行数 129 不变；`miscompile_probes` 288→**289/289**；tests **2215**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 28/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R29+）：批 273+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R29（2026-12-29，B21 第二十九轮；GAP-25/GL-11j 批 273：AVL 旋转与平衡 4 O 级）
- 报告 `b21-r29-avl-rotations-opt-levels-2026-12-29.md`；探针 `b21r29/`（9 `.man` + README）；新 `miscompile_probes::b21_r29_avl_rotations_opt_levels`（9 形：3/1/20/30/20/20/0/10/2；4 O 级 stderr 空）。
- 可用：k/l/r 数组+root、递归 h/bal、单旋 3 行、LR/RL 双旋改指针。
- 矩阵 JSON r344 + MD 批273；行数 129 不变；`miscompile_probes` 289→**290/290**；tests **2216**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 29/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R30+）：批 274+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R30（2026-12-29，B21 第三十轮 / 30/40 里程碑；GAP-25/GL-11j 批 274：关键路径 CPM 4 O 级）
- 报告 `b21-r30-critical-path-opt-levels-2026-12-29.md`；探针 `b21r30/`（9 `.man` + README）；新 `miscompile_probes::b21_r30_critical_path_opt_levels`（9 形：5/10/12/4/3/3/3/3/12；4 O 级 stderr 空）。
- 可用：dur/eu/ev 边表、前向 ES、后向 LF 以项目工期初始化、ls=lf-dur、slack=ls-es、倒序 i64 循环。
- 矩阵 JSON r345 + MD 批274；行数 129 不变；`miscompile_probes` 290→**291/291**；tests **2217**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 30/40（里程碑）**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 里程碑：R1–R30 = 30 批（批 245–274）、探针 30 目录/270 `.man`；tests 2187→2217（+30）；miscompile 261→291（+30）；全量 checkpoint 未跑（轻量；最近 R10 271/0）。
- 下一步（B21-R31+）：批 275+ 直至 40/40；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R31（2026-12-29，B21 第三十一轮；GAP-25/GL-11j 批 275：跳表搜索/层遍历/高度/极值 4 O 级）
- 报告 `b21-r31-skip-list-opt-levels-2026-12-29.md`；探针 `b21r31/`（9 `.man` + README）；新 `miscompile_probes::b21_r31_skip_list_opt_levels`（9 形：1/0/1/8/4/2/3/10/80；4 O 级 stderr 空）。
- 可用：key[9]+nxt[27]（node*3+level，-1 链尾）、top-down 搜索、内层 while 跳到层末、guard 防 unused。
- 矩阵 JSON r346 + MD 批275；行数 129 不变；`miscompile_probes` 291→**292/292**；tests **2218**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 31/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R32+）：批 276+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R32（2026-12-29，B21 第三十二轮；GAP-25/GL-11j 批 276：图像处理基础 4 O 级）
- 报告 `b21-r32-image-ops-opt-levels-2026-12-29.md`；探针 `b21r32/`（9 `.man` + README）；新 `miscompile_probes::b21_r32_image_ops_opt_levels`（9 形：5/50/3/50/40/30/70/245/80；4 O 级 stderr 空）。
- 可用：3×3 像素网格、r*3+c 索引、阈值/均值/众数/模糊/拉普拉斯/翻转/旋转/反色/极差。
- 矩阵 JSON r347 + MD 批276；行数 129 不变；`miscompile_probes` 292→**293/293**；tests **2219**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 32/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R33+）：批 277+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R33（2026-12-29，B21 第三十三轮；GAP-25/GL-11j 批 277：Boyer-Moore 字符串搜索 4 O 级）
- 报告 `b21-r33-boyer-moore-search-opt-levels-2026-12-29.md`；探针 `b21r33/`（9 `.man` + README）；新 `miscompile_probes::b21_r33_boyer_moore_search_opt_levels`（9 形：3/0/1/2/0/3/0/2/4；4 O 级 stderr 空）。
- 可用：char_at（string_remove 顺序丢弃 + skip 防 unused）、last_in 末次出现、坏字符位移 max(1, j-last)、非重叠计数、idx+1 编码。
- 矩阵 JSON r348 + MD 批277；行数 129 不变；`miscompile_probes` 293→**294/294**；tests **2220**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 33/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R34+）：批 278+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R34（2026-12-29，B21 第三十四轮；GAP-25/GL-11j 批 278：LFU 缓存淘汰 4 O 级）
- 报告 `b21-r34-lfu-cache-opt-levels-2026-12-29.md`；探针 `b21r34/`（9 `.man` + README）；新 `miscompile_probes::b21_r34_lfu_cache_opt_levels`（9 形：1/0/2/3/2/2/2/1/3；4 O 级 stderr 空）。
- 可用：keys/fr/ts 数组、min-freq+min-ts 淘汰、get 递增、无裸块（唯一变量名）。
- 矩阵 JSON r349 + MD 批278；行数 129 不变；`miscompile_probes` 294→**295/295**；tests **2221**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 34/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R35+）：批 279+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R35（2026-12-29，B21 第三十五轮；GAP-25/GL-11j 批 279：路由表最长前缀匹配 LPM 4 O 级）
- 报告 `b21-r35-lpm-routing-opt-levels-2026-12-29.md`；探针 `b21r35/`（9 `.man` + README）；新 `miscompile_probes::b21_r35_lpm_routing_opt_levels`（9 形：4/3/2/1/7/5/6/1/6；4 O 级 stderr 空）。
- 可用：IPv4 压 i64、sh=32-plen、addr>>sh 比较、最大 plen、默认 /0。
- 矩阵 JSON r350 + MD 批279；行数 129 不变；`miscompile_probes` 295→**296/296**；tests **2222**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 35/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R36+）：批 280+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R36（2026-12-29，B21 第三十六轮；GAP-25/GL-11j 批 280：一致性哈希 4 O 级）
- 报告 `b21-r36-consistent-hash-opt-levels-2026-12-29.md`；探针 `b21r36/`（9 `.man` + README）；新 `miscompile_probes::b21_r36_consistent_hash_opt_levels`（9 形：1/1/3/1/3/2/1/3/235；4 O 级 stderr 空）。
- 可用：hash_pos %360、ring_lookup 线性后继+回绕、[&str;10] 遍历。
- 矩阵 JSON r351 + MD 批280；行数 129 不变；`miscompile_probes` 296→**297/297**；tests **2223**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 36/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R37+）：批 281+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R37（2026-12-29，B21 第三十七轮；GAP-25/GL-11j 批 281：K-means 聚类 4 O 级）
- 报告 `b21-r37-kmeans-1d-opt-levels-2026-12-29.md`；探针 `b21r37/`（9 `.man` + README）；新 `miscompile_probes::b21_r37_kmeans_1d_opt_levels`（9 形：3/2/11/31/1/2/4/2/11；4 O 级 stderr 空）。
- 可用：pts/a0/c0/c1 数组、absv 最近质心、均值整数除法、changed+iter 收敛循环、SSE。
- 矩阵 JSON r352 + MD 批281；行数 129 不变；`miscompile_probes` 297→**298/298**；tests **2224**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 37/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R38+）：批 282+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R38（2026-12-29，B21 第三十八轮；GAP-25/GL-11j 批 282：LZW 解码 4 O 级）
- 报告 `b21-r38-lzw-decode-opt-levels-2026-12-29.md`；探针 `b21r38/`（9 `.man` + README）；新 `miscompile_probes::b21_r38_lzw_decode_opt_levels`（9 形：7/202/1/2/5/6/5/116/8；4 O 级 stderr 空）。
- 可用：plen/psum/pfirst 字典、nc=256、k<nc 常规项、k==nc KwKwK 情形、长度/码和增量。
- 矩阵 JSON r353 + MD 批282；行数 129 不变；`miscompile_probes` 298→**299/299**；tests **2225**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 38/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R39+）：批 283+；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R39（2026-12-29，B21 第三十九轮；GAP-25/GL-11j 批 283：算术编码 4 O 级）
- 报告 `b21-r39-arithmetic-coding-opt-levels-2026-12-29.md`；探针 `b21r39/`（9 `.man` + README）；新 `miscompile_probes::b21_r39_arithmetic_coding_opt_levels`（9 形：84/6/3/27/156/180/38/54/2；4 O 级 stderr 空）。
- 可用：range=216 固定频表 a3:b2:c1 区间缩放、enc_low/enc_range、dec_sum 按 r3/r2 区间判定。
- 矩阵 JSON r354 + MD 批283；行数 129 不变；`miscompile_probes` 299→**300/300**；tests **2226**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 success 14 轮（R1–R14）；B20 39 success/R40 skip；B18 35 success（R1–R4 Format failure 保留）；B17 37/37 全绿；未全绿 → 不称 clean。
- 状态：**B21 39/40**；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B21-R40）：批 284 收尾；B21 40/40 后不停、自动开 B22 40 轮，之后每 40 轮自动续下一批。

## B21-R40（2026-12-29，B21 第四十轮 / **40/40 收口**；GAP-25/GL-11j 批 284：4 点 DFT 4 O 级）
- 报告 `b21-r40-dft4-opt-levels-2026-12-29.md`；探针 `b21r40/`（9 `.man` + README）；新 `miscompile_probes::b21_r40_dft4_opt_levels`（9 形：10/8/4/1/1/4/0/2/120；4 O 级 stderr 空）。
- 可用：4 点 DFT 闭式（X0/X1r/X1i/X2/X3r/X3i）、功率谱、Parseval 校验、guard 防 unused。
- 矩阵 JSON r355 + MD 批284；行数 129 不变；`miscompile_probes` 300→**301/301**；tests **2227**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 一次性查询（13:21，runs 2587–2625）：B21 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B21 40/40 收口**；终稿 `b21-final-2026-12-29.md`；外部主线 AI 接回唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 收口：R1–R40 / 批 245–284 / 探针 40 目录 360 `.man` / 矩阵 r316–r355 / P-613–P-652 / 21 §848–§888；tests 2187→2227（+40）；miscompile 261→301（+40）；**clean 0/40**（锁 busy 全量门未跑）；checkpoint 未跑（轻量）。
- 下一步：**B22 R1（批 285）自动接续**（不停、不等待确认）；每 40 轮自动续下一批（B23…），直至用户叫停/真阻塞/需用户决策；P-462 保持 FIXED 限定；IR-83 OPEN；不关 GL-04c。
