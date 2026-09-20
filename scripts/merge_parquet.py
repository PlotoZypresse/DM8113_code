import pyarrow.dataset as ds
import pyarrow.parquet as pq

# Point to the directory containing your parquet files (supports glob patterns too)
dataset = ds.dataset("/Users/jan/MCMC/results", format="parquet")

# Write the combined dataset into a single new Parquet file
pq.write_table(dataset.to_table(), "merged_output.parquet")