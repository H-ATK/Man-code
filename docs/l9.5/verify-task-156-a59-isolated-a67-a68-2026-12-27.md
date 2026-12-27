# task-156：**A59 隔离 probe（独立重建 R24 基线/R25 修复）** + **A67/R8、A68/R9 探针** + task-157 v2 基线核

> 角色：verify-release（task-156；task-155 O1/O2/O5；Lead D396/D398）。**无全量门 → 不称 clean；B13 非 B9；不称安全；不关 Gate/不代签；无付费；未改主线源。**
> **结论（verify PASS，限定）**：**A59 隔离 probe 独立重建确认**——R24 基线（`02610896`；二进制 sha `ce194f2d…`）`--check` rc0、4 O 级 `--emit-ir` 含 **`store void`**、4 O 级 `--run` **clang 失败**；R25 修复（`0813ca2e`；sha `f74ae940…`）4 O 级 `--emit-ir` rc0、**无 `store void`、含 `unreachable`**；探针为隔离副本（sha `254ee630…`，与源相同；未改主线源）。**A67（b13r6）6/6、A68（b13r7）7/7 探针在 R9 二进制（sha `aadcc605…` = R-12 sha）全符**；R-12 11/11；R8 CI run `52123196081` att1 success；R9 CI run `52124207761` **att2 success（att1 P-18 偶发保留；不 clean）**；task-157 v2 基线已为 R9（1939/129）核过。

## 1. A59 隔离 probe（task-155 O1；静默窗口；独立构建/独立副本）

- 探针：`C:\tmp\t156-a59\A59.man` = `docs/l9.5/p36-rust-diff-probes/b10r24/A17mut_div_store_void.man` 的隔离副本（sha256 `254ee63069b925d6b1e3fbaa3fb9d7e26f30641c133fb135585e810947975d48`；与源一致；**未写主线源**）。
- 独立构建（git archive → zip → 独立 target；未用 target/debug）：**R24 `02610896…`** → `C:\tmp\t156-target-r24\debug\lanc.exe`（sha16 `ce194f2d7296c5a4`）；**R25 `0813ca2e…`** → `C:\tmp\t156-target-r25\debug\lanc.exe`（`f74ae940e79d6916`）。
- **R24 基线**：`--check` **rc0**；`--emit-ir -O0/-O2/-O3/-Os` rc0 但 IR **含 `store void`**（O0 count=1）；**`--run -O0/-O2/-O3/-Os` 全 rc=1 `clang 失败`** → 复现 A59（never 返回调用 store void）。
- **R25 修复**：`--check` **rc0**；`--emit-ir -O0/-O2/-O3/-Os` **rc0，`store void` count=0，`unreachable` count=5**（O0）；`--run` 不运行（`wr_sa` 循环；按 R25 文档）。
- 结论：**A59=FIXED 独立确认（R24 复现 → R25 修复）**；非新 IR/P0；不称 clean/安全。

## 2. A67 / A68（task-155 O2；R9 二进制 `target/debug/lanc.exe` sha `aadcc60594f1b8fa`）

| 项 | 探针（`p36-rust-diff-probes`） | 结果 |
|---|---|---|
| **A67 / B13-R8 `ff669477`** | `b13r6`: N5/K1/K2/K3 allow (rc0)；K4/K5 reject **E-TYPE-MISMATCH** | **6/6 匹配** |
| **A68 / B13-R9 `5cb876a2`** | `b13r7`: N4/D1/D2/D3 allow (rc0)；D4/D5/D6 reject **E-DROP-COPY** | **7/7 匹配** |
| R-12 | `verify-r12-ir42-repro.ps1 -Lanc <R9>` | **11/11**（mismatch=0；sha `aadcc605…`） |

- **CI**：R8 `ff669477` run **`52123196081`** att1 **success**；R9 `5cb876a2` run **`52124207761` att2 success**（att1 failure = P-18 `manc audit u64` 已知偶发；att1 保留；**不 clean**）。
- 分类（Lead D394/D396）：A67、A68 均 GAP-03 FP 收窄（非新 IR/P0；不称安全）；A67 矩阵 129/FIXED 27；A68（R9）同批；B13 非 B9。

## 3. task-157 v2 基线核（O5）

- `docs/l9.5/gl-04c-minimal-spinlock-once-design-draft-2026-12-27.md`：v2 已将基线 **R5 → B13 R9**（1939 tests / 129 行矩阵）；O5/O8/O9/O10 已更新；O9 记录 R8 CI `52123196081` in_progress（**现 success**）、R9 CI 待回填（**现 att2 success**）；R10+ 不在该稿（其范围）；**GL-04c 仍未实现/未关闭**；task-147 M1 待排期。

## 4. 残余

1. A59 为**独立临时 target 重建**（R24/R25 commits）验证；非主线 target；未改主线源；**非 clean**。
2. A67/A68 在 R9 累计二进制上验证（修复在 R9 成立）；逐轮 before/after 依 R8/R9 文档 + CI；R9 att1 失败保留（P-18 偶发），att2 success；**不称 clean**。
3. 未跑全量门/未本地重跑 miscompile 40/40 或 borrow 179（依文档+CI）；B13 21/40 快照（非 B9）。
4. task-159（B13 R9–R20 批次）未在本报告范围（下一步）；GL-04a/GL-04c 未完成；IR-83 OPEN；Gate-L NOT_PASSED；1.0 未完成；无付费。

## 5. 证据

- 本报告 + `verify-task-156-a59-isolated-a67-a68-2026-12-27.json`；归档 `Man大文件\task-156-a59-isolated-a67-a68-2026-12-27\`（A59.man、r24/r25 4 O 级 out、r12 json、probes 输出、build log、SHA256SUMS）。
- 关联：`verify-task-149-batch-a59-a66-2026-12-27.*`（A59 无专用 probe 的 O1）；`verify-task-148-dap-failure-triage-*`；`verify-task-154-*`。
