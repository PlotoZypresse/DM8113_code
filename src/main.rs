mod chains;
mod expirement;
mod graph;

use crate::chains::edge_switching::EdgeSwitching;
use crate::expirement::*;
use chrono::Local;
pub use graph::*;
use rand::{RngExt, rng};
use rayon::prelude::*;
use std::fs;
use std::ops::Bound::Included;
use std::path::Path;
use std::time::Instant;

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
    let file_path = Path::new("graphs/pwl_n10000_ple2.1_mindeg1.edgelist");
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
    let brun_in_steps = 10000;

    let dir = format!("results/{}", date);
    fs::create_dir_all(&dir).expect("Failed to create directory");

    let start = Instant::now();

    // this is bad as we generate a new g0 every time
    (0..100).into_par_iter().for_each(|i| {
        let result = experiment(
            randomizer.clone(),
            chain_name.clone(),
            seed,
            nr_steps,
            brun_in_steps,
        );
        let output_path = format!("{}/{}_{}.parquet", dir, date, i);
        save_to_parquet(output_path.as_str(), result).expect("Failed to save experiment results");
    });

    let duration = start.elapsed();
    println!(
        "Experiment simulation and writing to Parquet took {} seconds",
        duration.as_secs_f64()
    );
}
