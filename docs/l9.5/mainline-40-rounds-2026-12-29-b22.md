# 主线 40 轮台账 —— B22（2026-12-29 起；用户 12:10 指令：外部主线 AI 唯一 core writer 连续制；B21 40/40 收口后不停直接开 B22）

> B22 R1–R40（GL-11j/GAP-25 批 285 起）；**B21 40/40 收口 `a4bbe524`（终稿 `b21-final-2026-12-29.md`；tests 2227；miscompile 301/301；clean 0/40）**；B20 40/40 收口 `c933bed3`（D452）；B19 40/40 收口 `910f778f`；B18 40/40 收口 `4e70c0ec`；B17 40/40 收口 `cfc68bc3`；B16 6/40（暂停时）；B15/B14/B13 40/40；B9 clean 36/40 不变；**B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批（用户 12:10 指令），直至用户明确叫停/真阻塞/需用户决策**。当前值只认 `status/manifest.json` + `HANDOFF.md`。**不改 19/B17–B21 已收口历史**。

> 台账双写：本文件 + 同内容备份 `docs/l9.5/mainline-40-rounds-2026-12-29-b22.backup.md`（每轮同写）+ 仓外 `Man本地文件\b22-work\ledger-backup.md`（防丢失）。

| 轮次 | 日期 | 主题/结论 | 计数（tests / miscompile / evidence / 门-CI） | 报告/探针 |
|---|---|---|---|---|
| B22-R1 | 2026-12-29 | **GAP-25/GL-11j 批 285：Wordle 猜词反馈（绿/黄/灰 + 重复字母计数）4 O 级**：`b22-r1-wordle-feedback-opt-levels-2026-12-29.md`——T1→5；T2→5；T3→1；T4→4；T5→3；T6→1；T7→7；T8→15；T9→4（9 形×4 O 级、stderr 空）；记录：fb 编码 g*100+y*10+gray；[i64;5] 字符码 + used[5]；先绿后黄（重复字母只匹配一次）；string_remove 逐字符；guard 防 unused；矩阵 JSON `summary.r356` + MD 批 285；行数 129 不变；`miscompile_probes` **302/302**（301→302）；tests 2228；evidence OK（131/2232/6/2226/2228）；clippy 0；contract-bi PASS；**CI：B21 查询（13:21）R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；锁 busy 全量门未跑；B22 1/40 | miscompile 302/302；clippy 0；tests 2228；evidence 131/2232/6/2226/2228；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r1-wordle-feedback-opt-levels-2026-12-29.md`；`b22r1/` |
| B22-R2 | 2026-12-29 | **GAP-25/GL-11j 批 286：Markdown 行内解析 4 O 级**：`b22-r2-markdown-inline-opt-levels-2026-12-29.md`——9 形：标题级 3、标题长 5、粗体 2、链接 2、链接文本 5、行内码 2、列表 3、斜体 2、标题行 3；`miscompile_probes` **303/303**；tests **2229**；矩阵 r357/批 286；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/2；B22 2/40 | miscompile 303/303；clippy 0；tests 2229；evidence 131/2233/6/2227/2229；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r2-markdown-inline-opt-levels-2026-12-29.md`；`b22r2/` |
| B22-R3 | 2026-12-29 | **GAP-25/GL-11j 批 287：semver 版本比较 4 O 级**：`b22-r3-semver-compare-opt-levels-2026-12-29.md`——9 形：cmp+1 0/2/1/0/2/0/0/2；最大 minor 10；矩阵 r358/批 287；`miscompile_probes` **304/304**；tests **2230**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/3；B22 3/40 | miscompile 304/304；clippy 0；tests 2230；evidence 131/2234/6/2228/2230；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r3-semver-compare-opt-levels-2026-12-29.md`；`b22r3/` |
| B22-R4 | 2026-12-29 | **GAP-25/GL-11j 批 288：自动售货机状态机 4 O 级**：`b22-r4-vending-machine-opt-levels-2026-12-29.md`——9 形：投币 10、买1 营收 15、余额不足 10、缺货 0、退款 25、找零 25、库存耗尽 2、营收 40、找零 85；矩阵 r359/批 288；`miscompile_probes` **305/305**；tests **2231**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/4；B22 4/40 | miscompile 305/305；clippy 0；tests 2231；evidence 131/2235/6/2229/2231；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r4-vending-machine-opt-levels-2026-12-29.md`；`b22r4/` |
| B22-R5 | 2026-12-29 | **GAP-25/GL-11j 批 289：电阻网络与欧姆定律 4 O 级**：`b22-r5-resistor-network-opt-levels-2026-12-29.md`——9 形：串联 30、并联 6、等值并联 5、电流 30、分压 80、功率 10、混联 15、并串 25、串阻电流 20；矩阵 r360/批 289；`miscompile_probes` **306/306**；tests **2232**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/5；B22 5/40 | miscompile 306/306；clippy 0；tests 2232；evidence 131/2236/6/2230/2232；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r5-resistor-network-opt-levels-2026-12-29.md`；`b22r5/` |
| B22-R6 | 2026-12-29 | **GAP-25/GL-11j 批 290：运动学与抛体运动 4 O 级**：`b22-r6-kinematics-opt-levels-2026-12-29.md`——9 形：自由落体 45、速度 35、射程 6、最大高度 5、t1 高度 5、t2 高度 0、落地时间 2、弹跳 6/3；矩阵 r361/批 290；`miscompile_probes` **307/307**；tests **2233**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/6；B22 6/40 | miscompile 307/307；clippy 0；tests 2233；evidence 131/2237/6/2231/2233；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r6-kinematics-opt-levels-2026-12-29.md`；`b22r6/` |
| B22-R7 | 2026-12-29 | **GAP-25/GL-11j 批 291：俄罗斯方块 4 O 级**：`b22-r7-tetris-opt-levels-2026-12-29.md`——9 形：旋转 idx 和 25/35、满行 2、两行分 3、落点 3、碰撞 1、放置满行 1、四行分 8、列 0 落点 3；矩阵 r362/批 291；`miscompile_probes` **308/308**；tests **2234**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/7；B22 7/40 | miscompile 308/308；clippy 0；tests 2234；evidence 131/2238/6/2232/2234；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r7-tetris-opt-levels-2026-12-29.md`；`b22r7/` |
| B22-R8 | 2026-12-29 | **GAP-25/GL-11j 批 292：化学式摩尔质量 4 O 级**：`b22-r8-molar-mass-opt-levels-2026-12-29.md`——9 形：H2O 18、CO2 44、C6H12O6 180、NaCl 58、CaCO3 100、H2SO4 98、CH4 16、O2 32、Fe2O3 160；矩阵 r363/批 292；`miscompile_probes` **309/309**；tests **2235**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/8；B22 8/40 | miscompile 309/309；clippy 0；tests 2235；evidence 131/2239/6/2233/2235；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r8-molar-mass-opt-levels-2026-12-29.md`；`b22r8/` |
| B22-R9 | 2026-12-29 | **GAP-25/GL-11j 批 293：贪吃蛇 4 O 级**：`b22-r9-snake-opt-levels-2026-12-29.md`——9 形：初始长 3、3 步、吃食 10、吃食长 4、撞墙 0、4 步、转向 1、3 步、自撞 0；矩阵 r364/批 293；`miscompile_probes` **310/310**；tests **2236**；行 129 不变；clippy 0；contract-bi PASS；CI：B21 查询 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；clean 0/9；B22 9/40 | miscompile 310/310；clippy 0；tests 2236；evidence 131/2240/6/2234/2236；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R28、R30 success 29；R29、R31–R39 in_progress 10；未见 failure；R40 新 run 待跑**；全量门未跑 | `b22-r9-snake-opt-levels-2026-12-29.md`；`b22r9/` |
| B22-R10 | 2026-12-29 | **GAP-25/GL-11j 批 294：Bulls and Cows 4 O 级（B22 10/40 里程碑；用户指令本轮后暂停）**：`b22-r10-bulls-cows-opt-levels-2026-12-29.md`——9 形：40/0/4/22/13/10/30/21/12；矩阵 r365/批 294；`miscompile_probes` **311/311**；tests **2237**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~14:00）B21 R1–R37 success 37；B21 R38–R40/B22 R1–R9 in_progress 12；未见 failure；clean 0/10；**B22 10/40 停（用户暂停）** | miscompile 311/311；clippy 0；tests 2237；evidence 131/2241/6/2235/2237；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R37 success 37；B21 R38–R40、B22 R1–R9 in_progress 12；未见 failure**；全量门未跑；**用户暂停** | `b22-r10-bulls-cows-opt-levels-2026-12-29.md`；`b22r10/` |
| B22-R11 | 2026-12-29 | **GAP-25/GL-11j 批 295：Blackjack / 21 点 4 O 级（暂停后恢复首轮）**：`b22-r11-blackjack-opt-levels-2026-12-29.md`——9 形：17、21、16、21、24、18、庄 21、庄 26、比大小 1；矩阵 r366/批 295；`miscompile_probes` **312/312**；tests **2238**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure；clean 0/11；B22 11/40（恢复） | miscompile 312/312；clippy 0；tests 2238；evidence 131/2242/6/2236/2238；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r11-blackjack-opt-levels-2026-12-29.md`；`b22r11/` |
| B22-R12 | 2026-12-29 | **GAP-25/GL-11j 批 296：单位换算 4 O 级**：`b22-r12-unit-conversion-opt-levels-2026-12-29.md`——9 形：212、32、100、0、254、152、9、227、18；矩阵 r367/批 296；`miscompile_probes` **313/313**；tests **2239**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure；clean 0/12；B22 12/40 | miscompile 313/313；clippy 0；tests 2239；evidence 131/2243/6/2237/2239；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r12-unit-conversion-opt-levels-2026-12-29.md`；`b22r12/` |
| B22-R13 | 2026-12-29 | **GAP-25/GL-11j 批 297：BWT 与逆 BWT 4 O 级**：`b22-r13-bwt-opt-levels-2026-12-29.md`——9 形："banana" 长 6、原串排序行 3、L0 110、L2 98、L5 97、逆变换 98/97/110、和%256 97；矩阵 r368/批 297；`miscompile_probes` **314/314**；tests **2240**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/13；B22 13/40 | miscompile 314/314；clippy 0；tests 2240；evidence 131/2244/6/2238/2240；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r13-bwt-opt-levels-2026-12-29.md`；`b22r13/` |
| B22-R14 | 2026-12-29 | **GAP-25/GL-11j 批 298：数值方法 4 O 级**：`b22-r14-numeric-methods-opt-levels-2026-12-29.md`——9 形：二分 141、牛顿 141、迭代 3、梯形 9/5、辛普森 72/4、中点 2、∛8 2；矩阵 r369/批 298；`miscompile_probes` **315/315**；tests **2241**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/14；B22 14/40 | miscompile 315/315；clippy 0；tests 2241；evidence 131/2245/6/2239/2241；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r14-numeric-methods-opt-levels-2026-12-29.md`；`b22r14/` |
| B22-R15 | 2026-12-29 | **GAP-25/GL-11j 批 299：LEB128 变长整数与 zigzag 4 O 级**：`b22-r15-varint-opt-levels-2026-12-29.md`——9 形：2、172、2、1、2、129、44、5、7；矩阵 r370/批 299；`miscompile_probes` **316/316**；tests **2242**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/15；B22 15/40 | miscompile 316/316；clippy 0；tests 2242；evidence 131/2246/6/2240/2242；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r15-varint-opt-levels-2026-12-29.md`；`b22r15/` |
| B22-R16 | 2026-12-29 | **GAP-25/GL-11j 批 300：银行家算法 4 O 级**：`b22-r16-banker-opt-levels-2026-12-29.md`——9 形：Need 7/0、首 1、计数 5、末 2、Work 10/5、序列码 13、Need 总 35；矩阵 r371/批 300；`miscompile_probes` **317/317**；tests **2243**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/16；B22 16/40 | miscompile 317/317；clippy 0；tests 2243；evidence 131/2247/6/2241/2243；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r16-banker-opt-levels-2026-12-29.md`；`b22r16/` |
| B22-R17 | 2026-12-29 | **GAP-25/GL-11j 批 301：磁盘调度 4 O 级**：`b22-r17-disk-scheduling-opt-levels-2026-12-29.md`——9 形：FCFS 64、SSTF 23、LOOK 29、首 98、SSTF 首/次/第四 65/67/14、LOOK 首/末 65/14；矩阵 r372/批 301；`miscompile_probes` **318/318**；tests **2244**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/17；B22 17/40 | miscompile 318/318；clippy 0；tests 2244；evidence 131/2248/6/2242/2244；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r17-disk-scheduling-opt-levels-2026-12-29.md`；`b22r17/` |
| B22-R18 | 2026-12-29 | **GAP-25/GL-11j 批 302：分页地址翻译与页表 4 O 级**：`b22-r18-paging-opt-levels-2026-12-29.md`——9 形：VPN 18、偏移 52、PFN 7、物理低 8 位 52、TLB 1/0、L1 1、L2 5、缺页 1；矩阵 r373/批 302；`miscompile_probes` **319/319**；tests **2245**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/18；B22 18/40 | miscompile 319/319；clippy 0；tests 2245；evidence 131/2249/6/2243/2245；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r18-paging-opt-levels-2026-12-29.md`；`b22r18/` |
| B22-R19 | 2026-12-29 | **GAP-25/GL-11j 批 303：页面置换 FIFO/OPT 4 O 级**：`b22-r19-page-replacement-opt-levels-2026-12-29.md`——9 形：FIFO 15、OPT 9、命中 5/11、首淘汰 7、不同页 6、小串 9/7/6；矩阵 r374/批 303；`miscompile_probes` **320/320**；tests **2246**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~18:47）B21 R1–R40 success 40；B22 R1–R10 success 10；未见 failure；clean 0/19；B22 19/40 | miscompile 320/320；clippy 0；tests 2246；evidence 131/2250/6/2244/2246；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；R11 新 run 待跑；未见 failure**；全量门未跑 | `b22-r19-page-replacement-opt-levels-2026-12-29.md`；`b22r19/` |
| B22-R20 | 2026-12-29 | **GAP-25/GL-11j 批 304：文件权限位运算 4 O 级（B22 20/40 里程碑）**：`b22-r20-file-permissions-opt-levels-2026-12-29.md`——9 形：1/0/1/7/5/5/4/7/6；矩阵 r375/批 304；`miscompile_probes` **321/321**；tests **2247**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/20；B22 20/40 | miscompile 321/321；clippy 0；tests 2247；evidence 131/2251/6/2245/2247；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r20-file-permissions-opt-levels-2026-12-29.md`；`b22r20/` |
| B22-R21 | 2026-12-29 | **GAP-25/GL-11j 批 305：inode 多级索引与块数 4 O 级**：`b22-r21-inode-index-opt-levels-2026-12-29.md`——9 形：12、64、0、1、2、2、1、1、14；矩阵 r376/批 305；`miscompile_probes` **322/322**；tests **2248**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/21；B22 21/40 | miscompile 322/322；clippy 0；tests 2248；evidence 131/2252/6/2246/2248；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r21-inode-index-opt-levels-2026-12-29.md`；`b22r21/` |
| B22-R22 | 2026-12-29 | **GAP-25/GL-11j 批 306：信号量 PV 与有界缓冲区生产者-消费者 4 O 级**：`b22-r22-semaphore-opt-levels-2026-12-29.md`——9 形：0、1、1、0、1、4、4、1、2；矩阵 r377/批 306；`miscompile_probes` **323/323**；tests **2249**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/22；B22 22/40 | miscompile 323/323；clippy 0；tests 2249；evidence 131/2253/6/2247/2249；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r22-semaphore-opt-levels-2026-12-29.md`；`b22r22/` |
| B22-R23 | 2026-12-29 | **GAP-25/GL-11j 批 307：TCP/AIMD 拥塞窗口 4 O 级**：`b22-r23-aimd-cwnd-opt-levels-2026-12-29.md`——9 形：8、4、9、10、4、1、4、11、5；矩阵 r378/批 307；`miscompile_probes` **324/324**；tests **2250**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/23；B22 23/40 | miscompile 324/324；clippy 0；tests 2250；evidence 131/2254/6/2248/2250；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r23-aimd-cwnd-opt-levels-2026-12-29.md`；`b22r23/` |
| B22-R24 | 2026-12-29 | **GAP-25/GL-11j 批 308：模幂与 RSA 4 O 级**：`b22-r24-rsa-modpow-opt-levels-2026-12-29.md`——9 形：5、24、195、17、161、230、65、193、1；矩阵 r379/批 308；`miscompile_probes` **325/325**；tests **2251**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/24；B22 24/40 | miscompile 325/325；clippy 0；tests 2251；evidence 131/2255/6/2249/2251；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r24-rsa-modpow-opt-levels-2026-12-29.md`；`b22r24/` |
| B22-R25 | 2026-12-29 | **GAP-25/GL-11j 批 309：表达式树 4 O 级**：`b22-r25-expression-tree-opt-levels-2026-12-29.md`——9 形：14、3、3、14、5、5、1、29、4；矩阵 r380/批 309；`miscompile_probes` **326/326**；tests **2252**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/25；B22 25/40 | miscompile 326/326；clippy 0；tests 2252；evidence 131/2256/6/2250/2252；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r25-expression-tree-opt-levels-2026-12-29.md`；`b22r25/` |
| B22-R26 | 2026-12-29 | **GAP-25/GL-11j 批 310：XML 扫描 4 O 级**：`b22-r26-xml-scan-opt-levels-2026-12-29.md`——9 形：2、2、1、2、3、1、7、60、38；矩阵 r381/批 310；`miscompile_probes` **327/327**；tests **2253**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/26；B22 26/40 | miscompile 327/327；clippy 0；tests 2253；evidence 131/2257/6/2251/2253；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r26-xml-scan-opt-levels-2026-12-29.md`；`b22r26/` |
| B22-R27 | 2026-12-29 | **GAP-25/GL-11j 批 311：红黑树 4 O 级**：`b22-r27-red-black-tree-opt-levels-2026-12-29.md`——9 形：20、10、5、2、4、1、50、0、203；矩阵 r382/批 311；`miscompile_probes` **328/328**；tests **2254**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:12）B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure；clean 0/27；B22 27/40 | miscompile 328/328；clippy 0；tests 2254；evidence 131/2258/6/2252/2254；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R10 success 10；B22 R11–R19 in_progress 9；未见 failure**；全量门未跑 | `b22-r27-red-black-tree-opt-levels-2026-12-29.md`；`b22r27/` |
| B22-R28 | 2026-12-29 | **GAP-25/GL-11j 批 312：RMQ 稀疏表 4 O 级**：`b22-r28-sparse-table-rmq-opt-levels-2026-12-29.md`——9 形：1、3、8、6、3、1、8、2、4；矩阵 r383/批 312；`miscompile_probes` **329/329**；tests **2255**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/28；B22 28/40 | miscompile 329/329；clippy 0；tests 2255；evidence 131/2259/6/2253/2255；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r28-sparse-table-rmq-opt-levels-2026-12-29.md`；`b22r28/` |
| B22-R29 | 2026-12-29 | **GAP-25/GL-11j 批 313：分类评估指标 4 O 级**：`b22-r29-classification-metrics-opt-levels-2026-12-29.md`——9 形：70、80、66、75、72、60、40、25、33；矩阵 r384/批 313；`miscompile_probes` **330/330**；tests **2256**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/29；B22 29/40 | miscompile 330/330；clippy 0；tests 2256；evidence 131/2260/6/2254/2256；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r29-classification-metrics-opt-levels-2026-12-29.md`；`b22r29/` |
| B22-R30 | 2026-12-29 | **GAP-25/GL-11j 批 314：马尔可夫链 4 O 级**：`b22-r30-markov-chain-opt-levels-2026-12-29.md`——9 形：80、20、72、28、68、31、67、32、66；矩阵 r385/批 314；`miscompile_probes` **331/331**；tests **2257**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/30；B22 30/40 | miscompile 331/331；clippy 0；tests 2257；evidence 131/2261/6/2255/2257；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r30-markov-chain-opt-levels-2026-12-29.md`；`b22r30/` |
| B22-R31 | 2026-12-29 | **GAP-25/GL-11j 批 315：朴素贝叶斯 4 O 级**：`b22-r31-naive-bayes-opt-levels-2026-12-29.md`——9 形：26、4、32、22、6、19、75、24、1；矩阵 r386/批 315；`miscompile_probes` **332/332**；tests **2258**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/31；B22 31/40 | miscompile 332/332；clippy 0；tests 2258；evidence 131/2262/6/2256/2258；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r31-naive-bayes-opt-levels-2026-12-29.md`；`b22r31/` |
| B22-R32 | 2026-12-29 | **GAP-25/GL-11j 批 316：Gini 不纯度与分裂增益 4 O 级**：`b22-r32-gini-split-opt-levels-2026-12-29.md`——9 形：48、32、48、50、48、32、0、16、33；矩阵 r387/批 316；`miscompile_probes` **333/333**；tests **2259**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/32；B22 32/40 | miscompile 333/333；clippy 0；tests 2259；evidence 131/2263/6/2257/2259；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r32-gini-split-opt-levels-2026-12-29.md`；`b22r32/` |
| B22-R33 | 2026-12-29 | **GAP-25/GL-11j 批 317：RC4 密钥流 4 O 级**：`b22-r33-rc4-opt-levels-2026-12-29.md`——9 形：235、159、119、129、183、52、202、114、167；矩阵 r388/批 317；`miscompile_probes` **334/334**；tests **2260**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/33；B22 33/40 | miscompile 334/334；clippy 0；tests 2260；evidence 131/2264/6/2258/2260；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r33-rc4-opt-levels-2026-12-29.md`；`b22r33/` |
| B22-R34 | 2026-12-29 | **GAP-25/GL-11j 批 318：Feistel 网络 4 O 级**：`b22-r34-feistel-opt-levels-2026-12-29.md`——9 形：18、52、52、143、155、91、142、91、1；矩阵 r389/批 318；`miscompile_probes` **335/335**；tests **2261**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/34；B22 34/40 | miscompile 335/335；clippy 0；tests 2261；evidence 131/2265/6/2259/2261；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r34-feistel-opt-levels-2026-12-29.md`；`b22r34/` |
| B22-R35 | 2026-12-29 | **GAP-25/GL-11j 批 319：读者-写者问题 4 O 级**：`b22-r35-reader-writer-opt-levels-2026-12-29.md`——9 形：2、1、1、1、2、1、2、2、6；矩阵 r390/批 319；`miscompile_probes` **336/336**；tests **2262**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/35；B22 35/40 | miscompile 336/336；clippy 0；tests 2262；evidence 131/2266/6/2260/2262；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r35-reader-writer-opt-levels-2026-12-29.md`；`b22r35/` |
| B22-R36 | 2026-12-29 | **GAP-25/GL-11j 批 320：RAID5 奇偶校验 4 O 级**：`b22-r36-raid5-opt-levels-2026-12-29.md`——9 形：52、12、25、33、1、1、0、2、9；矩阵 r391/批 320；`miscompile_probes` **337/337**；tests **2263**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/36；B22 36/40 | miscompile 337/337；clippy 0；tests 2263；evidence 131/2267/6/2261/2263；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r36-raid5-opt-levels-2026-12-29.md`；`b22r36/` |
| B22-R37 | 2026-12-29 | **GAP-25/GL-11j 批 321：哲学家进餐 4 O 级**：`b22-r37-philosophers-opt-levels-2026-12-29.md`——9 形：5、5、0、5、0、0、1、0、2；矩阵 r392/批 321；`miscompile_probes` **338/338**；tests **2264**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/37；B22 37/40 | miscompile 338/338；clippy 0；tests 2264；evidence 131/2268/6/2262/2264；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r37-philosophers-opt-levels-2026-12-29.md`；`b22r37/` |
| B22-R38 | 2026-12-29 | **GAP-25/GL-11j 批 322：首次适应/最佳适应动态分区分配 4 O 级**：`b22-r38-fit-allocation-opt-levels-2026-12-29.md`——9 形：3、50、1、4、30、0、40、10、9；矩阵 r393/批 322；`miscompile_probes` **339/339**；tests **2265**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/38；B22 38/40 | miscompile 339/339；clippy 0；tests 2265；evidence 131/2269/6/2263/2265；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r38-fit-allocation-opt-levels-2026-12-29.md`；`b22r38/` |
| B22-R39 | 2026-12-29 | **GAP-25/GL-11j 批 323：B 树（t=2）4 O 级**：`b22-r39-btree-opt-levels-2026-12-29.md`——9 形：5、3、20、1、10、5、50、1、19；矩阵 r394/批 323；`miscompile_probes` **340/340**；tests **2266**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~19:47）B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure；clean 0/39；B22 39/40 | miscompile 340/340；clippy 0；tests 2266；evidence 131/2270/6/2264/2266；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R14 success 14；B22 R15–R27 in_progress 13；未见 failure**；全量门未跑 | `b22-r39-btree-opt-levels-2026-12-29.md`；`b22r39/` |
| B22-R40 | 2026-12-29 | **GAP-25/GL-11j 批 324：Clock 页面置换 4 O 级（B22 40/40 收口）**：`b22-r40-clock-replacement-opt-levels-2026-12-29.md`；终稿 `b22-final-2026-12-29.md`——9 形：9、3、6、1、12、3、0、4、2；矩阵 r395/批 324；`miscompile_probes` **341/341**；tests **2267**；行 129 不变；clippy 0；contract-bi PASS；CI 查询（~20:35）B21 R1–R40 success 40；B22 R1–R29 success 29；B22 R30–R39 in_progress 10；未见 failure；clean 0/40；**B22 40/40 收口** | miscompile 341/341；clippy 0；tests 2267；evidence 131/2271/6/2265/2267；borrow 179；矩阵 129；R-12 11/11 | **CI：B21 R1–R40 success 40；B22 R1–R29 success 29；B22 R30–R39 in_progress 10；未见 failure**；全量门未跑 | `b22-r40-clock-replacement-opt-levels-2026-12-29.md`；`b22-final-2026-12-29.md`；`b22r40/` |

## B22-R1（2026-12-29，B22 第一轮；GAP-25/GL-11j 批 285：Wordle 猜词反馈 4 O 级）
- 报告 `b22-r1-wordle-feedback-opt-levels-2026-12-29.md`；探针 `b22r1/`（9 `.man` + README）；新 `miscompile_probes::b22_r1_wordle_feedback_opt_levels`（9 形：5/5/1/4/3/1/7/15/4；4 O 级 stderr 空）。
- 可用：fb 编码 g*100+y*10+gray、[i64;5] 字符码 + used[5]、先绿后黄（重复字母只匹配一次）、string_remove 逐字符、guard 防 unused。
- 矩阵 JSON r356 + MD 批285；行数 129 不变；`miscompile_probes` 301→**302/302**；tests **2228**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询（13:21）R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 1/40**；**B21 40/40 收口 `a4bbe524`**；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R2+）：批 286+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R2（2026-12-29，B22 第二轮；GAP-25/GL-11j 批 286：Markdown 行内解析 4 O 级）
- 报告 `b22-r2-markdown-inline-opt-levels-2026-12-29.md`；探针 `b22r2/`（9 `.man` + README）；新 `miscompile_probes::b22_r2_markdown_inline_opt_levels`（9 形：3/5/2/2/5/2/3/2/3；4 O 级 stderr 空）。
- 可用：count_ch、prev 初始换行符跟踪行首、string_remove 逐字符、break、字符串换行转义可用。
- 矩阵 JSON r357 + MD 批286；行数 129 不变；`miscompile_probes` 302→**303/303**；tests **2229**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 2/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R3+）：批 287+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R3（2026-12-29，B22 第三轮；GAP-25/GL-11j 批 287：语义化版本比较 semver 4 O 级）
- 报告 `b22-r3-semver-compare-opt-levels-2026-12-29.md`；探针 `b22r3/`（9 `.man` + README）；新 `miscompile_probes::b22_r3_semver_compare_opt_levels`（9 形：0/2/1/0/2/0/0/2/10；4 O 级 stderr 空）。
- 可用：fn parse 数组返回 [i64;4] 可用；fn cmp；逐字符解析 major/minor/patch；预发布 alpha/beta/rc 等级；string_eq 判等；Man 函数返回类型不能写箭头。
- 矩阵 JSON r358 + MD 批287；行数 129 不变；`miscompile_probes` 303→**304/304**；tests **2230**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 3/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R4+）：批 288+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R4（2026-12-29，B22 第四轮；GAP-25/GL-11j 批 288：自动售货机状态机 4 O 级）
- 报告 `b22-r4-vending-machine-opt-levels-2026-12-29.md`；探针 `b22r4/`（9 `.man` + README）；新 `miscompile_probes::b22_r4_vending_machine_opt_levels`（9 形：10/15/10/0/25/25/2/40/85；4 O 级 stderr 空）。
- 可用：run(ops,n) op 编码（>0 投币、-1/-2/-3 买、-4 退款）；stock/prices 数组；结果编码 change*1000000+revenue*10000+dispensed*100+credit；分段解码；guard 防 unused。
- 矩阵 JSON r359 + MD 批288；行数 129 不变；`miscompile_probes` 304→**305/305**；tests **2231**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 4/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R5+）：批 289+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R5（2026-12-29，B22 第五轮；GAP-25/GL-11j 批 289：电阻网络与欧姆定律 4 O 级）
- 报告 `b22-r5-resistor-network-opt-levels-2026-12-29.md`；探针 `b22r5/`（9 `.man` + README）；新 `miscompile_probes::b22_r5_resistor_network_opt_levels`（9 形：30/6/5/30/80/10/15/25/20；4 O 级 stderr 空）。
- 可用：series/parallel 函数（整数除法）、嵌套调用、缩放整数单位。
- 矩阵 JSON r360 + MD 批289；行数 129 不变；`miscompile_probes` 305→**306/306**；tests **2232**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 5/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R6+）：批 290+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R6（2026-12-29，B22 第六轮；GAP-25/GL-11j 批 290：运动学与抛体运动 4 O 级）
- 报告 `b22-r6-kinematics-opt-levels-2026-12-29.md`；探针 `b22r6/`（9 `.man` + README）；新 `miscompile_probes::b22_r6_kinematics_opt_levels`（9 形：45/35/6/5/5/0/2/6/3；4 O 级 stderr 空）。
- 可用：g=10 定点；自由落体/速度/射程/最大高度/轨迹/落地时间/弹跳衰减（x*6/10）。
- 矩阵 JSON r361 + MD 批290；行数 129 不变；`miscompile_probes` 306→**307/307**；tests **2233**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 6/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R7+）：批 291+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R7（2026-12-29，B22 第七轮；GAP-25/GL-11j 批 291：俄罗斯方块 4 O 级）
- 报告 `b22-r7-tetris-opt-levels-2026-12-29.md`；探针 `b22r7/`（9 `.man` + README）；新 `miscompile_probes::b22_r7_tetris_opt_levels`（9 形：25/35/2/3/3/1/1/8/3；4 O 级 stderr 空）。
- 可用：&[i64] 切片参数下标；固定数组引用 &[i64;16] 不可下标需切片；rot_cw/rot_ccw 返回 [i64;16]；full_rows、drop_row、score。
- 矩阵 JSON r362 + MD 批291；行数 129 不变；`miscompile_probes` 307→**308/308**；tests **2234**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 7/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R8+）：批 292+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R8（2026-12-29，B22 第八轮；GAP-25/GL-11j 批 292：化学式摩尔质量 4 O 级）
- 报告 `b22-r8-molar-mass-opt-levels-2026-12-29.md`；探针 `b22r8/`（9 `.man` + README）；新 `miscompile_probes::b22_r8_molar_mass_opt_levels`（9 形：18/44/180/58/100/98/16/32/160；4 O 级 stderr 空）。
- 可用：字符码数组解析元素符号（双字符 Na/Cl/Ca/Fe）+ 多位下标 + 默认 1；质量表。
- 矩阵 JSON r363 + MD 批292；行数 129 不变；`miscompile_probes` 308→**309/309**；tests **2235**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 8/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R9+）：批 293+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R9（2026-12-29，B22 第九轮；GAP-25/GL-11j 批 293：贪吃蛇 4 O 级）
- 报告 `b22-r9-snake-opt-levels-2026-12-29.md`；探针 `b22r9/`（9 `.man` + README）；新 `miscompile_probes::b22_r9_snake_opt_levels`（9 形：3/3/10/4/0/4/1/3/0；4 O 级 stderr 空）。
- 可用：body[36] 蛇身、alive/score/len/steps/food、方向编码、结果编码+分段解码、while k>0 右移、自撞排除尾格、吃食扩身。
- 矩阵 JSON r364 + MD 批293；行数 129 不变；`miscompile_probes` 309→**310/310**；tests **2236**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 查询 R1–R28、R30 success（29）；R29、R31–R39 in_progress（10）；未见 failure；R40 新 run 待跑；不 rerun；未全绿 → 不称 clean。
- 状态：**B22 9/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R10+）：批 294+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R10（2026-12-29，B22 第十轮 / 10/40 里程碑；GAP-25/GL-11j 批 294：Bulls and Cows 4 O 级；用户指令本轮后暂停）
- 报告 `b22-r10-bulls-cows-opt-levels-2026-12-29.md`；探针 `b22r10/`（9 `.man` + README）；新 `miscompile_probes::b22_r10_bulls_cows_opt_levels`（9 形：40/0/4/22/13/10/30/21/12；4 O 级 stderr 空）。
- 可用：fb2(secret,guess)、字符码数组、usedS/usedG 先公牛后母牛（重复只匹配一次）、bulls*10+cows 编码。
- 矩阵 JSON r365 + MD 批294；行数 129 不变；`miscompile_probes` 310→**311/311**；tests **2237**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~14:00）**：B21 R1–R37 success（37）；B21 R38–R40、B22 R1–R9 in_progress（12）；未见 failure；不 rerun；未全绿 → 不称 clean。
- **里程碑 B22 10/40**：批 285–294 / 探针 10 目录 90 `.man` / 矩阵 r356–r365 / P-653–P-662 / §889–§898；tests 2227→2237（+10）；miscompile 301→311（+10）；clean 0/10。
- **⏸ 暂停（用户指令“本轮结束后先暂停”）**：B22 10/40 停；**不自动开 B22-R11**；待用户恢复后从 B22-R11（批 295）继续；goal pause；不关 IR/Gate、不新开 IR/P0、不称 clean。
- 状态：**B22 10/40（PAUSED）**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## B22-R11（2026-12-29，B22 第十一轮；GAP-25/GL-11j 批 295：Blackjack / 21 点 4 O 级；暂停后恢复首轮）
- 报告 `b22-r11-blackjack-opt-levels-2026-12-29.md`；探针 `b22r11/`（9 `.man` + README）；新 `miscompile_probes::b22_r11_blackjack_opt_levels`（9 形：17/21/16/21/24/18/21/26/1；4 O 级 stderr 空）。
- 可用：cval（A=11、面牌 10）、total 软硬 A 降 10、dealer while sum<17 抽牌、比较 1/0/-1。
- 矩阵 JSON r366 + MD 批295；行数 129 不变；`miscompile_probes` 311→**312/312**；tests **2238**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~18:47）**：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（clean 需全量门）→ 不称 clean。
- **恢复**：用户 R10 后暂停 → 18:44 goal 恢复（round 33）→ 本轮 B22-R11 继续；暂停记录已清。
- 状态：**B22 11/40**（ACTIVE）；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R12+）：批 296+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R12（2026-12-29，B22 第十二轮；GAP-25/GL-11j 批 296：单位换算 4 O 级）
- 报告 `b22-r12-unit-conversion-opt-levels-2026-12-29.md`；探针 `b22r12/`（9 `.man` + README）；新 `miscompile_probes::b22_r12_unit_conversion_opt_levels`（9 形：212/32/100/0/254/152/9/227/18；4 O 级 stderr 空）。
- 可用：整数定点换算（C/F、in→mm、ft→cm、km→mi、lb→kg×100、温差）。
- 矩阵 JSON r367 + MD 批296；行数 129 不变；`miscompile_probes` 312→**313/313**；tests **2239**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 12/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R13+）：批 297+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R13（2026-12-29，B22 第十三轮；GAP-25/GL-11j 批 297：BWT 与逆 BWT 4 O 级）
- 报告 `b22-r13-bwt-opt-levels-2026-12-29.md`；探针 `b22r13/`（9 `.man` + README）；新 `miscompile_probes::b22_r13_bwt_opt_levels`（9 形：6/3/110/98/97/98/97/110/97；4 O 级 stderr 空）。
- 可用：cmp_rot 旋转比较、bwt 返回 [n, 原串行, L]、inverse_at（F 排序 + LF less+occ + row 迭代）、break。
- 矩阵 JSON r368 + MD 批297；行数 129 不变；`miscompile_probes` 313→**314/314**；tests **2240**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 13/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R14+）：批 298+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R14（2026-12-29，B22 第十四轮；GAP-25/GL-11j 批 298：数值方法 4 O 级）
- 报告 `b22-r14-numeric-methods-opt-levels-2026-12-29.md`；探针 `b22r14/`（9 `.man` + README）；新 `miscompile_probes::b22_r14_numeric_methods_opt_levels`（9 形：141/141/3/9/5/72/4/2/2；4 O 级 stderr 空）。
- 可用：整数定点二分、牛顿 √/∛、|Δ|≤1 收敛计数、梯形/辛普森/中点积分公式。
- 矩阵 JSON r369 + MD 批298；行数 129 不变；`miscompile_probes` 314→**315/315**；tests **2241**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 14/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R15+）：批 299+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R15（2026-12-29，B22 第十五轮；GAP-25/GL-11j 批 299：LEB128 变长整数与 zigzag 4 O 级）
- 报告 `b22-r15-varint-opt-levels-2026-12-29.md`；探针 `b22r15/`（9 `.man` + README）；新 `miscompile_probes::b22_r15_varint_opt_levels`（9 形：2/172/2/1/2/129/44/5/7；4 O 级 stderr 空）。
- 可用：enc_len/enc_byte/dec（LEB128 7 位组 + 续位 +128；mult*128）；zz/zz_dec zigzag。
- 矩阵 JSON r370 + MD 批299；行数 129 不变；`miscompile_probes` 315→**316/316**；tests **2242**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 15/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R16+）：批 300+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R16（2026-12-29，B22 第十六轮；GAP-25/GL-11j 批 300：银行家算法 4 O 级）
- 报告 `b22-r16-banker-opt-levels-2026-12-29.md`；探针 `b22r16/`（9 `.man` + README）；新 `miscompile_probes::b22_r16_banker_opt_levels`（9 形：7/0/1/5/2/10/5/13/35；4 O 级 stderr 空）。
- 可用：alloc/mx 扁平数组、Need 现算、finish/work/seq、changed 外循环 + 内层找可满足、释放 work+=alloc、结果打包 [i64;16]。
- 矩阵 JSON r371 + MD 批300；行数 129 不变；`miscompile_probes` 316→**317/317**；tests **2243**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 16/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R17+）：批 301+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R17（2026-12-29，B22 第十七轮；GAP-25/GL-11j 批 301：磁盘调度 4 O 级）
- 报告 `b22-r17-disk-scheduling-opt-levels-2026-12-29.md`；探针 `b22r17/`（9 `.man` + README）；新 `miscompile_probes::b22_r17_disk_scheduling_opt_levels`（9 形：64/23/29/98/65/67/65/14/14；4 O 级 stderr 空）。
- 可用：fcfs_total、sstf_at/sstf_total（used 标记 + absv 最小距离）、scan_at/scan_total（选择排序 + 先上后下 LOOK）。
- 矩阵 JSON r372 + MD 批301；行数 129 不变；`miscompile_probes` 317→**318/318**；tests **2244**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 17/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R18+）：批 302+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R18（2026-12-29，B22 第十八轮；GAP-25/GL-11j 批 302：分页地址翻译与页表 4 O 级）
- 报告 `b22-r18-paging-opt-levels-2026-12-29.md`；探针 `b22r18/`（9 `.man` + README）；新 `miscompile_probes::b22_r18_paging_opt_levels`（9 形：18/52/7/52/1/0/1/5/1；4 O 级 stderr 空）。
- 可用：addr/4096 页号、addr%4096 偏移、pt(vpn) PFN/−1、tlb_lookup、vpn/1024 与 %1024 两级索引、phys=pfn*4096+offset。
- 矩阵 JSON r373 + MD 批302；行数 129 不变；`miscompile_probes` 318→**319/319**；tests **2245**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 18/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R19+）：批 303+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R19（2026-12-29，B22 第十九轮；GAP-25/GL-11j 批 303：页面置换 FIFO/OPT 4 O 级）
- 报告 `b22-r19-page-replacement-opt-levels-2026-12-29.md`；探针 `b22r19/`（9 `.man` + README）；新 `miscompile_probes::b22_r19_page_replacement_opt_levels`（9 形：15/9/5/11/7/6/9/7/6；4 O 级 stderr 空）。
- 可用：in_frames、fifo_plain/evicts/first_evict（frames[3] + 循环指针）、opt_faults（未来最远使用）、distinct、guard。
- 矩阵 JSON r374 + MD 批303；行数 129 不变；`miscompile_probes` 319→**320/320**；tests **2246**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；R11 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 19/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R20+）：批 304+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R20（2026-12-29，B22 第二十轮 / 20/40 里程碑；GAP-25/GL-11j 批 304：文件权限位运算 4 O 级）
- 报告 `b22-r20-file-permissions-opt-levels-2026-12-29.md`；探针 `b22r20/`（9 `.man` + README）；新 `miscompile_probes::b22_r20_file_permissions_opt_levels`（9 形：1/0/1/7/5/5/4/7/6；4 O 级 stderr 空）。
- 可用：八进制常量、位字段 (m>>6)&7 / (m>>3)&7 / m&7、m&493 代替 ~umask、| 加权限位。
- 矩阵 JSON r375 + MD 批304；行数 129 不变；`miscompile_probes` 320→**321/321**；tests **2247**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:12）**：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；R20 新 run 待跑；未见 failure；不 rerun；未全绿 → 不称 clean。
- **里程碑 B22 20/40**：批 285–304 / 探针 20 目录 180 `.man` / 矩阵 r356–r375 / P-653–P-672 / §889–§908；tests 2227→2247（+20）；miscompile 301→321（+20）；clean 0/20。
- 状态：**B22 20/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R21+）：批 305+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R21（2026-12-29，B22 第二十一轮；GAP-25/GL-11j 批 305：inode 多级索引 4 O 级）
- 报告 `b22-r21-inode-index-opt-levels-2026-12-29.md`；探针 `b22r21/`（9 `.man` + README）；新 `miscompile_probes::b22_r21_inode_index_opt_levels`（9 形：12/64/0/1/2/2/1/1/14；4 O 级 stderr 空）。
- 可用：level(lb) 直接/单/双；blocks_for(size)（data=ceil(size/4096) + 索引块）；直接 12、每块 1024 指针。
- 矩阵 JSON r376 + MD 批305；行数 129 不变；`miscompile_probes` 321→**322/322**；tests **2248**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 21/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R22+）：批 306+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R22（2026-12-29，B22 第二十二轮；GAP-25/GL-11j 批 306：信号量 PV 与生产者-消费者 4 O 级）
- 报告 `b22-r22-semaphore-opt-levels-2026-12-29.md`；探针 `b22r22/`（9 `.man` + README）；新 `miscompile_probes::b22_r22_semaphore_opt_levels`（9 形：0/1/1/0/1/4/4/1/2；4 O 级 stderr 空）。
- 可用：pv(ops,n,init)（P/V 与 blocked 编码 sem*100+blocked）、prodcons（cap3，produced/consumed/fullb/emptyb/count 编码）、guard。
- 矩阵 JSON r377 + MD 批306；行数 129 不变；`miscompile_probes` 322→**323/323**；tests **2249**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 22/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R23+）：批 307+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R23（2026-12-29，B22 第二十三轮；GAP-25/GL-11j 批 307：TCP/AIMD 拥塞窗口 4 O 级）
- 报告 `b22-r23-aimd-cwnd-opt-levels-2026-12-29.md`；探针 `b22r23/`（9 `.man` + README）；新 `miscompile_probes::b22_r23_aimd_cwnd_opt_levels`（9 形：8/4/9/10/4/1/4/11/5；4 O 级 stderr 空）。
- 可用：next_cwnd（<ssthresh 翻倍 否则+1）、after_rounds、rounds_to、快恢复/超时 ssthresh=cwnd/2。
- 矩阵 JSON r378 + MD 批307；行数 129 不变；`miscompile_probes` 323→**324/324**；tests **2250**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 23/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R24+）：批 308+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R24（2026-12-29，B22 第二十四轮；GAP-25/GL-11j 批 308：模幂与 RSA 4 O 级）
- 报告 `b22-r24-rsa-modpow-opt-levels-2026-12-29.md`；探针 `b22r24/`（9 `.man` + README）；新 `miscompile_probes::b22_r24_rsa_modpow_opt_levels`（9 形：5/24/195/17/161/230/65/193/1；4 O 级 stderr 空）。
- 可用：modpow 快速幂、invmod 迭代扩展欧几里得、gcd；RSA p61/q53/n3233/φ3120/e17/d2753 加解密闭环。
- 矩阵 JSON r379 + MD 批308；行数 129 不变；`miscompile_probes` 324→**325/325**；tests **2251**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 24/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R25+）：批 309+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R25（2026-12-29，B22 第二十五轮；GAP-25/GL-11j 批 309：表达式树 4 O 级）
- 报告 `b22-r25-expression-tree-opt-levels-2026-12-29.md`；探针 `b22r25/`（9 `.man` + README）；新 `miscompile_probes::b22_r25_expression_tree_opt_levels`（9 形：14/3/3/14/5/5/1/29/4；4 O 级 stderr 空）。
- 可用：后缀 token 建树（left/right/val/ev/h/lf/inn 数组 + 栈）、四则求值、高度/叶/内部节点统计。
- 矩阵 JSON r380 + MD 批309；行数 129 不变；`miscompile_probes` 325→**326/326**；tests **2252**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 25/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R26+）：批 310+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R26（2026-12-29，B22 第二十六轮；GAP-25/GL-11j 批 310：XML 扫描 4 O 级）
- 报告 `b22-r26-xml-scan-opt-levels-2026-12-29.md`；探针 `b22r26/`（9 `.man` + README）；新 `miscompile_probes::b22_r26_xml_scan_opt_levels`（9 形：2/2/1/2/3/1/7/60/38；4 O 级 stderr 空）。
- 可用：字符码数组扫描标签（开/闭/自闭合）、depth/maxd、textlen、attr_id、decode_ent；String 实参要 &str（传字面量）。
- 矩阵 JSON r381 + MD 批310；行数 129 不变；`miscompile_probes` 326→**327/327**；tests **2253**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 26/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R27+）：批 311+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R27（2026-12-29，B22 第二十七轮；GAP-25/GL-11j 批 311：红黑树 4 O 级）
- 报告 `b22-r27-red-black-tree-opt-levels-2026-12-29.md`；探针 `b22r27/`（9 `.man` + README）；新 `miscompile_probes::b22_r27_red_black_tree_opt_levels`（9 形：20/10/5/2/4/1/50/0/203；4 O 级 stderr 空）。
- 可用：节点数组 key/l/r/par/col（0=黑/NIL、1=红）+ root；BST 插入；CLRS 修复；旋转内联（&mut i64 形参不能赋值）；height/red_count/bh 递归；校验 minbh=maxbh=2、redred 0、中序和 203。
- 矩阵 JSON r382 + MD 批311；行数 129 不变；`miscompile_probes` 327→**328/328**；tests **2254**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI：B21 R1–R40 success（40）；B22 R1–R10 success（10）；B22 R11–R19 in_progress（9）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 27/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R28+）：批 312+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R28（2026-12-29，B22 第二十八轮；GAP-25/GL-11j 批 312：RMQ 稀疏表 4 O 级）
- 报告 `b22-r28-sparse-table-rmq-opt-levels-2026-12-29.md`；探针 `b22r28/`（9 `.man` + README）；新 `miscompile_probes::b22_r28_sparse_table_rmq_opt_levels`（9 形：1/3/8/6/3/1/8/2/4；4 O 级 stderr 空）。
- 可用：build/buildmax 建 ST、qmin/qmax 两次查表、lg；p2 数组代替移位（`<<` 需 u32）；`&[i64; N]` 形参不可下标 → `&[i64]`；guard 防 unused。
- 矩阵 JSON r383 + MD 批312；行数 129 不变；`miscompile_probes` 328→**329/329**；tests **2255**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~19:47）**：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；R28 新 run 待跑；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 28/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R29+）：批 313+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R29（2026-12-29，B22 第二十九轮；GAP-25/GL-11j 批 313：分类评估指标 4 O 级）
- 报告 `b22-r29-classification-metrics-opt-levels-2026-12-29.md`；探针 `b22r29/`（9 `.man` + README）；新 `miscompile_probes::b22_r29_classification_metrics_opt_levels`（9 形：70/80/66/75/72/60/40/25/33；4 O 级 stderr 空）。
- 可用：ratio=a*100/b、准确率/精确率/召回率/特异度/F1/FPR/FNR；guard 读取 tp/fp/fn_/tn 防 unused。
- 矩阵 JSON r384 + MD 批313；行数 129 不变；`miscompile_probes` 329→**330/330**；tests **2256**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 29/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R30+）：批 314+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R30（2026-12-29，B22 第三十轮；GAP-25/GL-11j 批 314：马尔可夫链 4 O 级）
- 报告 `b22-r30-markov-chain-opt-levels-2026-12-29.md`；探针 `b22r30/`（9 `.man` + README）；新 `miscompile_probes::b22_r30_markov_chain_opt_levels`（9 形：80/20/72/28/68/31/67/32/66；4 O 级 stderr 空）。
- 可用：run(n) 返回 [s,r]（×1000）；每步 ns/nr 整数转移；结果数组可下标；/10 转 ×100；整数截断致总量漂移（4 步 998；6 步 994）。
- 矩阵 JSON r385 + MD 批314；行数 129 不变；`miscompile_probes` 330→**331/331**；tests **2257**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 30/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R31+）：批 315+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R31（2026-12-29，B22 第三十一轮；GAP-25/GL-11j 批 315：朴素贝叶斯 4 O 级）
- 报告 `b22-r31-naive-bayes-opt-levels-2026-12-29.md`；探针 `b22r31/`（9 `.man` + README）；新 `miscompile_probes::b22_r31_naive_bayes_opt_levels`（9 形：26/4/32/22/6/19/75/24/1；4 O 级 stderr 空）。
- 可用：Laplace 平滑分子/分母、sc_s/sc_h 乘式、ratio、guard；`return if` 不可 → if 语句返回。
- 矩阵 JSON r386 + MD 批315；行数 129 不变；`miscompile_probes` 331→**332/332**；tests **2258**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 31/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R32+）：批 316+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R32（2026-12-29，B22 第三十二轮；GAP-25/GL-11j 批 316：Gini 不纯度与分裂增益 4 O 级）
- 报告 `b22-r32-gini-split-opt-levels-2026-12-29.md`；探针 `b22r32/`（9 `.man` + README）；新 `miscompile_probes::b22_r32_gini_split_opt_levels`（9 形：48/32/48/50/48/32/0/16/33；4 O 级 stderr 空）。
- 可用：gini(n,p)（×100 截断）、weighted、gain、gain ratio；guard 读全中间量。
- 矩阵 JSON r387 + MD 批316；行数 129 不变；`miscompile_probes` 332→**333/333**；tests **2259**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 32/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R33+）：批 317+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R33（2026-12-29，B22 第三十三轮；GAP-25/GL-11j 批 317：RC4 密钥流 4 O 级）
- 报告 `b22-r33-rc4-opt-levels-2026-12-29.md`；探针 `b22r33/`（9 `.man` + README）；新 `miscompile_probes::b22_r33_rc4_opt_levels`（9 形：235/159/119/129/183/52/202/114/167；4 O 级 stderr 空）。
- 可用：[0i64; 256] 重复数组、KSA、PRGA、swap；key "Key"；与 Python/已知测试向量一致。
- 矩阵 JSON r388 + MD 批317；行数 129 不变；`miscompile_probes` 333→**334/334**；tests **2260**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 33/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R34+）：批 318+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R34（2026-12-29，B22 第三十四轮；GAP-25/GL-11j 批 318：Feistel 网络 4 O 级）
- 报告 `b22-r34-feistel-opt-levels-2026-12-29.md`；探针 `b22r34/`（9 `.man` + README）；新 `miscompile_probes::b22_r34_feistel_opt_levels`（9 形：18/52/52/143/155/91/142/91/1；4 O 级 stderr 空）。
- 可用：^ 异或、轮函数 F(r,k)=(3r+k)%256、4 轮加解密回环、h[10] 中间记录、if a && b。
- 矩阵 JSON r389 + MD 批318；行数 129 不变；`miscompile_probes` 334→**335/335**；tests **2261**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 34/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R35+）：批 319+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R35（2026-12-29，B22 第三十五轮；GAP-25/GL-11j 批 319：读者-写者问题 4 O 级）
- 报告 `b22-r35-reader-writer-opt-levels-2026-12-29.md`；探针 `b22r35/`（9 `.man` + README）；新 `miscompile_probes::b22_r35_reader_writer_opt_levels`（9 形：2/1/1/1/2/1/2/2/6；4 O 级 stderr 空）。
- 可用：12 步读写锁状态机（写者优先）；r/wa/wr/ww/gr/gw；h[78] 快照；if/else if 链。
- 矩阵 JSON r390 + MD 批319；行数 129 不变；`miscompile_probes` 335→**336/336**；tests **2262**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 35/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R36+）：批 320+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R36（2026-12-29，B22 第三十六轮；GAP-25/GL-11j 批 320：RAID5 奇偶校验 4 O 级）
- 报告 `b22-r36-raid5-opt-levels-2026-12-29.md`；探针 `b22r36/`（9 `.man` + README）；新 `miscompile_probes::b22_r36_raid5_opt_levels`（9 形：52/12/25/33/1/1/0/2/9；4 O 级 stderr 空）。
- 可用：^ 异或多值链、单盘重建 P^其他数据盘、校验比较/翻位检出、if 赋标志、stripe%n、容量。
- 矩阵 JSON r391 + MD 批320；行数 129 不变；`miscompile_probes` 336→**337/337**；tests **2263**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 36/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R37+）：批 321+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R37（2026-12-29，B22 第三十七轮；GAP-25/GL-11j 批 321：哲学家进餐 4 O 级）
- 报告 `b22-r37-philosophers-opt-levels-2026-12-29.md`；探针 `b22r37/`（9 `.man` + README）；新 `miscompile_probes::b22_r37_philosophers_opt_levels`（9 形：5/5/0/5/0/0/1/0/2；4 O 级 stderr 空）。
- 可用：朴素先左后右死锁（持 5/等 5/吃 0/死锁 1）vs 资源有序（吃 5/持 0/等 0/死锁 0）；容量 2；guard 读全计数。
- 矩阵 JSON r392 + MD 批321；行数 129 不变；`miscompile_probes` 337→**338/338**；tests **2264**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 37/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R38+）：批 322+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R38（2026-12-29，B22 第三十八轮；GAP-25/GL-11j 批 322：首次适应/最佳适应动态分区分配 4 O 级）
- 报告 `b22-r38-fit-allocation-opt-levels-2026-12-29.md`；探针 `b22r38/`（9 `.man` + README）；新 `miscompile_probes::b22_r38_fit_allocation_opt_levels`（9 形：3/50/1/4/30/0/40/10/9；4 O 级 stderr 空）。
- 可用：sim(blocks,reqs,nreqs,mode)→[allocs,fails,firstblock,remaining,firstrem]；u[6] 占用标志；首次适应/最佳适应整块分配（不分割）；guard 读 ff/bf。
- 矩阵 JSON r393 + MD 批322；行数 129 不变；`miscompile_probes` 338→**339/339**；tests **2265**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 38/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R39+）：批 323+；B22 40/40 后不停、自动开 B23 40 轮，之后每 40 轮自动续下一批。

## B22-R39（2026-12-29，B22 第三十九轮；GAP-25/GL-11j 批 323：B 树 4 O 级）
- 报告 `b22-r39-btree-opt-levels-2026-12-29.md`；探针 `b22r39/`（9 `.man` + README）；新 `miscompile_probes::b22_r39_btree_opt_levels`（9 形：5/3/20/1/10/5/50/1/19；4 O 级 stderr 空）。
- 可用：keys[32×4]/ch[32×5]（子 stride=5）/nk[32]；迭代插入+路径栈；4 键分裂提升 keys[1]；根分裂；insum/find/height/min/max。
- 教训：`[-1i64; N]` 负常量重复字面量 E-UNSUPPORTED → 循环写 −1；ch stride=4 会越界覆盖并死循环（曾超时）→ stride=5；一次定向测试 -Os 因旧被杀进程的 stale temp 目录(32256) permission denied，重跑通过（87.7s）。
- 矩阵 JSON r394 + MD 批323；行数 129 不变；`miscompile_probes` 339→**340/340**；tests **2266**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- CI 查询（~19:47）：B21 R1–R40 success（40）；B22 R1–R14 success（14）；B22 R15–R27 in_progress（13）；未见 failure；不 rerun；未全绿（全量门未跑）→ 不称 clean。
- 状态：**B22 39/40**；B21 40/40 收口 `a4bbe524`；外部主线 AI 唯一 core writer（D459/D460）；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。
- 下一步（B22-R40）：批 324 收口轮 → 终稿 `b22-final-2026-12-29.md` + 里程碑 CI 查询 + 自动开 B23。

## B22-R40（2026-12-29，B22 第四十轮 / 收口轮；GAP-25/GL-11j 批 324：Clock 页面置换 4 O 级）
- 报告 `b22-r40-clock-replacement-opt-levels-2026-12-29.md`；探针 `b22r40/`（9 `.man` + README）；新 `miscompile_probes::b22_r40_clock_replacement_opt_levels`（9 形：9/3/6/1/12/3/0/4/2；4 O 级 stderr 空）。
- 可用：fr[3]/rf[3]/hand 环形扫描；引用位清零二次机会；缺页/命中/淘汰/首次/末次计数；guard 读全计数。
- 矩阵 JSON r395 + MD 批324；行数 129 不变；`miscompile_probes` 340→**341/341**；tests **2267**；clippy 0；contract-bi PASS（sha `58cd568f…`）；borrow 179；R-12 11/11。
- **CI 查询（~20:35）**：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun；未全绿 → 不称 clean。
- **B22 40/40 收口**：R1–R40（批 285–324）；探针 40 目录/360 `.man`（累计 80/720）；矩阵 r356–r395；P-653–P-692；§889–§928；tests 2227→2267（+40）；miscompile 301→341（+40）；clean 0/40；终稿 `b22-final-2026-12-29.md`。
- 下一步：不停，自动开 **B23 R1（批 325）**；B23 40/40 后同样自动续下一批；IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；不发布/P0 不 waiver/L2；不预判 v57；P-462 FIXED 限定（D434）。

## B22 收口（2026-12-29；40/40）
- **范围**：B22 R1–R40（GAP-25/GL-11j 批 285–324）；外部主线 AI 唯一 core writer（D459/D460）；B21 40/40 收口 `a4bbe524` 后不停；用户暂停后 R11 恢复。
- **计数**：tests 2227→**2267**（+40）；`miscompile_probes` 301→**341/341**（+40）；探针 **40 目录/360 `.man`**（累计 80 目录/720 `.man`）；矩阵 r356–r395（129 行不变）；P-653–P-692；21 §889–§928；borrow 179；R-12 11/11。
- **CI（~20:35 查询）**：B21 R1–R40 success（40）；B22 R1–R29 success（29）；B22 R30–R39 in_progress（10）；R40 新 run 待跑；未见 failure；不 rerun；未全绿 → **不称 clean**。
- **门/锁**：锁 busy → 全量门未跑；clean **0/40**（B21 clean 0/40 不变）；不称 clean/安全。
- **状态**：IR-83 OPEN；GL-04c 未关闭；GL-07 F1；Gate-L NOT_PASSED；1.0 未完成；P-462 FIXED 限定（D434）；不发布/P0 不 waiver/L2；不预判 v57；D398 待用户。
- **下一批**：不停，自动开 **B23（批 325 起；R1=r396）**；B23 40/40 后继续按 40 轮自动续批。
