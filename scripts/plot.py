import numpy as np
import polars as pl
import seaborn as sns
import matplotlib.pyplot as plt

folder = "results/2026-10-14_15-31-26"

steps = [0, 2, 4, 6, 8, 10, 12, 9999]

# Read all parquet files once.
# Inside each file, row number i is step i, so we add a "step" column and keep only the steps we plot.
df = (
    pl.scan_parquet(f"{folder}/*.parquet", include_file_paths="file")
    .with_columns(pl.int_range(pl.len()).over("file").alias("step"))
    .filter(pl.col("step").is_in(steps))
    .collect()
)

# Fraction of edges remaining = sum of step_cn / (2 * number of edges)
df = df.with_columns(
    (pl.col("step_cn").list.sum() / (2 * pl.col("num_edges"))).alias("fraction_remaining")
)

fig, axes = plt.subplots(4, 2, figsize=(8, 12))

for ax, step in zip(axes.flatten(), steps):
    step_df = df.filter(pl.col("step") == step)
    x = step_df["fraction_remaining"].to_numpy()
    m = step_df["num_edges"][0]

    bin_width = 20 / m
    bins = np.arange(x.min() - 0.5 / m, x.max() + bin_width, bin_width)

    sns.histplot(x=x, bins=bins, kde=True, ax=ax)
    ax.set_title(f"Step {step}")
    ax.set_xlabel("Fraction of edges remaining")  # (step_cn.sum / (2 · num_edges))
    # ax.set_ylabel("Number of runs (one graph per run)")
    ax.grid(True)

fig.tight_layout()
fig.savefig("scripts/cn_histogramg.png", dpi=300)
plt.show()
