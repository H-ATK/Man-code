import os,subprocess,glob,json
D=r'C:\Users\20823\Desktop\Man语言开发\scripts\verify-b9-r34-fn-cases'
exes={'R32':r'C:\tmp\b9-R32-target\debug\lanc.exe','R34wip':r'C:\tmp\b9-R34wip-target\debug\lanc.exe'}
rows=[]
for p in sorted(glob.glob(os.path.join(D,'*.man'))):
    n=os.path.basename(p)[:-4]; r={}
    for t,e in exes.items():
        q=subprocess.run([e,p],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=60)
        first=next((l.strip() for l in (q.stdout+q.stderr).splitlines() if l.strip()),'')
        r[t]=(q.returncode,first[:90])
    rows.append((n,r))
    print(f"{n:42s} R32={r['R32'][0]} {r['R32'][1][:45]:45s} | R34wip={r['R34wip'][0]} {r['R34wip'][1][:55]}")