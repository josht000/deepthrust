import pandas as p
for mode in ['delayed','open']:
 d=mode+'/results/jj_eval/databento/'
 a=p.read_csv(d+'variants_comparison.csv')
 s=p.read_csv(d+'signals.csv').dropna()
 t=a.pivot(index='variant',columns='firm',values='passes')
 t['trades']=s.groupby('variant').size()
 t['win_pct']=s.net.gt(0).groupby(s.variant).mean()*100
 t['mean_pass_pct']=t.iloc[:,:3].mean(axis=1)/2.39
 t=t.sort_values('mean_pass_pct',ascending=False).round(2)
 t.to_csv(mode+'.csv')
 v=t.loc[[x for x in t.index if x!='baseline' and int(x.split('_')[1])<int(x.split('_')[2])]]
 print(mode,t.head(2),v.head(5),v.loc['bos_100_150'],v.win_pct.idxmax(),v.win_pct.max())
 print(v.iloc[:,:3].idxmax(),v.iloc[:,:3].max())
 if mode=='delayed':
  b=p.read_csv('../../jj_eval/databento/variants_comparison.csv')
  assert b.sort_values(['firm','variant']).reset_index(drop=True).equals(a[a.variant.isin(b.variant)].sort_values(['firm','variant']).reset_index(drop=True))
