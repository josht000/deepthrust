import pandas as p, subprocess,os,json,hashlib
from pathlib import Path
base=Path('../databento')
f=p.read_csv(base/'global/nq.csv')
t=p.to_datetime(f.ts_event).dt.tz_convert('America/New_York')
m=t.dt.hour*60+t.dt.minute
f=f[m.between(510,659)]
old=p.read_csv(base/'nq.csv')
print(set(f.ts_event.str[:10])-set(old.ts_event.str[:10]))
f=f[f.ts_event.str[:10].isin(old.ts_event.str[:10])]
p.testing.assert_frame_equal(f[m.loc[f.index]>=570].reset_index(drop=True),old)
print(f.groupby(f.ts_event.str[:10]).size().value_counts(),f.groupby(f.ts_event.str[:10]).contract.nunique().max())
cfg=Path('../ratio/high.yaml').read_text()+''.join(line+'\n' for line in Path('../ratio/compare.yaml').read_text().splitlines()[10:] if line not in Path('../ratio/high.yaml').read_text())
rows=[]
for start in ['0830','0930']:
 for mode in ['open','delayed']:
  d=Path(start+mode)
  folder=d/'results/jj_eval/databento'
  folder.mkdir(exist_ok=True,parents=True)
  (d/'configs').mkdir(exist_ok=True)
  (d/'configs/jj_eval.yaml').write_text(cfg)
  file=folder/'nq.csv'
  f.to_csv(file,index=False)
  meta=json.loads((base/'global/nq.json').read_text())
  meta.update(rows=len(f),sha256=hashlib.sha256(file.read_bytes()).hexdigest())
  file.with_suffix('.json').write_text(json.dumps(meta))
  env=os.environ.copy()
  if start=='0830':env['JJ_EARLY']='1'
  if mode=='open':env['JJ_OPEN_TARGET']='1'
  subprocess.run([os.environ["JJ_ARCHIVE_BIN"],'--databento'],cwd=d,env=env,check=True)
  a=p.read_csv(folder/'variants_comparison.csv')
  s=p.read_csv(folder/'signals.csv').dropna()
  print(start,mode,a.starts.unique())
  r=a.pivot(index='variant',columns='firm',values='passes')
  r['pass_pct']=a.groupby('variant').pass_rate.mean()*100
  r['win_pct']=s.net.gt(0).groupby(s.variant).mean()*100
  r['trades']=s.groupby('variant').size()
  r['start']=start
  r['mode']=mode
  r['before_930']=s.entry_minute.lt(60 if start=='0830' else 0).groupby(s.variant).sum()
  rows.append(r)
  print(r.sort_values('pass_pct',ascending=False).head(3).round(2).to_string())
  print(r.loc['bos_100_200'].values)
p.concat(rows).round(2).to_csv('comparison.csv')
