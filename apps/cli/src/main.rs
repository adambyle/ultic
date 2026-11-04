use std::time::Instant;

use ultic::{Playout, Simulate, agents::RandomAgent};

fn main() {
    let mut x_agent = RandomAgent;
    let mut o_agent = RandomAgent;

    let start = Instant::now();
    for _ in 0..200_000 {
        let mut playout = Playout::new(&mut x_agent, &mut o_agent);
        playout.play_to_end();
    }
    println!("Random: {:?}", start.elapsed());
}
