import subprocess, json, os
R = r'C:\Users\20823\Desktop\Man语言开发'
def g(*args):
    return subprocess.run(['git'] + list(args), cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace').stdout.strip()
rounds = [
 ('R1','9fd186bf','4834f474',51604123743,850.2,'22:09:36-22:23:46','attempt2 pass; attempt1 failed clippy (-D unused-variables: acc closure after sibling-allow->rej)'),
 ('R2','152baa88','c336e1af',51611141598,774.3,'22:53:00-23:05:54','attempt2 pass; attempt1 env flake (lld-link permission denied in closure_owned_capture; re-run 7/7)'),
 ('R3','a7ff0f21','66956c63',51617009626,739.3,'23:28:10-23:40:29','attempt1 pass'),
 ('R4','26df52ec','4b596025',51622112966,771.9,'23:58:27-00:11:19','attempt1 pass'),
 ('R5','5b169732','c07aac4d',51628038047,779.4,'00:34:14-00:47:14','attempt1 pass; gate tree 4b596025 carried 5 lines MAN_DBG_B7R5 debug guard (removed before commit); CI on committed tree 5b169732 green'),
 ('R6','e4f34957','dde31af5',51633834686,725.6,'01:11:15-01:23:21','attempt1 pass'),
 ('R7','663c0efa','75e136df',51639778644,735.8,'01:49:14-02:01:30','attempt1 pass'),
 ('R8','e77d3390','eb437f87',51645109168,737.1,'02:23:19-02:35:37','attempt1 pass'),
 ('R9','1ead6f05','e6c67a7e',51651172315,734.7,'03:03:41-03:15:55','attempt2 pass; attempt1 failed cli doctor concurrency flake (unit 3/3 pass)'),
 ('R10','83930562','3dcccc78',51656394224,726.6,'03:39:33-03:51:40','attempt1 pass'),
 ('R11','692dcd02','58e81805',51661399329,744.4,'04:13:43-04:26:07','attempt1 pass'),
 ('R12','36e07f32','1b8f6a4c',51666004106,737.8,'04:46:46-04:59:04','attempt1 pass'),
 ('R13','4055195d','b087ec50',51670652446,731.5,'05:19:33-05:31:45','attempt1 pass'),
 ('R14','0506c5f5','2793295d',51675203575,727.8,'05:52:35-06:04:43','attempt1 pass'),
 ('R15','62b16adc','3a42681f',51680155981,738.3,'06:28:46-06:41:04','attempt1 pass'),
 ('R16','8656d67d','a5992e36',51684751461,760.6,'07:02:48-07:15:28','attempt1 pass'),
 ('R17','654dab40','990c0c22',51689466158,769.2,'07:39:08-07:51:58','attempt1 pass'),
 ('R18','9cc3add2','79509520',51694150486,786.7,'08:15:20-08:28:27','attempt1 pass'),
]
ci = {x['round']: x for x in json.load(open(os.path.join(os.environ.get('TEMP', r'C:\Users\20823\AppData\Local\Temp'), 'b7-ci-runs.json'), encoding='utf-8-sig'))}
jobs = {x['round']: x for x in json.load(open(os.path.join(os.environ.get('TEMP', r'C:\Users\20823\AppData\Local\Temp'), 'b7-ci-jobs.json'), encoding='utf-8-sig'))}
out = {'schema': 'man-verify-b7-r1-r18-gate-ci-data/v1', 'at': '2026-12-25T09:0x+08:00', 'source': 'B7 ledger + IR/R5/R6/R9 docs §5 + 21 §430-447; git commits/backfills; GitHub API runs/jobs', 'rounds': []}
prev = '110b9d2b'
for i, (r, c, bf, run, sec, win, note) in enumerate(rounds, 1):
    cr = g('diff', '--numstat', prev, c, '--', 'crates/').splitlines()
    files = [l.split('\t')[2] for l in cr if l.strip()]
    ins = sum(int(l.split('\t')[0]) for l in cr if l.strip() and l.split('\t')[0] != '-')
    dele = sum(int(l.split('\t')[1]) for l in cr if l.strip() and l.split('\t')[1] != '-')
    other = g('diff', '--name-only', prev, c, '--', '.github', 'Cargo.toml', 'Cargo.lock', 'scripts').splitlines()
    commit_files = g('show', '--numstat', '--format=', c).splitlines()
    bf_files = g('show', '--name-only', '--format=', bf).splitlines()
    bf_msg = g('show', '-s', '--format=%s', bf)
    bf_crates = [f for f in bf_files if f.startswith('crates/') or f.startswith('.github/') or f.startswith('scripts/') or f in ('Cargo.toml', 'Cargo.lock')]
    tests = 1802 + i
    borrow = 70 + i
    entry = {
      'round': r, 'commit': g('rev-parse', '--short', c), 'commit_full': g('rev-parse', c),
      'prev_commit': prev, 'backfill': g('rev-parse', '--short', bf),
      'ci': {'run': run, 'head': ci.get(r, {}).get('head'), 'status': ci.get(r, {}).get('status'), 'conclusion': ci.get(r, {}).get('conclusion'), 'workflow': ci.get(r, {}).get('name'), 'jobs': jobs.get(r, {}).get('jobs')},
      'gate': {'window': win, 'elapsed_s': sec, 'result': f'{tests} passed/0 failed/6 ignored/146 lines; QEMU 8/8; TOTAL 34/0; QUALITY GATE PASSED; EVIDENCE COUNTS OK; exit 0', 'note': note},
      'evidence_counts': {'tests': 1806 + i, 'ignored': 6, 'cargo_passed': 1800 + i, 'gate_expected': 1802 + i},
      'tests_total': tests, 'borrow_soundness': borrow,
      'scope': {'crates_files': files, 'crates_insertions': ins, 'crates_deletions': dele, 'other_code_or_ci': other, 'commit_crates_only_expected': (sorted(files) == ['crates/l-borrow/src/check.rs', 'crates/lanc/tests/borrow_soundness.rs']), 'commit_files_changed': len([l for l in commit_files if l.strip()])},
      'backfill_check': {'files': len(bf_files), 'docs_only': (len(bf_crates) == 0), 'crates_or_ci_files': bf_crates, 'msg_mentions_ci_success': ('success' in bf_msg and str(run) in bf_msg), 'ancestor_of_head': (subprocess.run(['git', 'merge-base', '--is-ancestor', bf, 'HEAD'], cwd=R).returncode == 0)},
    }
    out['rounds'].append(entry)
    prev = c
out['totals'] = {'rounds': 18, 'tests_start': 1803, 'tests_end': 1820, 'borrow_start': 71, 'borrow_end': 88, 'ci_runs': 18, 'ci_all_success': all(x['gate'] and x['ci']['status'] == 'completed' and x['ci']['conclusion'] == 'success' for x in out['rounds']), 'backfills_docs_only_all': all(x['backfill_check']['docs_only'] for x in out['rounds']), 'scope_only_check_and_borrow_all': all(x['scope']['commit_crates_only_expected'] for x in out['rounds']), 'gate_failed_attempts': {'R1': 'clippy unused acc after sibling-allow->rej (fixed before attempt2)', 'R2': 'env lld-link permission denied flake (attempt2 pass)', 'R9': 'cli doctor concurrency flake (attempt2 pass)'}, 'gate_special_notes': {'R5': 'attempt1 tree 4b596025 contained 5 debug-only lines MAN_DBG_B7R5; removed before commit; CI on 5b169732 green'}}
out['c4_ancestry'] = {
 'c4_pin': '7539ff37',
 'c4_ancestor_of_R1': subprocess.run(['git', 'merge-base', '--is-ancestor', '7539ff37', '9fd186bf'], cwd=R).returncode == 0,
 'c4_ancestor_of_R18': subprocess.run(['git', 'merge-base', '--is-ancestor', '7539ff37', '9cc3add2'], cwd=R).returncode == 0,
 'R1_ancestor_of_c4': subprocess.run(['git', 'merge-base', '--is-ancestor', '9fd186bf', '7539ff37'], cwd=R).returncode == 0,
 'R18_ancestor_of_c4': subprocess.run(['git', 'merge-base', '--is-ancestor', '9cc3add2', '7539ff37'], cwd=R).returncode == 0,
 'c4_ancestor_of_R28': subprocess.run(['git', 'merge-base', '--is-ancestor', '7539ff37', '110b9d2b'], cwd=R).returncode == 0,
 'R28_ancestor_of_R1': subprocess.run(['git', 'merge-base', '--is-ancestor', '110b9d2b', '9fd186bf'], cwd=R).returncode == 0,
}
p = os.path.join(R, 'docs', 'l9.5', 'verify-b7-r1-r18-gate-ci-data.json')
open(p, 'w', encoding='utf-8', newline='\n').write(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
print('wrote', p)
for x in out['rounds']:
    print(x['round'], x['commit'], 'bf', x['backfill'], 'ci', x['ci']['conclusion'], 'gate', x['gate']['elapsed_s'], 'tests', x['tests_total'], 'borrow', x['borrow_soundness'], 'scope', x['scope']['crates_insertions'], '+', x['scope']['crates_deletions'], '-', 'only2', x['scope']['commit_crates_only_expected'], 'bfdocs', x['backfill_check']['docs_only'])
print('totals:', json.dumps(out['totals'], ensure_ascii=False))
print('c4:', json.dumps(out['c4_ancestry']))
