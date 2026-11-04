use ultic::playout::{Playout, Simulate, agents::StdinAgent};

fn main() {
    let mut x_agent = StdinAgent::new();
    let mut o_agent = StdinAgent::new();
    let mut playout = Playout::new(&mut x_agent, &mut o_agent).before_turn(|state| {
        println!("{}", state.game_state());
    });

    let outcome = playout.play_to_end();
    println!("{outcome}")
}
