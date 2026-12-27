# 独立评审 task-160：B13 R9–R20（A68/C12/批 18–24/R20 半审）+ task-153 DAP + task-154/D398/task-158 + readelf/ELF glibc 核（只读；2026-12-27 23:1x–23:4x）

> 角色：独立评审 AI `independent-review`（task-160，并并入 Lead 追加的 task-158/ELF 核；L2 只读；只写 `docs/l9.5/independent-review-*`）。**不代签/不关闭/不发布/P0 不 waiver/L2/不预判 v57；无付费（$0）**；不抢 B13 门；未跑全量门/未触发 CI。
> **快照**：HEAD `c9828aa2`（D399）；**B13 21/40（D399 时点；交付时 22/40，R21/R22 在范围外、未审、不写）**；B10 28/40、B11 6/40、B12 1/40 停（非 B9；B9 clean 36/40 不变）；**GL-07 CLOSED（F1；1/3；GL-05/06 0/2）**；**Gate-L NOT_PASSED；1.0 未完成；外部审计待**；GL-04a/GL-04c 未完成；IR-83 OPEN。
> **结论（要点）**：
> 1. **B13 R9–R20 一致、无过度声明；A68/C12 与批 18–24 独立复测通过**。R9 **A68**（`drop(dive())` Never；32/32；tests 1939；矩阵 129/FIXED 27；R-12 `AADCC60594F1B8FA`；CI att1 P-18 fail→att2 success，att1 保留）；R10 **task-153 DAP 加固**（test-only；3 本机 PASS；1939 不变；不关闭 flake）；R11 GL-04a/GL-11i 评估（docs-only）；R12 **C12 更正**（UNVERIFIED→CLOSED；CLOSED 92/UNVERIFIED 0；K1–K4/K6 拒、K5=1；非新验证/非等价证明）；R13–R19 批 18–24（miscompile 34→**40/40**；tests 1941→**1947**；矩阵 129 不变）；**R20 半程审计（自审非 verify；不称 clean）**；**B13 0 clean**（全量门未跑；R14–R19 快照 in_progress）。**独立 R19 构建复测**：b13r7 D4–D6 拒/其余 allow（`--run` 发散超时符合预期）；b13r8 K1–K4/K6 拒、K5=1；b13r9–b13r15 全 allow 且运行值一致（样本 33 项 rc0）。**CI 实查**：R9 att2 success；R10、R12–R18 success；**R19 `52127895966` in_progress**；R20/R11 docs skip；R3/R7 skip；R14–R16 已 success（R20 快照后）；**13 产品轮 4/4 + R19 pending**（R21+ 不写）。
> 2. **task-154/D398/glibc（含 readelf/ELF 核）**：**task-154 数据属实**：Ubuntu 24.04 deb **32/0/2**；Fedora 43 strict air-gap **62/0/3**；Rocky 9.9 **52/10/3 未通过**（GLIBC_2.38/2.36 vs 2.34；E-DOCTOR-LLVM）。**readelf 结果**：**lanc 本体 = musl static-pie（无 PT_INTERP/无 NEEDED/无 GLIBC 版本需求；sha `635beb7c…`），不依赖 glibc**——**不得写 lanc 本体 ≥2.38/≥2.39**；旧 IR-30/README“lanc≥2.39”对当前产物不成立，应更正/历史化；**完整工具链**：clang/ld.lld/llvm-as 直接 GLIBC ≤2.34，但 **捆绑 `libstdc++.so.6` 需 GLIBC_2.38+2.36、`libgcc_s.so.1` 需 2.35** → **完整工具链最低 glibc = 2.38（D398 ≥2.38 只对完整工具链成立）**；Rocky 9.9 失败日志明确 `GLIBC_2.38 not found (required by .../lib/libstdc++.so.6)`。**Rocky 10**：D398 “未测” = **当前 bundle 未复测**；旧 F-04（2026-12-23）Rocky 10.3 **33/0/1** 为旧资产/旧时点证据（保留、不删、不当作当前 bundle 已验）。**D398 临时边界待用户确认、非 waiver；GL-01/GL-10 未关/未过；不称 Rocky9 通过；不称 clean**。
> 3. **task-158 `bc2b3414` 文档**：整体谨慎（D398 临时、待用户、两处待统一、GL-01 未关、无 clean）；**但两处措辞须按本次 ELF 证据修正**：①“当前二进制最低 glibc ≥2.38”过宽（lanc 本体 static-pie 无 glibc；仅完整工具链）；README Linux 行同此过宽；②“Rocky 9.9/RHEL 9 不支持当前 LLVM 捆绑”准确，但应并列“lanc/安装/rpm 可运行；完整工具链（doctor/--run）不支持；整体不通过”，避免读成 lanc 完全不可用。**无 GL-01/GL-10/Gate-L/1.0 关闭或 clean 声明；无“Rocky9 通过”**。
> 4. **过度声明**：R9–R20/R20 半审、task-153/154、D398、task-158 文档扫描 **0 正向过度声明**（“安全/已验证/clean/Rocky9 通过/GL-01 关闭/根因已证”均否定或限定）；**残余**见 O1–O11；不新开 IR/P0；IR-83 OPEN；非 B9；不发布/P0 不 waiver/L2；不预判 v57。

## 1. B13 R9–R20 核对（提交/计数/CI/独立复测）

| 轮 | 提交 | 内容/计数 | CI（实查） |
|---|---|---|---|
| R9 | `5cb876a2` | **A68** `drop(dive())`→只求值不产生 Drop；32/32；tests **1939**；矩阵 **129/FIXED 27**；R-12 `AADCC60594F1B8FA`；探针 `b13r7`；D396 | **att1 failure（P-18 偶发：linux-full manc audit u64）→ att2 success**；att1 保留 |
| R10 | `a1219a36` | **task-153 DAP 加固**（test-only）：去固定 2.4s/1s sleep→`proc_cpu_detail`/轮询+超时；3 测试本机 PASS（5.84–6.73s）；binary 不变；tests 1939 不变；不关闭 flake | `52124543095` **success** |
| R11 | `252540f8` | GL-04a/GL-11i Drop·RAII 收尾评估（docs-only；不关闭） | docs skip |
| R12 | `f40470cb` | **C12 更正**：UNVERIFIED→**CLOSED**（D330 2C；非 FP/FN）；K1–K6；33/33；tests 1940；**CLOSED 92/UNVERIFIED 0** | `52125105664` **success** |
| R13 | `7c38edae` | 批 18 mem_replace/swap via Box 4 形状；34/34；1941 | `52125425566` **success** |
| R14 | `baaca54b` | 批 19 drop-flag 混合路径 7 形状；35/35；1942 | `52125821254` **success** |
| R15 | `884cf2f1` | 批 20 owned enum match/drop 4 形状；36/36；1943 | `52126277048` **success** |
| R16 | `9eedeb26` | 批 21 match 表达式值位置 6 形状；37/37；1944 | `52126629849` **success** |
| R17 | `168f1dce` | 批 22 Vec/String 变更 6 形状；38/38；1945 | `52127033299` **success** |
| R18 | `174e8985` | 批 23 print/format 插值 4 形状；39/39；1946 | `52127478613` **success** |
| R19 | `ad4cdc2f` | 批 24 for/数组/闭包/嵌套循环 6 形状；**40/40**；**1947** | `52127895966` **in_progress** |
| R20 | `7213861a` | **半程审计（自审非 verify；docs-only）**：R1–R19 一致性/残余；不称 clean；HANDOFF 43KB>8KB；**B13 0 clean** | docs skip |

- **计数**：R19 树 `miscompile_probes` `#[test]`=**40**（我实测）与 R20 声明一致；矩阵 129 行（`CLOSED 92 / FIXED 27 / FP 2 / FP-STRUCT 1 / N/A 2 / GAP-03 2 / FN-DIFF 3`）；borrow 179；tests 1947；R20 时 evidence `1951/6/1945/1947`（commit `174e8985`）；**R21+ 不写**（交付时 B13 22/40；R21/R22 范围外/未审）。
- **独立复测（temp worktree `%TEMP%\ir-p34-t160-b13r19` @`ad4cdc2f`；未改仓库/未抢门）**：
  - **A68**（`b13r7`）：D1–D3/N4 `--check` allow（`--run` 超时=发散预期；R9 只做编译/emit 证据）；D4 `drop(i64)`/D5 `drop(bool)`/D6 `drop(unit)` → **E-DROP-COPY** — 与 R9 一致。
  - **C12**（`b13r8`）：K1/K2/K3/K4/K6 → **E-BORROW-CONFLICT**；K5 → **run=1** — 与 R12 一致。
  - **R13–R19**（`b13r9`–`b13r15`）：全部 allow、run 值与报告一致——S1/S2=9、S3=6、S4=8；F1–F7=0；E1=0/E2=2/E3=5/E4=1；G3=24、G7=2、G8=34、G9=56、G10=4、G11=2；H1=50/H2=33/H3=12/H4=5/H5=3/H6=2；I1=0（`42 true hi`）、I2=10、I3=0（`-5 5`）、I4=8；J1=10/J2=12/J3=204/J4=30/J5=3/J6=254。
- **R20 半审**：性质=自审，**非 verify/非独立**；声明“B13 0 clean（全量门未跑；R14–R19 CI 待）”；证据/计数与我核对一致；列出 P-18 偶发、HANDOFF 超 8KB、task-147/task-154/156、GL-04a/04c 未落等残余；**未发现 overclaim**（“偶发确认”偏强，见 O3）。
- **verify 状态**：task-156（A59 隔离 probe/A67/A68）与 task-159（R9–R20：A68/C12/批 18–24/R20 半审）均 **in_progress/未完成**；task-149 只覆盖 A60–A66；**A68、C12、批 18–24、R20 尚待 verify**；R19 CI in_progress；无 clean。
- **R10/task-153 DAP**：仅 `crates/lanc/tests/dap.rs` 测试加固（`proc_cpu_detail`、`wait_proc_cpu_alive/growth`；3 测试）；**未改产品语义；二进制 sha 不变；不关闭 flake（仍候选）；不称 clean/稳定性保证**；R10 CI success；R9 的 P-18 att1 与 DAP 的 `241cd7dd` att1 是两独立 failure，均保留；DAP 根因仍未证（沿用 task-148：“历史 flaky 候选”）。

## 2. task-154 / D398 / D399 / task-158 + readelf/ELF glibc 核

### 2.1 task-154 数据（已核 JSON）
- **Ubuntu 24.04.5 clean VM deb**：**32 PASS / 0 FAIL / 2 NOTE**（`dpkg -i`→doctor 0/0→`--check`→`dpkg -r`→残留；tar 8/8、残留 3/3；Debian 12-specific 仍 ENV/USER；phase1 HTTP staging→phase2 `-nic none`，**Ubuntu air-gap 未达**）。
- **Fedora 43 strict air-gap**：**62 PASS / 0 FAIL / 3 NOTE**（两阶段 `-nic none`；vvfat 拆分 `/dev/vdb1`+`/dev/vdc1`；cidata ISO seed；`ASSETS_SOURCE=local-disk`；tar 19+rpm 15+D180 19+残留 5）；**严格 air-gap 仅 Fedora**。
- **Rocky 9.9 strict air-gap**：**52 PASS / 10 FAIL / 3 NOTE 未通过**（安装/rpm/回滚/残留通过；失败 B4–B6/C4–C6/D9–D10/D15–D16；`GLIBC_2.38/2.36` vs glibc 2.34 → `E-DOCTOR-LLVM`；**非 lanc 代码缺陷**）。
- **D398 临时边界**（待用户确认）：最低 glibc≥2.38；Rocky 9.9/RHEL 9 不支持当前 LLVM 捆绑；Ubuntu 24.04/Fedora 43 通过；Rocky 10 未测；Debian 12 镜像占位；旧 glibc LLVM 后置；**不关 GL-01/GL-10/Gate-L；不发布**；**非 waiver**。

### 2.2 readelf/ELF 核（WSL；当前 full-tree 资产 `/tmp/t143-out/full-tree`；lanc sha `635beb7c…`；未改文件）
| 对象 | ELF 事实 | GLIBC 需求 |
|---|---|---|
| **`bin/lanc`**（`635beb7c2184…`；= task-143 musl lanc；`/tmp/t143linux/lanc` 同 hash） | ELF 64-bit LSB **pie, static-pie linked**；`readelf -d` **无 NEEDED**；`readelf -l` **无 PT_INTERP**；`readelf -V` **无 GLIBC 版本需求** | **无 glibc 动态依赖（N/A；musl static-pie）**；可在 glibc 2.34 的 Rocky 9.9 安装/运行/`--version`/rpm/回滚（task-154 实测） |
| **`lib/man/llvm/bin/clang` / `ld.lld` / `llvm-as`** | 动态 ELF；NEEDED `libm/libz/libstdc++.so.6/libgcc_s.so.1/libc.so.6/ld-linux`；RUNPATH `$ORIGIN/../lib:…`；其**直接** GLIBC 引用最高 **2.34** | 直接≤2.34；**但运行时加载捆绑库**（下） |
| **捆绑 `libstdc++.so.6`**（`lib/man/llvm/lib/`） | `readelf -V` 最高 **GLIBC_2.38**（含 2.36） | **要求 glibc ≥2.38**（Rocky 9.9 失败日志明确 `version 'GLIBC_2.38' not found (required by .../lib/libstdc++.so.6)`；2.36 亦缺） |
| **捆绑 `libgcc_s.so.1`** | 最高 **GLIBC_2.35** | 要求 ≥2.35 |
| **结论** | **lanc 本体无 glibc 要求；完整工具链（clang/lld/llvm-as + 捆绑 libstdc++/libgcc）有效最低 glibc = 2.38** | **D398 “≥2.38” 仅对完整工具链成立；不得写 “lanc 本体 ≥2.38/≥2.39”** |

- **建议统一口径（给 Lead/task-158 后续）**：
  1. **lanc 本体**：“musl static-pie，无 glibc 动态依赖（readelf：无 NEEDED/INTERP/GLIBC）；可在 glibc 2.34 上运行/安装/rpm”；
  2. **完整工具链**：“捆绑 LLVM 23.1.7 的 `libstdc++.so.6` 需 GLIBC_2.38（及 2.36）、`libgcc_s.so.1` 需 2.35 → **完整工具链最低 glibc ≥2.38**；`--run`/doctor/LLVM 编译路径需要”；clang/ld.lld 自身直接需求≤2.34，**不要把“clang 本体需 2.38”写成 readelf 直接结论**；
  3. **Rocky 9.9/RHEL 9（2.34）**：“lanc/安装/rpm/回滚可用；完整工具链不可用（doctor E-DOCTOR-LLVM/`--run` 失败）→ 整体不通过、不支持当前 LLVM 捆绑”；
  4. **旧 IR-30 / README “lanc≥2.39”**：**当前 ELF 不支持**（lanc static 无 glibc；旧结论可能对应旧 glibc-linked 构建）→ 标历史/更正；**不要沿用**；
  5. **Rocky 10**：“D398 未测 = **当前 bundle 未复测**；旧 F-04（2026-12-23）Rocky 10.3 **33/0/1 PASS** 为旧资产/旧时点证据（保留不删；不作当前 bundle 已验）；如要纳入当前支持矩阵需复测”。

### 2.3 task-158 `bc2b3414` 文档审计
- 范围：`gl-01-glibc-support-matrix-2026-12-27.md`（6545B）+ README Linux 行 + 18 §10 注（3 文件）；`[skip ci]`；无代码/CI/门。
- **优点**：D398 标“临时/待用户确认”；三处证据/失败细节正确；§4 主动列“待统一”（Rocky 10 时点；lanc vs 完整工具链；“lanc≥2.39”）；README 旧“RHEL/Rocky 10+ 支持”已替换为“Rocky 10 未测（旧 F-04 待统一）”；18 注同；**不称 GL-01/GL-10/Gate-L/1.0 过关或 clean；不给 Rocky9 通过**。
- **两处过宽/须修正（O1/O2）**：
  - 矩阵结论/§1/README 写“**当前二进制最低 glibc ≥2.38**”：**过宽**——lanc 本体无 glibc；应限定“**完整工具链**最低≥2.38；lanc static-pie 无 glibc 依赖”；README Linux 行同一措辞需同步；18 §10 已写“旧 IR-30 lanc≥2.39 ... 待 independent 核”，本次核后应写入结论；
  - “Rocky 9.9/RHEL 9 不支持当前 LLVM 捆绑”准确，但需与“lanc 安装/rpm 通过”并列，否则易读成全部不可用；建议“整体不通过（完整工具链不支持）；lanc/安装/rpm 可运行”。
  - **Rocky 10**：`未测` 已标“当前 bundle/D398”，旧 F-04 已保留；README/矩阵未声称当前通过；**残余：是否复测/是否纳入支持待 Lead/用户**。
  - **自洽性**：matrix 标题“D398 临时边界”、§4 “待统一”、README/18 “待 task-160/Lead 统一” 与 D399 修正一致；**无隐瞒/无删旧**；**无自相矛盾的“Rocky9 通过”**；**但 D398“≥2.38”与旧 IR-30“2.39”在 task-158 时并存待核** → 本次 readelf 已给答案（2.38 仅完整工具链；2.39 旧结论不成立）；需回写。
- **D398 边界性质**：**待用户确认；不是 waiver**；若用户不确认/要求 Rocky 9/RHEL 9，则需旧 glibc LLVM/静态工具链或更窄支持矩阵；**GL-01 未关闭、GL-10 未过、Gate-L NOT_PASSED、1.0 未完成**；不得写“GL-01 已解决/clean”。

## 3. 风险/缺口（O1–O11；非新 FN/P0；不改变安全/关闭结论）

- **O1（中；readelf 结论→文档修正）**：task-154/D398/task-158 的“当前二进制最低 glibc≥2.38”过宽：**lanc 本体 static-pie 无 glibc**；仅完整工具链（libstdc++ 2.38/2.36、libgcc 2.35）需 ≥2.38；旧 IR-30/README “lanc≥2.39”不成立 → 更正/历史注；避免“lanc≥2.38/≥2.39”。
- **O2（中；Rocky 10 时点）**：D398“未测”=当前 bundle 未复测；旧 F-04 10.3 33/0/1 为旧时点证据（保留、不删）；不得当当前已验；如纳入矩阵需复测；README/矩阵/18 现已注“待统一”，建议按本报告统一措辞（O1/O2）。
- **O3（低；P-18/R9）**：R9 att1 linux-full `u64_values_are_compared_as_unsigned`（manc）失败 → att2 success；已知 P-18 偶发族、非 R9 改动面；att1 保留；R20 写“偶发确认”偏强，建议“符合 P-18 已知偶发族/候选”；不称 clean；task-156/159 verify 核。
- **O4（中；verify 待）**：A68/R9、C12/R12、批 18–24/R13–R19、R20 半审均待 verify（task-159；A68 task-156）；A67 亦待 task-156；**R19 CI in_progress**；尚无 verify/clean；不得把 R20 自审当 verify；task-149 仅到 R6/A66。
- **O5（低；R20 自审）**：R20 为 self-audit（非独立/verify）；声明一致、残余如实；**不替代 task-159**；HANDOFF 43,459B > 8KB 规则（R20 自述；D293 目标）；全量门未跑（lock busy）→ B13 0 clean；B13 R14–R19 快照 in_progress（现 R14–R18 success、R19 in_progress）。
- **O6（低；C12 更正）**：C12 `UNVERIFIED→CLOSED`（D330 2C 更正；非新验证/等价证明）；K1–K6 与 R34 test 支持；**Rust 诊断名不同（E0499/E0382 vs Man E-BORROW-CONFLICT）**已记；verify pending；CLOSED 92/UNVERIFIED 0 与矩阵/文档一致。
- **O7（低；DAP 残留）**：R10 加固仅去固定 sleep+加 Err 细节；**DAP 根因仍未证、仍候选**；仅 3 本机 PASS + R10 CI success；未多次稳定性复测；task-153 完成≠flake 关闭；task-148 att1 保留；不称 clean。
- **O8（低；task-154 缺口）**：Debian 12 ENV/USER（镜像 28KB）；Ubuntu air-gap 未做（仅 Fedora strict）；Rocky 9 未通过；Rocky 10 当前未测；TCG/非物理/非 Windows；arm64 缺；GAP-35 OPEN；D398 待用户；旧 glibc LLVM 后置；**GL-01/GL-10 未过；不称 clean**。
- **O9（低；R10/task-153 声明）**：R10 报告明“test-only；不关闭 flake；不写 clean/稳定性保证”；诚实；验证链：R10 CI success；task-159 verify 待。
- **O10（低；记录）**：evidence 当前 `commit=c9828aa2`（D399）/totals 1949（R22，out-of-scope）；R20 时 `174e8985`/1947；**R21/R22 不写**；task-151/记录对齐待；R9 att1 保留；R20 不写 R21+；交付时 B13 22/40（范围 20/40）。
- **O11（低；task-154 初次失败）**：Fedora strict air-gap 初次 13/49 失败（fat:ro/挂盘问题）未计入最终 62/0/3；报告如实；不掩盖；最终有效运行证据；fine。

## 4. 过度声明核（0 正向）
- R9–R19 报告：均“不写成已验证/通用安全”；A68 D396、C12 更正；R20 自审明确非 verify/不称 clean；task-153 不关闭 flake；task-154/D398：不称 Rocky9 通过、不称 clean/Gate-L/1.0；task-158：D398 临时待用户、GL-01 未关、两处待统一；**0 正向“安全/已验证/clean/Rocky9 通过/GL-01 关闭/根因已证”**；唯一偏宽为“当前二进制最低 glibc≥2.38”（O1）与“偶发确认”（O3）；“clean VM”=全新客机、非 clean 判定（JSON clean=False）。
- 无新 IR/P0；IR-83 OPEN；非 B9；B9 clean 36/40 不变；不发布/P0 不 waiver/L2；不预判 v57。

## 5. 状态/限制
- **当前**：B13 21/40（D399 时点）/交付时 22/40（R21/R22 范围外、未审、不写）；B10 28/B11 6/B12 1 停；GL-07 CLOSED 1/3；GL-05/06 0/2；GL-04a/GL-04c 未完成；Gate-L NOT_PASSED；1.0 未完成；B9 clean 36/40；IR-83 OPEN；**B13 0 clean**；无付费（$0；本地临时 worktree/探针 + WSL readelf + API 只读；未触发 CI/VM/全量门/锁）；不代签/不关闭/不发布/L2；不预判 v57。
- **证据**：B13-R9/R10/R12/R13–R19 报告、R20 半审；task-154/158 报告/JSON；D396–D399；readelf/ELF（WSL `readelf -d/-l/-V`；lanc static-pie；libstdc++ 2.38/2.36；libgcc 2.35；clang/ld.lld direct 2.34）；R19 临时构建复测；GitHub API CI（R9 att2、R10/R12–R18 success、R19 in_progress）。
- **限制**：非 formal verify；task-156/159 待；A68/C12/批 18–24 未 verify；R19 CI in_progress；readelf 只核当前 full-tree 资产（sha `635beb7c…`）与捆绑 LLVM 23.1.7；未测 Rocky 10/未复测；未做 ELF 全依赖闭包（仅直接+捆绑 libstdc++/libgcc）；不预判。
