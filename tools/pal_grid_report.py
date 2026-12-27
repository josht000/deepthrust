"""Raw (unranked, unselected) report for the PAL sweep_reclaim timeframe grids.

Reads results/pal_sweep_reclaim/grid_raw.csv and writes, alongside it:
  grid_raw_tables.md   timeframe x entry pivots of dev|test Sharpe, PF, trades, win %, skill %
  grid_heatmaps.png    dev and test Sharpe heatmaps per market/direction (same color scale)
  grid_cumlog.png      cumulative log returns of every cell's daily series vs the benchmark
Cells are shown in grid order; nothing is ranked or filtered.
"""
import pathlib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np
import pandas as pd

OUT = pathlib.Path("results/pal_sweep_reclaim")
TAG = ""
TFS = ["c1m", "c5m", "c10m", "c15m", "c30m", "c1h", "c4h", "c1d"]
ENTRIES = ["e_limit", "e_closeback", "e_rejection", "e_engulfing", "e_atclose", "e_limitback"]
METRICS = [("sharpe", "Sharpe"), ("pf", "Profit factor"), ("trades", "# trades"),
           ("win_pct", "Win %"), ("skill_pct", "Skill %")]


def split_core(df):
    parts = df["variant"].str.replace(r"_sum$", "", regex=True).str.split("_", n=2, expand=True)
    df = df.assign(market=parts[0], tf=parts[1])
    rest = parts[2].str.split("_", n=1, expand=True)
    return df.assign(dir=rest[0], entry=rest[1])


def fmt(v, metric):
    if pd.isna(v):
        return "n/a"
    return f"{v:.0f}" if metric == "trades" else f"{v:.2f}"


def tables(core):
    md = ["# PAL sweep_reclaim timeframe grid (raw, unranked)", "",
          "Cells are `dev | test`. Pivots are timeframe (rows) x entry (columns). "
          "No selection applied; every cell is a trial. `e_atclose` and `e_limitback` only "
          "apply to break-type events, so sweep_reclaim has 0 trades there (n/a).", ""]
    for (mkt, d), g in core.groupby(["market", "dir"], sort=False):
        md += [f"## {mkt.upper()} / {d}", ""]
        for m, label in METRICS:
            md += [f"**{label}**", "", "| tf | " + " | ".join(ENTRIES) + " |",
                   "|---|" + "---|" * len(ENTRIES)]
            for tf in TFS:
                cells = []
                for e in ENTRIES:
                    r = g[(g.tf == tf) & (g.entry == e)]
                    cells.append("n/a" if r.empty else
                                 f"{fmt(r.iloc[0]['dev_' + m], m)} \\| {fmt(r.iloc[0]['test_' + m], m)}")
                md.append(f"| {tf} | " + " | ".join(cells) + " |")
            md.append("")
    (OUT / f"grid_{TAG}raw_tables.md").write_text("\n".join(md), encoding="utf-8")


def heatmaps(core):
    groups = list(core.groupby(["market", "dir"], sort=False))
    fig, axes = plt.subplots(len(groups), 2, figsize=(11, 3.2 * len(groups)), squeeze=False)
    vals = core[["dev_sharpe", "test_sharpe"]].to_numpy(float)
    lo, hi = np.nanmin(vals), np.nanmax(vals)
    for row, ((mkt, d), g) in enumerate(groups):
        for col, per in enumerate(["dev", "test"]):
            ax = axes[row][col]
            mat = np.full((len(TFS), len(ENTRIES)), np.nan)
            for i, tf in enumerate(TFS):
                for j, e in enumerate(ENTRIES):
                    r = g[(g.tf == tf) & (g.entry == e)]
                    if not r.empty:
                        mat[i, j] = r.iloc[0][f"{per}_sharpe"]
            im = ax.imshow(mat, cmap="viridis", vmin=lo, vmax=hi, aspect="auto")
            ax.set_xticks(range(len(ENTRIES)), [e[2:] for e in ENTRIES], fontsize=7)
            ax.set_yticks(range(len(TFS)), TFS, fontsize=7)
            ax.set_title(f"{mkt.upper()} {d} {per} Sharpe", fontsize=9)
            for i in range(len(TFS)):
                for j in range(len(ENTRIES)):
                    if not np.isnan(mat[i, j]):
                        ax.text(j, i, f"{mat[i, j]:.1f}", ha="center", va="center",
                                fontsize=6, color="w")
    fig.colorbar(im, ax=axes, shrink=0.5)
    fig.savefig(OUT / f"grid_{TAG}heatmaps.png", dpi=110, bbox_inches="tight")
    plt.close(fig)


def cumlog(core):
    fig, axes = plt.subplots(1, 2, figsize=(14, 5), sharey=True)
    for ax, mkt in zip(axes, ["nq", "es"]):
        bench = None
        for v in core[core.market == mkt].variant:
            p = OUT / f"{v}__daily_returns.csv"
            if not p.exists():
                continue
            d = pd.read_csv(p)
            x = pd.to_datetime(d["date"])
            ax.plot(x, d["pal_r_day"].fillna(0).cumsum(), lw=0.4, alpha=0.35)
            if bench is None:
                bench = (x, np.log1p(d["b_day"].fillna(0)).cumsum())
        if bench is not None:
            ax.plot(*bench, color="k", lw=2, label=f"{mkt.upper()} buy-hold")
            ax.legend()
        ax.set_title(f"{mkt.upper()}: every cell's cumulative log return")
        ax.axvline(pd.Timestamp("2023-01-01"), color="r", ls="--", lw=0.8)
    fig.savefig(OUT / f"grid_{TAG}cumlog.png", dpi=110, bbox_inches="tight")
    plt.close(fig)


def html_table(raw):
    """Single sortable/filterable page over every grid row (initial order = run order)."""
    cols = [c for c in raw.columns if c != "fill"]
    head = "".join(f"<th onclick='srt({i})'>{c}</th>" for i, c in enumerate(cols))
    rows = []
    for _, r in raw.iterrows():
        cells = [f"<td><a href='{r['variant']}__report.md'>{r['variant']}</a></td>"]
        for c in cols[1:]:
            v = r[c]
            cells.append(f"<td data-v='{v}'>{'' if pd.isna(v) else f'{v:.3f}'}</td>")
        rows.append("<tr>" + "".join(cells) + "</tr>")
    page = f"""<!doctype html><meta charset=utf-8><title>PAL grid (raw)</title>
<style>body{{font:12px sans-serif}}th{{cursor:pointer;position:sticky;top:0;background:#eee;resize:horizontal;overflow:auto}}
td,th{{border:1px solid #ccc;padding:2px 5px}}input{{width:300px}}</style>
<p>Raw grid, unranked. Click a header to sort; filter by variant name (regex).
<input id=f placeholder="e.g. ^nq_c5m|_both_" oninput="flt()"></p>
<table id=t><thead><tr>{head}</tr></thead><tbody>{''.join(rows)}</tbody></table>
<script>
let dir=1;
function srt(i){{const b=document.querySelector('#t tbody');const r=[...b.rows];dir=-dir;
r.sort((x,y)=>{{const a=x.cells[i],c=y.cells[i];const p=i?parseFloat(a.dataset.v):a.textContent,q=i?parseFloat(c.dataset.v):c.textContent;
const na=(isNaN(p)&&i),nc=(isNaN(q)&&i);if(na||nc)return na-nc;return (p>q?1:p<q?-1:0)*dir}});r.forEach(x=>b.appendChild(x))}}
function flt(){{const re=new RegExp(document.getElementById('f').value||'.');
document.querySelectorAll('#t tbody tr').forEach(r=>r.style.display=re.test(r.cells[0].textContent)?'':'none')}}
</script>"""
    (OUT / "grid_raw.html").write_text(page, encoding="utf-8")


def main():
    raw = pd.read_csv(OUT / "grid_raw.csv")
    html_table(raw)
    core_all = raw[raw.variant.str.split("_").str[1].isin(TFS) & raw.variant.str.contains("_e_")]
    global TAG
    for TAG, is_sum in (("", False), ("sum_", True)):
        sel = core_all[core_all.variant.str.endswith("_sum") == is_sum]
        core = split_core(sel)
        if core.empty:
            continue
        tables(core)
        heatmaps(core)
        cumlog(core)
        print(f"{TAG or 'legacy'}: {len(core)} core cells of {len(raw)} rows")


if __name__ == "__main__":
    main()
