import polars as pl
import matplotlib.pyplot as plt

df = pl.read_parquet("/merged/merged_output2.parquet")

# Aggregate per-node → per-run: sum retained counts across all nodes in each run
run_df = (
    df
    .group_by("run_id")
    .agg(
        pl.col("retained_step1").sum().alias("C_1"),
        pl.col("retained_step2").sum().alias("C_2"),
        pl.col("retained_step10000").sum().alias("C_10000"),
    )
)

fig, axes = plt.subplots(1, 3, figsize=(15, 5))
for ax, col, label in zip(axes, ["C_1", "C_2", "C_10000"],
                          ["N = 1", "N = 2", "N = 10 000"]):
    vals = run_df[col].to_list()
    mean_v = sum(vals) / len(vals)
    ax.hist(vals, bins=50, edgecolor="black", alpha=0.7, color="steelblue")
    ax.axvline(mean_v, color="red", linestyle="--", label=f"mean = {mean_v:.0f}")
    ax.set_title(label)
    ax.set_xlabel("Total common neighbours C")
    ax.legend()

axes[0].set_ylabel("Number of runs")
plt.suptitle(f"Distribution of C across {run_df.height} runs", y=1.02)
plt.tight_layout()
plt.savefig("common_neighbours_histogram.png", dpi=300)
plt.show()
