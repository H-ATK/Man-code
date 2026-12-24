# 独立评审 P20：docs task-33 `7a9103c8` + R-12 分诊（**漏报+误报 → 新 IR-42 P0 候选**）+ 图标接入 + R20/R21 + v24（2026-12-24 12:2x–12:3x）

> 角色：独立评审 AI `independent-review`（task-6；本任务 task-38，L2 只读）。触发：Lead “docs task-33 `7a9103c8`；R-12 分诊重点；repair task-35 图标接入 `f4668ab7`/`f128acfb`；R20 CI 待回填/R21；repair task-36 B04；v23 若 R-12 成立则新 IR 计数由你登记”。范围：docs `7a9103c8` 复核、R-12 独立复现/分诊、图标接入复核、R20 CI/回填、状态、B04 修复状态；不代签/不发布/P0 不 waiver/L2。
> **结论（P20；不代签/不发布/P0 不 waiver/L2）**：
> - **R-12 成立，且比 docs 记录更严重**：**不仅是“旧 a3 保守误报”**——P20 用现有 `lanc`（11:53:00；R20 门 11:57–12:14 所用实现期构建；`ff6bc1b3` 提交于 12:14:20）独立复现：**同函数先 Vec 元素借用（`q=&mut *v[0]`，甚至未读；或 R16 `v=w`+q）再做 R18 `sa.v=sb.v; q3=&mut *sa.v[0]`** 时：
>   - **误报（FP）**：写旧 `a3` → `E-BORROW-CONFLICT: 无法写入 a3：它正被 &mut a3 借用`（K/P8/P9；R18 单独/拆函数/仅 v=w/标量借用/R18 后 R16 均不触发）；
>   - **漏报（unsound FN，新发现）**：写**新** `b3`（R18 负例：`b3=5; *q3=6`）→ **被接受（exit0）**（P2/P3/P4/P7/P11）；而 R18 单独（P6/L）、官方负例 `neg-gap03-r18-field-vec.man`、拆函数（P10）、标量借用（P5）、仅另一 `vec_push`（P1）均正确拒绝。**q3 活跃期间写新 b3 漏报 = R18 保证失效（unsound）；镜像误报 = 旧 a3 被误拒**。证据一致指向：**先 Vec 元素借用使 R18 字段到字段移动后 q3/旧 a3 映射错位**（旧 a3 被当作 q3 借用对象；写旧 a3 拒、写新 b3 放行）。
>   - **定级建议**：**P0（P0 候选；安全漏报；GAP-03 P0 不 waiver）**——原 docs R-12 记“P2 保守误报”**低估**；镜像漏报按安全应 **P0**（至少 P1，不应按 P2）。**登记新 IR-42 [P0] OPEN**（本评审登记；无新 FI-FIND——FI 系列为安装/故障注入，本项为编译器借用回归）。**R20 回归高置信**（docs 对照：R18 单独/拆函数/仅 v=w/R19 后/R18 后 R16 不触发 + R20 diff 触及 ancestors/ref_bases/直接重借用/祖先别名；P20 独立仅能跑现有 11:53 lanc，**未重建 R19/R20 或旧版二进制**→建议主线用 `ff6bc1b3` 与 R19 `94fd5592` 重建/二分确认；`ff6bc1b3` 为 R20 门后提交）。
>   - **主线建议**：**R20 门虽过但 R-12 属未覆盖回归 → 建议暂缓 R20 CI/回填“干净收口”，R21 优先 hotfix + 回归测试（FP+FN 双向）+ 重跑门/CI；修前不把 R20 当已接受**；GAP-03/GL-11c 仍 OPEN；P0 不 waiver；**C+3 不含 R20（E4 9b504a93）不受影响**；B6 不入 C+3；docs 不得写入 R18 同函数保证；R-12 记录须更新（不是仅 FP/P2）。
> - **docs task-33 `7a9103c8` 复核通过（限定；不代签关闭）**：26 文件全 docs/docs manual/examples；无核心/CI/status/HANDOFF/19/AGENTS；**示例 34/34（19 正+15 负）**、教程 19/19、片段 33/33（66/19/33）；**HTML 314,704 B / `90db3fa1899d591d01983a4e5a3f3bf102fded6a120d9ae83e2989a90d8bbcde` 独立匹配**（md 137,136 B@12:16:12）；**GL-05 未关闭、GL-06 未完成（18/91/5355，未新增）、GL-07 0 fail/2 warn/5 info + BI 0 fail/1 warn/3 info（R-03/R-11/binary_stale）**；R20 **未写入**（sync 明示）；overclaim 0 实质命中；旧证据保留；**R-12 记录需更新（FP+FN/P0）**；旧 HTML 312,043/`0d46e05d…` 已被 314,704 覆盖（桌面仅现存新 HTML；旧哈希见 docs/P19b；建议归档旧 HTML 或保留哈希记录，非阻断）；GL-05/06/07 不关闭；不发布。
> - **repair task-35 图标接入 `f4668ab7`/`f128acfb` 复核通过（限定；不宣称已接入 C+3/C+4）**：改动仅 `dist/package.ps1`、`dist/windows/{inno.iss,inno-smoke.ps1,inno-upgrade-smoke.ps1}` + docs/l6、docs/l7 smoke、assets README、requests；**TEMP slim fixture + 真 inno.iss**：inno-smoke/inno-upgrade **ALL PASS**；`man.ico` canonical `7b72b228…`（70,332 B）→ stage/安装树/manifest/SBOM/zip；Setup/unins/man.ico bitmap `e5f0438c…`；快捷方式 `IconLocation=<prefix>\man.ico,0`；`DisplayIcon→man.ico`；D16 7 文件（LICENSE, man.ico, manifest.json, mans.lock, mans.toml, README.md, sbom.spdx.json）；**C+3/C+2 归档未变**（10/10 `98d3fd81`；9/9 `88ff6f05`）；**未越界**（无 crates/C+3/发布）；`lanc.exe` 无嵌入图标→请求主线；真实 full Inno/clean Win11/C+4 待；不宣称 C+3/C+4 就绪/发布。
> - **R20/R21/B04/状态**：R20 `ff6bc1b3` 门 976.5s/1794/0/6/146+QEMU 8/8；**CI 待回填**（无 backfill；R21 待续）→ 不计已核收口（且 R-12 建议暂缓/带缺陷跟踪）；R21 未起；repair task-36 B04 修复 WIP（未见提交/验证；P20b 补 A/B+fresh）；**B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 OPEN 不关闭；P0 不成立**；IR-39/40 CLOSED；dev-latest 已删/无 Release（API `[]`/`[]`）；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
> - **v24 计数**：**42 发现；`CLOSED_BY_REVIEW` 24；`CWL` 1；`FIXED` 4；`PARTIAL` 4；`OPEN` 9（P0 4：IR-01/02/03/**42**；P1 1：IR-41；P2 4：IR-28/29/35/38）**；校验 24+1+4+4+9=42；P0 5（1/4）；P1 12（7/2/1/1/1）；P2 25（16/2/3/4）。

## 1. R-12 分诊（重点；独立复现矩阵）

### 1.1 运行环境/可复现性
- 二进制：`target/debug/lanc.exe` **11:53:00**（7,779,840 B；docs `gl-05-*r16-r19` 记录 `mtime 2026-12-24T11:53:00.5716450+08:00`；R20 门 11:57:44–12:14:00 所用实现期构建；`ff6bc1b3` 提交于 **12:14:20**）。**P20 不构建**（L2）；现有二进制与 `ff6bc1b3`/R19 的一致性由主线重建/二分确认。
- 方法：`target/debug/lanc.exe --check <temp .man>`；临时复现文件在 `%TEMP%\ir_r12\`（不入库；关键源码见 §1.3）；P20 只读运行，不跑 cargo/check/QEMU/VM、不抢门/锁。

### 1.2 结果矩阵（独立实测；`--check`）
| 用例 | 构造 | 期望 | 实测 | 说明 |
|---|---|---|---|---|
| **P2** prior q + R18 负例 | 先 `q=&mut *pv[0]`（另一 Vec）→ R18 `sa.v=sb.v; q3=&mut *sa.v[0]; b3=5; *q3=6` | 拒（R18/负例） | **exit=0 接受** | **漏报（unsound）** |
| **P3** prior q 且写 `*q=7` | 同 P2 + `*pq=7` | 拒 | **exit=0 接受** | 漏报 |
| **P4** prior R16 `v=w`+q | `pv=pw; q=&mut *pv[0]` → R18 负例 | 拒 | **exit=0 接受** | 漏报（与 R-12 一致“R16 v=w+q”触发） |
| **P7** prior q + b3 写于 q3 前 | `b3=5; q3=&mut *sa.v[0]; *q3=6` | 拒（R18 `new_b_live_sa`） | **exit=0 接受** | 漏报 |
| **P11** prior q + 负例 + print | 同 P2 + `print("b3=@{b3} ")` | 拒 | **exit=0 接受** | 漏报（q3 被使用） |
| **P6** R18 单独负例 | R18 负例（无 prior） | 拒 | exit=1 `无法写入 b3：它正被 &mut b3 借用` | 正确 |
| **L** 同 P6（另一文件） | 同上 | 拒 | exit=1 同 | 正确 |
| **OFFICIAL** 官方负例 | `neg-gap03-r18-field-vec.man` | 拒 | exit=1 `无法写入 b：它正被 &mut b 借用` | 正确 |
| **K** prior q + 写旧 a3 | `sa.v=sb.v; q3; a3=5; *q3=6` | 允许（旧 a） | **exit=1 `无法写入 a3：它正被 &mut a3 借用`** | **误报（R-12 原观察）** |
| **A/G** prior q（含/不含 `*q=6`）+ R18 正例 | 先 q → R18 旧 a3 | 允许 | **exit=1 同误报** | 误报（未读 q 也触发） |
| **B** prior R16+q + R18 正例 | 先 `v=w`+q → R18 旧 a3 | 允许 | exit=1 同误报 | 误报 |
| **P8/P9** prior q + 旧/新写并存 | `a3=5; b3=5; *q3=6` 或反序 | 拒 b3 | exit=1 **拒 a3** | 先报旧 a3（说明 a3 被当成 q3 借用对象） |
| **C** R18 单独正例 | R18 正例（无 prior） | 允许 | exit=0 | 正确 |
| **D/P10** 拆函数 | prior q 在 `warmup()`、R18 在 `r18()` | 允许 / 负例拒 | D exit0；**P10 负例 exit=1 拒 b3** | 正确（拆函数正常） |
| **E** 仅 `v=w`+q 无 R18 | 无 R18 | 允许 | exit=0 | 正确（仅 unused warning） |
| **F** R18 后 R16 | R18 正例 → R16 `v=w`+q | 允许 | exit=0 | 正确 |
| **H** 标量借用 prior | `q=&mut pa` → R18 正例 | 允许 | exit=0 | 标量不触发 |
| **P5** 标量借用 prior + 负例 | `q=&mut pa` → R18 负例 | 拒 | exit=1 拒 b3 | 正确 |
| **P1** 仅另一 `vec_push`（无元素借用） | `vec_push(pv,&mut pa)` → R18 负例 | 拒 | exit=1 拒 b3 | 正确（触发需元素借用 q，不是另一 push） |
| **N** prior q + 旧 a3（无 R18） | prior q；另一 SV 旧 a3 写 | 允许 | exit=0 | 正确 |

- **结论**：①R-12 的旧 a3 误报**独立复现**（A/B/G/K/P8/P9）；②**镜像漏报**：prior q/R16+q 下 q3 活跃期间写**新 b3** 被接受（P2/P3/P4/P7/P11），而 R18 单独/官方负例/拆函数/标量/仅 push 均拒绝；③P8/P9 先拒 a3、P2 放行 b3 → **q3 被错挂到旧 a3（或旧 a3 事实未清）**，旧/新映射错位；④触发条件需“同函数先 Vec 元素借用 q（或 R16+q）”，标量/仅 push/拆函数/R18 后 R16 不触发；R19 后/R18 单独对照与 docs 记录一致（P20 未跑 R19 构建）。
- **回归判定**：**R20 回归高置信**——docs 对照（R18 单独/拆函数/仅 v=w/R19 后/R18 后 R16 不触发）+ R20 diff 恰改 `ref_bases` 链式解析、`collect_refs` 重写、`map_read_place` 链式、直接重借用拒绝、`conflict_with_excluding` 祖先别名（`crates/l-borrow/src/check.rs`）；现有 R20 门构建触发。**保留**：P20 未构建 R19/ff6bc1b3 对照；请主线用 `94fd5592`（R19）与 `ff6bc1b3`（R20）重建跑 §1.3 的 P2/P6/K/C，二分确认 R20 回归后再修。
- **严重度**：R-12 原记录仅 FP（P2）；**镜像 FN（漏报）→ 安全（GAP-03）→ 建议 P0（P0 候选；至少 P1）**；**不按 P2/P3 轻放**；GAP-03 仍 OPEN/P0 不 waiver。
- **新 IR**：**IR-42 [P0] OPEN**（R20 回归：同函数先 Vec 元素借用后 R18 字段到字段 Vec → 旧 a3 误报 + 新 b3 漏报（unsound）；R20 嫌疑；待主线重建/二分确认+hotfix；GAP-03 OPEN；C+3 不含 R20 不受影响）。**无新 FI-FIND**（FI 系列为安装/故障注入；本项为编译器借用回归；如 Lead 需 defect id 可另开）。

### 1.3 最小复现（供主线；`%TEMP%\ir_r12\P2_priorq_neg.man` 等）
```
#[panic_handler]
fn on_panic() ! { loop { } }
struct SV { v: Vec<&mut i64> }

fn main() i64 {
    // prior Vec element borrow (separate Vec)
    let mut pa: i64 = 11i64
    let mut pv: Vec<&mut i64> = vec_new()
    vec_push(pv, &mut pa)
    let pq: &mut i64 = &mut *pv[0]

    let mut a3: i64 = 1i64
    let mut b3: i64 = 2i64
    let mut sa = SV(vec_new())
    vec_push(sa.v, &mut a3)
    let mut sb = SV(vec_new())
    vec_push(sb.v, &mut b3)
    sa.v = sb.v
    let q3: &mut i64 = &mut *sa.v[0]
    b3 = 5i64        // R18 负例：应拒；实测接受（漏报）
    *q3 = 6i64
    return 0
}
```
- 对照：删去 prior `pq` 两行 → `exit=1 无法写入 b3`（正确，P6）；把 `b3=5` 改 `a3=5` 保留 prior → `exit=1 无法写入 a3`（误报，K）；把 prior 放独立函数 → 负例 `exit=1`（P10）。
- 建议主线测试：(a) prior Vec 元素借用 + R18 负例必须拒（E-BORROW-CONFLICT）；(b) prior + R18 旧 a3 必须允许；(c) prior R16+q 两向；(d) 对照 R18 单独/拆函数/标量/仅 push/R18→R16；R20 双引用测试保持。

## 2. docs task-33 `7a9103c8` 复核（通过、限定；不代签关闭）

- **范围**：26 文件全 `docs/`（manual 00/14/15/README/examples + 5 新示例 + examples.json、l9.5 gl-05/06/07 r16-r19 证据、sync、plan、requests、gl-07 review、dogfood-report）；**无核心/测试/CI/status/HANDOFF/19/AGENTS**；commit 信息如实；未发布。
- **计数/证据**：示例 **34/34**（`gl-05-manual-verify-2026-12-24-r16-r19.json` totals 34/34/0）、教程 **19/19**（blocks 19/19/0）、片段 33/33/66/19（check summary total 33/expected 33/failed 0）；GL-06 `18/91/5355`（test_run 91/0；未新增；**未完成**）；GL-07 `contract-all` 0 fail/2 warn/5 info（R-03 termcheck；binary_stale=lanc 11:53<源 11:54:48 瞬态）、`contract-bi` 0 fail/1 warn/3 info（R-11 hashmap_entries）；**GL-05/06/07 均未关闭**；GL-06 D1/D4/10k/双端/DAP 等未做；无 overclaim 实质命中（扫描命中的是“未发布/未完成/不得写已发布”等否定/历史句）。
- **HTML**：桌面 `Man语言-零基础教程.html` **314,704 B；SHA256 `90db3fa1899d591d01983a4e5a3f3bf102fded6a120d9ae83e2989a90d8bbcde`**（独立复算匹配；md 137,136 B@12:16:12；与 docs 记录一致）；**新一期增量复评通过（不关闭 GL-05/IR-13 旧覆盖不变）**；旧 312,043/`0d46e05d…`、307,605/`c32f8156…` **未在桌面/归档保留副本**（仅哈希记录；建议归档旧 HTML 或保留哈希链；非阻断）。
- **R20 不写入**：sync/教程/示例均按轮分函数（r16–r19b），示例 19 不写 R20 保证；R20 仅状态行/未写入；边界如实（GAP-03 OPEN、`*r` 双重引用 R19 仍漏、未覆盖项）。**R-12 记录需更新**：docs 仅记“旧 a3 保守误报/P2/待分诊”；P20 发现镜像漏报 → 应改为“FP+FN（unsound）/P0 候选/IR-42/R20 回归嫌疑”；**不得写入 R18 同函数保证**（现 docs 未写，保持）；示例 19 按轮分函数仍 PASS；**不因 docs 未关 GL-05/06/07**。
- **证据归属**：旧 `gl-05-*` 12-24 早期文件保留（新 r16-r19 并存）；旧 `gl-06/07` 历史注记；无覆盖；R-12 记录跨 plan/requests/sync；R-11/R-03/R-05/R-09 仍待；docs 下轮更新 R-12。

## 3. repair task-35 图标接入（`f4668ab7`/`f128acfb`）复核（通过、限定）

- **范围**：`dist/package.ps1`、`dist/windows/{inno.iss,inno-smoke.ps1,inno-upgrade-smoke.ps1}`、docs/l6、docs/l7 smoke、assets README、requests；**无 crates/C+3/归档/CI/release/C+2**；未越界；**C+3 10/10 `98d3fd81…`、C+2 9/9 `88ff6f05…` 复核未变**；release API `[]`/`[]`。
- **接入**：规范图标=`assets/brand/man-icon/man-icon.ico`（70,332 B；`7b72b228…`）；`package.ps1` stage→`man.ico`（fail-closed；manifest/SBOM/zip/D16）；`inno.iss` `SetupIconFile` + `UninstallDisplayIcon={app}\man.ico` + `[Files] man.ico`（必需）+ `[Icons]×3 IconFilename={app}\man.ico` + `[InstallDelete]` + `StageDir/IconFile` 可覆盖；smoke 断言 ico 哈希/快捷方式 IconLocation/Setup+unins+ico 位图/DisplayIcon/卸载清除；upgrade smoke 覆盖升级-回滚-损坏卸载器恢复。
- **证据（TEMP、非真实 full/C+4）**：`repair-495-icon-inno-evidence-2026-12-24.json`：`result=ALL PASS`、`fail=0`；setup 2,251,975 B；canonical/installed/manifest ico `7b72b228…`；**Setup/unins/man.ico bitmap `e5f0438c24756f1bee2b6ad2a87aa0b71a1c4c16c7d76171834eb669ef686d54`**；快捷方式 IconLocation `<prefix>\man.ico,0`；DisplayIcon `<prefix>\man.ico`；D16 7 文件 `[ok]`；F2P 旧产物无 ico（`2024f80a…`）。inno-upgrade ALL PASS（TEMP）。
- **边界/未做**：真实 full Inno（LLVM/CRT/man.ico）与 clean Win11 双屏/全 UAC/视觉渲染**未验**（待下一构建 + F-04/FI 窗口）；`lanc.exe` 无嵌入图标→**请求主线**（`crates/lanc` build.rs/winresource；非本轮）；桌面 Docs 快捷方式 `desktopicon` 默认未选（仅静态配置）；`inno-smoke` 默认模式未跑（避免覆盖真实 dist/out）；**不宣称 C+3/C+4 就绪/已接入 C+3/发布**；C+3 仍无图标（不回溯）。
- **建议**：Lead 排期下一构建（C+4/新候选）接入 + clean Win11 视觉核验（V-495-1/2）；主线评估 `lanc.exe` 图标资源（可选）；task-36 的 `dist/windows/inno.iss`/smoke 改动与 task-35 分开提交/复核（task-35 已提交、task-36 未提交）；P20 审阅通过（限定）。

## 4. R20 / R21 / B04 / 状态

- **R20**：`ff6bc1b3`（12:14:20 提交；门 11:57:44–12:14:00/976.5s/1794/0/6/146+QEMU 8/8）；**CI 待回填**（无 backfill；R21 待续）→ 不计已核收口；**R-12 → 建议暂缓/带缺陷跟踪，R21 hotfix + 回归测试**；GAP-03/GL-11c OPEN；B6 不入 C+3；H3 非性能；仅 core writer；release 未触发。
- **R21**：未起（无提交/WIP；crates clean；仅 untracked `.bak`/`__pycache__`）；待 R-12 分诊/Lead 排期。
- **B04/IR-41**：repair task-36 修复 WIP（未见提交；`dist` 当前干净=task-35 已提交；B04 修复未落）；**B04 保持 PARTIAL；IR-41/FI-FIND-05 P1 OPEN（不关闭）；P0 不成立**；verify `5e6fece9`/P19e 已核；**P20b 补 A/B+fresh 修复后复测**；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL。
- **状态**：`e359a6cf`（D158）已同步 docs task-33/图标/R-12 路由/P20；manifest `open_ir` v23；`fi29` 27/2；readiness 4/24；IR-39/40 CLOSED；dev-latest 已删/无 Release；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；Gate-L NOT PASSED；1.0 未完成。
- **R-12 对 v24 的影响**：**+IR-42 [P0]** → v24：42 发现；CLOSED 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38）；P0 5（1/4）；P1 12；P2 25。
- **需 Lead/主线**：
  1. **R-12/IR-42 分诊**：主线重建 R19 `94fd5592` vs R20 `ff6bc1b3`（或二分）跑 §1.3 最小复现/对照；确认回归后 **R21 hotfix**：修 q3 映射错位（prior Vec 元素借用 + R18 字段到字段移动）；加 FP+FN 回归测试；重跑门/CI；**R20 CI/回填暂缓/带 IR-42 跟踪**；GAP-03 OPEN/P0 不 waiver；C+3 不含 R20 不受影响；B6 不入 C+3。
  2. **Lead 同步 v24**：manifest `open_ir` v24（42/CLOSED 24/CWL 1/FIXED 4/PARTIAL 4/OPEN 9；`open_p0` 4；`open_p1` 1 IR-41；`open_p2` 4）/`ir42` P0/`independent_commit`=P20；19 **D159**；AGENTS/HANDOFF；R-12 记录/分诊结果；R20 CI/回填状态；R21；P20b；docs 下轮更新 R-12（FP+FN/P0）；verify/repair 同步；F-04 不动；发布冻结；无发布；P0 不 waiver；L2。
  3. **docs**：R-12 记录改“FP+FN（unsound）/P0 候选/IR-42/R20 回归嫌疑/待主线确认”；不写 R18 同函数保证；示例保持按轮分函数；下一期同步 R-12 结论；旧 HTML 归档建议。
  4. **verify/repair**：B04 task-36 修复后 P20b A/B+fresh 复测（IR-41 P1 不关）；图标下一构建 clean Win11 视觉核验（V-495-1/2）；R-12 修复后回归测试由主线加、independent 复评。
  5. **不动**：F-04；29FI 27/2；readiness 4/24；C+2/C+3/归档；F-03/F-02；发布冻结；P0 不 waiver；L2；Gate-L/1.0 不宣称。

## 5. 已核/待核/证据

- **已核**：R-12 独立复现（FP+FN；矩阵 §1.2）；docs `7a9103c8`（范围/计数/HTML/GL-06/07/R20 不写入/overclaim）；repair 图标（diff/证据/TEMP ALL PASS/C+3 未变/边界）；R20 状态/CI；R21 未起；B04/IR-41 状态；C+3/C+2/API；v24 计数。
- **待核（P20b/后续）**：R-12 主线二分/修复/回归测试/门/CI；R20 CI/回填；R21；B04 task-36 修复+A/B/fresh 复测；docs R-12 更新；图标 C+4/clean Win11 视觉；IR-28/29/35/38；F-03/F-02；P0 GAP-25/GL-11。
- **证据**：R-12 temp `%TEMP%\ir_r12\`（未入库；§1.3 源码可复现；`lanc.exe` 11:53:00；矩阵 §1.2）；docs `7a9103c8`（26 文件；证据 JSON totals；HTML `90db3fa1…`；md 137,136）；repair `f4668ab7`/`f128acfb` + `docs/l6/repair-495-icon-*` + requests；R20 `ff6bc1b3`/manifest；C+3 10/10 `98d3fd81`；C+2 9/9 `88ff6f05`；API `[]`/`[]`；19 D158（`e359a6cf`）；F-04 07:32 未动。
- **范围**：只读；未改被审/其他线/status/HANDOFF/19/AGENTS/F-04/C+2/C+3；未构建/未跑 cargo/check/QEMU/VM；临时复现仅 `%TEMP%`；未抢/未释锁（锁现 absent）；仅写 independent-review-*。

## 6. 签署与限制

- 本意见为独立评审 L2 只读复核（P20；task-38）：**R-12 成立且含漏报（unsound）** → **新 IR-42 [P0] OPEN**（P0 候选；R20 回归高置信；待主线重建/二分确认 + R21 hotfix + 回归测试；R20 CI/回填暂缓/带缺陷跟踪；GAP-03 OPEN/P0 不 waiver；C+3 不含 R20 不受影响；不新增 FI-FIND）；**v24：42 发现；CLOSED_BY_REVIEW 24；CWL 1；FIXED 4；PARTIAL 4；OPEN 9（P0 4：IR-01/02/03/42；P1 1：IR-41；P2 4：IR-28/29/35/38）**；docs `7a9103c8` 通过（限定；HTML 314,704/`90db3fa1…` 匹配；34/34；GL-05/06/07 未关闭；R-12 记录需更新）；repair 图标通过（限定；TEMP ALL PASS；C+3 未动；真实 full/C+4 待）；R20 门过/CI 待；R21 未起；B04 PARTIAL；IR-41 P1 OPEN；29FI 27/2；readiness 4/24；F-03/F-02 OPEN；F-04 CWL；C+3 冻结；发布冻结；无发布；P0 不 waiver；L2；**不代签**发布/验收、不宣告 29/29/F-04 全过/F-03/F-02 关闭/C+3 release-ready/发布/Gate-L 通过/1.0 完成。
- 仅写 `docs/l9.5/independent-review-*`。
