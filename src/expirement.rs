use crate::Node;
use crate::chains::edge_switching::EdgeSwitching;
use crate::chains::randomizer::Randomizer;
use polars::prelude::*;
use rand_pcg::Pcg64Mcg;
use rand_pcg::rand_core::SeedableRng;
use std::fs::File;

pub struct Expirement {
    pub num_nodes: u32,
    pub num_edges: u32,
    pub run_id: u32,
    pub chain: String,
    pub seed: u64,

    pub original_degree: Vec<u32>,
    pub cn_step1: Vec<u32>,
    pub cn_step2: Vec<u32>,
    pub cn_step10000: Vec<u32>,
}

impl Expirement {
    pub fn save_to_parquet(&self, file_path: &str) -> PolarsResult<()> {
        let node_ids: Vec<u32> = (0..self.num_nodes).collect();
        let num_rows = self.num_nodes as usize;

        // creates dataframe(df)
        let mut df = df!(
           "run_id" => vec![self.run_id; num_rows],
            "chain" => vec![self.chain.as_str(); num_rows],
            "seed" => vec![self.seed; num_rows],
            "node_id" => node_ids,
            "original_degree" => &self.original_degree,
            "retained_step1" => &self.cn_step1,
            "retained_step2" => &self.cn_step2,
            "retained_step10000" => &self.cn_step10000,
        )?;

        let mut file = File::create(file_path).expect("Failed to create Parquet file.");
        ParquetWriter::new(&mut file).finish(&mut df)?;

        Ok(())
    }
}

pub fn expirement(
    mut randomizer: EdgeSwitching,
    run_id: u32,
    chain: String,
    seed: u64,
) -> Expirement {
    let num_nodes = randomizer.num_nodes();
    let num_edges = randomizer.edges().count() as u32;

    let mut exp = Expirement {
        num_nodes,
        num_edges,
        run_id,
        chain,
        seed,

        original_degree: Vec::with_capacity(num_nodes as usize),
        cn_step1: Vec::with_capacity(num_nodes as usize),
        cn_step2: Vec::with_capacity(num_nodes as usize),
        cn_step10000: Vec::with_capacity(num_nodes as usize),
    };

    let mut rng = Pcg64Mcg::seed_from_u64(seed);

    randomizer.update_adjacency_list();

    let initial_adj_list = randomizer.adjacency_list().clone();

    for u in 0..num_nodes as usize {
        exp.original_degree.push(initial_adj_list[u].len() as u32);
    }

    let milestones = [
        (1, &mut exp.cn_step1),
        (1, &mut exp.cn_step2),
        (9998, &mut exp.cn_step10000),
    ];

    for (step, exp_buffer) in milestones {
        randomizer.randomize(&mut rng, step);
        randomizer.update_adjacency_list();

        let current_adj_list = randomizer.adjacency_list();
        for u in 0..num_nodes as usize {
            exp_buffer.push(common_neighbors_count(
                &initial_adj_list[u],
                &current_adj_list[u],
            ));
        }
    }

    exp
}

fn common_neighbors_count(intital_adj_list: &Vec<Node>, current_adj_list: &Vec<Node>) -> u32 {
    let mut i = 0;
    let mut j = 0;
    let mut count = 0;
    while i < intital_adj_list.len() && j < current_adj_list.len() {
        if intital_adj_list[i] < current_adj_list[j] {
            i += 1
        } else if intital_adj_list[i] > current_adj_list[j] {
            j += 1
        } else if intital_adj_list[i] == current_adj_list[j] {
            count += 1;
            i += 1;
            j += 1;
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Edge;

    #[test]
    fn test_common_neighbors_count() {
        let initial = vec![1, 3, 5, 7, 9];
        let current = vec![3, 5, 8, 9, 10];

        let count = common_neighbors_count(&initial, &current);
        // Shared elements are 3, 5, and 9 -> total of 3
        assert_eq!(count, 3);
    }

    #[test]
    fn test_common_neighbors_count_disjoint() {
        // No shared elements
        let initial = vec![1, 2, 3];
        let current = vec![4, 5, 6];

        let count = common_neighbors_count(&initial, &current);
        assert_eq!(count, 0);
    }

    #[test]
    fn test_common_neighbors_count_identical() {
        // Identical lists (0 steps or fully retained neighborhood)
        let initial = vec![10, 20, 30, 40];
        let current = vec![10, 20, 30, 40];

        let count = common_neighbors_count(&initial, &current);
        assert_eq!(count, 4);
    }
    #[test]
    fn test_experiment_struct_initialization_and_sizes() {
        // Construct edges using the project's Edge type rather than raw tuples
        let edges = vec![
            Edge(0, 1),
            Edge(1, 2),
            Edge(2, 0),
        ];

        let num_nodes = 3;
        // Pass the vector directly (or edges.into_iter() depending on EdgeSwitching signature)
        let randomizer = EdgeSwitching::new(num_nodes, edges);

        let run_id = 1;
        let chain = "edge_switching".to_string();
        let seed = 12345;

        let res = expirement(randomizer, run_id, chain, seed);

        // Verify dimensions match the number of nodes
        assert_eq!(res.num_nodes, 3);
        assert_eq!(res.original_degree.len(), 3);
        assert_eq!(res.cn_step1.len(), 3);
        assert_eq!(res.cn_step2.len(), 3);
        assert_eq!(res.cn_step10000.len(), 3);

        // For a triangle graph, all nodes have degree 2 initially
        for &deg in &res.original_degree {
            assert_eq!(deg, 2);
        }
    }
}
