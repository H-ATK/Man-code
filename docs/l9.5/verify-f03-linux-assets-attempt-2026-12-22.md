# F-03 Linux 3 资产下载尝试（2026-12-22 19:4x；**BLOCKED/超时**；公开可达但吞吐过低）— verify-release

> 角色：并行 AI-2 `verify-release`（task-14 续）。Lead 批准：**仅尝试下载** Linux 3 资产（`tar.gz`/`.deb`/`.rpm`；候选 C=`0c7224aa`；release run 502）做本地 `-Strict`/provenance 审计；**不下载 cloud image/Windows ISO**；公开不可达/超时则写 **blocked**、不阻塞（修复 AI 469 已超时放弃一轮）。
> 结果：**BLOCKED/超时（未下载大资产）**；已下载 2 个小 sums 并完成 **API digest ↔ SHA256SUMS-linux 逐行核对**；本地全量 6 资产 Strict/provenance 仍未做 → **F-03 余项保持**；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN**；**F-04 未执行**。
> 证据：`verify-f03-linux-assets-attempt-2026-12-22.json`；`verify-f03-devlatest-SHA256SUMS-linux-2026-12-22.txt`（291B）；`verify-f03-devlatest-SHA256SUMS-2026-12-22.txt`（514B）；`verify-f03-candidate-audit-2026-12-22.md`。

## 1. 尝试结果（19:40–19:43；只读；无 Windows gate/cargo/构建）

| 步骤 | 结果 |
|---|---|
| GitHub API（匿名；`repos/H-ATK/Man-code/releases/tags/dev-latest`） | **HTTP 200**（0.67s）；tag=`dev-latest`；release id `479127198`；assets=8；仓库公开可达 |
| Linux 资产元数据（API） | `man-lang-0.1.0-1.x86_64.rpm` **129,346,875 B**，`sha256:e00d2d6a…4055d`；`man-lang-0.1.0-linux-x86_64-full.tar.gz` **174,044,716 B**，`sha256:1e25dd6d…31e59`；`man-lang_0.1.0_amd64.deb` **172,845,318 B**，`sha256:c3d0e2b1…b44c` |
| 小文件下载 | `SHA256SUMS-linux`（291B，sha256=`40c0a7c2…c220`，与 API digest 一致）；`SHA256SUMS`（514B，sha256=`14654667…66b6`，与 API 一致）；各 1.1–1.7s；**已存 `verify-f03-devlatest-SHA256SUMS-linux-2026-12-22.txt` / `-SHA256SUMS-2026-12-22.txt`** |
| 大资产下载测试 | 无 `--ssl-no-revoke` 时 `HEAD` 20s 超时（schannel `CRYPT_E_REVOCATION_OFFLINE`）；加 `--ssl-no-revoke` 后 2MB range 成功（HTTP 206；**2,097,152 B / 60.6s = 34,591 B/s ≈ 2.08MB/min**）；总 **476,236,909 B（454.2MB）** → 单流约 **3.6–3.8 小时**（修复 AI 469 先前测 ~2.8MB/min，同样超一轮）；`-4`/`--http1.1` 两次定向探测对 rpm URL 返回 404（异常，未影响 deb 测试/API 核对） |
| 结论 | **BLOCKED/超时**：未下载 tar/deb/rpm；未做本地 6 资产+两 sums 的 `-Strict`/provenance；按 Lead 要求不阻塞（不改 dist/不伪造） |

## 2. 交叉核对（无需下载大资产即可确认的事实）

- **`SHA256SUMS-linux` 3 行 ↔ API `digest` 逐行一致**（rpm `e00d2d6a…`、tar `1e25dd6d…`、deb `c3d0e2b1…`）→ 与修复 AI 469 记录一致；Linux 资产来源/摘要可交叉核对。
- **dev-latest 仍非候选一致集**：dev-latest `SHA256SUMS` 列 `full.zip=d72e2895…`（153,457,626 B）、`Inno=be3812f4…`（89,791,039 B）、**`portable.zip=baee3aba…`（834,480 B；旧 12-12）**；`release-provenance.json` 未在 8 资产中（未挂接上传）。
- **本地 F-03 重建（Strict OK）与 dev-latest CI 构建不同**（同 C 输入；本地 vs CI 打包/环境差异）：
  - 本地：full `c0c73c49…`（149,973,531 B）、portable `a377b477…`（1,772,132 B）、Inno `788f5538…`（89,712,234 B）；
  - dev-latest：full `d72e2895…`、portable `baee3aba…`（旧）、Inno `be3812f4…`；
  - → **两个 Windows 构建集合不同**；本地候选集（4 资产）Strict OK；dev-latest 非一致集（portable 旧 + provenance 缺）。**候选集口径（本地重建 vs CI-run-502；F-04 用哪套/是否重发 dev-latest）需 Lead/independent 明确**（本线不代定）。
- Linux 资产（dev-latest/CI run 502@C）与本地 Windows 集均为 C 输入；Linux 摘要已交叉核对但**未下载/未本地校验**。

## 2.1 D107 + Lead 代理后台下载（后续）

- **D107（Lead 决策）**：候选 C 必须是**一致的 CI/dev-latest 发布集**（同 C Windows full/portable/Inno + Linux tar/deb/rpm + SHA256SUMS + release-provenance.json）；**本地 Windows 重建仅 pre-audit，不得与 CI Linux 混用**；dev-latest 当前不合格（portable 旧 12-12 + provenance 缺）→ 需 F-05/CI 重发（主线/Lead）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN；F-03 未全关；F-04 用一致集待做**。
- **Lead 代理后台下载（19:45–19:50 完成）**：Lead 用系统代理 `127.0.0.1:60721` 下载到 `C:\Users\20823\Desktop\Man大文件\f03-linux-0c7224aa`（rpm 129,303,741B/rpm `bc9c9196…`；tar 174,033,158B `44352886…`；deb 172,845,304B `45fa32cf…`；`SHA256SUMS-linux.new` 291B sha256 `d2e636c6…`）。
- **19:43/19:48 dev-latest 已被 `8a7c77e5` 更新覆盖**：release run `51047261667` head=`8a7c77e5`（success，11:35:22Z–11:48:15Z）上传新 Linux 3 资产（11:43Z）+ Windows full/Inno（11:48Z）；**本文件 §1 的 19:39 旧预期（`e00d2d6a…`/`1e25dd6d…`/`c3d0e2b1…`、旧 sums `40c0a7c2…`）已过时**，仅作历史；当前对比以 `verify-f03-linux-preaudit-2026-12-22.md` 为准（下载文件 = 当前 sums/API；tar/deb manifest commit=`8a7c77e5`；**非 `0c7224aa`**；候选 C 未冻结；`a7ae78bf` release 在途）。
- **pre-audit 已完成（只读；快照=`8a7c77e5`）**：干净预审目录 `Man大文件\f03-linux-preaudit-verify`（3 资产硬链接 + 当前 `SHA256SUMS-linux`）→ `install-verify-artifacts -ExpectCommit 8a7c77e5 -Strict` **exit 0 / OK（findings 0）**；provenance **exit 0（assets=4、sums_ok、unlisted=0、commit=8a7c77e5）**；tar/deb manifest commit=8a7c77e5；rpm 仅魔数/sums/API（无 rpm 工具）；**pre-audit only ≠ 候选集验收/clean-VM**；D107 不变（dev-latest 仍非一致集：portable 旧 + 无 provenance）；**F-01 保持 FIXED_AWAITING_REVIEW/OPEN；F-03 未全关；F-04 待**。详见 `verify-f03-linux-preaudit-2026-12-22.md`。
- 本线此前直连尝试：**BLOCKED/超时**（§1：API 可达、sums 核对 OK、~2.08MB/min → 476MB 约 3.6–3.8h）；小文件证据已入库；未下载大资产。

## 3. 状态（写清）

- **F-03**：本地 Windows 4 资产 + stage Strict OK、provenance sums_ok（`verify-f03-candidate-audit`）；**Linux 3 资产本地化/全量 Strict 仍缺**（本次下载 blocked）→ **F-03 余项保持、未全关**。
- **F-01**：保持 **FIXED_AWAITING_REVIEW / OPEN**（等 F-03 余项 + independent task-17 + F-04；不提前关）。
- **F-04**：clean VM 安装/升级/回滚/离线**未执行**（无 Windows 交互 VM/ISO、无 glibc cloud image、WSL Rust 未成、GHA 日志无 gh/token）。
- **F-05**：生成器/审计/候选 provenance 已落；**dev-latest portable/provenance 上传 = F-05/CI（主线/Lead），不在本线范围**。
- **IR-15**：等第 7 跑日志/TAIL/artifact；skip/覆盖审计未做；观察期未绿。
- **WSL**：Rust 暂不重装（无 toolchain；partials ~54MB）；`--no-run` 待 Lead 通知。

## 4. 解除阻塞的选项（供 Lead/用户；未擅自执行）

1. **更快网络/镜像**或 **CI artifact + token**（本机无 gh/token；artifact 需鉴权）；2. **后台多时窗口断点续传**（476MB @ ~2MB/min ≈ 3.6–3.8h；可用 `curl -C -`）；3. **WSL 重建**（需 Rust/LLVM/rpmbuild；WSL 当前无 toolchain；本机有 Windows Rust/LLVM 但不产 Linux 包）；4. **口径决定**：候选集以本地重建 Windows 集 + CI-run-502 Linux 资产为准，还是要求 dev-latest 重发（CI 全量重跑/上传 portable+provenance）——CI 改动归主线/Lead。

## 5. 边界

- 本次仅做**下载尝试与小文件/API 摘要核对**；**未下载 Linux 大资产**；未跑 cargo/构建/安装器；未改 CI/核心/dist/共享/他线 WIP；只清理自有临时 range 文件；**不写通过**；VM≠真机；WSL 非 clean OS；F-01/F-03/F-04 状态如上；IR 结论归 independent/Lead。
