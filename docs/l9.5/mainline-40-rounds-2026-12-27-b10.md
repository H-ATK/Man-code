# 主线 B10 R1–R40 台账（2026-12-27 起；紧接 B9 40/40 收口；B10-R1 = 原 R41+）——门/CI/回填/状态

> 角色：主线 AI（唯一 core writer，l-borrow 热区；B10 40 轮，每轮一个可验证 Gate-L/GAP-03 主线增量 + 测试/证据/文档/状态/提交推送/CI/回填/清理；每轮自动下一轮；B10 40 轮跑完自停并写摘要）。
> 启动：用户 2026-12-27“继续。开40轮。每轮结束后自动下一轮。”；**B10 非 B9**（B9 40/40 收口、clean 31/40、P36 终稿 `9b03b5a3`/verify `d2f5814e` 状态不变；B10 不混入 B9 clean；CI 重跑 R32/R36/R40 属 B9/P36 复核，D354 全绿、clean 31/40 待 independent/verify 复核，不预判 40/40 clean）。
> 范围：① IR-83 冻结保守 FP 收窄（A40 族/A47/A16-D10/A13–A18/B6/B7/B13/B14 等；非 FN/P0 族）+ GAP-03 残余；② Gate-L 其他关键块（GL-11 其余、GL-04、GL-08/09/10）中主线 core 可行项（按 Lead/清单）；③ CI 每轮尝试/记录；④ 测试/证据/文档/状态/提交/推送/回填/清理；P0 不 waiver；L2；IR-83 保持 OPEN（不关闭/不新开 IR/P0 族）；不预判 v57；不发布；不代签；不宣称 Gate-L/1.0 完成。

## 轮次表

| 轮 | 日期 | 内容 | 门/CI | clean | 备注 |
|---|---|---|---|---|---|
| B10-R1 | 2026-12-27 | **R41+ FP 收窄：FnOnce 闭包消费路径敏感计数（A40 族 FP 修复；`check_closure_consumption`）**；A40 族（if/else 各一次、提前返回守卫、if/else 各 return、分支 alias 各一次）→ 允；顺序/join/循环/同分支两次/alias 后复用 → 拒；A47 仍 FP；回归 `fn_once_path_sensitive_consumption_b10r1`（4 允+7 拒）；borrow 168→**169**；测试 1901；矩阵 110 行；探针 `b10r1/` | 定向预检绿（R-12 11/11 sha `FE522860B20647BC`；real_bench；17 套件；clippy 0）；**B10-R1 head CI run `52088269927` = **success 4/4****；**D354：R32/R36/R40 重跑 4/4 绿；D355 clean 复核：P36a/P36c clean、P36b/P36 不 clean、B9 clean 36/40；IR-83 OPEN；用户选 C → Gate-L 其他关键块** | 待回填（B10 首轮；非 B9） | 报告 `b10-r1-path-sensitive-closure-consumption-2026-12-27.md` |
| B10-R2 | 2026-12-27 | **R42+ FP 收窄：只读内层闭包两次（A47）修复**——`closure_consumption_inherited` 全局继承上下文；`check_closure_consumption` 闭包体 seed 仅取 inherited；只读内层两次/外层两次/别名/嵌套链 → 允（Q1–Q4）；可消费内层两次/循环/alias/嵌套/别名链 → 仍拒（Q5–Q10）；回归 `readonly_nested_closure_twice_b10r2`（4 允+6 拒）；borrow 169→**170**；测试 1902；矩阵 111 行（FP 9；FIXED 10）；探针 `b10r2/`；B10 非 B9 | 定向预检绿（R-12 11/11 sha `9C0F06712078DD95`；real_bench；17 套件；clippy 0）；B10-R2 head CI runs `52090083299`/`52090107261`（排队/进行中；待回填）；B9 clean 36/40（D355） | 待回填（B10 第二轮） | 报告 `b10-r2-readonly-nested-closure-2026-12-27.md` |
| B10-R3 | 2026-12-27 | **R43+ FP 收窄：`&mut` 字段隐式重借用（A16/D10）修复**——`check_mut_ref_copy_out` 放行具名 `&mut` ← 投影 `&mut` 来源（非内部名）；事实层合成等价 `&mut *place` Borrow；允 A1/A2/A6/A7/A3/A4/G3/G5/G6/G7/B1/B2；拒 G1/G4/A10/A5/A9/G8/G9；R7-R7 3 处 needle 更新（DB/DC/EC 仍拒；BL for-each 内部名保持拒）；新 `implicit_reborrow_and_mut_field_b10r3`（10 允+4 拒）；borrow 170→**171**；测试 1903；矩阵 112 行（FP 7；FIXED 12）；探针 `b10r3/`；**D363：本轮单次推送（code+docs+state 合 1 commit；不单独 hash-fix）** | 定向预检绿（R-12 11/11 sha `D4BBFB8853B3C1FD`；17 套件+real_bench；clippy 0）；B10-R3 head CI 见回填（单次 push） | 待回填（B10 第三轮） | 报告 `b10-r3-implicit-reborrow-2026-12-27.md`；提交哈希见 git log（本轮单 commit） |
| B10-R4 | 2026-12-27 | **R44+ FP 收窄：捕获后共享读同被捕获路径（A13）修复**——`closure_body_is_pure_read` + `stmt_is_readonly_root_use`（标量 Int/Float/Bool/Char 守卫）；R32 捕获窗口放行纯只读闭包+外部标量只读读；允 K3/L3/L4/L5；拒 L1 写（E0506）/L2 FnMut 读（E0502）/L6 读根（E0506）；R32 捕获后移出聚合仍拒；新 `shared_read_after_closure_capture_b10r4`（4 允+3 拒）；borrow 171→**172**；测试 1904；矩阵 113 行（FP 6；FIXED 13）；探针 `b10r4/`；**D363 本轮单次推送（code+docs+state 合 1 commit）** | 定向预检绿（R-12 11/11 sha `7C3DBD39FD620647`；17 套件+real_bench；clippy 0）；B10-R4 head CI 见回填（单次 push） | 待回填（B10 第四轮） | 报告 `b10-r4-shared-read-after-capture-2026-12-27.md`；提交哈希见 git log |
| B10-R5 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化（core-first）**：新增 `miscompile_probes::b10_closure_reborrow_probes_across_opt_levels`——B10-R1–R4 允许形状（A40 分支/提前返回、A47 只读内层两次、A16/D10 隐式重借、A13 共享读）在 `-O0/-O2/-O3/-Os` 四级运行值断言（5→5/5/10/7/10）；miscompile_probes 8→9；总测试 1904→**1905**；borrow 172 不变；**CI 回填**：R1 4/4；R2 代码 head 4/4、hash-fix windows audit flake（如实）；R3 4/4；R4 in_progress；**D363 单次推送** | miscompile_probes 9/9；R-12 11/11；clippy 0；evidence OK（129/1909/6/1903/1905）；B10-R5 head CI 见回填 | 待回填（B10 第五轮） | 报告 `b10-r5-miscompile-probes-b10-shapes-2026-12-27.md`；提交哈希见 git log |
| B10-R6 | 2026-12-27 | **GL-04a core-first：`drop(p.s)` 自有聚合字段显式析构**——HIR `is_drop_place` 允许直接局部或自有 Struct/Tuple 字段链；lowering 既有字段 place（mark moved + Drop{place} + 作用域末仅析构剩余字段）；允 D1（→1）/E8 嵌套（→2）/E9 条件（→7）/Vec 字段（→7）；拒 D2/D3（E-USE-AFTER-MOVE）、E1（E-DOUBLE-DROP）、E2/E3（E-BORROW-CONFLICT）、E4（E-DROP-COPY）、E5/E6/E7（E-DROP-REF）；Rust 对照 R1/R4/R6 允、R2 E0382；R3 临时/R5 经 Box 保守（Rust 允）；旧限制测试更新；新 `drop_owned_field_moves_out_b10r6`（4 允+9 拒）；总测试 1905→**1906**；矩阵 114 行（CLOSED 85）；探针 `b10r6/`；**D363/D365 单次推送** | drop_frontend 10/10；field_moves/init_flow/box_field_move/borrow_soundness/real_bench 无失败；R-12 11/11（sha `2C126DB76A6A847A`）；clippy 0；evidence OK（129/1910/6/1904/1906）；B10-R6 head CI 见回填 | 待回填（B10 第六轮） | 报告 `b10-r6-drop-field-gap-04a-2026-12-27.md`；提交哈希见 git log |
| B10-R7 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 2（core-first）**：`miscompile_probes::b9_b10_closure_drop_probes_across_opt_levels`——B9 闭包允许形状（链别名一次→21、分支别名各一次→21、只读别名两次→42）+ B10-R6 字段析构（`drop(p.s)`→1、嵌套→2、条件→7）；6 案例×4 O 级运行值断言；miscompile_probes 9→**10**；总测试 1906→**1907**；**CI 回填**：R4 4/4、R5 4/4、R6 in_progress、R2 hash-fix flake 如实；**D363/D365 单次推送** | miscompile_probes 10/10；R-12 11/11（sha `2C126DB76A6A847A`）；clippy 0；evidence OK（129/1911/6/1905/1907）；B10-R7 head CI 见回填 | 待回填（B10 第七轮） | 报告 `b10-r7-miscompile-probes-batch2-2026-12-27.md`；A14/N1/N3 复现、move-out-of-ref M1–M6 安全探针、GAP-07/GL-04c 现状调研（R7 未改代码） |
| B10-R8 | 2026-12-27 | **GAP-03 FP 收窄：嵌套只读闭包深捕获路径（A14）修复**——`closure_capture_paths_deep` + `closure_capture_moves_deep`（递归内层闭包路径/移出；喂内层 env 复制不记 moved；写入捕获路径计入）；`closure_paths`/`env_cap_paths`/`env_cap_moves` 用 deep；允 N1/N2/N3（→23）、R2 FnMut arr+移 w（→30）、R4（→23）、Q4 NLL（→11）；拒 Q1 写捕获/Q2 移捕获/Q3 直接捕获后移/R1 FnMut 写 w+移 w/R3 FnMut arr 写+读 arr[1]；Rust 对照 R1 E0505/R2 允/R3 E0503/R4 允；新 `nested_readonly_closure_capture_b10r8`（5 允+5 拒）；borrow 172→**173**；总测试 **1908**；矩阵 115 行（FP 5；FIXED 14；CLOSED 86）；探针 `b10r8/`；**D363/D365 单次推送** | borrow 173/0；closure/drop/field/init/real_bench/miscompile 10/10 无失败；R-12 11/11（sha `F413AD210324015A`）；clippy 0；evidence OK（129/1912/6/1906/1908）；**CI 回填：R6 4/4；R7 53ca27c6 in_progress；R8 待** | 待回填（B10 第八轮） | 报告 `b10-r8-nested-closure-deep-capture-2026-12-27.md`；提交哈希见 git log |
| B10-R9 | 2026-12-27 | **GAP-03 矩阵复核/回归锁（非新修复）：A15 FnMut 写 env 字段当前实测已允**——矩阵 A15 由 FP 更正为 CLOSED（R31 时点滞后；R7 探针首见；非 R49 新修）；新增 **A55**（FnMut 存活期访问不相交 `sa.w` 仍保守拒；Rust 允）；新 `fmut_env_write_b10r9`（4 允+1 拒）；允 A15_1→9/A15_2→9/A15_3→5/A15_4→18；拒 A15_5 闭包存活期外部读同路径；A15_6/A15_7 保守；borrow 173→**174**；总测试 **1909**；矩阵 116 行（CLOSED 87；FP 5）；探针 `b10r9/`；**D363/D365 单次推送** | borrow 174/0；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1913/6/1907/1909）；**CI 回填：R7 in_progress；R8 queued；R9 待** | 待回填（B10 第九轮） | 报告 `b10-r9-a15-fmut-matrix-recheck-2026-12-27.md`；D366 账单核对（net $0；不欠 $300）；提交哈希见 git log |
| B10-R10 | 2026-12-27 | **GAP-03 矩阵复核/回归锁（非新修复）：B7 `vec_extend(vv, &[i64])` 当前实测已允**——矩阵 B7 由 FP 更正为 CLOSED（R27/R32 时点滞后）；允 B7a→2/B7b→3/B7c→1/B7d→1（Rust extend_from_slice 允）；B6 值传递 Vec 仍 FP（E-TYPE-MISMATCH）；B8 W2 切片保守拒（E-BORROW-CONFLICT）；B13/B14/A17/A18 保持；新 `vec_extend_i64_slice_b10r10`（4 允+2 拒）；borrow 174→**175**；总测试 **1910**；矩阵 116 行（CLOSED 88；FP 4）；探针 `b10r10/`；**D363/D365 单次推送** | borrow 175/0；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1914/6/1908/1910）；**CI 回填：R7 4/4；R8 in_progress；R9 in_progress；R10 待** | 待回填（B10 第十轮） | 报告 `b10-r10-b7-vec-extend-matrix-recheck-2026-12-27.md`；提交哈希见 git log |
| B10-R11 | 2026-12-27 | **GAP-03 FP 收窄：A17 闭包经共享引用调用（间接读 env）修复**——`closure_body_is_pure_read` 扩展（共享引用 + 只读派生值调用参数；`ro` 集；仍拒可变引用/聚合/投影写/移出）；允 A17a→22/A17d→22/A17e→42；拒 A17b 写（E0506）/A17c 移 w（E0505）；Rust 对照对齐；新 `indirect_env_shared_ref_b10r11`（3 允+2 拒）；borrow 175→**176**；总测试 **1911**；矩阵 117 行（FP 4；FIXED 15；CLOSED 89）；探针 `b10r11/`；**D363/D365 单次推送** | borrow 176/0；R-12 11/11（sha `3B1B8AAED74B439F`）；示例 19 正确；clippy 0；evidence OK（129/1915/6/1909/1911）；**CI 回填：R8/R9 in_progress；R10 待；R11 待** | 待回填（B10 第十一轮） | 报告 `b10-r11-indirect-env-shared-ref-2026-12-27.md`；提交哈希见 git log |
| B10-R12 | 2026-12-27 | **GAP-03 矩阵复核 + 边界发现：A18 细化**——只读闭包存活期写根/写捕获路径/捕获前写根 → 拒（Rust E0506 对齐）；死亡后写/读根 → 允（Rust OK）；**⚠ 新发现 A57（FN-DIFF 候选；IR-83 同族；报 Lead 判；不写成安全）**：FnMut 闭包（`||{sa.arr[0]...=9}` / `||{sa.w...=9}`）存活期外部写根 `p5.a` → **Man 允（run=9/18）/ Rust E0506**（env 持 `&mut p5` 副本 + 外部写根；运行时同一位置顺序写；无双重释放）；含后续 `sa.w` 读/移 → 拒；新 `root_write_after_capture_b10r12`（3 拒+3 允；仅对齐项）；borrow 176→**177**；总测试 **1912**；矩阵 118 行（CLOSED 90；FP 3；FN-DIFF 4）；探针 `b10r12/`；**D363/D365 单次推送** | borrow 177/0；R-12 11/11（sha `0F8CDC9F39FFADBA`）；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912）；**CI 回填：R8/R9/R10/R11 待；R12 待** | 待回填 + **A57 报 Lead 判** | 报告 `b10-r12-a18-root-write-reclass-2026-12-27.md`；提交哈希见 git log |
| B10-R13 | 2026-12-27 | **task-125 / R-03 修复（GL-07 CLI 契约）**：`lanc termcheck` 进 `--help` 与 `termcheck --help`（`cli::subcommand_help` + `usage_text`）；`termcheck` 多余参数 exit 2（同 `lsp`）；tests/cli 帮助表 + tests/checks help_lists 加 termcheck；**`contract-cli -CheckOnly` 0 fail/0 warn/1 info PASS；`contract-all -CheckOnly` 0 fail/0 warn/5 info PASS（R-03 warn 清零）**；cli 65/65；help_lists 1/1；R-12 11/11（sha `04520CD34D33E5CB`）；示例 19 正确；clippy 0；测试 1912 不变；**18 §8.1/§8.2/§10「未写 usage」待 docs/Lead 同步**；**D363/D365 单次推送** | contract-cli 0 fail/0 warn PASS；contract-all 0 fail/0 warn PASS；cli 65/65；help_lists 1/1；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912） | 待回填（B10 第十三轮） | 报告 `b10-r13-r03-termcheck-help-2026-12-27.md`；task-125 完成；提交哈希见 git log |
| B10-R14 | 2026-12-27 | **A57 收紧（IR-83 同族；非新 IR/P0 族）**：FnMut 闭包存活期外部写根 → **拒**（对齐 Rust E0506）——`env_of` caps 把内部名临时 `&mut` 引用解析回具名聚合 `sa`；根规则对 ref→聚合取聚合内 `&mut` 字段根（p1..p6）；A18d/A18h 由 R52 Man 允（run=9/18）→ **现拒**；A18a/c/e/g/i 仍拒；A18b→21/A18j→16/A18f→42 仍允；R1 拒；R2→30/R4→23/N1–N3→23/Q1–Q3 拒/A15_1–4 允/A15_5–7 拒 全部保持；`root_write_after_capture_b10r12` +A18d/A18h 拒（3+2 拒、3 允）；borrow **177/0**；总测试 **1912** 不变；R-12 11/11（sha `981F691B917D620D`）；矩阵 118 行（FP 3；FN-DIFF 3；FIXED 16）；探针 `b10r14/`；**D363/D365 单次推送** | borrow 177/0；closure/drop/field/init/real_bench/miscompile(10/10)/checks 无失败；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912）；**CI 回填：R10–R12 in_progress；R13 待；R14 待** | 待回填（B10 第十四轮） | 报告 `b10-r14-a57-tighten-fmut-root-write-2026-12-27.md`；提交哈希见 git log |
| B10-R15 | 2026-12-27 | **GAP-03 FP 收窄：A17 嵌套间接闭包修复**——`closure_body_is_pure_read(body, fns, types, depth)` 递归（允许内层闭包构造/只读 env 复制；`Statement::Panic` 视为纯只读；`allow_call_arg` 允许 ro 局部含投影）；移出判定用 deep moves；嵌套只读闭包 → 外部标量读放行；允 C1→23/C4→42；拒 C2 写（E0506）/C3 移 w（E0505）；Rust 对照对齐；A57 兄弟 B1–B6 均拒；新 `nested_indirect_env_b10r15`（2 允+2 拒）；borrow 177→**178**；总测试 **1913**；矩阵 119 行（CLOSED 91；FP 3；FIXED 16）；探针 `b10r15/`；**D363/D365 单次推送** | borrow 178/0；closure/drop/field/init/real_bench/miscompile(10/10)/checks/cli 无失败；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1917/6/1911/1913）；**CI 回填：R13 in_progress；R14 待；R15 待** | 待回填（B10 第十五轮） | 报告 `b10-r15-a17-nested-pure-read-2026-12-27.md`；提交哈希见 git log |
| B10-R16 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 3**：新 `miscompile_probes::b10_closure_probes_batch3_across_opt_levels`——B10-R8–R15 的 9 个允许形状 × 4 O 级（-O0/-O2/-O3/-Os）运行值（a17_read=22、a17e_read_w=42、a14_nested_write=23、r2_nested_fmut=30、a15_twice=5、a18b_after=30、c1_nested_indirect=23、b7_vec_extend=2）全部相符；`miscompile_probes` 10→**11/11**；A17 经 `&mut` 函数调用边界 D1–D5 均拒（Rust E0506/E0505 对齐；无新增 Man-允/Rust-拒 缺口）；总测试 1913→**1914**；R-12 11/11；clippy 0；evidence OK（129/1918/6/1912/1914）；**D363/D365 单次推送** | miscompile_probes 11/11；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1918/6/1912/1914）；**CI 回填：R14 in_progress；R15 待；R16 待** | 待回填（B10 第十六轮） | 报告 `b10-r16-gap25-batch3-opt-probes-2026-12-27.md`；探针 `b10r16/`；提交哈希见 git log |
| B10-R17 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 4（所有权/析构侧）**：新 `miscompile_probes::b10_ownership_probes_batch4_across_opt_levels`——7 个允许形状 × 4 O 级运行值（drop_field=7、drop_tuple=9、drop_nested=12、mixed_path=3、enum_match_move=2、enum_num=5、string_len=4）全部相符；边界：`drop(p.s)` 后再 `drop(p)` → E-USE-AFTER-MOVE（保守拒）；字面条件混合路径 + 之后读 → E-USE-AFTER-MOVE（须运行期条件/形参）；`miscompile_probes` 11→**12/12**；总测试 1914→**1915**；R-12 11/11；clippy 0；evidence OK（129/1919/6/1913/1915）；**D363/D365 单次推送** | miscompile_probes 12/12；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1919/6/1913/1915）；**CI 回填：R14/R15 in_progress；R16 queued；R17 待** | 待回填（B10 第十七轮） | 报告 `b10-r17-gap25-batch4-ownership-probes-2026-12-27.md`；探针 `b10r17/`；提交哈希见 git log |
| B10-R18 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 5（早期 B10 FP 修复侧）**：新 `miscompile_probes::b10_early_closure_probes_batch5_across_opt_levels`——B10-R1–R4 允许形状 8×4 O 级运行值（r1_branch_once=21、r2_inner_twice=42、r2_nested_chain=42、r2_alias_twice=42、r3_reborrow_field=7、r3_reborrow_nested=30、r4_shared_read=42、r4_sibling_read=44）全部相符、stderr 空；覆盖 R1 FnOnce 路径敏感消费、R2 A47 只读嵌套两次、R3 A16/D10 隐式重借用、R4 A13 共享读；`miscompile_probes` 12→**13/13**；总测试 1915→**1916**；R-12 11/11；clippy 0；evidence OK（129/1920/6/1914/1916）；**D363/D365 单次推送** | miscompile_probes 13/13；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1920/6/1914/1916）；**CI 回填：R15/R16/R17 in_progress；R18 待** | 待回填（B10 第十八轮） | 报告 `b10-r18-gap25-batch5-early-closure-probes-2026-12-27.md`；探针 `b10r18/`；提交哈希见 git log |
| B10-R19 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 6（补充覆盖）**：新 `miscompile_probes::b10_late_closure_probes_batch6_across_opt_levels`——B10-R6–R15 其余允许形状 8×4 O 级运行值（r1_early_return=21、r1_both_return=21、r3_array_elem=7、r2_chain_arr=2、a15_fmut_env=18、a14_n1_move_w=23、a18j=16、a18f=42）全部相符、stderr 空；覆盖 R1 C2/C7、R3 A6 数组元素、R2 A47 链+数组、R9/A15、R8/A14 N1、R12/A18j/A18f；边界：helper 两分支都 return 仍需尾随 return（E-MISSING-RETURN 语法）；`miscompile_probes` 13→**14/14**；总测试 1916→**1917**；R-12 11/11；clippy 0；evidence OK（129/1921/6/1915/1917）；**D363/D365 单次推送** | miscompile_probes 14/14；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1921/6/1915/1917）；**CI 回填：R15–R18 in_progress；R19 待** | 待回填（B10 第十九轮） | 报告 `b10-r19-gap25-batch6-late-closure-probes-2026-12-27.md`；探针 `b10r19/`；提交哈希见 git log |
| B10-R20 | 2026-12-27 | **B10 半程审计（docs-only；`[skip ci]`）**：119 行矩阵 JSON/MD 一致；borrow 178、miscompile 14、evidence 129/1921/6/1915/1917、台账 19/19、探针 16 目录、R1–R19 提交映射全核对相符；**CI 回填：R1–R14 4/4 success（R2 hash-fix ca25ee99 windows audit flake 单列）；R15–R19 in_progress**（R15–R18 Ubuntu test success，windows/linux-full 进行中）；**全量门未跑**（ai-write.lock 被其他 agent 持有；不抢锁/不跑 check.cmd）→ B10 半程 clean 结论待全量门+CI+verify；半程 20/40；FP 3（B6/B13/A55）+FP-STRUCT 1（B14）；B6/B13/B14 冻结（需 Vec/place 结构改造）；清理自有临时 256 项；**B10 非 B9；IR-83 OPEN** | 审计只读；evidence OK（最近 129/1921/6/1915/1917）；无代码/测试改动；CI 待 R15–R19 收尾 | 全量门待锁窗口；R15–R19 CI 待回填 | 报告 `b10-r20-halfway-audit-2026-12-27.md`；提交哈希见 git log |
| B10-R21 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 7（拒绝侧/错误路径）**：新 `miscompile_probes::b10_probe_archive_reject_side_batch7`——以 B10 探针归档为输入，31 例拒绝侧 `--check`/`--run` 均 exit 1 + `error[E-BORROW-CONFLICT]`；8 例允许侧归档 `--check` exit 0；**发现并修复归档缺陷**：`b10r1/C10_if_then_else_use_reject.man` 缺 `take_w2`（原报 E-RESOLVE-UNDEFINED）→ 补 helper 后 exit 1 + E-BORROW-CONFLICT（README 注记）；`miscompile_probes` 14→**15/15**；总测试 1917→**1918**；R-12 11/11；clippy 0；evidence OK（129/1922/6/1916/1918）；**D363/D365 单次推送** | miscompile_probes 15/15；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1922/6/1916/1918）；**CI 回填：R15 4/4 success；R16–R19 in_progress；R21 待** | 全量门待锁窗口；R16–R19 CI 待回填 | 报告 `b10-r21-gap25-batch7-reject-side-2026-12-27.md`；提交哈希见 git log |
| B10-R22 | 2026-12-27 | **A55 收窄（IR-83 同族；非新 IR/P0 族）**：FnMut 闭包存活期外部访问**不相交**字段 → **允**（对齐 Rust 2021 不相交捕获）——`closure_capture_paths`/`_deep` 记录 FnMut 写路径（跳过 Deref、Index 截断）；捕获窗口 cap_paths 接受映射到具名聚合的临时 `&mut` 条目；跳过 env 捕获 `&mut` 聚合临时引用的整根 `&mut sa` 事实；A55a 移出 `sa.w`→30、A55b 读 `sa.w`→30、A55c 写 `sa.w` 时读 `sa.arr`→30；A15_6/A15_7/B2/B6 归档由拒→允（30/30/16/16）；同路径仍拒（A55d E0503/A55e E0506）；A18d/A18h/B1/B3/B4/B5 仍拒；新 `fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）；`fmut_env_write_b10r9` +4 允；`b10_probe_archive_reject_side_batch7` 拒绝侧 27+允许侧 12；borrow 178→**179**；总测试 1918→**1919**；R-12 11/11（sha `06FA7FE956B3A8E9`）；矩阵 119 行（A55=FIXED；FP 2；FIXED 17）；探针 `b10r22/`；**用户暂停令（D379）：R22 后暂停，不开始 R23+** | borrow 179/0；miscompile 15/15；closure/drop/field/init/real_bench/enum_drop/checks 无失败；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1923/6/1917/1919）；**全量门未跑（锁 busy）；CI 回填：R15/R16 4/4、R17–R19/R21 in_progress；R22 待** | **R22 后暂停（D379）；不开始 R23+；恢复等用户指令** | 报告 `b10-r22-a55-disjoint-fnmut-2026-12-27.md`；提交哈希见 git log |
| B10-R23 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 8（A55 运行值；D380 恢复后首轮）**：新 `miscompile_probes::b10_a55_disjoint_probes_batch8_across_opt_levels`——A55 允许形状归档 7×4 O 级运行值（A55a=30、A55b=30、A55c=10（9+1）、A15_6=30、A15_7=30、B2=16、B6=16）全部相符、stderr 空；`b10_probe_archive_reject_side_batch7` 增补拒绝侧 +4（A55d/A55e/B3/B5）+ 允许侧 +3（A55a/b/c）→ 拒绝侧 31、允许侧 15；`miscompile_probes` 15→**16/16**；总测试 1919→**1920**；R-12 11/11；clippy 0；evidence OK（129/1924/6/1918/1920）；**CI 回填：R1–R19、R21 全部 4/4 success；R22 in_progress**；**D363/D365 单次推送** | miscompile_probes 16/16；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；clippy 0；evidence OK（129/1924/6/1918/1920）；**CI：R22 in_progress；R23 待** | 全量门待锁窗口；R22/R23 CI 待回填 | 报告 `b10-r23-gap25-batch8-a55-runtime-2026-12-27.md`；提交哈希见 git log |
| B10-R24 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 9（A17 &mut 调用允许形状 + D1–D5 拒绝侧）**：新 `miscompile_probes::b10_a17mut_unit_probes_batch9_across_opt_levels`——`fn wr_sa(x:&mut SA){x.w.inner.r.a=9}`；`f=||{wr_sa(&mut sa);1}` 调用后读源→10、仅调用→1（2×4 O 级相符、stderr 空）；D1–D5 拒绝侧入 batch7（拒绝侧 31→36）；**⚠ 新发现（报 Lead 判；不新开 IR/P0 族；不写成安全）**：`b10r24/A17mut_div_store_void`——闭包体调用 `!` 返回函数 → `--check` 允但 `--run` clang 失败 `store void`（codegen bug；编译失败；非静默错编译；Rust 允）；`miscompile_probes` 16→**17/17**；总测试 1920→**1921**；R-12 11/11；clippy 0；evidence OK（129/1925/6/1919/1921）；**CI：R22/R23 in_progress**；**D363/D365 单次推送** | miscompile_probes 17/17；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；clippy 0；evidence OK（129/1925/6/1919/1921）；**CI：R22、R23 in_progress；R24 待** | **新发现报 Lead 判**；全量门待锁窗口；R22/R23/R24 CI 待回填 | 报告 `b10-r24-gap25-batch9-a17mut-2026-12-27.md`；探针 `b10r24/`；提交哈希见 git log |
| B10-R25 | 2026-12-27 | **GAP-25/GL-11j P1 codegen 修复（Lead D382；task-140；非 P0/IR）——A59：闭包体 never 返回调用不再 `store void`**——`l-codegen-llvm/src/emit.rs` Assign 无值跳过 `Unit` → `Unit \| Never`；`b10r24/A17mut_div_store_void.man`：`--check` 允；`--emit-ir` -O0/-O2/-O3/-Os 全部成功、IR 无 `store void`、含 `unreachable`（**不运行**：`wr_sa` 不返回会 hang）；新 `b10_r25_never_call_in_closure_compiles`；`miscompile_probes` 17→**18/18**；l-codegen-llvm 16/16；closure/drop/field/init/real_bench/enum_drop/checks 无失败；borrow 179 不变；R-12 11/11（sha `01996AC0CE60B0B2`）；总测试 1921→**1922**；矩阵 **120 行**（A59=FIXED；FIXED 18）；**CI：R22/R23/R24 全部 4/4 success**；**D363/D365 单次推送** | miscompile_probes 18/18；l-codegen-llvm 16/16；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1926/6/1920/1922）；**CI：R1–R24（R20 skip）全 4/4；R25 待** | 全量门待锁窗口；R25 CI 待回填 | 报告 `b10-r25-never-call-codegen-fix-2026-12-27.md`；探针 `b10r24/`；提交哈希见 git log |
| B10-R26 | 2026-12-27 | **GAP-25/GL-11j 错编译检测体系化·批 10（Never 边界）**：新 `miscompile_probes::b10_r26_never_codegen_boundaries`——R25 修复泛化：`diverge()` 在 main 语句/if 体内/tuple 前置/`|| -> !` 闭包（N1/N8/N6/N5b）4 形状 × 4 O 级 `--emit-ir` 成功、无 `store void`、含 `unreachable`（**不运行**：不返回→hang）；**⚠ GAP-03 新残余 A60（报 Lead 判；非新 IR/P0 族；不写成安全/已实现）**：Never 强制转换未实现——`match` never 分支 / `return diverge()` / `let x:i64 = diverge()` → `--check` 报内部 `E-MIR-MISMATCH`（Man 拒/Rust 允；编译拒绝非静默；非 FN）；`miscompile_probes` 18→**19/19**；总测试 1922→**1923**；R-12 11/11；clippy 0；evidence OK（129/1927/6/1921/1923）；矩阵 **121 行**（A60=GAP-03；GAP-03 3）；探针 `b10r26/`；**CI：R25 in_progress**；**D363/D365 单次推送** | miscompile_probes 19/19；R-12 11/11（sha `01996AC0CE60B0B2`）；示例 19 正确；clippy 0；evidence OK（129/1927/6/1921/1923）；**CI：R25 in_progress；R26 待** | **A60 报 Lead 判**；全量门待锁窗口；R25/R26 CI 待回填 | 报告 `b10-r26-never-boundaries-a60-2026-12-27.md`；探针 `b10r26/`；提交哈希见 git log |
| B10-R27 | 2026-12-27 | **GAP-03 A60 修复（R67；FP 收窄；非新 IR/P0 族）——Never（`!`）强制转换 → 允（match 分支/return/let/实参/闭包 return；对齐 Rust）**：① `l-mir/src/verify.rs` Assign 放行 Never→T；② `l-codegen-llvm/src/emit.rs` `llty=="void"` 不 store（同 R25）；③ `l-hir/src/check.rs` match 分支合并（Never arm 强转；首/后续 arm 均支持）；T1 match never arm→**5**、T2 match never else→**7**、T3 无标注 match→**5**（4 O 级）；只编译（4 O 级 emit-ir 无 `store void`）：b10r26 N3/N4/N7 + b10r27 U1/U2/U3；新 `miscompile_probes::b10_r27_never_coercion_a60`；`miscompile_probes` 19→**20/20**；borrow 179；l-mir/l-hir/l-codegen-llvm、closure/drop/field/init/real_bench/enum_drop/checks 无失败；R-12 11/11（sha `61F76BD21DA1D45A`）；总测试 1923→**1924**；矩阵 **121 行**（A60=FIXED；GAP-03 3→2；FIXED 19）；探针 `b10r27/`；**CI：R25/R26 in_progress**；**D363/D365 单次推送** | miscompile_probes 20/20；borrow 179/0；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1928/6/1922/1924）；**CI：R25/R26 in_progress；R27 待** | 全量门待锁窗口；R25–R27 CI 待回填 | 报告 `b10-r27-never-coercion-a60-fix-2026-12-27.md`；探针 `b10r27/`；提交哈希见 git log |
| B10-R28 | 2026-12-27 | **GAP-03 A61 修复（R68；FP 收窄；非新 IR/P0 族）——`&&`/`||` 操作数 Never（`!`）→ bool 强制转换（短路保留；对齐 Rust）**：① `l-hir/src/check.rs` And/Or 允许 Never 操作数（仍走 lower_short_circuit）；② `l-codegen-llvm/src/emit.rs` `Rvalue::Use(p)` 对 `llvm_ty=="void"`（Never 局部）不发 `load void`（初版只改 HIR 曾发 `load void` → clang 失败），返回占位值+void；Assign void 跳过 store（R25/R27）；X1 `c=true; c\|\|diverge()`→**1**、X2 `c=false; c&&diverge()`→**2**（4 O 级；短路保留）；X3/X4（会发散）4 O 级 emit-ir 成功、无 `load void`/`store void`、含 `unreachable`；新 `miscompile_probes::b10_r28_never_logical_a61`；`miscompile_probes` 20→**21/21**；borrow 179/0；l-mir/l-hir/l-codegen-llvm、closure/drop/field/init/real_bench/enum_drop/checks 无失败；R-12 11/11（sha `88C170AAB2199DFB`）；总测试 1924→**1925**；矩阵 **122 行**（A61=FIXED；FIXED 20）；探针 `b10r28/`；**CI：R22–R27 全部 4/4 success；R28 待**；**⏸ 用户暂停令（21:0x）：R28 后暂停，不开始 R29+** | miscompile_probes 21/21；borrow 179/0；R-12 11/11；示例 19 正确；clippy 0；evidence OK（129/1929/6/1923/1925）；**CI：R1–R19、R21、R22–R27 4/4；R28 待** | **⏸ R28 后暂停（用户指令）；不开始 R29+；恢复等用户指令**；全量门待锁窗口 | 报告 `b10-r28-never-logical-a61-fix-2026-12-27.md`；探针 `b10r28/`；提交哈希见 git log |

## B10-R1（2026-12-27，B10 第一轮；R41+）— A40 族保守 FP 修复（闭包消费路径敏感计数）；CI R32/R36/R40 重跑 4/4 绿（D354；clean 待复核）

- **背景**：D340 冻结 A40 族（if/else 各一次、提前返回守卫、if/else 各 return、分支 alias 各一次；Rust 允/Man 拒）；D350 记录 B10-R1 WIP（路径敏感计数）；D352 用户选 B 临时公开 → 重跑 R32/R36/R40；D353 保持 public；**D354 CI 全绿（R32 att3/R36 att2/R40 att2 均 4/4 success）；clean 31/40；P36/B9 clean 待 independent/verify 复核；不预判 40/40 clean**。
- **修（`crates/l-borrow/src/check.rs` `check_closure_consumption`）**：使用计数由扁平出现次数改为 **CFG 前向 may-count**（`in_max[b][local]` 最大已用次数 cap 2；块内累加；循环块 use 标 `looped`）；仅路径总使用 ≥2 或循环块 use 拒。
- **验证**：允 C1（if/else 各一次）/C2（提前返回）/C7（if/else 各 return）/C3（分支 alias 各一次）；拒 C4（顺序）/C5/C10（join 后用）/C6（先用后分支）/C8（循环）/C9（alias 后复用）/C11（同分支两次）/C12（分支内 alias 两次）；Rust 对照允 C1/C2；拒 C4/C5/C6/C8/C9/C11/C12（E0382）；r37 25 例、r38 13 例、r39 25 例回归保持（L7/M7 由拒→允 = 本轮修复；P7 仍拒 = A47）。
- **测试/计数**：新 `fn_once_path_sensitive_consumption_b10r1`（4 允+7 拒）；`borrow_soundness` **169/169**（168→169）；总测试 **1901**；`closure_owned_capture` 7/7；`checks` 406；`l-borrow` 6/6；`real_bench` 通过；17 套件无失败；R-12 **11/11**（sha `FE522860B20647BC`）；示例 19 正确；clippy 0；evidence OK（129/1905/6/1899/1901；B2 169/checks 406）。
- **矩阵**：110 行（`CLOSED 81 / FP 10 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 9`）；A40 族=FIXED B10-R1；A49=CLOSED B10-R1；A47=FP（B10+）；探针 `p36-rust-diff-probes/b10r1/`。
- **状态**：**IR-83 [P0] OPEN（v56 83/OPEN 8；P0 4：IR-01/02/03/83；P2 4；closed 67；P0 45/41；不关闭、不新开 IR）**；**B9 40/40 收口（clean 36/40（R1–R32、R37–R40）；R33–R36 不 clean；P36a clean/P36b 不 clean/P36c clean/P36 不 clean（D355）；P36 终稿 `9b03b5a3`/verify `d2f5814e` 验收）**；**B10 1/40（R1 收口；非 B9；不混入 B9 clean）**；**A40 族 FIXED B10-R1；A47 仍 FP**；**FN=2 族 R34/R35/R37/R38/R39 修复；FN-OPEN 0**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。
- **文档/证据**：`b10-r1-path-sensitive-closure-consumption-2026-12-27.md`、矩阵 R41 版（110 行）、`p36-rust-diff-probes/b10r1/`、P-293、21 §528、B10 台账本文件、17/三环 B10-R1、HANDOFF、manifest。

## 待续（B10-R2+）
- A47 只读内层两次（区分只读/可消费捕获闭包）；A16/D10 `&mut` 字段隐式重借用；A13/A14/A15/A17/A18；B6/B7/B13/B14；GAP-03 E5/E6；Gate-L 其他关键块（GL-11 其余、GL-04、GL-08/09/10）按 Lead/清单；CI 重跑/clean 复核由 Lead/independent/verify 主导；B10 40 轮跑完自停并写摘要。

## B10-R2（2026-12-27，B10 第二轮；R42+）— 只读捕获闭包在内层闭包体中两次（A47 保守 FP 修复；`closure_consumption_inherited` 全局继承上下文）
- **旧**：R39 起闭包体 cap 载入的 Closure 局部一律当可消费 → 只读内层两次（`f=|| sa.w.inner.r.a; g=|| { f(); f() }; g()`；Rust 允）被拒（A47 保守 FP；非 FN）。
- **修（`crates/l-borrow/src/check.rs`）**：新增 `closure_consumption_inherited`（全局不动点：闭包体继承的可消费 cap 集合；只读捕获闭包不传播；可消费捕获闭包→inherited cap）；`check_closure_consumption` 闭包体 seed 仅取 `inherited_caps`。
- **验证**：允 Q1 只读内层两次/Q2 外层两次/Q3 只读 alias 两次/Q4 只读嵌套链两次；拒 Q5 可消费内层两次/Q6 循环/Q7 alias/Q8 嵌套/Q9 别名链/Q10 外层两次；Rust 允 Q1–Q4、拒 Q5–Q10（E0382）；r37/r38/r39/b10r1 探针回归保持（P7 现允=A47；FN-2 全拒；C 系 A40 保持）。
- **测试/计数**：新 `readonly_nested_closure_twice_b10r2`（4 允+6 拒）；`borrow_soundness` 169→**170**；总测试 **1902**；R-12 **11/11**（sha `9C0F06712078DD95`）；示例 19 正确；real_bench/17 套件/l-borrow/clippy 通过；evidence OK（129/1906/6/1900/1902；B2 170/checks 406）。
- **矩阵**：111 行（`CLOSED 82 / FP 9 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 10`）；A47=FIXED B10-R2；A50=CLOSED B10-R2；探针 `b10r2/`。
- **状态**：**B9 40/40 收口；clean 36/40（R1–R32、R37–R40）；P36a/P36c clean、P36b/P36 不 clean（D355）**；**B10 2/40（B10 非 B9、不混入 B9 clean）**；**IR-83 [P0] OPEN（v56 83/OPEN 8；P0 4；P2 4；closed 67；P0 45/41；留 Gate-L/GAP-03 收口阶段）**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。
- **文档/证据**：`b10-r2-readonly-nested-closure-2026-12-27.md`、矩阵 R42 版、`p36-rust-diff-probes/b10r2/`、P-294、21 §529、17/三环 B10-R2、HANDOFF、manifest。

## B10-R3（2026-12-27，B10 第三轮；R43+）— `&mut` 字段/元素隐式重借用（A16/D10 保守 FP 修复；事实层合成等价 `&mut *place`）
- **旧**：R7-R7 起 `let g: &mut Pair = sa.w.r`（字段/嵌套/数组元素/元组；捕获/非捕获）一律按“复制 &mut”拒（A16/D10 保守 FP）；Rust 语义为隐式重借用。
- **修（`crates/l-borrow/src/check.rs`）**：① `check_mut_ref_copy_out` ② 具名 `&mut` 目标 ← 投影 `&mut` 来源（`!is_internal_name`）放行；② 事实层合成等价 Borrow（root=来源局部、path=投影+Deref、MUT；持有者/NLL 同显式 `&mut *place`）；内部名（`<for-*>` 等）保持原拒绝。
- **验证**：允 A1/A2/A6/A7/A3/A4/G3/G5/G6/G7/B1/B2（Rust 允）；拒 G1（E0505）/G4（E0506）/A10（重初始化）/A5/A9（E0499 探针基数）/G8（调用实参仍保守）/G9（字段赋值）；H1/H2 显式链既有保守；R7-R7 测试 3 处 needle 随语义更新（DB 两副本仍拒=E0499 冲突；DC/EC 复制后写根仍拒=无法写入 z1；BL for-each 仍拒=内部名守卫）；r37/r38/r39/b10r1/b10r2 探针回归保持。
- **测试/计数**：新 `implicit_reborrow_and_mut_field_b10r3`（10 允+4 拒）；`borrow_soundness` 170→**171**；总测试 **1903**；R-12 **11/11**（sha `D4BBFB8853B3C1FD`）；示例 19 正确；17 套件+real_bench；l-borrow 6/6；clippy 0；evidence OK（129/1907/6/1901/1903；B2 171/checks 406）。
- **矩阵**：112 行（`CLOSED 83 / FP 7 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 12`）；A16/D10=FIXED B10-R3；A51=CLOSED B10-R3；探针 `b10r3/`。
- **D363 成本红线**：本轮起每轮 **1 次推送**（code+docs+state 合 1 commit；不再单独 hash-fix/docs push）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 3/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R4（2026-12-27，B10 第四轮；R44+）— 捕获后共享读同被捕获路径（A13 保守 FP 修复；纯只读闭包 + 外部标量只读读）
- **旧**：`let f = || sa.w.inner.r.a; let t = sa.w.inner.r.a; f()`（只读闭包捕获后共享读同路径；Rust 共享读允）被 R32 捕获窗口规则拒（A13 FP）。
- **修（`crates/l-borrow/src/check.rs`）**：新增 `closure_body_is_pure_read`（无投影赋值/移出/调用/可变借用；仅 Use/算术/转换/比较）与 `stmt_is_readonly_root_use`（目标简单局部、来源 `q.path`、场所类型标量 Int/Float/Bool/Char）；R32 捕获窗口规则对“纯只读闭包 + 外部标量只读读”放行；写/移出/可变借用/FnMut 仍拒。
- **验证**：允 K3 共享读同路径/L3 调用后读/L4 兄弟读/L5 多调用前读；拒 L1 写同路径（E0506）/L2 FnMut 外部读（E0502）/L6 读根（E0506）；R32 `b9r32_capture_then_move_captured_w_rejected` 保持拒（标量守卫）；r37/r38/r39/b10r1–b10r3 探针回归保持。
- **测试/计数**：新 `shared_read_after_closure_capture_b10r4`（4 允+3 拒）；`borrow_soundness` 171→**172**；总测试 **1904**；R-12 **11/11**（sha `7C3DBD39FD620647`）；示例 19 正确；17 套件+real_bench；l-borrow 6/6；clippy 0；evidence OK（129/1908/6/1902/1904；B2 172/checks 406）。
- **矩阵**：113 行（`CLOSED 84 / FP 6 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 13`）；A13=FIXED B10-R4；A52=CLOSED B10-R4；探针 `b10r4/`。
- **D363 成本红线**：本轮 1 次推送（code+docs+state 合 1 commit；不单独 hash-fix/docs push）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 4/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R5（2026-12-27，B10 第五轮）— GAP-25/GL-11j 错编译检测体系化：B10 修复形状的多 O 级运行探针（core-first；非 FP）
- **D364**：R1–R3 为 FP 系列；R4=A13 FP（如实标注）；**R5 core-first：GAP-25/GL-11j**。
- **新增** `miscompile_probes::b10_closure_reborrow_probes_across_opt_levels`：A40 分支/提前返回（R41）、A47 只读内层两次（R42）、A16/D10 隐式重借（R43）、A13 共享读（R44）→ 在 `-O0/-O2/-O3/-Os` 断言运行值（5/5/10/7/10 退出码）；含 `#[panic_handler]`；防 B10 修复引入错编译。
- **验证**：`miscompile_probes` **9/9**（原 8+新 1；5 案例×4 O 级）；clippy 0；R-12 11/11（sha `7C3DBD39FD620647`）；示例 19 正确；evidence OK（129/1909/6/1903/1905；测试 1905；borrow 172 不变）。
- **B10 CI 回填**：R1 `52088269927` 4/4 success；R2 代码 head `4c3b5cb6` 4/4 success、hash-fix head `ca25ee99` windows audit flake（audit.rs:805 `struct_fields_read_back_in_declaration_order`；已知偶发族；linux/arm/linux-full success；不写成 clean）；R3 `e0932e40` run `52091469025` 4/4 success；R4 `8b8e4d85` in_progress；R5 本轮单次 push 待回填。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 5/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；**D363：每轮单次推送**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R6（2026-12-27，B10 第六轮；core-first）— GL-04a Drop 全语义：`drop(p.s)` 自有聚合字段显式析构
- **旧**：`drop(v)` 只允许直接局部；`drop(p.s)` 一律 E-DROP-REF（GL-04a 剩余边界；Rust 允）。
- **修**：`crates/l-hir/src/check.rs` `is_drop_place`（直接局部或自有 Struct/Tuple 字段链；拒临时/下标/解引用/经引用或 Box 字段）；lowering 既有字段 place 机制复用（mark moved + Drop{place} + 作用域末仅析构剩余字段）。
- **验证**：允 D1→1 / E8 嵌套→2 / E9 条件→7 / Vec 字段→7（`--run` 运行值）；拒 D2/D3（E-USE-AFTER-MOVE）、E1（E-DOUBLE-DROP）、E2/E3（E-BORROW-CONFLICT）、E4（E-DROP-COPY）、E5/E6/E7（E-DROP-REF）；Rust 对照 R1/R4/R6 允、R2 E0382；R3 临时字段/R5 经 Box 保守（Rust 允；→后续）；`emit-mir` D1 `drop(_1.s)`（无整根/重复 drop）。
- **测试/计数**：新 `drop_owned_field_moves_out_b10r6`（4 允+9 拒）；旧限制测试更新（field_moves/init_flow/box_field_move 改临时/Box 字段负例；dap 注释）；`drop_frontend` 9→10；总测试 **1906**；borrow 172 不变；R-12 11/11（sha `2C126DB76A6A847A`）；miscompile_probes 9/9；示例 19 正确；clippy 0；evidence OK（129/1910/6/1904/1906）。
- **矩阵**：114 行（`CLOSED 85 / FP 6 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 13`）；A53=CLOSED B10-R6；探针 `b10r6/`。
- **D363/D365**：本轮 1 次推送；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 6/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R7（2026-12-27，B10 第七轮；core-first）— GAP-25/GL-11j 错编译检测体系化·批 2：B9 闭包允许形状 + B10-R6 字段析构 多 O 级运行探针
- **新增** `miscompile_probes::b9_b10_closure_drop_probes_across_opt_levels`（6 案例×4 O 级）：P1 链别名一次→21；P2 分支别名各一次→21；P3 只读别名两次→42；P4 `drop(p.s)`→1；P5 嵌套 `drop(o.p.s)`→2；P6 条件 drop→7；drop 探针独立最小 fixture（免 W-UNUSED-VARIABLE 污染 stderr）。
- **验证**：`miscompile_probes` 9→**10/10**；总测试 **1907**；borrow 172 不变；clippy 0；R-12 11/11（sha `2C126DB76A6A847A`）；示例 19 正确；evidence OK（129/1911/6/1905/1907）。
- **CI 回填**：R4 `8b8e4d85` run `52092558692` 4/4 success；R5 `cdcebc93` run `52093080639` 4/4 success；R6 `633fb3c8` run `52094542777` in_progress；R2 hash-fix `ca25ee99` windows audit flake（如实）；R1/R3 4/4。
- **R7 调研（未改代码）**：A14 复现（N1/N3：嵌套闭包根捕获粗化）；A15 当前已允（K1/K2/N4；矩阵状态待复核）；move-out-of-ref 安全探针 M1–M6 全拒（无 FN）；GAP-07 剩余为硬件/内核 ENV 或 GL-08 FFI（ABI 版本）；GL-04c 需多 crate 设计（`SpinLock`/`Once`/线程/litmus/SMP 未做）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 7/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；**D363/D365：每轮单次推送**；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R8（2026-12-27，B10 第八轮；GAP-03 FP 收窄）— 嵌套只读闭包深捕获路径（A14 修复）
- **旧**：嵌套闭包 f 的 env 复制整根 `sa`；capture paths=[]、被记移出整根 → 捕获后移出/读不相交 `sa.w` 误拒（A14 FP）。
- **修（`crates/l-borrow/src/check.rs`）**：`closure_capture_paths_deep`（递归内层闭包路径经外层 cap 前缀拼接；喂内层 env 复制不粗化；写入捕获路径计入）；`closure_capture_moves_deep`（喂内层 env 复制替换为内层真正移出；内层只读不记 moved）；`closure_paths`/`env_cap_paths`/`env_cap_moves` 用 deep。
- **验证**：允 N1→23/N2→23/N3→23/R2→30/R4→23/Q4→11；拒 Q1 写捕获/Q2 移捕获/Q3 直接捕获后移/R1 FnMut 写 w+移 w/R3 FnMut arr 写+读 arr[1]；Rust 对照 R1 E0505/R2 允/R3 E0503/R4 允 → 对齐。
- **测试/计数**：新 `nested_readonly_closure_capture_b10r8`（5 允+5 拒）；`borrow_soundness` 172→**173**；总测试 **1908**；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；closure/drop/field/init/real_bench/miscompile 10/10 无失败；clippy 0；evidence OK（129/1912/6/1906/1908；B2 173/checks 406）。
- **CI 回填**：R6 `633fb3c8` run `52094542777` 4/4 success；R7 `53ca27c6` run `52095012418` in_progress；R1/R3/R4/R5 4/4；R2 hash-fix windows audit flake 如实。
- **矩阵**：115 行（`CLOSED 86 / FP 5 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`）；A14=FIXED B10-R8；A54=CLOSED B10-R8；探针 `b10r8/`。
- **D363/D365**：本轮 1 次推送；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 8/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R9（2026-12-27，B10 第九轮；GAP-03 矩阵复核）— A15 FnMut 写 env 字段当前已允（矩阵更正 + 回归锁；A55 残留）
- **复核**：矩阵 A15 原为 R31 时点 FP（拒）；当前实测**已允**（R7 探针 K1/K2/N4 首见；B9 后期/B10 轮次引入；非 R49 新修）；A15 → CLOSED B10-R9；新增 A55（FnMut 存活期访问不相交 `sa.w` 仍保守拒；Rust 2021 不相交捕获允）→ FP→B10+。
- **验证**：允 A15_1→9/A15_2→9/A15_3→5/A15_4→18；拒 A15_5 闭包存活期外部读同路径（Rust 拒；正确）；A15_6/A15_7 保守拒（A55）。
- **测试/计数**：新 `fmut_env_write_b10r9`（4 允+1 拒）；`borrow_soundness` 173→**174**；总测试 **1909**；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1913/6/1907/1909；B2 174/checks 406）。
- **CI 回填**：R7 `53ca27c6` run `52095012418` in_progress；R8 `f8778fc3` run `52096155174` queued；R1/R3–R6 4/4；R2 hash-fix windows audit flake 如实。
- **矩阵**：116 行（`CLOSED 87 / FP 5 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`）；A15=CLOSED B10-R9；A55=FP；探针 `b10r9/`。
- **D366**：用户 mm.pdf 核对：gross $318.79 / discount $318.79 / net $0.00；无支付/订阅 → **不欠 $300**；public 免费；成本纪律继续；不代付。
- **D363/D365**：本轮 1 次推送；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 9/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R10（2026-12-27，B10 第十轮；GAP-03 矩阵复核）— B7 `vec_extend(vv, &[i64])` 当前已允（矩阵更正 + 回归锁；B6 值传递仍 FP）
- **复核**：矩阵 B7 为 R27/R32 时点 FP（拒）；当前实测**已允**（Rust extend_from_slice 允；Rust 编译 OK）→ B7=CLOSED B10-R10（非新修；归因未逐轮溯源）。
- **保持**：B6 值传递 `Vec<P>` → E-TYPE-MISMATCH（仍 FP）；B8 `W2` 切片 → E-BORROW-CONFLICT（保守对齐）；B13 `&mut *vec_get` → E-TYPE-MISMATCH；B14 写 → E-NOT-A-PLACE；A17 间接 env → 拒（FP）；A18 根写 → 拒（Rust 亦 E0506）。
- **验证**：允 B7a→2/B7b→3/B7c→1/B7d→1；拒 B6/B8。
- **测试/计数**：新 `vec_extend_i64_slice_b10r10`（4 允+2 拒）；`borrow_soundness` 174→**175**；总测试 **1910**；R-12 11/11（sha `F413AD210324015A`）；示例 19 正确；clippy 0；evidence OK（129/1914/6/1908/1910；B2 175/checks 406）。
- **CI 回填**：R7 `53ca27c6` run `52095012418` 4/4 success；R8 `f8778fc3` in_progress；R9 `7d14524a` in_progress；R1/R3–R6 4/4；R2 hash-fix windows audit flake 如实。
- **矩阵**：116 行（`CLOSED 88 / FP 4 / FP+UNVERIFIED 1 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 14`）；B7=CLOSED B10-R10；探针 `b10r10/`。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 10/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R11（2026-12-27，B10 第十一轮；GAP-03 FP 收窄）— A17 闭包经共享引用调用（间接读 env）——纯只读体扩展
- **旧**：`let f = || rd_sa(&sa);` 捕获路径整根 → 闭包存活期外部读 `sa.arr[0].inner.r.a`/`sa.w.inner.r.a` 被拒（A17 FP）。
- **修（`crates/l-borrow/src/check.rs`）**：`closure_body_is_pure_read` 扩展——允许共享引用与只读派生值调用参数（`ro` 集）；仍拒可变引用/聚合/投影写/移出；纯只读闭包+外部标量只读读放行（A13 守卫复用）。
- **验证**：允 A17a→22/A17d→22/A17e→42；拒 A17b 写（Rust E0506）/A17c 移 w（E0505）；Rust 对照对齐。
- **测试/计数**：新 `indirect_env_shared_ref_b10r11`（3 允+2 拒）；`borrow_soundness` 175→**176**；总测试 **1911**；R-12 11/11（sha `3B1B8AAED74B439F`）；示例 19 正确；clippy 0；evidence OK（129/1915/6/1909/1911；B2 176/checks 406）。
- **矩阵**：117 行（`CLOSED 89 / FP 4 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 15`）；A17=FIXED B10-R11；A56=CLOSED B10-R11；探针 `b10r11/`。
- **CI 回填**：R1/R3–R7 4/4；R2 hash-fix windows audit flake 如实；R8/R9 in_progress；R10 待；R11 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 11/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R12（2026-12-27，B10 第十二轮；GAP-03 矩阵复核 + 边界发现）— A18 细化；**A57 新发现（FN-DIFF 候选；IR-83 同族；报 Lead 判）**
- **A18 细化**：只读闭包存活期写根/写捕获路径/捕获前写根 → 拒（Rust E0506 对齐）；死亡后写/读根 → 允（Rust OK）→ A18=CLOSED B10-R12（对齐项）。
- **⚠ A57 新发现**：FnMut 闭包（`||{sa.arr[0]...=9}` / `||{sa.w...=9}`）存活期外部写根 `p5.a` → **Man 允（run=9/18）/ Rust E0506**；env 持 `&mut p5` 副本 + 外部写根；运行时同一位置顺序写（无双重释放/错值）；含后续 `sa.w` 读/移（A18g/A18i）→ 拒；**IR-83 同族；是否 P0/FN-DIFF 由 Lead 判；不新开 IR/P0 族；不写成安全**。
- **测试/计数**：新 `root_write_after_capture_b10r12`（3 拒+3 允；仅对齐项）；`borrow_soundness` 176→**177**；总测试 **1912**；R-12 11/11（sha `0F8CDC9F39FFADBA`）；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912；B2 177/checks 406）。
- **矩阵**：118 行（`CLOSED 90 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 4 / FIXED 15`）；A18=CLOSED B10-R12；A57=FN-DIFF 候选；探针 `b10r12/`。
- **CI 回填**：R1/R3–R7 4/4；R2 hash-fix windows audit flake 如实；R8/R9/R10/R11 待回填；R12 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 12/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R13（2026-12-27，B10 第十三轮；task-125/R-03 修复；GL-07 CLI 契约）— `lanc termcheck` 进 `--help`；contract-all 0 warn
- **旧**：`termcheck` 出厂但不在 `--help` → contract-cli warn（`shipped_not_in_help_termcheck`）；18 §8.1「未写 usage」；`termcheck --bogus` 静默忽略。
- **修**：`cli::subcommand_help("termcheck")` + `usage_text()` 主帮助行；`main.rs` 多余参数 exit 2；tests/cli 与 tests/checks 帮助表加 termcheck。
- **验证**：`contract-cli -CheckOnly` **0 fail/0 warn/1 info PASS**（dispatched=15；doc=15；flags 34）；`contract-all -CheckOnly` **0 fail/0 warn/5 info PASS**；cli 65/65；help_lists 1/1；R-12 11/11（sha `04520CD34D33E5CB`）；示例 19 正确；clippy 0；evidence OK（129/1916/6/1910/1912）。
- **边界**：GL-07 未关闭（生成化/BI 单一源等余项）；18 §8.1/§8.2/§10 文字待 docs/Lead 同步；B10 非 B9；IR-83 OPEN；A57 待 Lead 判。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 13/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R14（2026-12-27，B10 第十四轮；A57 收紧；IR-83 同族）— FnMut 闭包存活期外部写根 → 拒（对齐 Rust E0506）
- **A57（R52 发现）**：A18d/A18h FnMut 写 env 字段 + 外部写根 `p5.a` → R52 Man 允（run=9/18）/Rust E0506；本轮主动收紧 → **拒**。
- **根因**：FnMut 写 env 时 lowering 捕获源为临时 `&mut` 引用（`_t = ref mut sa`）；`env_of` caps 因内部名跳过 → 聚合未登记 → 根规则漏检。
- **修（`crates/l-borrow/src/check.rs`）**：① `env_of` caps 把内部名临时 `&mut` 引用解析回具名聚合；② 根规则对 ref→聚合取聚合内 `&mut` 字段根（p1..p6）。
- **验证**：A18d/A18h → REJ（E-BORROW-CONFLICT）；A18b→21/A18j→16/A18f→42 允；A18a/c/e/g/i 拒；R1 拒；R2→30/R4→23/N1–N3→23/Q1–Q3 拒/A15_1–4 允/A15_5–7 拒 保持。
- **测试/计数**：`root_write_after_capture_b10r12` +A18d/A18h 拒（3+2 拒、3 允）；borrow **177/0**；总测试 **1912** 不变；R-12 11/11（sha `981F691B917D620D`）；示例 19 正确；closure/drop/field/init/real_bench/miscompile(10/10)/checks 无失败；clippy 0；evidence OK（129/1916/6/1910/1912）。
- **矩阵**：118 行（`CLOSED 90 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`）；A57=FIXED B10-R14；探针 `b10r14/`。
- **CI 回填**：R1/R3–R9 4/4；R2 hash-fix windows audit flake 如实；R10/R11/R12 in_progress；R13 待；R14 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 14/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R15（2026-12-27，B10 第十五轮；GAP-03 FP 收窄）— A17 嵌套间接闭包纯只读体递归
- **旧**：`let f=||{let g=|| rd_sa(&sa); g()+1};` 嵌套+间接 → f 非纯只读 → 捕获路径整根 → 外部读 `sa.arr[0].inner.r.a` 被拒（A17 嵌套 FP；Rust 允）。
- **修（`crates/l-borrow/src/check.rs`）**：`closure_body_is_pure_read(body, fns, types, depth)` 递归（内层闭包构造/只读 env 复制；`Statement::Panic` 视为纯只读；`allow_call_arg` 允许 ro 局部含投影）；deep moves 判移出；嵌套只读闭包 → 外部标量读放行（A13 守卫复用）；写/移出仍拒。
- **验证**：允 C1→23/C4→42；拒 C2 写（Rust E0506）/C3 移 w（E0505）；Rust 对照对齐；A57 兄弟 B1–B6 均拒；A17a–e、A18、R1/R2/R4、N1–N3、Q1–Q3、A15_1–7 不回归。
- **测试/计数**：新 `nested_indirect_env_b10r15`（2 允+2 拒）；borrow 177→**178**；总测试 **1913**；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；closure/drop/field/init/real_bench/miscompile(10/10)/checks/cli 无失败；clippy 0；evidence OK（129/1917/6/1911/1913；B2 178/checks 406）。
- **矩阵**：119 行（`CLOSED 91 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3 / FIXED 16`）；A17=FIXED B10-R11+R15；A58=CLOSED B10-R15；探针 `b10r15/`。
- **CI 回填**：R1/R3–R12 4/4；R2 hash-fix windows audit flake 如实；R13 `d145d184` in_progress；R14/R15 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 15/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R16（2026-12-27，B10 第十六轮；GAP-25/GL-11j 错编译检测体系化·批 3）— 允许形状 9×4 O 级运行值 + A17 &mut 调用边界
- **新探针**：`miscompile_probes::b10_closure_probes_batch3_across_opt_levels`——a17_read=22、a17e_read_w=42、a14_nested_write=23、r2_nested_fmut=30、a15_twice=5、a18b_after=30、c1_nested_indirect=23、b7_vec_extend=2（9×4 O 级全部相符）；`miscompile_probes` 10→**11/11**。
- **边界**：A17 经 `&mut` 函数改捕获值 + 外部写 p5/借 &mut p5/写 sa.w/读 p5/移 sa.w（D1–D5）→ 均拒（Rust E0506/E0505 对齐）；无新增 Man-允/Rust-拒 缺口。
- **A57 回应 D372**：Lead 判 A57 为 FN（非 FN-DIFF；IR-83 同族；R14 必修）；B10-R14 已收紧（A18d/A18h → 拒，对齐 Rust E0506；FN-DIFF 4→3；FIXED 15→16）。
- **测试/计数**：总测试 1913→**1914**；borrow 178 不变；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1918/6/1912/1914）。
- **矩阵**：119 行不变；`summary.r56` 记录批 3；探针 `b10r16/`（D1–D5 + README）。
- **CI 回填**：R1/R3–R13 4/4；R2 hash-fix windows audit flake 如实；R14 in_progress；R15/R16 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 16/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R17（2026-12-27，B10 第十七轮；GAP-25/GL-11j 错编译检测体系化·批 4；所有权/析构侧）— 7 形状 × 4 O 级运行值
- **新探针**：`miscompile_probes::b10_ownership_probes_batch4_across_opt_levels`——drop_field=7、drop_tuple=9、drop_nested=12、mixed_path=3、enum_match_move=2、enum_num=5、string_len=4（7×4 O 级全部相符）；`miscompile_probes` 11→**12/12**。
- **边界**：`drop(p.s)` 后再 `drop(p)` → E-USE-AFTER-MOVE（保守拒）；字面条件混合路径 + 之后读 → E-USE-AFTER-MOVE（须运行期条件/形参，同 B2-R4）。
- **测试/计数**：总测试 1914→**1915**；borrow 178 不变；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1919/6/1913/1915）。
- **矩阵**：119 行不变；`summary.r57`；探针 `b10r17/`（11 文件 + README）。
- **CI 回填**：R1/R3–R13 4/4；R2 hash-fix windows audit flake 如实；R14/R15 in_progress；R16 queued；R17 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 17/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R18（2026-12-27，B10 第十八轮；GAP-25/GL-11j 错编译检测体系化·批 5；早期 B10 FP 修复侧）— B10-R1–R4 允许形状 8×4 O 级运行值
- **新探针**：`miscompile_probes::b10_early_closure_probes_batch5_across_opt_levels`——r1_branch_once=21、r2_inner_twice=42、r2_nested_chain=42、r2_alias_twice=42、r3_reborrow_field=7、r3_reborrow_nested=30、r4_shared_read=42、r4_sibling_read=44（8×4 O 级全部相符、stderr 空）；`miscompile_probes` 12→**13/13**。
- **覆盖**：B10-R1 FnOnce 分支互斥各一次（A40 族）；B10-R2 只读嵌套两次/链/alias（A47）；B10-R3 `&mut` 字段/嵌套隐式重借用（A16/D10）；B10-R4 共享读同路径/兄弟（A13）。
- **测试/计数**：总测试 1915→**1916**；borrow 178 不变；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1920/6/1914/1916）。
- **矩阵**：119 行不变；`summary.r58`；探针 `b10r18/`（9 文件）。
- **CI 回填**：R1/R3–R14 4/4；R2 hash-fix windows audit flake 如实；R15/R16/R17 in_progress；R18 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 18/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R19（2026-12-27，B10 第十九轮；GAP-25/GL-11j 错编译检测体系化·批 6；补充覆盖）— B10-R6–R15 其余允许形状 8×4 O 级运行值
- **新探针**：`miscompile_probes::b10_late_closure_probes_batch6_across_opt_levels`——r1_early_return=21、r1_both_return=21、r3_array_elem=7、r2_chain_arr=2、a15_fmut_env=18、a14_n1_move_w=23、a18j=16、a18f=42（8×4 O 级全部相符、stderr 空）；`miscompile_probes` 13→**14/14**。
- **边界**：helper 两分支都 `return` 时 Man 语法仍要求尾随 `return`（E-MISSING-RETURN；`g7` 加尾随 `return 0i64`）——语法规则、非错编译。
- **测试/计数**：总测试 1916→**1917**；borrow 178 不变；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1921/6/1915/1917）。
- **矩阵**：119 行不变；`summary.r59`；探针 `b10r19/`（9 文件）。
- **CI 回填**：R1/R3–R14 4/4；R2 hash-fix windows audit flake 如实；R15–R18 in_progress；R19 待。
- **D363/D365/D366/D367**：本轮 1 次推送（public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 19/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R20（2026-12-27，B10 第二十轮；半程审计；docs-only；[skip ci]）— R1–R19 一致性/CI/证据/清理审计；半程 20/40
- **一致性（全相符）**：矩阵 JSON=MD=**119 行**（`CLOSED 91 / FIXED 16 / FP 3 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；borrow **178**；miscompile **14**；evidence 129/1921/6/1915/**1917**；台账 19 行/19 节；探针 16 目录；提交 R1–R19 全可查。
- **CI 回填**：R1–R14 **4/4 success**（R2 代码 head 4c3b5cb6 success + hash-fix ca25ee99 windows audit flake 单列）；**R15–R19 in_progress**（R15–R18 Ubuntu test success；windows/linux-full 进行中；R19 ubuntu-l 进行中）→ 不称 clean。
- **全量门未跑**：ai-write.lock 被其他 agent 持有（主机无 cargo/rustc/lanc/qemu）；按 AGENTS 不抢锁/不跑 check.cmd；建议锁空闲窗口/波次补跑；**B10 半程 clean 结论待全量门+CI+verify**。
- **半程状态（20/40）**：FIXED 16（A40 族/A47/A16-D10/A13/A14/A17/A57）；CLOSED 91 含 A53/A15/B7/A18/A58；FP 3（B6/B13/A55）+FP-STRUCT 1（B14）→ 冻结（B6/B13/B14 需 Vec/place 结构改造）；GAP-03 2；FN-DIFF 3（C23/C23b/A32）；待 verify：R-03/task-127、A57/task-129、task-130。
- **清理**：自有临时/探针/脚本 256 项（%TEMP%，路径核对）；未动他人 WIP/`ir-p34-*`；无残留进程。
- **体量**：manifest 29,798B（≤30KB）；AGENTS 17,753B / HANDOFF 16,266B 超目标（Lead 文件，建议瘦身）。
- **D363/D365/D366/D367**：本轮 docs-only → **`[skip ci]`**；无计费动作；单次推送。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 20/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R21（2026-12-27，B10 第二十一轮；GAP-25/GL-11j 错编译检测体系化·批 7；拒绝侧/错误路径）— 归档拒绝侧 31 例 CLI 回归 + 允许侧 8 例；修 C10 归档缺陷
- **新测试**：`miscompile_probes::b10_probe_archive_reject_side_batch7`——拒绝侧 31 例（b10r14 A18d/A18h/A18g/A18i；b10r15 C2/C3/B1/B2/B4/B6；b10r12 A18a/c/e；b10r11 A17b/c；b10r8 R1/Q1/Q2/Q3/R3；b10r9 A15_5/6/7；b10r1 C4/C5/C6/C8/C9/C10/C11/C12）`--check`/`--run` 均 exit 1 + `error[E-BORROW-CONFLICT]`；允许侧 8 例 `--check` exit 0；`miscompile_probes` 14→**15/15**。
- **归档缺陷修复**：`b10r1/C10_if_then_else_use_reject.man` 缺 `take_w2` → 原报 E-RESOLVE-UNDEFINED（非本意 borrow 拒绝）；补 `fn take_w2(x: W2) i64` 后 exit 1 + E-BORROW-CONFLICT（FnOnce 重复消费）；b10r1 README 注记。
- **测试/计数**：总测试 1917→**1918**；borrow 178 不变；R-12 11/11（sha `D7332DD52F5E0894`）；示例 19 正确；clippy 0；evidence OK（129/1922/6/1916/1918）。
- **CI 回填**：R1–R15 4/4（R15 `f6c58dfa` 本轮前已 success；R2 hash-fix ca25ee99 windows audit flake 单列）；R16–R19 in_progress；R20 docs-only [skip ci]；R21 待。
- **矩阵**：119 行不变；`summary.r61`；归档沿用 `b10r*/`（修 C10 + 注记）。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 21/40（非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R22（2026-12-27，B10 第二十二轮；A55 收窄；IR-83 同族）— FnMut 闭包存活期外部访问不相交字段 → 允（对齐 Rust 2021 不相交捕获）；**用户暂停令（D379）：R22 后暂停**
- **A55（R49 保守 → R62 修复）**：`closure_capture_paths`/`_deep` 记录 FnMut 写路径（`_1.*.arr…` 跳过 Deref、Index 截断）；捕获窗口 cap_paths 接受映射到具名聚合 q 的临时 `&mut` 条目；跳过 env 捕获 `&mut` 聚合临时引用的整根 `&mut sa` 事实（路径窗口 + 根规则 p1..p6 覆盖）。
- **验证**：A55a 移出 `sa.w`→30、A55b 读 `sa.w`→30、A55c 写 `sa.w` 时读 `sa.arr`→30；A15_6/A15_7/B2/B6 归档由拒→允（30/30/16/16）；同路径仍拒（A55d E0503/A55e E0506）；A18d/A18h/B1/B3/B4/B5 仍拒；Rust 对照对齐（允/E0503/E0506）。
- **测试/计数**：新 `fmut_disjoint_capture_a55_b10r22`（3 允+2 拒）；`fmut_env_write_b10r9` +4 允；`b10_probe_archive_reject_side_batch7` 拒绝侧 27+允许侧 12；borrow 178→**179**；总测试 1918→**1919**；R-12 11/11（sha `06FA7FE956B3A8E9`）；miscompile 15/15；closure/drop/field/init/real_bench/enum_drop/checks 无失败；clippy 0；evidence OK（129/1923/6/1917/1919）。
- **矩阵**：119 行（`CLOSED 91 / FIXED 17 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；A55=FIXED B10-R22；A58 更新（B2/B6 允；B1/B3/B4/B5 拒）；探针 `b10r22/`（A55a–e + README）；b10r9/b10r15 README 注记。
- **CI 回填**：R1–R13 4/4；R15/R16 4/4 success；R17–R19/R21 in_progress；R20 docs-only `[skip ci]`；R22 待（**暂停令下不跟查/补推**）。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify（暂停期间不跑）。
- **用户暂停令（D379 / `status/PAUSE.md`）**：R22 后暂停；**不开始 R23+、不开新任务/新 CI/新 VM/新复审/新构建**；恢复仅等用户指令。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 22/40（暂停；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R23（2026-12-27，B10 第二十三轮；GAP-25/GL-11j 错编译检测体系化·批 8；A55 运行值；D380 恢复后首轮）— A55 允许形状 7×4 O 级运行值 + batch7 增补
- **新测试**：`miscompile_probes::b10_a55_disjoint_probes_batch8_across_opt_levels`——A55a=30、A55b=30、A55c=10（9+1）、A15_6=30、A15_7=30、B2=16、B6=16（7×4 O 级全部相符、stderr 空）；`miscompile_probes` 15→**16/16**。
- **batch7 增补**：拒绝侧 +4（b10r22 A55d/A55e、b10r15 B3/B5）；允许侧 +3（b10r22 A55a/b/c）→ 拒绝侧 31、允许侧 15。
- **CI 回填（D380 恢复后）**：**R1–R19、R21 全部 4/4 success**；R20 docs-only `[skip ci]`；R22 `a011e36f` in_progress；R23 待。
- **测试/计数**：总测试 1919→**1920**；borrow 179 不变；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；clippy 0；evidence OK（129/1924/6/1918/1920）。
- **矩阵**：119 行不变；`summary.r63`；b10r22 README 注记（运行值/批次）。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 23/40（D380 恢复；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R24（2026-12-27，B10 第二十四轮；GAP-25/GL-11j 错编译检测体系化·批 9；A17 &mut 调用允许形状 + D1–D5 拒绝侧）— **⚠ 新发现：闭包体 never 返回调用 → `store void`（clang 失败；报 Lead 判）**
- **允许形状**：`fn wr_sa(x:&mut SA){x.w.inner.r.a=9}`；`f=||{wr_sa(&mut sa);1}` 调用后读 `sa.w.inner.r.a`→10；仅调用→1（2×4 O 级、stderr 空）；新 `b10_a17mut_unit_probes_batch9_across_opt_levels`。
- **拒绝侧**：D1–D5（b10r16）入 batch7（拒绝侧 31→**36**、允许侧 15）；`miscompile_probes` 16→**17/17**。
- **⚠ 新发现（报 Lead 判；不新开 IR/P0 族；不写成安全）**：`b10r24/A17mut_div_store_void`——`fn wr_sa(..) ! {..;loop{}}` 的 never 返回调用在闭包体 → `--check` 允，但 `--run` clang 失败 `store void`（codegen bug；编译失败；非静默错编译；Rust 允）；不入断言；探针 `b10r24/`。
- **测试/计数**：总测试 1920→**1921**；borrow 179 不变；R-12 11/11（sha `06FA7FE956B3A8E9`）；示例 19 正确；clippy 0；evidence OK（129/1925/6/1919/1921）。
- **CI 回填**：R1–R19、R21 4/4；R20 docs-only [skip ci]；**R22 `a011e36f`、R23 `55863092` in_progress**；R24 待。
- **矩阵**：119 行不变；`summary.r64`；探针 `b10r24/`；新发现暂不入行（报 Lead 判）。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 24/40（D380 恢复；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R25（2026-12-27，B10 第二十五轮；GAP-25/GL-11j P1 codegen 修复；Lead D382；task-140）— **A59：闭包体 never 返回调用不再 `store void`**
- **R24 新发现 → R25 修复**：`fn wr_sa(..) ! {..; loop{}}` 的 never 返回调用在闭包体 → `--check` 允但 codegen `store void`（clang 失败；编译失败；非静默；Rust 允）。
- **修（`crates/l-codegen-llvm/src/emit.rs`）**：Assign 无值跳过条件 `TyData::Unit` → **`TyData::Unit | TyData::Never`**（只发 rvalue、不 store）。
- **验证**：`b10r24/A17mut_div_store_void.man` `--check` 允；`--emit-ir` 4 O 级成功、无 `store void`、含 `unreachable`；**不运行**（不返回→hang）；新 `b10_r25_never_call_in_closure_compiles`；`miscompile_probes` 17→**18/18**；`l-codegen-llvm` 16/16；closure/drop/field/init/real_bench/enum_drop/checks 无失败；borrow 179 不变；R-12 11/11（sha `01996AC0CE60B0B2`）；示例 19 正确；clippy 0；总测试 1921→**1922**；evidence OK（129/1926/6/1920/1922）。
- **矩阵**：**120 行**（`CLOSED 91 / FIXED 18 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；**A59=FIXED B10-R25**；探针 `b10r24/`（README R25 更新）。
- **CI 回填**：R1–R19、R21 4/4；R20 docs-only `[skip ci]`；**R22/R23/R24 全部 4/4 success**；R25 待。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 25/40（D380 恢复；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R26（2026-12-27，B10 第二十六轮；GAP-25/GL-11j 批 10；Never 边界）— **R25 修复泛化验证 + ⚠ GAP-03 新残余 A60（Never 强制转换未实现；报 Lead 判）**
- **R25 泛化**：`b10_r26_never_codegen_boundaries`——`diverge()` 在 main 语句/if 体内/tuple 前置/`|| -> !` 闭包（N1/N8/N6/N5b）4 形状 × 4 O 级 `--emit-ir` 成功、无 `store void`、含 `unreachable`（不运行）；`miscompile_probes` 18→**19/19**。
- **⚠ A60（GAP-03 新残余；报 Lead 判；非新 IR/P0 族）**：`match` never 分支 / `return diverge()` / `let x:i64 = diverge()` → `--check` 报内部 `E-MIR-MISMATCH`（Man 拒 / Rust 允；编译拒绝非静默；非 FN）；探针 b10r26 N3/N4/N7；不入断言；矩阵新行 A60=GAP-03（**121 行**；GAP-03 3）。
- **设计边界**：`let x = if ...` → E-PARSE-EXPR；闭包须显式 `-> T`（`|| -> !` 可）。
- **测试/计数**：总测试 1922→**1923**；borrow 179 不变；R-12 11/11（sha `01996AC0CE60B0B2`）；示例 19 正确；clippy 0；evidence OK（129/1927/6/1921/1923）。
- **CI 回填**：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22/R23/R24 4/4 success；**R25 `0813ca2e` in_progress**；R26 待；另 `241cd7dd`（非主线轮次）failure 如实记录。
- **矩阵**：**121 行**（`CLOSED 91 / FIXED 18 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 3 / FN-DIFF 3`）；`summary.r66`；探针 `b10r26/`。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 26/40（D380 恢复；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R27（2026-12-27，B10 第二十七轮；GAP-03 A60 修复；R67；FP 收窄；非新 IR/P0 族）— **Never（`!`）强制转换 → 允（match 分支 / return / let / 实参 / 闭包 return；对齐 Rust）**
- **R66 残余 → R67 修复**：`let x:i64 = match n {0=>diverge(), _=>5}`、`return diverge()`、`let x:i64 = diverge()` → `--check` 报内部 E-MIR-MISMATCH；无标注 `let x = match ...` → E-TYPE-MISMATCH；Rust 均允。
- **修（3 处）**：① `l-mir/src/verify.rs` Assign 放行 Never→T；② `l-codegen-llvm/src/emit.rs` `llty=="void"` 不 store；③ `l-hir/src/check.rs` match 分支合并（Never arm 强转到其他 arm 类型；首/后续 arm 均支持）。
- **验证**：T1→5、T2→7、T3（无标注）→5（4 O 级）；b10r26 N3/N4/N7、b10r27 U1（闭包 `return diverge()`）/U2（let 推断后 return）/U3（实参）→ `--check` 允、4 O 级 emit-ir 成功、无 `store void`（不运行）；`miscompile_probes` 19→**20/20**；borrow **179/0**；l-mir/l-hir/l-codegen-llvm、closure/drop/field/init/real_bench/enum_drop/checks 无失败；R-12 11/11（sha `61F76BD21DA1D45A`）；示例 19 正确；clippy 0；总测试 1923→**1924**；evidence OK（129/1928/6/1922/1924）。
- **矩阵**：**121 行**（`CLOSED 91 / FIXED 19 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；**A60=FIXED B10-R27**；GAP-03 3→2；FIXED 18→19；`summary.r67`；探针 `b10r27/`（T1–T3/U1–U3 + README）。
- **CI 回填**：R1–R19、R21 4/4；R20 docs-only [skip ci]；R22–R24 4/4 success；**R25 `0813ca2e`、R26 `603cc8f8` in_progress**；R27 待；`241cd7dd`（非主线）failure 如实。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **D363/D365/D366/D367**：本轮 1 次推送（含代码/测试；public 免费；无计费动作）；提交哈希见 git log（下轮回填）。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 27/40（D380 恢复；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。

## B10-R28（2026-12-27，B10 第二十八轮；GAP-03 A61 修复；R68；FP 收窄；非新 IR/P0 族）— **`&&`/`||` 操作数 Never（`!`）→ bool 强制转换（短路保留；对齐 Rust）；⏸ 用户暂停令：R28 后暂停**
- **R67 前拒 → R68 允**：`c || diverge()` / `c && diverge()` → E-TYPE-MISMATCH；修：`l-hir/src/check.rs` And/Or 允许 Never（仍走 lower_short_circuit）；`l-codegen-llvm/src/emit.rs` `Rvalue::Use(p)` 对 `llvm_ty=="void"`（Never 局部）不发 `load void`；Assign void 跳过 store（R25/R27）。
- **中间修正记录**：初版只改 HIR 曾发 `%t = load void` → clang 失败（X2 `--run` 返回 1 实为 clang 失败，非值 1）；加 Use-Never 修复后 4 O 级运行值复查通过。
- **验证**：X1→**1**、X2→**2**（4 O 级；短路保留）；X3/X4 4 O 级 emit-ir 成功、无 `load void`/`store void`、含 `unreachable`；`miscompile_probes` 20→**21/21**；borrow **179/0**；l-mir/l-hir/l-codegen-llvm、closure/drop/field/init/real_bench/enum_drop/checks 无失败；R-12 11/11（sha `88C170AAB2199DFB`）；示例 19 正确；clippy 0；总测试 1924→**1925**；evidence OK（129/1929/6/1923/1925）。
- **矩阵**：**122 行**（`CLOSED 91 / FIXED 20 / FP 2 / FP-STRUCT 1 / N/A 2 / UNVERIFIED 1 / GAP-03 2 / FN-DIFF 3`）；**A61=FIXED B10-R28**；FIXED 19→20；`summary.r68`；探针 `b10r28/`（X1–X4 + README）；解析边界记录（match 分支块 `=> {}` → E-PARSE-EXPR）。
- **CI 回填**：**R1–R19、R21 4/4 success；R22–R27 全部 4/4 success**；R20 docs-only [skip ci]；**R28 待**（暂停不跟查）；`241cd7dd`（非主线）failure 如实。
- **全量门**：ai-write.lock 仍被其他 agent 持有 → 本轮仍**未跑 `scripts\check.cmd`**；B10 clean 待全量门+CI+verify。
- **⏸ 暂停（用户 21:0x“本轮结束后先暂停”）**：R28 为暂停前最后一轮；不开始 R29+；不开新任务/新 CI/新 VM/新复审/新构建；恢复仅等用户指令。
- **状态**：**B9 40/40 收口、clean 36/40（D355）**；**B10 28/40（暂停；非 B9）**；**IR-83 [P0] OPEN**；用户选 C → Gate-L 其他关键块；无发布；P0 不 waiver；L2；Gate-L 未过；1.0 未完成；不预判 v57。
