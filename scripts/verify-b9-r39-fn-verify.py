import os,subprocess,glob,json,time
R=r'C:\Users\20823\Desktop\Man语言开发'
D=os.path.join(R,'scripts','verify-b9-r39-fn-cases')
meta={m['name']:m for m in json.load(open(os.path.join(D,'_meta.json'),encoding='utf-8'))}
exes={'R38':r'C:\tmp\b9-R38-target\debug\lanc.exe','R39':r'C:\tmp\b9-R39-target\debug\lanc.exe'}
res={}
for p in sorted(glob.glob(os.path.join(D,'*.man'))):
    n=os.path.basename(p)[:-4]; r={}
    for t,e in exes.items():
        q=subprocess.run([e,p],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=60)
        first=next((l.strip() for l in (q.stdout+q.stderr).splitlines() if 'error' in l or 'E-' in l),'')
        r[t]={'rc':q.returncode,'actual':'allow' if q.returncode==0 else 'reject','first':first[:160]}
    res[n]={'kind':meta[n]['kind'],**r}
    print(f"{n:28s} {meta[n]['kind']:11s} R38={r['R38']['actual']:6s} R39={r['R39']['actual']:6s} {r['R39']['first'][:85]}")
json.dump({'schema':'man-verify-b9-r39-fn/v1','at':time.strftime('%Y-%m-%dT%H:%M:%S%z'),'r38':{'commit':'701adcfa','build':'377f9d06'},'r39':{'commit':'da7e29f5','build':'a15f4f3d'},'results':res},open(os.path.join(R,'docs','l9.5','verify-b9-r39-fn.json'),'w',encoding='utf-8'),ensure_ascii=False,indent=2)