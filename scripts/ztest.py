from pathlib import Path
import polars as pl
import seaborn as sns
import scipy.stats as stats
import matplotlib.pyplot as plt
from statsmodels.stats.weightstats import ztest
from scipy.stats import ks_2samp, kstest, chi2_contingency, chisquare, mannwhitneyu

folder = "results/curveball_2026-11-05_12-18-47_exp-100000"

steps = list(range(200)) + [9999]

n_files = 2  # how many files to scan

files = sorted(Path(folder).glob("*.parquet"))[:n_files]

# Read all parquet files once.
# Inside each file, row number i is step i, so we add a "step" column and keep only the steps we plot.
df = (
    # pl.scan_parquet(f"{folder}/*.parquet")
    pl.scan_parquet(files)
    .filter(pl.col("step").is_in(steps))
    .collect()
)

# Fraction of edges remaining = sum of step_cn / (2 * number of edges)
df = df.with_columns(
    (pl.col("step_cn").list.sum() / (2 * pl.col("num_edges"))).alias("fraction_remaining")
)

step_df = df.filter(pl.col("step") == 9999)
y = step_df["fraction_remaining"].to_numpy()

p_values = []
p_mw = []
p_ks = []
p_tt = []
# p_chi = []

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

    # Chi squared
    # obs = [[x], [y]]
    # chi2, p_cs, dof, _ = chi2_contingency(obs)
    # p_chi.append(p_cs)

ax = sns.lineplot(x=steps[:-1], y=p_values, label="z-test")
sns.lineplot(x=steps[:-1], y=p_mw, label="Mann Whitney", ax=ax)
sns.lineplot(x=steps[:-1], y=p_ks, label="Kolmogorov–Smirnov", ax=ax)
sns.lineplot(x=steps[:-1], y=p_tt, label="t-test", ax=ax)
# sns.lineplot(x=steps[:-1], y=p_chi, label="Chi Squared", ax=ax)

# ax.set_yscale("log")
ax.set_ylim(1e-300, 1)  # p-values !< 1
ax.set_yticks([1e-300, 1e-200, 1e-100, 1])
ax.legend(loc="lower right")
ax.set_xlim(0, 300)

ax.set_xlabel("Mixing step $t$")
plt.legend(loc="lower center", bbox_to_anchor=(0.5, 1.02), ncol=3)
plt.ylabel("p-value when step i compared to step 9999")
plt.savefig(f"scripts/ztest_files_plot/plot_ztest_{folder.split('/')[-1]}-200steps-nr_exp-{n_files * 500}.png",
            bbox_inches="tight")
plt.show()
