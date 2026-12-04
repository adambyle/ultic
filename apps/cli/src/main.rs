use ultic::{
    Player, Playout, PlayoutOutcome, Simulate,
    agents::{ErrorAgent, RandomAgent},
};

fn sim_many() {
    let mut agents = (RandomAgent, ErrorAgent);
    let mut wins = (0, 0);
    let mut cats = 0;

    for _ in 0..500_000 {
        let mut playout = Playout::new(&mut agents.0, &mut agents.1);
        let outcome = playout.play_to_end();
        match outcome {
            PlayoutOutcome::Win { winner: Player::X }
            | PlayoutOutcome::Forfeit {
                winner: Player::X, ..
            } => wins.0 += 1,
            PlayoutOutcome::Win { winner: Player::O }
            | PlayoutOutcome::Forfeit {
                winner: Player::O, ..
            } => wins.1 += 1,
            PlayoutOutcome::Cat => cats += 1,
        }
    }
    for _ in 0..500_000 {
        let mut playout = Playout::new(&mut agents.1, &mut agents.0);
        let outcome = playout.play_to_end();
        match outcome {
            PlayoutOutcome::Win { winner: Player::X }
            | PlayoutOutcome::Forfeit {
                winner: Player::X, ..
            } => wins.1 += 1,
            PlayoutOutcome::Win { winner: Player::O }
            | PlayoutOutcome::Forfeit {
                winner: Player::O, ..
            } => wins.0 += 1,
            PlayoutOutcome::Cat => cats += 1,
        }
    }
    println!("  1: {:>7}", wins.0);
    println!("  2: {:>7}", wins.1);
    println!("Cat: {cats:>7}");
}

fn main() {
    sim_many();
}
