from pathlib import Path
import polars as pl
import seaborn as sns
import scipy.stats as stats
import matplotlib.pyplot as plt
from statsmodels.stats.weightstats import ztest
from scipy.stats import ks_2samp, kstest, chi2_contingency, chisquare, mannwhitneyu
from itertools import accumulate

folder = "results/curveball_2026-11-05_12-18-47_exp-100000"

steps = list(range(200)) + [9999]

n_files = 200  # how many files to scan

good_looking_bounds = [0, 1000, 2500, 5000, 10000, 25000, 50000]
exp_bound = [0, *accumulate(good_looking_bounds[1:])]

cut_off_points = {"z-test": [], "t-test": [], "Mann-Whitney": [], "KS": []}

files = sorted(Path(folder).glob("*.parquet"))[:n_files]
df = (
    # pl.scan_parquet(f"{folder}/*.parquet")
    pl.scan_parquet(files)
    .filter(pl.col("step").is_in(steps))
    .collect()
)

for exp in range(len(exp_bound) - 1):

    exp_df = df.filter(pl.col("exp").is_between(exp_bound[exp], exp_bound[exp + 1], closed="left"))

    # Fraction of edges remaining = sum of step_cn / (2 * number of edges)
    exp_df = exp_df.with_columns(
        (pl.col("step_cn").list.sum() / (2 * pl.col("num_edges"))).alias("fraction_remaining")
    )

    step_df = exp_df.filter(pl.col("step") == 9999)
    y = step_df["fraction_remaining"].to_numpy()

    p_values = []
    p_mw = []
    p_ks = []
    p_tt = []

    for step in steps[:-1]:
        step_df = exp_df.filter(pl.col("step") == step)
        x = step_df["fraction_remaining"].to_numpy()

        # ztest
        stat, pval = ztest(x, y)
        p_values.append(pval)

        # ttest
        t_stat, p_ttest = stats.ttest_ind(x, y)
        p_tt.append(p_ttest)

        # Mann–Whitney U
        stat_mw, pval_mw = mannwhitneyu(x, y, alternative="two-sided")
        p_mw.append(pval_mw)

        # Kolmogorov–Smirnov
        stat_ks, pval_ks = ks_2samp(x, y)
        p_ks.append(pval_ks)

    cut_off = 0.05
    tests = {"z-test": p_values, "t-test": p_tt, "Mann-Whitney": p_mw, "KS": p_ks}
    for name, pvals in tests.items():
        for i, p in enumerate(pvals):
            if p > cut_off:
                cut_off_points[name].append((good_looking_bounds[exp + 1], i))
                break

print(cut_off_points)

for name, points in cut_off_points.items():
    nr_exp, cut_off_step = zip(*points)
    ax = sns.lineplot(x=nr_exp, y=cut_off_step, label=name)

ax.set_xlabel("Nr of independent experminets")
ax.set_ylabel("First Exp with p>0.05")
plt.savefig(f"scripts/cut_off_points_plots/cutoff_point{folder.split('/')[-1]}")
plt.show()
