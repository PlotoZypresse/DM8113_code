use crate::chains::randomizer::Randomizer;
pub use crate::chains::*;
pub use crate::graph::*;
use rand::Rng;
use rand::prelude::SliceRandom;
use rand_distr::{Binomial, Distribution};
use randomizer::RandomizerBuilder;
use rustc_hash::FxHashSet;
use sampler::Sampler;

#[derive(Clone)]
pub struct GlobalEdgeSwitching {
    num_nodes: Node,
    edges: Vec<Edge>,
    adjacency_list: Vec<Vec<Node>>,
    edge_set: FxHashSet<Edge>,

    sampler: Sampler,
}

impl GlobalEdgeSwitching {
    pub fn new(num_nodes: Node, mut edges: Vec<Edge>) -> Self {
        let m = edges.len();
        let mut edge_set = FxHashSet::with_capacity_and_hasher(m, Default::default());

        for edge in &mut edges {
            *edge = edge.normalized();
        }

        for &edge in &edges {
            assert!(edge.normalized().1 < num_nodes);
            assert!(!edge.is_loop());
            assert!(edge_set.insert(edge));
        }

        Self {
            num_nodes,
            edges,
            adjacency_list: vec![Vec::new(); num_nodes as usize],
            edge_set: edge_set,
            sampler: Sampler::new(m as u64),
        }
    }
}

impl RandomizerBuilder for GlobalEdgeSwitching {
    fn new_from(num_nodes: Node, edges: Vec<Edge>) -> Self {
        Self::new(num_nodes, edges)
    }
}

impl Randomizer for GlobalEdgeSwitching {
    fn num_nodes(&self) -> Node {
        self.num_nodes
    }

    fn randomizer_step(&mut self, rng: &mut impl Rng) -> u64 {
        // calculate nr of edges once
        let m = self.edges.len();

        //draw l from binomial distribution
        let bin = Binomial::new((m / 2) as u64, 0.99).unwrap();
        let l = bin.sample(rng);

        //sample 2*l edges from the set of edges
        //let mut sampled_edges: Vec<usize> = Vec::with_capacity(2 * l as usize);
        //let mut edge_index = FxHashSet::with_capacity_and_hasher(m, Default::default());

        self.edges.shuffle(rng);

        let mut accepted_switches: u64 = 0;

        // // loop to sample edges for one global step
        // while sampled_edges.len() < (2 * l) as usize {
        //     let (i0, i1) = self.sampler.sample(rng);
        //     let (i0, i1) = (i0 as usize, i1 as usize);
        //
        //     if i0 == i1 {
        //         continue;
        //     }
        //
        //     if edge_index.contains(&i0) || edge_index.contains(&i1) {
        //         continue;
        //     }
        //
        //     edge_index.insert(i0);
        //     edge_index.insert(i1);
        //
        //     sampled_edges.push(i0);
        //     sampled_edges.push(i1);
        // }

        // do the global step
        for i in 0..l {
            let pos = 2 * i;

            let e0 = self.edges[pos as usize];
            let e1 = self.edges[(pos + 1) as usize];

            let free_random_bit = self.edges[(pos + 1) as usize] > self.edges[pos as usize];

            let Edge(u, v) = e0;
            let Edge(x, y) = if free_random_bit { e1 } else { e1.flipped() };

            let e2 = Edge(u, x).normalized();
            let e3 = Edge(v, y).normalized();

            if e2.is_loop() || e3.is_loop() || e2 == e3 {
                continue;
            }

            if self.edge_set.contains(&e2) || self.edge_set.contains(&e3) {
                continue;
            }

            let removed_e0 = self.edge_set.remove(&e0);
            let removed_e1 = self.edge_set.remove(&e1);
            debug_assert!(removed_e0);
            debug_assert!(removed_e1);

            self.edge_set.insert(e2);
            self.edge_set.insert(e3);

            self.edges[pos as usize] = e2;
            self.edges[(pos + 1) as usize] = e3;

            accepted_switches += 1;
        }

        accepted_switches
    }

    fn edges(&self) -> impl Iterator<Item = Edge> {
        self.edges.iter().copied()
    }

    fn update_adjacency_list(&mut self) {
        for adj in self.adjacency_list.iter_mut() {
            adj.clear();
        }

        for e in &self.edges {
            self.adjacency_list[e.0 as usize].push(e.1);
            self.adjacency_list[e.1 as usize].push(e.0);
        }

        for adj in self.adjacency_list.iter_mut() {
            adj.sort_unstable();
        }
    }

    fn adjacency_list(&self) -> &Vec<Vec<Node>> {
        &self.adjacency_list
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use rand::SeedableRng;
    use rand_pcg::Pcg64Mcg;
    use rustc_hash::FxHashMap;
    use std::collections::HashSet;

    fn assert_consistency(es: &GlobalEdgeSwitching) {
        assert_eq!(es.edges.len(), es.edge_set.len());

        for &e in &es.edges {
            assert!(e.is_normalized());
            assert!(es.edge_set.contains(&e));
        }
    }

    fn run_switchings(
        randomizer: &mut GlobalEdgeSwitching,
        org_degrees: FxHashMap<u32, u32>,
        num_steps: u32,
    ) -> (u32, FxHashSet<Vec<Edge>>) {
        let mut graphs = HashSet::default();
        let mut successful_steps = 0;

        let mut rng = Pcg64Mcg::seed_from_u64(42);

        for _ in 0..num_steps {
            let success = randomizer.randomizer_step(&mut rng);
            successful_steps += success as u32;

            let mut edges = randomizer.edges().collect::<Vec<_>>();
            edges.sort_unstable();

            assert!(is_simple(edges.iter().copied()));
            let degrees = compute_degrees(edges.iter().copied());
            assert_eq!(degrees, org_degrees);

            assert_consistency(randomizer);

            graphs.insert(edges);
        }

        (successful_steps, graphs)
    }

    #[test]
    fn test_es_two_pairs() {
        const NUM_STEPS: u32 = 100;
        let num_nodes = 4;

        let edges = vec![Edge(0, 1), Edge(2, 3)];
        let org_degrees = compute_degrees(edges.iter().copied());

        let mut randomizer = GlobalEdgeSwitching::new(num_nodes, edges);
        let (successful_steps, graphs) = run_switchings(&mut randomizer, org_degrees, NUM_STEPS);

        assert!(
            (((NUM_STEPS * 95) / 100)..NUM_STEPS).contains(&successful_steps),
            "Successful steps: {successful_steps} Expected:"
        );

        assert_eq!(graphs.len(), 3, "{graphs:?}");
    }

    #[test]
    fn test_es_star() {
        const NUM_STEPS: u32 = 100;
        let num_nodes = 10;

        let mut edges = Vec::new();
        for x in 1..num_nodes {
            edges.push(Edge(0, x));
        }

        let org_degrees = compute_degrees(edges.iter().copied());

        let mut randomizer = GlobalEdgeSwitching::new(num_nodes, edges);
        let (successful_steps, graphs) = run_switchings(&mut randomizer, org_degrees, NUM_STEPS);

        assert_eq!(successful_steps, 0);
        assert_eq!(graphs.len(), 1, "{graphs:?}");
    }

    #[test]
    fn test_es_two_star() {
        const NUM_STEPS: u32 = 10000;
        let num_nodes = 10;

        // nodes 0 and 5 are centers
        // nodes 1..4 and 6..9 are leaves
        // the edge between 0 and 5 cannot be removed
        let edges = vec![
            Edge(0, 1),
            Edge(0, 2),
            Edge(0, 3),
            Edge(0, 4),
            Edge(5, 6),
            Edge(5, 7),
            Edge(5, 8),
            Edge(5, 9),
            Edge(0, 5),
        ];

        // the number of instances is simply 8 choose 4 = 70,
        // as we basically select 4 nodes to go to the center 0;
        // the other 4 nodes are then forced to go to the center 5

        let org_degrees = compute_degrees(edges.iter().copied());

        let mut randomizer = GlobalEdgeSwitching::new(num_nodes, edges);
        let (_, graphs) = run_switchings(&mut randomizer, org_degrees, NUM_STEPS);

        assert_eq!(graphs.len(), 70);
    }

    #[test]
    fn test_es_cover_gnp() {
        // some G(n, p) graphs; coverage was computed with networkit

        #[rustfmt::skip]
        let graphs = vec![
            (5, 6, vec![Edge(0, 1), Edge(2, 3), Edge(3, 4)]),
            (6, 6, vec![Edge(0, 2), Edge(0, 4), Edge(0, 5), Edge(1, 2), Edge(1, 3), Edge(1, 5), Edge(2, 4), Edge(2, 5), Edge(3, 5), Edge(4, 5)]),
            (6, 6, vec![Edge(0, 5), Edge(2, 3), Edge(2, 4)]),
            (6, 13, vec![Edge(0, 1), Edge(1, 4), Edge(1, 5), Edge(2, 3), Edge(3, 4), Edge(3, 5), Edge(4, 5)]),
            (6, 31, vec![Edge(0, 1), Edge(0, 2), Edge(0, 5), Edge(1, 2), Edge(1, 3), Edge(2, 4), Edge(2, 5), Edge(3, 4), Edge(3, 5), Edge(4, 5)]),
            (7, 312, vec![Edge(0, 5), Edge(0, 6), Edge(1, 2), Edge(1, 4), Edge(2, 3), Edge(2, 4), Edge(2, 6), Edge(3, 5), Edge(5, 6)]),
            (7, 132, vec![Edge(0, 3), Edge(0, 4), Edge(0, 5), Edge(0, 6), Edge(1, 2), Edge(1, 4), Edge(1, 5), Edge(2, 5), Edge(2, 6), Edge(3, 5), Edge(5, 6)]),
            (9, 915, vec![Edge(0, 8), Edge(1, 2), Edge(2, 4), Edge(3, 5), Edge(3, 6), Edge(5, 7)]),
            (10, 105, vec![Edge(0, 8), Edge(1, 9), Edge(2, 9), Edge(5, 7), Edge(6, 9)]),
            (10, 570, vec![Edge(0, 4), Edge(0, 5), Edge(1, 2), Edge(2, 8), Edge(2, 9), Edge(5, 8), Edge(5, 9), Edge(7, 9)]),
        ];

        for (num_nodes, num_graphs, edges) in graphs {
            let org_degrees = compute_degrees(edges.iter().copied());

            let mut randomizer = GlobalEdgeSwitching::new(num_nodes, edges);
            let (_, graphs) =
                run_switchings(&mut randomizer, org_degrees, 10_000.max(num_graphs * 20));

            assert_eq!(graphs.len(), num_graphs as usize);
        }
    }
}
