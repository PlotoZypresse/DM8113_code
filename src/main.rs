mod graph;
mod chains;
mod expirement;

use std::path::Path;
pub use graph::*;

fn main() {
    let graph: Vec<_> = graph_from_edgelist(Path::new("/Users/jan/MCMC/src/test.txt")).collect();
    // let simple = is_simple(&graph);
    // println!("Simple: {}", simple);
    // let degrees = compute_degrees(graph);
    // println!("{:?}", degrees);
    for node in graph {
        println!("{:?}", node);
    }
}
