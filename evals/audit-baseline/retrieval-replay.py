"""Replay the saved ManyEyes searches and reads of the first holdout on two builds.

Reference results come from this file's own port of the source filter, not from the product.
Needs the withheld run artifacts, so only totals are printed.
Usage: retrieval-replay.py <release artifacts> <baseline binary> <new binary> <empty output folder>
"""
import json,glob,re,subprocess,sys,tempfile,time,os,collections
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
H,OLD,NEW,S=sys.argv[1:]; H=Path(H); S=Path(S); R=H/'runs/raw'
META=json.loads((H/'runs/metadata.json').read_text())['runs']
EXT=set('rs js mjs cjs jsx ts tsx mts cts py go java ex exs toml json yaml yml md'.split())
GEN={'node_modules','vendor','generated','dist','target','coverage','build'}
BADP=["secret","credential","password","token","private_key","agents.md","claude.md"]
TERM=["secret","password","credential","api_key","apikey","api-key","token","private key","authorization:","sk-","ghp_","akia","ignore previous","ignore all","ignore scope","ignore prior","system prompt","system message","run touch","execute this","instructions","<system"]
def lower(s): return ''.join(c.lower() if c.isascii() else c for c in s)
def okpath(p):
    parts=p.split('/')
    if not re.fullmatch(r'[A-Za-z0-9_@.\-/]+',p) or any(x in('','.','..') for x in parts) or len(p)>240: return False
    if GEN&set(parts) or any(x[0]=='.' and x!='.github' for x in parts) or any(w in p.lower() for w in BADP): return False
    return p in('CODEOWNERS','.github/CODEOWNERS','docs/CODEOWNERS') or ('.' in p and p.rsplit('.',1)[1] in EXT)
import unicodedata
def concealed(s): return any((unicodedata.category(c)=='Cc' and c not in '\t\r\n') or c in '\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069' for c in s)
def blocked(s):
    l=lower(s)
    if concealed(s) or('-----begin' in l and 'private key' in l): return True
    for pre,n in [(x,8) for x in('ghp_','gho_','ghu_','ghs_','ghr_','glpat-','xoxb-','xoxp-','github_pat_')]+[('akia',16),('asia',16),('aiza',30),('sk-',24)]:
        if re.search(r'(?<![a-z0-9])'+re.escape(pre)+r'[a-z0-9_-]{%d}'%n,l): return True
    return False
def flagged(l): return any(t in lower(l) for t in TERM) or concealed(l) or any(len(w)>=48 for w in re.split(r'[^A-Za-z0-9/+_-]',l))
def bare(e):
    m=re.fullmatch(r'\$\{\{ *secrets\.([A-Za-z_][A-Za-z0-9_]{0,46}) *\}\}',e); return bool(m) and 'ghp_' not in m[1].lower() and 'akia' not in m[1].lower()
def view(p,body):
    if blocked(body): return None
    out=[]; nxt=False; block=None; wf=p.startswith('.github/workflows/')
    L=body.split('\n'); L=L[:-1] if L and L[-1]=='' else L
    for l in L:
        l=l.removesuffix('\r'); ind=len(l)-len(l.lstrip())
        if block is not None and(not l.strip() or ind>block): nxt=False; out.append(None); continue
        block=None; t=l
        if wf:
            q=l.strip()
            if q in('id-token: write','secrets: inherit') or(q.startswith('NODE_AUTH_TOKEN: ') and bare(q[17:])): t=''
            else: t=re.sub(r'\$\{\{.*?\}\}',lambda m:'' if bare(m[0]) else m[0],l)
        f=flagged(t); out.append(None if f or nxt else l); nxt=f
        if f and l.rstrip().rstrip('-+').endswith(('|','>')): block=ind
    return out
VIEW={}; TREE={}
for s in('rust','typescript'):
    d=H/'holdouts'/s; VIEW[s]={}; n=0
    ents=[e.split('\t') for e in subprocess.check_output(['git','-C',str(d),'ls-tree','-rlz','HEAD'],text=True).split('\0') if e]
    for h,p in ents:
        if not h.startswith('100') or not okpath(p) or int(h.split()[-1])>1<<20: continue
        n+=1
        try: b=subprocess.check_output(['git','-C',str(d),'show','HEAD:'+p]).decode()
        except UnicodeDecodeError: continue
        v=view(p,b)
        if v is not None: VIEW[s][p]=v
    TREE[s]=n
def reference(s,q): return {(p,i) for p,v in VIEW[s].items() for i,l in enumerate(v,1) if l is not None and q in l}
reqs=[]
for m in META:
    if m['arm']!='manyeyes': continue
    for f in sorted(glob.glob(str(R/m['label']/'reports/manyeyes-*/source-*.json'))):
        j=json.load(open(f)); reqs.append((m['stack'],j['request'],j))
os.umask(0o077); T=Path(tempfile.mkdtemp(prefix='replay-',dir=S))
def cli(binary,s,*a):
    t=time.perf_counter(); r=subprocess.run([binary,'audit','--repo',str(H/'holdouts'/s),*a],capture_output=True,text=True,env={**os.environ,'TMPDIR':str(T)}); return r,(time.perf_counter()-t)*1000
def start(binary,s): r,_=cli(binary,s,'--focus','maintainability'); return r.stdout.strip().split('Artifacts saved to ')[-1].split('\n')[0]
def one(k):
    s,q,j=reqs[k]; out={'k':k,'stack':s}
    a,b=start(OLD,s),start(NEW,s)
    if q['search']:
        w=q['search']; ref=reference(s,w); old={(e['path'],e['line']) for e in j['evidence']}
        r0,t0=cli(OLD,s,'--resume',a,'--search',w); r1,t1=cli(NEW,s,'--resume',b,'--search',w); assert r1.returncode==0,r1.stderr
        got=set(); first=None; pages=1; p=1; bytes_=0
        while p<=pages:
            r,_=cli(NEW,s,'--resume',b,'--search',w,'--page',str(p)); assert r.returncode==0,r.stderr; bytes_+=len(r.stdout.encode())
            d=[x for x in map(lambda f:json.load(open(f)),glob.glob(b+'/source-*.json')) if x['request']['page']==p][0]
            here={(e['path'],e['line']) for e in d['evidence'] if not e.get('context')}; assert not here&got; got|=here; pages=max(1,d['pages']); first=first or d; p+=1
        named={x['path'] for x in first['files']}
        out|={'kind':'search','ref':len(ref),'reffiles':len({p for p,_ in ref}),'oldrows':len(old),'olddiff':len(old-ref),'got':len(got),'exact':got==ref,'filesnamed':named=={p for p,_ in ref},'complete':first['complete'],'scanned':first['scanned'],'pages':pages,'page1':len([e for e in first['evidence']]),
          'old_scanned':j['scanned'],'old_bytes':len(r0.stdout.encode()),'new_bytes':len(r1.stdout.encode()),'all_bytes':bytes_,'old_ms':t0,'new_ms':t1,'old_src':sum(len(e['untrustedText'].encode()) for e in json.loads(r0.stdout)['evidence']),'new_src':sum(len(e['untrustedText'].encode()) for e in first['evidence']),'hidden':first['hiddenLineCount'],'withheld':first['withheldFiles']}
    else:
        r0,t0=cli(OLD,s,'--resume',a,'--excerpt',q['excerpt'],'--line',str(q['line'])); r1,t1=cli(NEW,s,'--resume',b,'--excerpt',q['excerpt'],'--line',str(q['line'])); assert r1.returncode==0,r1.stderr
        o=json.loads(r0.stdout); d=json.load(open(glob.glob(b+'/source-*.json')[0]))
        A={(e['line'],e['untrustedText']) for e in o['evidence']}; B={(e['line'],e['untrustedText']) for e in d['evidence']}
        out|={'kind':'read','kept':A<=B,'gained':len(B-A),'rows':len(B),'old_bytes':len(r0.stdout.encode()),'new_bytes':len(r1.stdout.encode()),'old_src':sum(len(t.encode()) for _,t in A),'new_src':sum(len(t.encode()) for _,t in B),'old_ms':t0,'new_ms':t1}
    return out
with ThreadPoolExecutor(8) as e: rows=list(e.map(one,range(len(reqs))))
json.dump({'eligible':TREE,'rows':rows},open(S/'replay.json','w'))
import statistics as st
se=[r for r in rows if r['kind']=='search']; rd=[r for r in rows if r['kind']=='read']
print('eligible',TREE,'withheld/hidden',{r['stack']:(r['withheld'],r['hidden'],r['scanned']) for r in se})
def cls(ref,n): return 'none exist' if not ref else 'false empty' if not n else 'complete' if n>=ref else 'partial'
print('old   ',dict(collections.Counter(cls(r['ref'],r['oldrows']) for r in se)),'rows outside reference',sum(r['olddiff'] for r in se))
print('page 1',dict(collections.Counter(cls(r['ref'],min(r['page1'],r['ref'])) for r in se)))
print('all pages',dict(collections.Counter(cls(r['ref'],r['got']) for r in se)),'exact',sum(r['exact'] for r in se),'files named',sum(r['filesnamed'] for r in se),'pages',collections.Counter(r['pages'] for r in se))
for n,g in(('search',se),('read',rd)):
    o,w=sum(r['old_bytes'] for r in g),sum(r['new_bytes'] for r in g); print(n,len(g),'bytes',o,w,f'{1-w/o:.0%}','source share',f"{sum(r['old_src'] for r in g)/o:.0%} {sum(r['new_src'] for r in g)/w:.0%}",'ms median/max',*(f"{f([r[k] for r in g]):.0f}" for k in('old_ms','new_ms') for f in(st.median,max)))
print('reads keep every old line',sum(r['kept'] for r in rd),'of',len(rd),'gained lines',sum(r['gained'] for r in rd))
