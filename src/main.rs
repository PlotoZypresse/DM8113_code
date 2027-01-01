mod chains;
mod expirement;
mod graph;

use crate::chains::curveball::Curveball;
use crate::chains::edge_switching::EdgeSwitching;
use crate::chains::global_es::GlobalEdgeSwitching;
use crate::chains::randomizer::Randomizer;
use crate::expirement::*;
use chrono::Local;
use clap::Parser;
use clap::ValueEnum;
pub use graph::*;
use indicatif::ParallelProgressIterator;
use rand::RngExt;
use rand_pcg::Pcg64Mcg;
use rand_pcg::rand_core::SeedableRng;
use rayon::prelude::*;
use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "edge-switching")]
    chain: Chains,
    #[arg(short, long, default_value = "10000")]
    burnin: u32,
    #[arg(short, long, default_value = "1")]
    nr_exp: usize,
    #[arg(short, long, default_value = "10000")]
    exp_steps: u64,
    #[arg(short, long, default_value = "100")]
    saving: u32,
    #[arg(short, long, default_value = "graphs/reg_n01000_deg6.edgelist")]
    file: String,
    #[arg(short, long, default_value = "500")]
    batch_size: u32, // how many experiments per file
}

#[derive(ValueEnum, Clone, Debug)]
enum Chains {
    EdgeSwitching,
    GlobalEdgeSwitching,
    Curveball,
    GlobalCurveball,
}

impl Chains {
    pub fn as_str(&self) -> &'static str {
        match self {
            Chains::EdgeSwitching => "edge_switching",
            Chains::GlobalEdgeSwitching => "global_es",
            Chains::Curveball => "curveball",
            Chains::GlobalCurveball => "global_curveball",
        }
    }

    pub fn unit_steps(&self, num_edges: u32, num_nodes: u32) -> u32 {
        let unit_step = match self {
            Chains::EdgeSwitching => num_edges / 2,
            Chains::GlobalEdgeSwitching => 1,
            Chains::Curveball => num_nodes / 2,
            Chains::GlobalCurveball => num_nodes / 2, // test with cb nr trades
        };
        unit_step
    }
}

fn main() {
    let args = Args::parse();
    println!("{:#?}", args);
    let file_path = Path::new(args.file.as_str());
    let file_name = file_path.clone().to_str().unwrap().to_string();

    let edges_iterator = graph_from_edgelist(file_path);
    let edges: Vec<Edge> = edges_iterator.collect();
    let num_nodes = edges.iter().map(|e| e.0.max(e.1)).max().unwrap_or(0) + 1;

    let chain_name = args.chain;

    match chain_name {
        Chains::EdgeSwitching => run(
            EdgeSwitching::new(num_nodes, edges),
            chain_name,
            args.nr_exp,
            args.burnin,
            args.exp_steps,
            args.saving,
            args.batch_size,
            file_name,
        ),
        Chains::GlobalEdgeSwitching => run(
            GlobalEdgeSwitching::new(num_nodes, edges),
            chain_name,
            args.nr_exp,
            args.burnin,
            args.exp_steps,
            args.saving,
            args.batch_size,
            file_name,
        ),
        Chains::Curveball => run(
            Curveball::new(adjvec_from_edgelist(num_nodes, edges)),
            chain_name,
            args.nr_exp,
            args.burnin,
            args.exp_steps,
            args.saving,
            args.batch_size,
            file_name,
        ),
        Chains::GlobalCurveball => {
            let mut cb: Curveball = Curveball::new(adjvec_from_edgelist(num_nodes, edges));
            cb.enable_global_trades();
            run(
                cb,
                chain_name,
                args.nr_exp,
                args.burnin,
                args.exp_steps,
                args.saving,
                args.batch_size,
                file_name,
            );
        }
    }
}

fn run<R: Randomizer + Clone + Sync>(
    randomizer: R,
    chain_name: Chains,
    nr_of_exp: usize,
    burnin: u32,
    nr_steps: u64,
    saving: u32,
    batch_size: u32,
    file_name: String,
) {
    let mut rng = rand::rng();

    let date_now = Local::now();
    let date = date_now.format("%Y-%m-%d_%H-%M-%S").to_string();

    println!("Running experiment simulation...");

    let seed: u64 = rng.random();

    // let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let dir = format!("results/n_scaling_exp_2/{}_{}_exp-{}", chain_name.as_str(), date, nr_of_exp);
    fs::create_dir_all(&dir).expect("Failed to create directory");

    let start = Instant::now();

    // every experiment runs its own burnin to create a dedicated g0,
    // before running the desired steps

    //let batch_size = batch_size;
    for i in (0..nr_of_exp).step_by(batch_size as usize) {
        let end = i + batch_size as usize;

        let batch = (i..end)
            .into_par_iter()
            .progress_count((end - i) as u64)
            .flat_map_iter(|i| {
                let run_seed = seed.wrapping_add(i as u64);
                let mut rng = Pcg64Mcg::seed_from_u64(run_seed);
                experiment(
                    randomizer.clone(),
                    chain_name.clone(),
                    run_seed,
                    nr_steps,
                    &mut rng,
                    burnin,
                    saving,
                    i as u32,
                    file_name.clone(),
                )
            })
            .collect();

        let output_path = format!("{}/{}_{}.parquet", dir, date, i);
        save_to_parquet(output_path.as_str(), batch).expect("Failed to save experiment results");
    }

    let duration = start.elapsed();
    println!(
        "Experiment simulation and writing to Parquet took {} seconds",
        duration.as_secs_f64()
    );
}
