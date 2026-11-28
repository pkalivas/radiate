use crate::{mutator::ImageMutator, problem::ImageProblem};
use radiate::*;

mod chromosome;
mod mutator;
mod polygon;
mod problem;

// Based on:
// https://medium.com/@sebastian.charmot/genetic-algorithm-for-image-recreation-4ca546454aaa

const NUM_GENES: usize = 175;
const POLYGON_SIZE: usize = 5;

fn main() {
    random_provider::seed(50);

    let image_bytes = include_bytes!("../../../data/monalisa.png");

    let problem = ImageProblem::new(
        NUM_GENES,
        POLYGON_SIZE,
        image::load_from_memory(image_bytes).unwrap(),
    );

    let engine = GeneticEngine::builder()
        .problem(problem)
        .minimizing()
        .parallel()
        .survivor_selector(RouletteSelector::new())
        .offspring_selector(TournamentSelector::new(3))
        .alter(alters!(
            MeanCrossover::new(0.3),
            ImageMutator::new(0.01, 0.15),
            UniformCrossover::new(0.4)
        ))
        .build();

    let result = engine.iter().ui().take(1000).last().unwrap();

    println!("{}", result.metrics().dashboard());

    result
        .value()
        .save(
            std::env::current_dir()
                .map(|dir| dir.join("examples/rust/image-evo/output.png"))
                .unwrap(),
        )
        .unwrap();
}
