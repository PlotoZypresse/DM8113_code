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

nr_of_experiments = 1000000

folder = "results/1M_exp/curveball_2026-11-10_10-03-50_exp-1000000"

rng = np.random.default_rng(69)
exp_range = np.arange(nr_of_experiments)

steps = list(range(200)) + [9999]

n_files = 200  # how many files to scan

# good_looking_bounds = [0, 1000, 2000, 5000, 7000, 10000, 20000, 25000, 30000]  # ,50000 , 75000, 100000, 150000, 250000, 300000]
# good_looking_bounds = [0, 100, 500, 1000, 2000, 3000, 5000, 7500, 10000, 20000, 50000, 100000, 300000, 500000]
good_looking_bounds = [0, 1000, 5000, 10000, 15000, 20000, 25000, 30000, 50000, 75000, 100000, 150000, 200000, 300000, 400000, 500000, 600000, 700000, 800000, 900000, 1000000]

print(sum(good_looking_bounds))
# if sum(good_looking_bounds) > nr_of_experiments:
#     print(sum(good_looking_bounds))
#     exit("Couldnt fit the desired bounds into the nr of experiments")

exp_bound = [0, *accumulate(good_looking_bounds[1:])]

cut_off_points = {"z-test": [], "t-test": [], "Mann-Whitney": [], "KS": []}

files = sorted(Path(folder).glob("*.parquet"))[:n_files]

df = (
    pl.scan_parquet(files)
    .filter(pl.col("step").is_in(steps))
    .with_columns(
        (pl.col("step_cn").list.sum() / (2 * pl.col("num_edges"))).alias("fraction_remaining")
    )
    .select("exp", "step", "fraction_remaining")
    .collect(engine="streaming")
)
for exp in good_looking_bounds[1:]:
    for rep in range(10):
        sample = rng.choice(exp_range, size=exp, replace=False)
        # exp_df = df.filter(pl.col("exp").is_between(exp_bound[exp], exp_bound[exp + 1], closed="left"))
        exp_df = df.filter(pl.col("exp").is_in(sample))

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

        cut_off = 0.05 #also checked 0.01 and 0.10 no signigficant chang in cutoff
        tests = {"z-test": p_values, "t-test": p_tt, "Mann-Whitney": p_mw, "KS": p_ks}
        for name, pvals in tests.items():
            for i, p in enumerate(pvals):
                if p > cut_off:
                    cut_off_points[name].append((exp, i, rep))
                    break

print(cut_off_points)

# for name, points in cut_off_points.items():
#     nr_exp, cut_off_step, rep = zip(*points)
#     ax = sns.lineplot(x=nr_exp, y=cut_off_step, label=name, errorbar="sd")

nr_exp, cut_off_step, rep = zip(*cut_off_points["t-test"])
# ax = sns.lineplot(x=nr_exp, y=cut_off_step, label="t-test", errorbar="sd") 
ax = sns.lineplot(x=nr_exp, y=cut_off_step, label="t-test", estimator="median")

ax.set_xlabel("Nr of independent experminets")
ax.set_ylabel("First Exp with p>0.05")
ax.set_xticks(good_looking_bounds)
ax.set_xscale("log")
plt.savefig(f"scripts/cut_off_points_plots/cutoff_point{folder.split('/')[-1]}_only_t_1M_log_median")
# plt.show()
