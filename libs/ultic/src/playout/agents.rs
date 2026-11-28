use std::io;

use crate::{BigCell, BigField, BigIndex, playout::Agent};

use super::PlayoutSnapshot;

/// A simple agent that takes textual representations of
/// moves to make from the command line.
///
/// Useful foe human test-runs.
pub struct StdinAgent;

impl Agent for StdinAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
        println!("Enter cell row col (1-9):");
        let stdin = io::stdin();
        let mut input = String::new();
        loop {
            input.clear();
            stdin.read_line(&mut input).expect("failed to read line");
            let parts: Vec<_> = input.split_whitespace().collect();
            let [row, col] = parts.as_slice() else {
                eprintln!("Please enter two numbers 1-9");
                continue;
            };
            let Ok(row) = row.parse::<u8>() else {
                eprintln!("Invalid row number");
                continue;
            };
            let Ok(col) = col.parse::<u8>() else {
                eprintln!("Invalid col number");
                continue;
            };
            let Some(row) = BigIndex::try_from_value(row.wrapping_sub(1)) else {
                eprintln!("Row number not 1-9");
                continue;
            };
            let Some(col) = BigIndex::try_from_value(col.wrapping_sub(1)) else {
                eprintln!("Col number not 1-9");
                continue;
            };
            let cell_index = BigCell::from_row_col(row, col);
            if let Err(err) = state.check_cell_legal(cell_index) {
                eprintln!("Illegal play: {err}");
                continue;
            }
            return cell_index;
        }
    }
}

/// Agent that always picks the top-left-most cell,
/// used for benchmarking purposes.
pub struct FirstOptionAgent;

impl Agent for FirstOptionAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
        state.legal_cells.into_iter().next().unwrap()
    }
}

fn opportunistic_field(state: &PlayoutSnapshot) -> BigField {
    let mut strategy = state.game.strategy();
    let not_losing = !strategy.game_losing();
    strategy
        .game_winning()
        .or_else(|| strategy.subboard_winning() & !strategy.subboard_losing())
        .or_else(|| strategy.subboard_winning() & not_losing & !strategy.subboard_self_blocking())
        .or_else(|| strategy.subboard_winning() & not_losing & !strategy.game_self_blocking())
        .or_else(|| strategy.subboard_winning() & not_losing)
        .or_else(|| not_losing)
        .or_else(|| state.game.legal_cells())
}

/// Agent which wins when possible.
pub struct OpportunisticAgent;

impl Agent for OpportunisticAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
        let field = opportunistic_field(state);
        field.into_iter().next().unwrap()
    }
}

#[cfg(feature = "rand")]
pub use rand::{RandomAgent, RandomOpportunisticAgent};

#[cfg(feature = "rand")]
pub mod rand {
    use super::*;

    pub struct RandomAgent;

    impl Agent for RandomAgent {
        fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
            state.legal_cells().random().unwrap()
        }
    }

    /// Agent which wins when possible.
    /// Chooses from candidates randomly.
    pub struct RandomOpportunisticAgent;

    impl Agent for RandomOpportunisticAgent {
        fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
            let field = opportunistic_field(state);
            field.random().unwrap()
        }
    }
}
