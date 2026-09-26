import pyarrow.dataset as ds
import pyarrow.parquet as pq

# Point to the directory containing your parquet files (supports glob patterns too)
dataset = ds.dataset("/Users/jan/MCMC/results", format="parquet")

# Write the combined dataset into a single new Parquet file
pq.write_table(dataset.to_table(), "merged_output.parquet")

# 1. Check the true row count of your merged output
merged_meta = pq.read_metadata("merged_output.parquet")
print(f"True merged rows: {merged_meta.num_rows}")

# 2. Check the structural shape of a single input file
# Replace with the name of any single file from your results directory
single_file = pq.read_table("/Users/jan/MCMC/results/1_2026-09-20_21-03-11.parquet")
print(f"Single file shape (rows, columns): {single_file.shape}")