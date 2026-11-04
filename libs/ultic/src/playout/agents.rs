use std::io::{self, Stdin};

use crate::{GameCellIndex, GameLineIndex, playout::Agent};

use super::PlayoutSnapshot;

pub struct StdinAgent {
    stdin: Stdin,
}

impl StdinAgent {
    pub fn new() -> Self {
        StdinAgent { stdin: io::stdin() }
    }
}

impl Default for StdinAgent {
    fn default() -> Self {
        Self::new()
    }
}

impl Agent for StdinAgent {
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
        println!("Enter cell row col (1-9):");
        let mut input = String::new();
        loop {
            input.clear();
            self.stdin
                .read_line(&mut input)
                .expect("failed to read line");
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
