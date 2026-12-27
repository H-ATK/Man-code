import os,subprocess,glob,json,time
R=r'C:\Users\20823\Desktop\Man语言开发'
D=os.path.join(R,'scripts','verify-b9-r37-fn2-cases')
meta={m['name']:m for m in json.load(open(os.path.join(D,'_meta.json'),encoding='utf-8'))}
exes={'R35':r'C:\tmp\b9-R35-target\debug\lanc.exe','R37':r'C:\tmp\b9-R37-target\debug\lanc.exe'}
res={}
for p in sorted(glob.glob(os.path.join(D,'*.man'))):
    n=os.path.basename(p)[:-4]; r={}
    for t,e in exes.items():
        q=subprocess.run([e,p],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=60)
        first=next((l.strip() for l in (q.stdout+q.stderr).splitlines() if 'error' in l or 'E-' in l),'')
        r[t]={'rc':q.returncode,'actual':'allow' if q.returncode==0 else 'reject','first':first[:160]}
    res[n]={'kind':meta[n]['kind'],**r}
    print(f"{n:40s} {meta[n]['kind']:11s} R35={r['R35']['actual']:6s} R37={r['R37']['actual']:6s} {r['R37']['first'][:75]}")
json.dump({'schema':'man-verify-b9-r37-fn2/v1','at':time.strftime('%Y-%m-%dT%H:%M:%S%z'),'r35':{'commit':'d07cb22b','build':'532500c7'},'r37':{'commit':'1fa3347d','build':'b8230052'},'results':res},open(os.path.join(R,'docs','l9.5','verify-b9-r37-fn2.json'),'w',encoding='utf-8'),ensure_ascii=False,indent=2)