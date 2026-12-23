#!/usr/bin/env python3
"""C+3/E4 readiness summary (verify-release; derived from C+2 readiness + C+3 evidence; read-only inputs).

Outputs:
  docs/l9.5/verify-release-readiness-2026-12-23-c3.json
  docs/l9.5/verify-release-readiness-2026-12-23-c3.md
Basis: C+2 readiness (33 checks; DEFECT 2 = C+2 legacy) + C+3/E4 evidence:
  E4 gate 9b504a93; 10-item archive candidate-c3-9b504a93 (D116 local rebuild);
  consistency/strict/audit-packages/WSL rpm/clean-SDK/clean VM 19/19; E01/E02; C03.
Conservative: C+3 REL-08/REL-09 -> PARTIAL (fix delivered+retested; IR-31/32 OPEN -> P11 closure; C+2 kept DEFECT 2);
C+3 release_gate_ready=false; not release-ready; no release. Does NOT alter C+2 readiness file.
"""
import json, os, datetime, copy
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
D = os.path.join(R, 'docs', 'l9.5')
def rd(n): return json.load(open(os.path.join(D, n), encoding='utf-8'))
now = datetime.datetime.now().astimezone().isoformat(timespec='seconds')
base = rd('verify-release-readiness-2026-12-23-c2.json')
e4 = rd('candidate-c3-e4-gate-2026-12-23.json')
clean = rd('verify-c3-clean-vm-2026-12-23.json')
d = copy.deepcopy(base)
d['generated_at'] = now
d['basis'] = 'C+3 readiness（verify 派生；C+2 基线 + C+3 delta）：E4 9b504a93（E2+repair-485+checks test-only）；D116 本地重打 10 项归档 candidate-c3-9b504a93；E4 CI 51314533415；10 项一致集/Strict/audit-packages/WSL rpm/clean-SDK/clean VM；E01/E02；C03。只读输入；不跑构建；不改 C+2 归档/候选；不写 release-ready/发布。'
d['candidate'] = {'label': 'C+3（E4=9b504a93；本地重打 D116；非 release-ready/未发布；P11 待）', 'frozen_short': '9b504a93', 'frozen_full': '9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2', 'base_candidate': 'be292d70', 'base_note': 'C+2 E2 保留缺陷候选（含旧 install.sh；不可 release-ready；归档保留）', 'repair_485': '28cecbb6', 'e3_void': 'f989ef49（CI 红；不用于交付）', 'archive': 'Man大文件/candidate-c3-9b504a93（10 项+证据；local build；未上传 dev-latest）', 'items': 10, 'install_sh_sha256': '38645def84d79e5476d32696fb871fb8a3419ebc6a94e2e71ed9c2cd2fb382a1', 'c3_ci_run': 51314533415, 'local_build': True, 'note': 'C+3 非 release-ready/未发布；P11 待；不写 29/29/F-04 全过/release-ready/发布；P0 不 waiver；L2'}
d['git'] = {'head': '9b504a935b7b12dfb8260fbba82ce7a59e1523e8d29595639352f2fa1a4263c2', 'head_short': '9b504a93', 'release_commit': '9b504a93', 'base_commit': 'be292d70', 'repair_485': '28cecbb6', 'e3_void': 'f989ef49', 'note': 'candidate-c3 @E4（固定；不加 E5）；E3 作废；E4 CI green；本地重打（D116）'}
c3_files = ['candidate-c3-e4-gate-2026-12-23.{md,json}', 'verify-c3-full-audit-2026-12-23.{md,json}', 'verify-c3-clean-vm-2026-12-23.{md,json,raw,run.sh}',
            'verify-c3-10-consistency-2026-12-23.json', 'verify-c3-strict-2026-12-23.json', 'verify-c3-audit-packages-2026-12-23.json',
            'verify-c3-rpm-wsl-raw-2026-12-23.txt', 'verify-c3-clean-sdk-inventory-2026-12-23.json', 'verify-c3-clean-sdk-runhello-2026-12-23.json']
for c in d['checks']:
    cid = c['id']
    if cid == 'REL-08':
        c['status'] = 'PARTIAL'
        c['evidence'] = c.get('evidence', []) + c3_files
        c.setdefault('measured', {}).update({'c3': 'C+3/E4 含 repair-485 修复（install.sh 38645def）；E4 clean VM 19/19 PASS（E4 tar+交付 installer）；10 项 Strict/audit/WSL rpm/clean-SDK PASS；IR-31 OPEN → independent P11 闭合意见；C+2 保留 DEFECT 2'})
        c['gaps'] = ['C+3 已含 FI-FIND-01 修复并经 clean VM 复测（19/19）；IR-31 仍 OPEN（P11 复核）；C+2 保留缺陷候选（旧 install.sh）→ DEFECT 2；不写 IR-31 已闭合/release-ready']
        c['next'] = 'independent P11 复核 IR-31 → Lead/用户冻结；C+3 非 release-ready；C+2 保留；不 waiver'
    elif cid == 'REL-09':
        c['status'] = 'PARTIAL'
        c['evidence'] = c.get('evidence', []) + c3_files
        c.setdefault('measured', {}).update({'c3': 'C+3/E4 含 repair-485 清理/强制清理；clean VM 真 ENOSPC 无半装 + 旧半装基线 + --uninstall --force/--clean-partial 清理 + D4 user-keep 保留；F-02/F-03 仍看余项/H3/29FI/P0/IR；IR-32 OPEN → P11'})
        c['gaps'] = ['C+3 已含 FI-FIND-02 修复并经 clean VM 真 ENOSPC 复测；IR-32 仍 OPEN（P11）；F-02 余项/F-03 关闭未完成（Windows/物理/arm64/E02-H3/IR-22/29/33）；不写 F-02/F-03 关闭']
        c['next'] = 'independent P11 复核 IR-32；F-02 余项/H3 22:00/29FI/Windows；C+3 非 release-ready'
    elif cid == 'REL-07':
        c['evidence'] = c.get('evidence', []) + c3_files[:2] + ['docs/l9.5/e01-e02-candidate-c2-evidence-2026-12-23.{md,txt}']
        c.setdefault('measured', {}).update({'c3': 'C+3 clean VM 19/19；FI-FIND-01/02 修复复测；C03 限定 PASS；E01 EXECUTED/E02 PARTIAL（H3 22:00 待）；Windows clean VM FI/物理/arm64 待；P0 不 waiver；F-03/F-02 OPEN'})
        c['gaps'] = [g for g in c.get('gaps', []) if 'FI-FIND' not in g and 'C03' not in g] + ['C+3: clean VM 19/19 + 10 项审计通过；余：E02-H3（22:00）、Windows clean VM FI（Lead/用户）、物理/arm64/真实断电、Linux 后期中断（限定已做）、Inno 内部；F-03/F-02 OPEN；P0 不 waiver']
        c['next'] = 'E02-H3 22:00；Windows FI 批次；F-02/F-03 收口；IR-22/29/33；P11/签核；C+3 非 release-ready'
    elif cid == 'REL-02':
        c['evidence'] = c.get('evidence', []) + c3_files
        c.setdefault('measured', {}).update({'c3': '10 项（9+install.sh 38645def）+ local-build provenance（run_id=local；非 GHA；未上传 dev-latest）+ ARCHIVE-SHA256/README/LOCAL-BUILD/日志；Strict 0；audit-packages 0；WSL rpm 23/0/0；clean-SDK inventory/RunHello PASS；tar commit=E4；tar 不含 installer'})
        c['gaps'] = [g for g in c.get('gaps', []) if not any(k in g for k in ['C+2 候选未冻结', 'install.sh', '本地重打'])] + ['C+3 为 D116 本地重打（无 GHA run id/URL；未上传 dev-latest）；C+3 10 项自洽/审计通过；clean Win11 正式复测 Lead/用户；P11 待']
        c['next'] = 'independent P11；Lead 冻结核查；C+3 非 release-ready'
# summary
def by(s): return [c['id'] for c in d['checks'] if c['status'] == s]
d['summary'] = {'total': len(d['checks']), 'evidence_present': by('EVIDENCE_PRESENT'), 'partial': by('PARTIAL'), 'missing': by('MISSING'),
                'env_blocked': by('ENV_BLOCKED'), 'blocked': by('BLOCKED'), 'not_run': by('NOT_RUN'), 'defect': by('DEFECT'),
                'counts': {s: len(by(s)) for s in ['EVIDENCE_PRESENT', 'PARTIAL', 'MISSING', 'ENV_BLOCKED', 'BLOCKED', 'NOT_RUN', 'DEFECT']},
                'release_gate_ready': False,
                'note': 'C+3/E4 readiness（派生）：EVIDENCE 4（REL-01/02/06、GL11D-07）/PARTIAL 24/ENV_BLOCKED 4（GL11D-01/02/03、REL-05）/BLOCKED 1（GL11D-04）/DEFECT 0；REL-08/REL-09 → PARTIAL（C+3 已修复+clean VM 19/19；IR-31/32 OPEN→P11；C+2 保留 DEFECT 2）；C+3 本地重打 10 项/审计/clean VM 通过；C+3 非 release-ready/未发布；Gate-L NOT_PASSED；F-04 带限制关闭；F-03/F-02 OPEN；P0 不 waiver；P11 待；不写 29/29/F-04 全过/C+2/C+3 release-ready/发布'}
d['c3_update'] = {'at': now, 'e4': '9b504a93（E3 作废）', 'e4_ci': {'run': 51314533415, 'status': 'completed/success', 'gate': 'E4 gate PASS'}, 'delivery': {'mode': 'local rebuild D116（非 GHA；run_id=local；未上传 dev-latest）', 'archive': 'Man大文件/candidate-c3-9b504a93', 'items': 10, 'install_sh': '38645def…', 'tar': 'dc6e629c…', 'tar_commit': '9b504a93', 'tar_contains_installer': False}, 'audits': {'consistency': 'PASS 14/0', 'strict': 'OK/0 findings', 'audit_packages': 'OK/0 findings', 'wsl_rpm': '23/0/0', 'clean_sdk_inventory': 'PASS（477/464/454/uuid9/28-28）', 'clean_sdk_runhello_envproxy': 'PASS', 'clean_vm': '19/19 PASS（E4 tar+交付 install.sh；D4 user-keep 闭环）'}, 'fi_find': 'FI-FIND-01/02 修复+C+3 clean VM 复测 PASS；IR-31/32 OPEN→P11；C+2 保留 DEFECT 2', 'ir34': 'E4 身份/计数：分支 manifest/gate 仍 E3 期→E4 CI/归档/local provenance/main/本文件/P11 IR-34 覆盖；不加 E5；不冒充 GHA', 'f04_f03_f02': 'F-04 带限制关闭不变；F-03/F-02 OPEN；不因 C+3 自动关闭', 'e01_e02': 'E01 EXECUTED/E02 PARTIAL（H3 22:00 待）；29 FI 17/12/0/0；C03 已执行（限定 PASS）', 'next': 'independent P11 → Lead/用户冻结；Windows clean VM FI（Lead/用户）；H3 22:00；C+2 保留；不写 release-ready/发布'}
d['c2_reference'] = {'file': 'docs/l9.5/verify-release-readiness-2026-12-23-c2.{md,json}', 'counts': '33 checks；EVIDENCE 4/PARTIAL 22/DEFECT 2（C+2 保留缺陷候选）', 'note': 'C+2 文件保持为 C+2 审计（DEFECT 2）；C+3 用本文件；不静默改 C+2/归档'}
d['lead_disposition'] = {'lead_disposition_at': now, 'source': 'D114–D117（candidate-c3-decision §1–§7；19 §4.37–§4.40）+ repair-491 本地归档 + verify C+3 审计/clean VM',
    'C+3': 'E4 9b504a93（固定；E3 作废）；D116 本地重打 10 项归档 candidate-c3-9b504a93；10 项/Strict/audit/WSL rpm/clean-SDK/clean VM 19/19；C+3 非 release-ready/未发布；P11 待',
    'C+2': 'E2 be292d70 保留缺陷候选（旧 install.sh；不可 release-ready/发布阻断）；归档保留；DEFECT 2 保留于 C+2 readiness',
    'F-04': 'CLOSED_WITH_LIMITATIONS（用户签核+P9；非全过；限制 7 项保留）；C+3 不改变',
    'F-03': 'OPEN（F-02 余项/FI 复测已完成但 IR-31/32 待 P11/H3/29FI/Windows/物理/IR-22/29/33/签核）',
    'F-02': '余项 OPEN（Windows/物理/arm64/Inno 内部/C03 已做/后期中断限定）',
    'IR': 'IR-31 [P0] OPEN；IR-32 [P1] OPEN；IR-33 [P2] OPEN（readiness 已反映 2 gaps；C+2 保留 DEFECT 2）；IR-34 [P2 候选] E4 身份/计数声明闭环（供 P11）；IR-30 CLOSED_BY_REVIEW；IR-29 OPEN；IR-24/28 OPEN',
    'standby': 'verify：C+3 审计/clean VM 已完成；P11 交 independent；Windows FI Lead/用户；E02-H3 22:00；不启动 H3；不改 C+2/C/C+1 归档；不写 release-ready/发布；P0 不 waiver；L2'}
fi = d.setdefault('fi29', {})
fi['executed_counts'] = {'EXECUTED_VERIFY': 17, 'PARTIAL': 12, 'NEEDS_MAINLINE': 0, 'NEEDS_DRILL': 0}
fi['c3_clean_vm'] = 'C+3/E4 clean VM 19/19（E4 tar+交付 install.sh；FI-FIND 19/19 主链/回归；D4 user-keep 闭环）'
fi['e01_e02'] = 'B5-R25 b7ed0596：E01 EXECUTED（verify 复核）；E02 PARTIAL（H3 22:00 待）；不写 29/29'
fi['c03_note'] = '29 FI：17/12/0/0；C03 已执行（限定 PASS）；E02-H3/Windows/物理/arm64/后期中断（限定已做）待；P11 定最终'
d['f04_closure']['status'] = 'F-04 = CLOSED_WITH_LIMITATIONS（用户签核+P9；非全过；限制 7 项保留）；F-03 OPEN；C+3 不改变；Windows clean VM FI 批次 Lead/用户；不写 F-04 全过/F-03 关闭'
g = d.setdefault('gaps', [])
for x in ['C+3/E4：10 项/审计/clean VM 19/19 通过；**C+3 非 release-ready/未发布**；P11 待；local-build（D116；run_id=local；未上传 dev-latest）',
          'IR-31/IR-32：C+3 已含修复+clean VM 复测；仍 OPEN→P11；C+2 保留 DEFECT 2',
          'IR-34 [P2 候选]：E4 分支 manifest/gate 仍 E3 期→E4 CI/归档/local provenance/main/本文件/P11 覆盖；不加 E5；不冒充 GHA',
          'E02-H3 8h 22:00；Windows clean VM FI（Lead/用户）；物理/arm64/真实断电；Inno 内部；F-02 余项；F-03 OPEN']:
    if x not in g: g.append(x)
lim = d.setdefault('limits', [])
for x in ['C+3 = D116 本地重打（非 GHA；无 run id/run_url；未上传 dev-latest）+ E4 CI 另证；C+3 未 release-ready/未发布；C+2 保留缺陷候选',
          'clean-SDK RunHello 为宿主 env 代理（非 clean VM）；Windows clean VM FI 批次 Lead/用户；VM/QEMU TCG 非物理',
          'IR-28 flake（本地 checks run1 383/1→run2 384/0/1；E4 CI 绿）；install.sh 与 tar 分离（10 项须同时取）；回滚恢复树损坏负例仅 fixtures',
          '不写 29/29、F-04 全过、F-03 关闭、C+2/C+3 release-ready、发布；P0 不 waiver；L2']:
    if x not in lim: lim.append(x)
src = d.setdefault('sources', [])
for x in ['docs/l9.5/candidate-c3-e4-gate-2026-12-23.{md,json}', 'docs/l9.5/verify-c3-full-audit-2026-12-23.{md,json}', 'docs/l9.5/verify-c3-clean-vm-2026-12-23.{md,json,raw,run.sh}',
          'docs/l9.5/verify-c3-10-consistency-2026-12-23.json', 'docs/l9.5/verify-c3-strict-2026-12-23.json', 'docs/l9.5/verify-c3-audit-packages-2026-12-23.json',
          'docs/l9.5/verify-c3-rpm-wsl-raw-2026-12-23.txt', 'docs/l9.5/verify-c3-clean-sdk-inventory-2026-12-23.json', 'docs/l9.5/verify-c3-clean-sdk-runhello-2026-12-23.json',
          'docs/l6/repair-491-c3-e4-local-rebuild-2026-12-23.{md,json}', 'Man大文件/candidate-c3-9b504a93/ARCHIVE-SHA256.json']:
    if x not in src: src.append(x)
json.dump(d, open(os.path.join(D, 'verify-release-readiness-2026-12-23-c3.json'), 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=2)
open(os.path.join(D, 'verify-release-readiness-2026-12-23-c3.json'), 'a', encoding='utf-8', newline='\n').write('\n')
# ---- MD ----
md = f"""# 候选 C+3 / E4（`9b504a93`）发布准备度摘要（verify；{now}；**C+2 保留缺陷候选**；非 release-ready/未发布）

> 派生文件：C+2 readiness（`verify-release-readiness-2026-12-23-c2.*`；33 checks；DEFECT 2）为基线 + C+3 delta；完整 33 checks 明细见 `verify-release-readiness-2026-12-23-c3.json`（本文件摘要）。依据 D114–D117；**E4 `9b504a93`**（E3 `f989ef49` 作废）；**D116 本地重打**归档 `Man大文件\\candidate-c3-9b504a93`（10 项；非 GHA；`run_id=local`；未上传 dev-latest）；**C+2 E2 保留缺陷候选**（DEFECT 2 保留于 C+2 readiness）；B5 不入；不写 29/29、F-04 全过、C+2/C+3 release-ready、发布；P0 不 waiver；L2。

## 汇总（33 checks）

- **EVIDENCE_PRESENT 4**：REL-01、REL-02、REL-06、GL11D-07。
- **PARTIAL 24**：GL09-01…11、GL10-S1…S5、GL11D-05/06/08、REL-03、REL-04、**REL-07**（C+3 clean VM/审计/C03/E01/E02；余 E02-H3/Windows/物理/arm64）、**REL-08**（FI-FIND-01：C+3 已修+clean VM；IR-31 OPEN→P11；C+2 保留 DEFECT 2）、**REL-09**（FI-FIND-02：C+3 已修+clean VM；IR-32 OPEN→P11；F-02/F-03 未关）。
- **MISSING 0**；**ENV_BLOCKED 4**（GL11D-01/02/03、REL-05）；**BLOCKED 1**（GL11D-04）；**NOT_RUN 0**；**DEFECT 0**（C+2 的 DEFECT 2 保留在 C+2 readiness）。
- **release_gate_ready=false；Gate-L NOT_PASSED；1.0 未完成；无发布；C+3 非 release-ready**；P0 不 waiver；L2。

## C+3 交付/审计（verify）

- **10 项**：6 包 + `install.sh`（`38645def…`，第 10 项；tar 不含）+ `SHA256SUMS`（6 行）/`SHA256SUMS-linux`（4 行）+ local-build `release-provenance.json`（commit=E4；`run_id=local`；无 run_url；assets=9；items_total=10；sums_ok=true；unlisted=[]；is_signed/is_release=false）。
- **一致集** PASS 14/0；**Strict** `-ExpectCommit 9b504a93` OK/0；**audit-packages** OK/0（3 包 manifest.commit=E4；sums 4 行含 install.sh）；**WSL rpm** 23/0/0；**clean-SDK inventory** PASS（477/464/454/uuid9/28-28；commit=E4）＋ **RunHello**（env 代理）PASS；**clean VM**（E4 tar `dc6e629c…` + 交付 install.sh `38645def…`；离线）**19/19 PASS**（D4 user-keep 闭环）。
- **E4 CI** `51314533415` success（E4 gate）；**E3 作废**；本地 checks 384/0/1（run1 383/1 = IR-28 flake）；checks bin 385/1；workspace base E2 1753/6/1747/1749（不写 1771）；**不冒充 GHA**；IR-34 候选按 D117 覆盖声明。

## 29 FI / F / IR

- **29 FI：17/12/0/0**（E01 EXECUTED/E02 PARTIAL；C03 已执行限定 PASS；E02-H3 22:00 待；Windows FI Lead/用户）；**不写 29/29**。
- **F-04**：CLOSED_WITH_LIMITATIONS 不变；**F-03/F-02 OPEN**（不因 C+3 自动关闭）。
- **IR**：IR-31 [P0] OPEN、IR-32 [P1] OPEN（P11 闭合意见）；IR-33 [P2] OPEN（readiness 已反映 2 gaps）；IR-34 [P2 候选] E4 身份/计数声明；IR-30 closed；IR-29/24/28 open。

## 待/红线

- **independent P11**（E4 范围/10 项/local-build 声明/两 hash/IR-31/32/IR-34/C+2 保留/残余限制）→ Lead/用户冻结；**Windows clean VM FI 批次 Lead/用户**；**H3 22:00**（verify 不启动）；F-02/F-03；发布由用户决定。
- 不写 C+2/C+3 release-ready、已发布、IR-31/32 已闭合、F-04 全过、29/29；P0 不 waiver；L2。
"""
open(os.path.join(D, 'verify-release-readiness-2026-12-23-c3.md'), 'w', encoding='utf-8', newline='\n').write(md)
print('C+3 readiness written; counts=', d['summary']['counts'], 'total=', d['summary']['total'])
