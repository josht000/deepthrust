import pandas as p
starts=set(p.read_csv('bos-all/attempts.csv').start)
rows=[]
for label in ['asia','london','ny','all']:
 a=p.read_csv(f'bos-{label}/attempts.csv').replace({'baseline':'bos_100_200'})
 s=p.read_csv(f'bos-{label}/signals.csv').replace({'baseline':'bos_100_200'})
 assert starts<=set(a.start)
 for v,b in a.groupby('variant'):
  _,st,t=v.split('_')
  c=b[b.start.isin(starts)]
  assert len(c)==594
  n=s[s.variant.eq(v)].net.dropna()
  rows.append(dict(session=label,stop=int(st),target=int(t),ratio=int(t)/int(st),signals=len(n),signal_win_pct=(n>0).mean()*100,pass_pct=(c.outcome=='Pass').mean()*100,passes=(c.outcome=='Pass').sum(),median=c[c.outcome=='Pass'].sessions.median(),all_available_pct=(b.outcome=='Pass').mean()*100))
r=p.DataFrame(rows).round(2)
r.to_csv('bos_summary.csv',index=False)
print(r[r.stop==100].to_string(index=False))
print(r.loc[r.groupby(['session','ratio']).pass_pct.idxmax()].to_string(index=False))
