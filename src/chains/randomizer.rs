pub use crate::graph::*;
use rand::Rng;

pub trait Randomizer {
    fn num_nodes(&self) -> Node;
    fn randomizer_step(&mut self, rng: &mut impl Rng) -> u64;
    fn randomize(&mut self, rng: &mut impl Rng, nr_steps: u32)->u64{
        let mut succesfull_steps = 0;
        for _ in 0..nr_steps {
            succesfull_steps += self.randomizer_step(rng);
        }
        succesfull_steps
    }
    fn edges(&self) -> impl Iterator<Item = Edge>;

    fn update_adjacency_list(&mut self);
    fn adjacency_list(&self) -> &Vec<Vec<Node>>;
}

pub trait RandomizerBuilder {
    fn new_from(num_nodes: Node, edges: Vec<Edge>) -> Self;
}