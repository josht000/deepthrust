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
   (d/'configs/jj_eval.yaml').symlink_to(root/'grid10.yaml')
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
    pd.testing.assert_frame_equal(s,original)
    ledger=pd.read_csv(folder/'attempts.csv')
    assert ledger.sessions.max()==10 and a.passed_10.eq(a.passes).all()
    ledger.to_csv(mode+'_attempts10.csv',index=False)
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
t.to_csv('timing10.csv',index=False)
print(t.query("mode=='open' and variant=='bos_90_135'").to_string(index=False))
print(t.query("mode=='open'").nlargest(6,'pass_pct').iloc[:,:10].to_string(index=False))
