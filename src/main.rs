mod graph;

use std::path::Path;
pub use graph::*;

fn main() {
    let graph: Vec<Edge> = graph_from_edgelist(Path::new("/Users/jan/MCMC/src/test.txt")).collect();
    for node in graph {
        println!("{:?}", node);
    }
}
