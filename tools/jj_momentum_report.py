"""Summarize the offline Rust sweep and verify the archived 100/200 benchmark."""
from pathlib import Path
from statistics import NormalDist
import math
import numpy as np
import pandas as pd

root = Path(__file__).resolve().parents[1]
out = root / 'results/jj_momentum'
a = pd.read_csv(out/'scores.csv')
s = pd.read_csv(out/'signals.csv')
dates = (out/'dates.txt').read_text().splitlines()
ref = root/'results/jj_eval/early/0830open/results/jj_eval/databento'
benchmark = 'control_0_100_200'
old = pd.read_csv(ref/'signals.csv').query("variant=='bos_100_200'").dropna()
cols = ['date','entry_minute','exit_minute','net']
pd.testing.assert_frame_equal(old[cols].reset_index(drop=True),
    s[s.variant==benchmark][cols].reset_index(drop=True),check_dtype=False)
assert a.query("sample=='full' and variant==@benchmark").passes.sum()==108
assert not s.duplicated(['variant','date']).any()
assert (a.passes+a.breaches+a.blocked<=a.starts).all()
g=a.groupby(['family','variant','sample'],as_index=False)[['passes','starts','by5','breaches','blocked']].sum()
g['pass_pct']=100*g.passes/g.starts
g['five_pct']=100*g.by5/g.starts
def select(x):
    return x[x['sample']=='dev'].sort_values(['passes','by5','variant'],ascending=[False,False,True]).drop_duplicates('family').variant.tolist()
chosen=select(g)+[benchmark]
fixed=select(g[g.variant.str.endswith('_100_200')])
g['selected']=g.variant.isin(chosen)
g['fixed_select']=g.variant.isin(fixed)
g.round(4).to_csv(out/'rankings.csv',index=False)
a[a.variant.isin(chosen+fixed)].round(3).to_csv(out/'firms.csv',index=False)
# NQ point-equivalents. Random side has expected gross zero on the same path.
n=a.variant.nunique()
q=NormalDist().inv_cdf
haircut=.42278434*q(1-1/n)+.57721566*q(1-1/(n*math.e))
rows=[]
for sample,ds in [('dev',dates[:172]),('check',dates[172:]),('full',dates)]:
    f=s[s.date.isin(ds)].copy()
    f['win']=f.net>0
    f['profit']=f.net.clip(lower=0)
    f['loss']=-f.net.clip(upper=0)
    f['trend']=f.exit-f.entry
    f['random']=-.2
    v=f.groupby('variant')
    t=v[['profit','loss','trend','random','net']].sum()
    t['trades']=v.size()
    t['win_pct']=100*v.win.mean()
    t['profit_factor']=t.profit/t.loss.replace(0,np.nan)
    daily=f.pivot(index='variant',columns='date',values='net').reindex(columns=ds).fillna(0)/20
    t['sharpe']=daily.mean(axis=1)/daily.std(axis=1)*np.sqrt(252)
    t['bias']=daily.std(axis=1)*np.sqrt(len(ds))*haircut if sample=='dev' else 0
    t['net_points']=t.net/20
    t['skill']=t.net_points-t.trend-t.bias
    t['skill_pct']=(100*t.skill/t.net_points).where((t.skill>=0)&(t.net_points>0))
    t['sample']=sample
    rows.append(t.reset_index())
metrics=pd.concat(rows)
metrics.round(4).to_csv(out/'partition.csv',index=False)
z=g.pivot(index='variant',columns='sample',values='pass_pct')
summary=z.loc[chosen+sorted(set(fixed)-set(chosen))].copy()
summary['trades']=metrics[metrics['sample']=='check'].set_index('variant').trades
summary['win_pct']=metrics[metrics['sample']=='check'].set_index('variant').win_pct
summary.round(2).to_csv(out/'shortlist.csv')
print(summary.loc[chosen].round(2).to_string())
print(z.loc[fixed].round(2).to_string(),dates[172])
print(a[(a.variant.isin([benchmark,chosen[0]]))&(a['sample']=='check')].to_string(index=False))
