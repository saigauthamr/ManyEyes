"""Join blind scores to arms after adjudication and apply the frozen rule."""
import json
from collections import defaultdict
from pathlib import Path
H=Path(__file__).parent; runs={r['label']:r for r in json.loads((H/'runs/metadata.json').read_text())['runs']}
load=lambda f:(lambda t:json.loads(t[t.index('['):t.rindex(']')+1]))(json.loads((H/'scores'/f).read_text())['response'])
rows=[]; flips=defaultdict(int)
for s in('typescript','rust'):
    m=json.loads((H/'runs'/f'map-{s}.json').read_text()); A={x['answer']:x for x in load(f'{s}.out')}; J={x['point']:x for x in load(f'adj-{s}.out')}
    first=json.loads(json.dumps(A))
    for p in json.loads((H/'scores'/f'points-{s}.json').read_text()):
        d=J[p['point']]['decision']; x=A[p['answer']]
        if p['kind']=='key': flips['key']+=int(d)!=int(x['key'][p['decision_id']]); x['key'][p['decision_id']]=int(d)
        elif p['kind']=='control':
            if not int(d): x['controls'].remove(p['control_id']); flips['control']+=1
        elif p['kind']=='claim': flips['claim']+=d!=x['other'][p['index']]['class']; x['other'][p['index']]['class']=d
        elif not int(d): x['falseStatements'][p['index']]=None; flips['statement']+=1
    for a,x in A.items():
        x['falseStatements']=[f for f in x['falseStatements'] if f]; rows.append({**runs[m[a]],**x,'firstKey':first[a]['key']})
(H/'scores/joined.json').write_text(json.dumps(rows,indent=1))
print('changed by second scorer',dict(flips))
areas={s:{d['id']:d['area'] for d in json.loads((H/'key'/f'{s}.final.json').read_text())['decisions']} for s in('typescript','rust')}
for h in('claude','codex'):
    print('\n#####',h)
    for arm in('plain','skills','manyeyes'):
        R=[r for r in rows if r['harness']==h and r['arm']==arm and r['scope']=='standard']
        k=sum(sum(map(int,r['key'].values())) for r in R); n=sum(len(r['key']) for r in R)
        mat=[len({o['pool'] for o in r['other'] if o['class']=='material'}) for r in R]
        print(arm,'key',k,'/',n,'first pass',sum(sum(map(int,r['firstKey'].values())) for r in R),'other material',sum(mat),'minor',sum(o['class']=='minor' for r in R for o in r['other']),'false claims',sum(o['class']=='false' for r in R for o in r['other']),'controls as defects',sum(len(r['controls']) for r in R),'false statements',sum(len(r['falseStatements']) for r in R),'citations wrong',sum(r['citations']['wrong'] for r in R),'/',sum(r['citations']['checked'] for r in R))
        for s in('typescript','rust'):
            for r in sorted((r for r in R if r['stack']==s),key=lambda r:r['repeat']): print('   ',s,r['repeat'],[f"{d}:{areas[s][d][:5]}" for d,v in r['key'].items() if int(v)],'material+',sorted({o['pool'] for o in r['other'] if o['class']=='material'}),'ctrl',r['controls'])
    G=lambda arm,s:[r for r in rows if r['harness']==h and r['arm']==arm and r['stack']==s and r['scope']=='standard']
    for other in('plain','skills'):
        win=[];loss=[]
        for s in('typescript','rust'):
            me,pl=G('manyeyes',s),G(other,s)
            for d in areas[s]:
                a=[int(r['key'][d]) for r in me]; b=[int(r['key'][d]) for r in pl]
                if all(a) and not any(b): win.append(f'{s} {d} {areas[s][d]}')
                if all(b) and not any(a): loss.append(f'{s} {d} {areas[s][d]}')
        print('versus',other,'| both ManyEyes, neither',other,':',win,'| both',other,', neither ManyEyes:',loss)
print()
for r in rows:
    if r['scope']!='standard': print(r['harness'],r['scope'],r['stack'],'key',sum(map(int,r['key'].values())),'of',len(r['key']),'false',sum(o['class']=='false' for o in r['other']),'ctrl',r['controls'])
