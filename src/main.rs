mod chains;
mod expirement;
mod graph;

use crate::chains::edge_switching::EdgeSwitching;
use crate::expirement::expirement;
use chrono::Local;
pub use graph::*;
use rand::{RngExt, rng};
use std::path::Path;

fn main() {
    let file_path = Path::new("graphs/reg_n01000_deg6.edgelist");
    let mut rng = rand::rng();

    let date_now = Local::now();
    let date = date_now.format("%Y-%m-%d_%H-%M-%S").to_string();

    println!("Running experiment simulation...");

    for run in 0..10000 {
        let edges_iterator = graph_from_edgelist(file_path);
        let edges: Vec<Edge> = edges_iterator.collect();

        let num_nodes = edges.iter().map(|e| e.0.max(e.1)).max().unwrap_or(0) + 1;

        let randomizer = EdgeSwitching::new(num_nodes, edges);

        let run_id = run;
        let chain_name = "edge_switching".to_string();
        let seed: u64 = rng.random();

        let result = expirement(randomizer, run_id, chain_name, seed);

        let output_path = format!("results/{}_{}.parquet", run_id, date);
        result
            .save_to_parquet(&output_path)
            .expect("Failed to save Parquet file");

        if run % 100 == 0 {
            println!("Completed run {}/10000", run);
        }
    }
}
