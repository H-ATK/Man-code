import os,subprocess,glob,json,time
R=r'C:\Users\20823\Desktop\Man语言开发'
D=os.path.join(R,'scripts','verify-b9-r37-fn2-cases')
e=r'C:\tmp\b9-R35-target\debug\lanc.exe'
meta={m['name']:m for m in json.load(open(os.path.join(D,'_meta.json'),encoding='utf-8'))}
res={}
for p in sorted(glob.glob(os.path.join(D,'*.man'))):
    n=os.path.basename(p)[:-4]; k=meta[n]['kind']
    q=subprocess.run([e,p],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=60)
    check=('allow' if q.returncode==0 else 'reject'); first=next((l.strip() for l in (q.stdout+q.stderr).splitlines() if 'error' in l or 'E-' in l),'')
    run=None
    if check=='allow' and k.startswith('runtime'):
        r=subprocess.run([e,'--run',p],capture_output=True,text=True,encoding='utf-8',errors='replace',timeout=60)
        run={'rc':r.returncode,'out':' | '.join([x.strip() for x in (r.stdout+r.stderr).splitlines() if x.strip()])[:200]}
    res[n]={'kind':k,'check':check,'check_error':first[:160],'run':run}
    print(f"{n:40s} {k:10s} check={check:6s} run={run['out'] if run else '-'}")
json.dump({'schema':'man-verify-b9-r37-fn2-r35-baseline/v1','at':time.strftime('%Y-%m-%dT%H:%M:%S%z'),'build':{'r35_commit':'d07cb22b','r35_sha256':'532500c7'},'results':res},open(os.path.join(R,'docs','l9.5','verify-b9-r37-fn2-r35.json'),'w',encoding='utf-8'),ensure_ascii=False,indent=2)