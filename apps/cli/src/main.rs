use std::io;

use ultic::{CellIndex, GameCellField, GameCellIndex, GameLineIndex, GameState};

fn player_choose_cell() -> GameCellIndex {
    println!("Enter cell row col (1-9):");
    let stdin = io::stdin();
    let mut input = String::new();
    loop {
        input.clear();
        stdin.read_line(&mut input).expect("failed to read line");
        let parts: Vec<_> = input.trim().split_whitespace().collect();
        let [row, col] = parts.as_slice() else {
            println!("Please enter two numbers 1-9");
            continue;
        };
        let Ok(row) = row.parse::<u8>() else {
            println!("Invalid row number");
            continue;
        };
        let Ok(col) = col.parse::<u8>() else {
            println!("Invalid col number");
            continue;
        };
        let Some(row) = GameLineIndex::try_from_value(row.wrapping_sub(1)) else {
            println!("Row number not 1-9");
            continue;
        };
        let Some(col) = GameLineIndex::try_from_value(col.wrapping_sub(1)) else {
            println!("Col number not 1-9");
            continue;
        };
        return GameCellIndex::from_row_col(row, col);
    }
}

fn computer_choose_cell(legal_cells: GameCellField) -> GameCellIndex {
    let legal_cells: Vec<_> = legal_cells.into_iter().collect();
    let index = rand::random::<u32>() as usize % legal_cells.len();
    legal_cells[index]
}

fn main() {
    let mut game = GameState::new();
    while !game.is_game_over() {}
}
