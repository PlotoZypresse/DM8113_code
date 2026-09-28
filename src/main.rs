mod chains;
mod expirement;
mod graph;

use crate::chains::edge_switching::EdgeSwitching;
use crate::expirement::*;
use chrono::Local;
pub use graph::*;
use rand::{RngExt, rng};
use std::path::Path;

#[derive(Clone)]
enum Chains {
    EdgeSwitching,
    Curveball,
    GlobalCurveball,
}

impl Chains {
    pub fn as_str(&self) -> &'static str {
        match self {
            Chains::EdgeSwitching => "edge_switching",
            Chains::Curveball => "curveball",
            Chains::GlobalCurveball => "global_curveball",
        }
    }
}

fn main() {
    let file_path = Path::new("graphs/pwl_n00100_ple2.1_mindeg1.edgelist");
    let mut rng = rand::rng();

    let date_now = Local::now();
    let date = date_now.format("%Y-%m-%d_%H-%M-%S").to_string();

    println!("Running experiment simulation...");

    let edges_iterator = graph_from_edgelist(file_path);
    let edges: Vec<Edge> = edges_iterator.collect();

    let num_nodes = edges.iter().map(|e| e.0.max(e.1)).max().unwrap_or(0) + 1;

    let randomizer = EdgeSwitching::new(num_nodes, edges);

    let chain_name = Chains::EdgeSwitching;
    let seed: u64 = rng.random();
    let nr_steps = 10000;
    let brun_in_steps = 100;

    let result = experiment(randomizer, chain_name, seed, nr_steps, brun_in_steps);

    let output_path = format!("results/{}.parquet", date);
    save_to_parquet(output_path.as_str(), result).expect("Failed to save experiment results");
}
