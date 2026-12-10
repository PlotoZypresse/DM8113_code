from pathlib import Path
import polars as pl
import seaborn as sns
import scipy.stats as stats
import matplotlib.pyplot as plt
import numpy as np
from statsmodels.stats.weightstats import ztest
from scipy.stats import ks_2samp, kstest, chi2_contingency, chisquare, mannwhitneyu
from itertools import accumulate
from sys import exit

nr_of_experiments = 10000

folder = Path("results/500_exp_final/")

rng = np.random.default_rng(69)
exp_range = np.arange(nr_of_experiments)

steps = list(range(100)) + [9999]

cut_off_points = {"z-test": [], "t-test": [], "Mann-Whitney": [], "KS": []}

for sub in folder.iterdir():
    if not sub.is_dir():
        continue
    files = sorted(sub.glob("*.parquet"))

    df = (
        pl.scan_parquet(files)
        .filter(pl.col("step").is_in(steps))
        .with_columns(
            (pl.col("step_cn").list.sum() / (2 * pl.col("num_edges"))).alias("fraction_remaining")
        )
        .select("exp", "step", "fraction_remaining")
        .collect(engine="streaming")
    )

    # exp_df = df.filter(pl.col("exp").is_in(sample))
    # exp_df = df.filter(pl.col("exp").is_between(exp_bound[exp], exp_bound[exp + 1], closed="left"))
    step_df = df.filter(pl.col("step") == 9999)
    y = step_df["fraction_remaining"].to_numpy()

    p_values = []
    p_mw = []
    p_ks = []
    p_tt = []

    for step in steps[:-1]:
        step_df = df.filter(pl.col("step") == step)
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
                cut_off_points[name].append((sub.name, i))
                break

# for name, points in cut_off_points.items():
#     nr_exp, cut_off_step, rep = zip(*points)
#     ax = sns.lineplot(x=nr_exp, y=cut_off_step, label=name, errorbar="sd")

nr_exp, cut_off_step = zip(*cut_off_points["t-test"])
# ax = sns.lineplot(x=, y=cut_off_step, label="t-test")  # , errorbar="sd"

x_plot = [nr_of_experiments] * len(cut_off_step)

ax = sns.violinplot(x=x_plot, y=cut_off_step, inner=None, color="lightgrey", cut=0)
sns.stripplot(x=x_plot, y=cut_off_step)

ax.set_xlabel("Nr of independent experminets")
ax.set_ylabel("First Exp with p>0.05")
# ax.set_xticks(good_looking_bounds)
# ax.set_xscale("log")
plt.savefig(f"scripts/cut_off_points_plots/cutoff_point_500_exp_{folder.name}_only_t")
# plt.show()