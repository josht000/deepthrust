from pathlib import Path
cfg=Path('grid10.yaml').read_text().split('variants:')[0]+'variants:\n'
for r in (15,17.5,20):
 for i in range(2,11):
  for m in ['bos','either','displacement','sequence']:
   cfg+=f'  {m}_{10*i}_{int(r*i+0.5)}: {{entry: {m}, stop_ticks: {10*i}, reward_ticks: {int(r*i+0.5)}}}\n'
Path('high.yaml').write_text(cfg)
import os, subprocess, tempfile
from pathlib import Path
import pandas as pd
root=Path.cwd()
sub=Path('results/jj_eval/databento')
windows=[(0,90),(0,10),(10,15),(15,30),(30,60),(60,90),(10,30)]
def clock(i):
 h,m=divmod(570+i,60)
 return f'{h}:{m:02}'
rows=[]
for mode in ['open','delayed']:
 original=pd.read_csv(root/mode/sub/'signals.csv')
 for lo,hi in windows:
  with tempfile.TemporaryDirectory() as tmp:
   d=Path(tmp)
   (d/'configs').mkdir()
   (d/'configs/jj_eval.yaml').symlink_to(root/'high.yaml')
   folder=d/sub
   folder.mkdir(parents=True)
   for f in ['nq.csv','nq.json']:
    (folder/f).symlink_to(root.parent/'databento'/f)
   env=dict(os.environ,JJ_START=str(lo),JJ_END=str(hi))
   env.pop('JJ_OPEN_TARGET',None)
   if mode=='open': env['JJ_OPEN_TARGET']='1'
   subprocess.run([os.environ["JJ_ARCHIVE_BIN"],'--databento'],cwd=d,env=env,check=True)
   s=pd.read_csv(folder/'signals.csv')
   a=pd.read_csv(folder/'variants_comparison.csv')
   if (lo,hi)==(0,90):
    original=s
    ledger=pd.read_csv(folder/'attempts.csv')
    assert ledger.sessions.max()==10 and a.passed_10.eq(a.passes).all()
   assert s.entry_minute.dropna().between(lo,hi-1).all() and a.starts.eq(249).all()
   for v,b in s.groupby('variant'):
    if v=='baseline': continue
    _,stop,target=v.split('_')
    if int(stop)>=int(target) and v!='bos_100_50': continue
    x=original[original.variant.eq(v)&original.entry_minute.between(lo,hi-1)].net
    y=b.net.dropna()
    z=a[a.variant.eq(v)]
    rows.append(dict(mode=mode,window=clock(lo)+'–'+clock(hi-1),variant=v,original_n=len(x),original_wins=sum(x>0),original_pct=100*(x>0).mean(),replay_n=len(y),wins=sum(y>0),win_pct=100*(y>0).mean(),pass_pct=z.pass_rate.mean()*100,**dict(zip(z.firm,z.passes))))
t=pd.DataFrame(rows).round(2)
t['ratio']=t.variant.map(lambda v:int(v.split('_')[2])/int(v.split('_')[1]))
t["ratio"]=t.ratio.round(1).where(~t.ratio.between(1.74,1.77),1.75)
ref=pd.read_csv('timing10.csv')
keys=['mode','window','variant']
a=t.merge(ref,on=keys)
assert len(a)==504 and (a.pass_pct_x==a.pass_pct_y).all() and (a.win_pct_x==a.win_pct_y).all()
t.to_csv('high_ratios.csv',index=False)
cols=['mode','window','variant','ratio','win_pct','pass_pct']
print(t.loc[t.groupby(['mode','ratio']).pass_pct.idxmax(),cols])
print(t[t.window.eq('9:30–10:59') & t.variant.str.startswith('bos_90_')][cols])
