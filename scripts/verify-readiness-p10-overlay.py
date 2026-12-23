#!/usr/bin/env python3
"""P10 定稿后 readiness c2 增量更新（verify-release 范围；只改本线 readiness JSON）。

背景：independent P10 于 17:5x 定稿（FI-FIND-01 P0/IR-31；FI-FIND-02 P1/IR-32；IR-30 closed；IR-33 收窄）；
用户 17:35 开工；C03 已执行；repair-485 修复侧完成待交付。原 readiness 4/22/0/4/1/0 (DEFECT 0) 未反映 2 gaps（IR-33）。
本脚本在原 31 checks 上追加 REL-08（FI-FIND-01 P0 DEFECT）与 REL-09（FI-FIND-02 P1 DEFECT），
并同步 fi29/f04/C+2/IR/lead_disposition/gaps/limits/sources；不修改原 31 项状态、不改 EV/artifacts、不改 C+2/候选人归档。
输出：docs/l9.5/verify-release-readiness-2026-12-23-c2.json（原地；先备份 .pre-p10.bak 不入库）。
"""
import json, os, datetime, shutil
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
p = os.path.join(R, 'docs', 'l9.5', 'verify-release-readiness-2026-12-23-c2.json')
bak = p + '.pre-p10.bak'
if not os.path.exists(bak):
    shutil.copy2(p, bak)
d = json.load(open(p, encoding='utf-8'))
now = datetime.datetime.now().astimezone().isoformat(timespec='seconds')
checks = d['checks']
ids = [c['id'] for c in checks]
def upsert(c):
    for i, x in enumerate(checks):
        if x['id'] == c['id']:
            checks[i] = c; return
    checks.append(c)
upsert({
    'id': 'REL-08', 'area': 'release',
    'item': 'FI-FIND-01（D01）install.sh 升级/回滚 payload 完整性校验（P0；IR-31；阻断）',
    'status': 'DEFECT',
    'evidence': ['docs/l9.5/verify-fi-linux-vm-2026-12-23.{md,json}', 'docs/l9.5/verify-29fi-execution-plan-2026-12-23.{md,json}',
                 'docs/l9.5/independent-review-p10-fi-findings-2026-12-23.md', 'docs/l6/repair-485-fi-find-01-02-install-sh-2026-12-23.md'],
    'measured': {'finding': 'FI-FIND-01', 'severity': 'P0', 'ir': 'IR-31', 'status': 'OPEN', 'p10': '定稿 P0（阻断；不 waiver）',
                 'repair': '485 修复侧完成（未交付/未提交）；verify clean VM 复测待做', 'c2': 'C+2 含旧 install.sh → 不可 release-ready/发布阻断；C+3 待 Lead/用户定'},
    'gaps': ['C+2 旧 install.sh 升级/回滚不校验 payload：旧包 bin/lanc 截 0B 仍 --force rc0；lanc --version/doctor 无输出 rc0 → 静默损坏安装；D01 P0 标记；P10 定稿 P0，不 waiver；C+2 含此缺陷，非 release-ready/发布阻断'],
    'next': 'repair 交付（485）→ verify clean VM 复测（截断/0B payload 拒绝、不静默损坏、有效包回滚回归）→ independent/Lead 复核 IR-31 → C+3 决策/P11'})
upsert({
    'id': 'REL-09', 'area': 'release',
    'item': 'FI-FIND-02（B08）Linux fresh ENOSPC 半装清理/安全卸载（P1；IR-32；F-02/F-03）',
    'status': 'DEFECT',
    'evidence': ['docs/l9.5/verify-fi-linux-vm-2026-12-23.{md,json}', 'docs/l9.5/verify-29fi-execution-plan-2026-12-23.{md,json}',
                 'docs/l9.5/independent-review-p10-fi-findings-2026-12-23.md', 'docs/l6/repair-485-fi-find-01-02-install-sh-2026-12-23.md'],
    'measured': {'finding': 'FI-FIND-02', 'severity': 'P1', 'ir': 'IR-32', 'status': 'OPEN', 'p10': '定稿 P1（F-02；阻断 F-02/F-03；不 waiver；非 P0）',
                 'repair': '485 修复侧完成（未交付/未提交）；verify clean VM 复测待做', 'c2': 'C+2 含旧 install.sh → 不可 release-ready/发布阻断；C+3 待 Lead/用户定'},
    'gaps': ['C+2 旧 install.sh：Linux fresh 220MB 磁盘满 ENOSPC rc1 但留半装（无 manifest）；--uninstall/--force 拒绝；恢复=手工 rm -rf；P10 定稿 P1；不 waiver；修后需真 ENOSPC 清理/可卸载验证'],
    'next': 'repair 交付（485）→ verify clean VM 复测（真 220MB loop ENOSPC 清理/无半装/半装 --uninstall --force/--clean-partial 可卸载）→ independent/Lead 复核 IR-32 → F-02/F-03'})
# summary recompute
def st(x): return x['status']
by = lambda s: [c['id'] for c in checks if st(c) == s]
d['summary'] = {
    'total': len(checks),
    'evidence_present': by('EVIDENCE_PRESENT'), 'partial': by('PARTIAL'), 'missing': by('MISSING'),
    'env_blocked': by('ENV_BLOCKED'), 'blocked': by('BLOCKED'), 'not_run': by('NOT_RUN'), 'defect': by('DEFECT'),
    'counts': {'EVIDENCE_PRESENT': len(by('EVIDENCE_PRESENT')), 'PARTIAL': len(by('PARTIAL')), 'MISSING': len(by('MISSING')),
               'ENV_BLOCKED': len(by('ENV_BLOCKED')), 'BLOCKED': len(by('BLOCKED')), 'NOT_RUN': len(by('NOT_RUN')), 'DEFECT': len(by('DEFECT'))},
    'release_gate_ready': False,
    'note': 'C+2 readiness（Lead 8a3d4a39 冻结；非 release-ready/未发布）：EVIDENCE 4（REL-01/02/06、GL11D-07）/PARTIAL 22/ENV_BLOCKED 4（GL11D-01/02/03、REL-05）/BLOCKED 1（GL11D-04）/DEFECT 2（REL-08 FI-FIND-01 P0/IR-31、REL-09 FI-FIND-02 P1/IR-32；P10 定稿；IR-33 已反映 2 gaps）；C+2 含旧 install.sh → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；C03 已执行（29 FI 16/11/2/0）；E01/E02 P0、Windows/物理/arm64 等仍待；release_gate_ready=false；P0 不 waiver；不写 29/29、F-04 全过、C+2 release-ready'}
d['generated_at'] = now
d['p10_update'] = {
    'at': now, 'trigger': 'independent P10 定稿（17:5x）；用户 17:35“暂时就先这样。开始动工”（清单冻结/HOLD 解除）；C03 已执行；repair-485 修复侧完成待交付',
    'p10_doc': 'docs/l9.5/independent-review-p10-fi-findings-2026-12-23.md（定稿；independent 落库中）',
    'fi_find_01': 'P0/IR-31 OPEN（定稿；阻断；不 waiver）', 'fi_find_02': 'P1/IR-32 OPEN（定稿；F-02/F-03；不 waiver）',
    'ir_30': 'CLOSED_BY_REVIEW（文档已补；P10 定稿）', 'ir_29': 'OPEN', 'ir_33': 'OPEN（收窄；readiness 已反映 2 gaps；F-04 残留由 Lead 同步）',
    'f04': 'CLOSED_WITH_LIMITATIONS 不变（用户签核+P9；非全过）', 'f03': 'OPEN', 'f02': '余项 OPEN',
    'c2': 'C+2 含 install.sh P0/P1 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；修复→clean VM 复测→P11；C+2 E2 保留为缺陷/证据候选，不静默改；C/C+1/C+2 归档保留；B5 不入',
    'c03': '已执行（verify-c03-runtime-capture-2026-12-23.*；PASS 限定；OS 后台 snapd/DNS/NTP 归因；不宣称绝对零外连）；29 FI 16/11/2/0；仍非 29/29',
    'repair': 'repair-485 修复侧完成（install.sh 校验/清理/rollback 校验；fixtures+真实 C+2 tar 22/0；WSL）；未交付/未提交；verify clean VM 复测待做（真 ENOSPC/FI-D01/B08）',
    'readiness_change': '新增 REL-08/REL-09 DEFECT；total 31→33；原 31 项状态不变；EVIDENCE 4/PARTIAL 22/MISSING 0/ENV 4/BLOCKED 1/NOT_RUN 0/DEFECT 2；release_gate_ready=false',
    'update_provenance': 'scripts/verify-readiness-p10-overlay.py（P10 后手工增量overlay；verify-c2-readiness.ps1 生成器基线待后续同步）'}
d['lead_disposition'] = {
    'lead_disposition_at': now,
    'source': 'independent P10 定稿（17:5x）+ Lead 17:35 恢复指示 + 用户 17:35“暂时就先这样。开始动工”',
}
d['lead_disposition'].update({
    'FI-FIND-01': 'P0/IR-31 OPEN（定稿；阻断；不 waiver）；repair-485 修复侧完成、未交付/未提交；verify clean VM 复测待做（截断/0B 拒绝、不静默损坏、rollback 校验）→ independent/Lead 复核 → C+3',
    'FI-FIND-02': 'P1/IR-32 OPEN（F-02/F-03；不 waiver）；repair-485 修复侧完成；verify clean VM 复测待做（真 ENOSPC 清理/无半装/--uninstall --force/--clean-partial）',
    'F-04': 'CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 8c4550f3；非全过；限制 7 项保留）；P10 定稿不变；F-03 不随之关闭',
    'F-03': 'OPEN（F-02 余项/FI-FIND-01/02 修复复测/H3/29 FI/E01-E02 P0/IR-22/29/33/independent+Lead 签核；IR-30 closed；IR-31/32 open）',
    'C+2': 'C+2 含 install.sh P0/P1 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；C+2 E2 保留为缺陷/证据候选、不静默改；C/C+1/C+2 归档保留；B5 不入；无发布',
    'IR': 'IR-31 [P0] OPEN；IR-32 [P1] OPEN；IR-33 [P2] OPEN（收窄；readiness 已反映 2 gaps；F-04 残留待 Lead）；IR-30 CLOSED_BY_REVIEW；IR-29 OPEN；IR-24/28 OPEN；F-02 余项 OPEN',
    'standby': 'verify 恢复（17:35）：C03 已执行；FI-FIND 复测待 repair 交付；Linux 安装后期中断（可选）；readiness 本文件已按 P10 更新；H3 22:00 由 Lead 后台启动（verify 不启动）；Windows 批次 Lead/用户；E01/E02 主线/H3；不写 29/29、F-04 全过、C+2 release-ready；P0 不 waiver；L2'})
fi = d.setdefault('fi29', {})
fi['executed_counts'] = {'EXECUTED_VERIFY': 16, 'PARTIAL': 11, 'NEEDS_MAINLINE': 2, 'NEEDS_DRILL': 0}
fi['c03'] = '已执行（17:35 恢复后）：verify-c03-runtime-capture-2026-12-23.{md,json}+raw+static audit；PASS 限定（网络可用+filter-dump pcap+ss 1s；OS 后台 snapd/DNS/NTP 归因；不宣称绝对零外连）；非 P0'
fi['gaps'] = ['FI-FIND-01（D01；install.sh 无 payload 校验→静默损坏安装）→ P10 定稿 P0/IR-31 OPEN；阻断；不 waiver',
              'FI-FIND-02（B08；fresh ENOSPC 半装无 manifest，卸载需手工 rm）→ P10 定稿 P1/IR-32 OPEN；F-02/F-03；不 waiver']
fi['c03_note'] = '29 FI：16/11/2/0；不写 29/29；E01/E02、Windows、物理/arm64、后期中断待'
d['f04_closure']['status'] = 'F-04 = CLOSED_WITH_LIMITATIONS（用户签核 + independent P9 8c4550f3；非全过；限制 7 项保留）；F-03 保持 OPEN；FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32（P10 定稿；不 waiver；修复→复测→C+3）；IR-30 CLOSED_BY_REVIEW；IR-29 OPEN'
cu = d.setdefault('c2_update', {})
cu['c2_status'] = '候选（冻结 E2）；含 install.sh P0/P1 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定'
cu['p10_overlay'] = '17:5x P10 定稿后更新：DEFECT 2（FI-FIND-01 P0/IR-31、FI-FIND-02 P1/IR-32）；C+2 发布阻断；C+3 待定；C03 已执行；仍非 release-ready/未发布'
cu['non_release_ready'] = True
cu['release_blocked_by'] = ['FI-FIND-01 P0（IR-31）install.sh payload 校验', 'FI-FIND-02 P1（IR-32）ENOSPC 半装清理/安全卸载']
g = d.setdefault('gaps', [])
for x in ['FI-FIND-01 P0/IR-31 OPEN：install.sh 升级/回滚不校验 payload → 静默损坏安装（P10 定稿；C+2 阻断；不 waiver；repair-485 待交付→verify 复测→C+3）',
          'FI-FIND-02 P1/IR-32 OPEN：Linux fresh ENOSPC 半装/卸载需手工（P10 定稿；F-02/F-03；repair-485 待交付→verify 真 ENOSPC 复测）',
          'IR-33 [P2]：readiness 已反映 2 gaps（DEFECT 2）；F-04 记录 L27/L44 残余由 Lead 同步']:
    if x not in g:
        g.append(x)
lim = d.setdefault('limits', [])
for x in ['C+2 含 install.sh P0/P1 → 不可 release-ready/发布阻断；C+3 待 Lead/用户定；不写 C+2 release-ready',
          'FI-FIND-01 P0（IR-31）/FI-FIND-02 P1（IR-32）P10 定稿 OPEN；不 waiver；修复/复测前 C+2 不 release-ready',
          'C03 已执行（PASS 限定；OS 后台 snapd/DNS/NTP 外连归因；不宣称绝对零外连）；29 FI 16/11/2/0；仍非 29/29']:
    if x not in lim:
        lim.append(x)
src = d.setdefault('sources', [])
for x in ['docs/l9.5/independent-review-p10-fi-findings-2026-12-23.md（P10 定稿）', 'docs/l9.5/verify-c03-runtime-capture-2026-12-23.{md,json}',
          'docs/l9.5/verify-c03-static-audit-2026-12-23.json', 'docs/l6/repair-485-fi-find-01-02-install-sh-2026-12-23.md（repair 侧完成；未交付）']:
    if x not in src:
        src.append(x)
json.dump(d, open(p, 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, indent=2)
open(p, 'a', encoding='utf-8', newline='\n').write('\n')
print('updated:', p)
print('summary:', json.dumps(d['summary']['counts'], ensure_ascii=False), 'total', d['summary']['total'], 'defect', d['summary']['defect'])
