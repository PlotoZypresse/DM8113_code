import polars as pl
import matplotlib.pyplot as plt
import seaborn as sns

file_path = "merged_output.parquet"
print(f"Loading data from {file_path}...")
df = pl.read_parquet(file_path)

# Convert only the columns we need to a Pandas DataFrame
plot_df = df.select([
    pl.col("retained_step1").alias("Step 1"),
    pl.col("retained_step2").alias("Step 2"),
    pl.col("retained_step10000").alias("Step 10,000")
]).to_pandas()

sns.set_theme(style="whitegrid")
plt.figure(figsize=(10, 6))

# THE FIX: common_norm=False ensures each step is calculated out of 100% individually
sns.histplot(
    data=plot_df,
    discrete=True,
    stat="proportion",
    common_norm=False, 
    multiple="dodge", 
    shrink=0.8,
    palette=["blue", "orange", "green"],
    alpha=0.8
)

plt.title("Proportion of Retained Neighbors Over Time", fontsize=14)
plt.xlabel("Exact Number of Retained Neighbors", fontsize=12)
plt.ylabel("Proportion of Nodes", fontsize=12)

max_neighbors = df["original_degree"].max()
if max_neighbors is not None:
    plt.xticks(range(max_neighbors + 1))

plt.tight_layout()
output_image = "retained_neighbors_histogram.png"
plt.savefig(output_image, dpi=300)
print(f"Histogram saved successfully to '{output_image}'!")

plt.show()