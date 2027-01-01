use crate::chains::randomizer::Randomizer;
use crate::{Chains, Node};
use polars::prelude::*;
use rand_pcg::Pcg64Mcg;
use rustc_hash::FxHashSet;
use std::fs::File;

pub struct Experiment {
    pub num_nodes: u32,
    pub num_edges: u32,
    pub exp: u32, // what experiment this entry belongs to
    pub step: u32,
    pub chain: Chains,
    pub seed: u64,
    pub nr_steps: u64,
    pub step_cn: Vec<u32>,
    pub file_name: String,
}

/// Saves experiments to a Parquet file.
pub fn save_to_parquet(file_path: &str, exp: Vec<Experiment>) -> PolarsResult<()> {
    //loops over every entry in the exp vec it then, for every exp entry,
    // converts the step_cn vec into a series and collects it into a vec of series
    let inner_step_cn_list: Vec<Series> = exp
        .iter()
        .map(|exp| Series::new(PlSmallStr::from(""), &exp.step_cn))
        .collect();

    let mut df = df!(
        // iterates over the exp vec and maps each node entry to an entry in a vec
        "num_nodes" => exp.iter().map(|e| e.num_nodes).collect::<Vec<u32>>(),
        "num_edges" => exp.iter().map(|e| e.num_edges).collect::<Vec<u32>>(),
        "exp" => exp.iter().map(|e| e.exp).collect::<Vec<u32>>(),
        "step" => exp.iter().map(|e| e.step).collect::<Vec<u32>>(),
        "chain" => exp.iter().map(|e| e.chain.as_str()).collect::<Vec<&str>>(),
        "seed" => exp.iter().map(|e| e.seed).collect::<Vec<u64>>(),
        "nr_steps" => exp.iter().map(|e| e.nr_steps).collect::<Vec<u64>>(),
        // Wrap the Vec<Series> in a parent Series to create the List column natively
        "step_cn" => Series::new(PlSmallStr::from("step_cn"), &inner_step_cn_list),
        "file_name" => exp.iter().map(|e| e.file_name.as_str()).collect::<Vec<&str>>(),
    )?;

    let mut file = File::create(file_path).expect("Failed to create Parquet file.");
    ParquetWriter::new(&mut file).finish(&mut df)?;

    Ok(())
}

/// Burn-in phase for the randomization process.
pub fn burn_in<R: Randomizer>(
    randomizer: &mut R,
    rng: &mut Pcg64Mcg,
    burnin_steps: u32,
    chain: &Chains,
) -> Vec<Vec<Node>> {
    randomizer.update_adjacency_list();
    let num_edges = randomizer.edges().count();
    let num_nodes = randomizer.num_nodes() as usize;
    //println!("num of nodes {:?} --- num of edges {:?} ", num_nodes, num_edges);

    let unit_step = chain.unit_steps(num_edges as u32, num_nodes as u32);

    for _ in 0..burnin_steps {
        randomizer.randomize(rng, unit_step);
        randomizer.update_adjacency_list();
    }

    randomizer.adjacency_list().clone()
}

/// Runs a Markov-chain experiment.
pub fn experiment<R: Randomizer>(
    mut randomizer: R,
    chain: Chains,
    seed: u64,
    nr_steps: u64,
    mut rng: &mut Pcg64Mcg,
    burnin_steps: u32,
    saving: u32,
    exp: u32,
    file_name: String,
) -> Vec<Experiment> {
    let num_nodes = randomizer.num_nodes();
    let num_edges = randomizer.edges().count() as u32;

    //define unit step
    let unit_step = chain.unit_steps(num_edges, num_nodes);

    //result vec
    let mut experiment_results = Vec::with_capacity(nr_steps as usize);

    let g0 = burn_in(&mut randomizer, &mut rng, burnin_steps, &chain);

    //run experiment nr_steps times and populate struct and result list
    for i in 0..nr_steps {
        let exp_step = experiment_step(
            &mut randomizer,
            rng,
            &chain,
            &g0,
            i as u32,
            seed,
            nr_steps,
            num_nodes,
            num_edges,
            unit_step,
            exp,
            file_name.clone(),
        );
        if i < saving as u64 || i == nr_steps - 1 {
            experiment_results.push(exp_step);
        }
    }

    experiment_results
}

/// Performs one experiment step
pub fn experiment_step<R: Randomizer>(
    randomizer: &mut R,
    rng: &mut Pcg64Mcg,
    chain: &Chains,
    g0_degree: &Vec<Vec<Node>>,
    step: u32,
    seed: u64,
    nr_steps: u64,
    num_nodes: Node,
    num_edges: u32,
    unit_step: u32,
    exp: u32,
    file_name: String,
) -> Experiment {
    randomizer.randomize(rng, unit_step);
    randomizer.update_adjacency_list();

    let step_cn = common_neighbors_count(g0_degree, randomizer.adjacency_list());

    Experiment {
        num_nodes,
        num_edges,
        exp,
        step,
        chain: chain.clone(),
        seed,
        nr_steps,
        step_cn,
        file_name,
    }
}

/// Takes a current and initial adjacency list as input.
/// Returns a vec with index representing node id
/// and entry the nodes common neighbours compared to G0
fn common_neighbors_count(
    initial_adj_list: &Vec<Vec<Node>>,
    current_adj_list: &Vec<Vec<Node>>,
) -> Vec<u32> {
    let mut cn_vec = vec![0; current_adj_list.len()];
    let mut current_nodes = FxHashSet::default();
    for i in 0..initial_adj_list.len() {
        // insert all neigbours (from current) of node i into a hashset
        for &neighbour in &current_adj_list[i] {
            current_nodes.insert(neighbour);
        }

        // check if node i in initial has the same nodes
        let mut count = 0;
        for &neighbour in &initial_adj_list[i] {
            if current_nodes.contains(&neighbour) {
                count += 1;
            }
        }
        cn_vec[i] = count;
        current_nodes.clear();
    }
    cn_vec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // fn test_experiment_struct_initialization_and_sizes() {
    //     // Construct edges using the project's Edge type rather than raw tuples
    //     let edges = vec![Edge(0, 1), Edge(1, 2), Edge(2, 0)];
    //
    //     let num_nodes = 3;
    //     // Pass the vector directly (or edges.into_iter() depending on EdgeSwitching signature)
    //     let randomizer = EdgeSwitching::new(num_nodes, edges);
    //
    //     let run_id = 1;
    //     let chain = Chains::EdgeSwitching;
    //     let seed = 12345;
    //
    //     let res = expirement(randomizer, run_id, chain, seed);
    //
    //     // Verify dimensions match the number of nodes
    //     assert_eq!(res.num_nodes, 3);
    //     assert_eq!(res.original_degree.len(), 3);
    //     assert_eq!(res.cn_step1.len(), 3);
    //     assert_eq!(res.cn_step2.len(), 3);
    //     assert_eq!(res.cn_step10000.len(), 3);
    //
    //     // For a triangle graph, all nodes have degree 2 initially
    //     for &deg in &res.original_degree {
    //         assert_eq!(deg, 2);
    //     }
    // }

    fn test_common_neighbors_count_identical() {
        let initial: Vec<Vec<Node>> = vec![vec![1, 2], vec![0, 3], vec![0], vec![1]];
        // If the graphs are identical, the common neighbors count
        // should just be the original degree of each node.
        let current = initial.clone();

        let counts = common_neighbors_count(&initial, &current);
        assert_eq!(counts, vec![2, 2, 1, 1]);
    }

    #[test]
    fn test_common_neighbors_count_partial_overlap() {
        let initial: Vec<Vec<Node>> = vec![
            vec![1, 2], // Node 0
            vec![0, 3], // Node 1
            vec![0, 3], // Node 2
            vec![1, 2], // Node 3
        ];

        let current: Vec<Vec<Node>> = vec![
            vec![1, 3], // Node 0 (shares neighbor 1)
            vec![0, 2], // Node 1 (shares neighbor 0)
            vec![1],    // Node 2 (shares nothing with [0, 3])
            vec![0],    // Node 3 (shares nothing with [1, 2])
        ];

        let counts = common_neighbors_count(&initial, &current);
        assert_eq!(counts, vec![1, 1, 0, 0]);
    }

    #[test]
    fn test_common_neighbors_count_completely_disjoint() {
        let initial: Vec<Vec<Node>> = vec![
            vec![1], // Node 0 connects to 1
            vec![0], // Node 1 connects to 0
            vec![3], // Node 2 connects to 3
            vec![2], // Node 3 connects to 2
        ];

        let current: Vec<Vec<Node>> = vec![
            vec![2], // Node 0 connects to 2
            vec![3], // Node 1 connects to 3
            vec![0], // Node 2 connects to 0
            vec![1], // Node 3 connects to 1
        ];

        let counts = common_neighbors_count(&initial, &current);
        // None of the nodes share any neighbors between the two states
        assert_eq!(counts, vec![0, 0, 0, 0]);
    }
}
