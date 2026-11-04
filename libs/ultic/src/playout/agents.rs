use std::io;

use crate::{GameCellField, GameCellIndex, GameLineIndex, Player, playout::Agent};

use super::PlayoutSnapshot;

pub struct StdinAgent;

impl Agent for StdinAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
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
            let Some(row) = GameLineIndex::try_from_value(row.wrapping_sub(1)) else {
                eprintln!("Row number not 1-9");
                continue;
            };
            let Some(col) = GameLineIndex::try_from_value(col.wrapping_sub(1)) else {
                eprintln!("Col number not 1-9");
                continue;
            };
            let cell_index = GameCellIndex::from_row_col(row, col);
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
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
        state.legal_cells.into_iter().next().unwrap()
    }
}

#[derive(Default)]
struct DefensiveAgentFields {
    riskless_winning: GameCellField,
    riskless: GameCellField,
    riskful_winning: GameCellField,
    riskful: GameCellField,
}

impl DefensiveAgentFields {
    pub fn from(state: &PlayoutSnapshot) -> Self {
        let legal_cells = state.legal_cells();
        let game_state = state.game_state();

        // Candidate fields.
        let mut fields = DefensiveAgentFields::default();

        // First pass: winning cells.
        for cell in legal_cells {
            let sub_board_index = cell.sub_board_index();
            let sub_cell_index = cell.sub_cell_index();

            let mut sub_board = game_state.board().sub_board(sub_board_index);
            sub_board.set_cell_played(sub_cell_index, game_state.turn);
            let is_sub_win = sub_board.is_winner(game_state.turn);
            let is_benefit_opponent = 'opp: {
                if game_state.is_sub_board_closed(sub_cell_index) {
                    // Gives opponent chance to play anywhere.
                    break 'opp true;
                }
                let next_sub_board = game_state.board().sub_board(sub_cell_index);
                if next_sub_board.player_can_win(Player::X)
                    || next_sub_board.player_can_win(Player::O)
                {
                    // Opponent can win or block.
                    break 'opp true;
                }
                false
            };

            if is_benefit_opponent {
                fields.riskful.toggle_cell(cell);
                if is_sub_win {
                    fields.riskful_winning.toggle_cell(cell);
                }
            } else {
                fields.riskless.toggle_cell(cell);
                if is_sub_win {
                    fields.riskless_winning.toggle_cell(cell);
                }
            }
        }

        fields
    }
}

/// Agent that wins sub-boards when it can but never sends an opponent
/// to a filled sub-board or to win or block a sub-board.
pub struct DefensiveAgent;

impl Agent for DefensiveAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
        let fields = DefensiveAgentFields::from(state);

        (fields.riskless_winning.into_iter().next())
            .or_else(|| fields.riskless.into_iter().next())
            .or_else(|| fields.riskful_winning.into_iter().next())
            .or_else(|| fields.riskful.into_iter().next())
            .unwrap()
    }
}

#[cfg(feature = "rand")]
pub use rand::{RandomAgent, RandomDefensiveAgent};

#[cfg(feature = "rand")]
pub mod rand {
    use super::*;

    pub struct RandomAgent;

    impl Agent for RandomAgent {
        fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
            state.legal_cells().random().unwrap()
        }
    }

    /// Agent that wins sub-boards when it can but never sends an opponent
    /// to a filled sub-board or to win or block a sub-board. Chooses
    /// from candidates randomly.
    pub struct RandomDefensiveAgent;

    impl Agent for RandomDefensiveAgent {
        fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
            let fields = DefensiveAgentFields::from(state);

            (fields.riskless_winning.random())
                .or_else(|| fields.riskless.random())
                .or_else(|| fields.riskful_winning.random())
                .or_else(|| fields.riskful.random())
                .unwrap()
        }
    }
}
