use std::io;

use crate::{GameCellField, GameCellIndex, GameLineIndex, GameState, PlayCellError, Player};

pub trait Agent {
    fn choose_cell(&mut self, playout_state: &PlayoutState) -> GameCellIndex;

    fn error(&mut self, err: PlayCellError) {
        _ = err;
    }
}

type PlayoutStateReaction<'a> = dyn FnMut(&PlayoutState) -> PlayoutAction<'a> + 'a;

pub struct PlayoutOptions<'a> {
    pub x_player: Box<dyn Agent + 'a>,
    pub o_player: Box<dyn Agent + 'a>,
    between_turns: Option<Box<PlayoutStateReaction<'a>>>,
}

impl<'a> PlayoutOptions<'a> {
    pub fn new(x_player: impl Agent + 'a, o_player: impl Agent + 'a) -> Self {
        PlayoutOptions {
            x_player: Box::new(x_player),
            o_player: Box::new(o_player),
            between_turns: None,
        }
    }

    pub fn agent(&mut self, player: Player) -> &mut dyn Agent {
        match player {
            Player::X => self.x_player.as_mut(),
            Player::O => self.o_player.as_mut(),
        }
    }

    pub(crate) fn react_between_turns(
        &mut self,
        playout_state: &PlayoutState,
    ) -> PlayoutAction<'a> {
        if let Some(ref mut between_turns) = self.between_turns {
            between_turns(playout_state)
        } else {
            PlayoutAction::Continue
        }
    }

    pub fn between_turns<A: Into<PlayoutAction<'a>>>(
        mut self,
        mut f: impl FnMut(&PlayoutState) -> A + 'a,
    ) -> Self {
        self.between_turns = Some(Box::new(move |state| f(state).into()));
        self
    }
}

pub enum PlayoutAction<'a> {
    Intervene(Box<dyn FnOnce(&mut GameState) + 'a>),
    Continue,
    Halt,
}

impl From<()> for PlayoutAction<'static> {
    fn from(_value: ()) -> Self {
        PlayoutAction::Continue
    }
}

impl<'a> PlayoutAction<'a> {
    pub fn intervene(f: impl FnOnce(&mut GameState) + 'a) -> Self {
        PlayoutAction::Intervene(Box::new(f))
    }
}

pub struct StdinAgent;

impl Agent for StdinAgent {
    fn choose_cell(&mut self, _playout_state: &PlayoutState) -> GameCellIndex {
        println!("enter row col: (1-9)");
        let mut input = String::new();
        let stdin = io::stdin();

        loop {
            input.clear();
            stdin.read_line(&mut input).expect("failed to read stdin");
            let indices: Vec<_> = input.split_whitespace().collect();
            let [row, col] = indices.as_slice() else {
                eprintln!("please enter two numbers 1-9 separated by space");
                continue;
            };
            let Ok(row) = row.parse::<u8>() else {
                eprintln!("could not parse row as int");
                continue;
            };
            let Ok(col) = col.parse::<u8>() else {
                eprintln!("could not parse col as int");
                continue;
            };
            if row == 0 {
                eprintln!("row out of range");
                continue;
            }
            if col == 0 {
                eprintln!("col out of range");
                continue;
            }
            let Some(row) = GameLineIndex::try_from_value(row - 1) else {
                eprintln!("row out of range");
                continue;
            };
            let Some(col) = GameLineIndex::try_from_value(col - 1) else {
                eprintln!("col out of range");
                continue;
            };
            return GameCellIndex::from_row_col(row, col);
        }
    }

    fn error(&mut self, err: PlayCellError) {
        eprintln!("invalid move: {err}");
    }
}

pub struct PlayoutState<'a> {
    pub game_state: &'a GameState,
    pub legal_cells: GameCellField,
    pub turn_count: usize,
}

#[cfg(feature = "rand")]
pub struct RandAgent {
    legal_moves: Vec<GameCellIndex>,
}

#[cfg(feature = "rand")]
impl RandAgent {
    pub fn new() -> Self {
        RandAgent {
            legal_moves: Vec::with_capacity(81),
        }
    }
}

#[cfg(feature = "rand")]
impl Default for RandAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "rand")]
impl Agent for RandAgent {
    fn choose_cell(&mut self, playout_state: &PlayoutState) -> GameCellIndex {
        self.legal_moves.clear();
        self.legal_moves.extend(playout_state.legal_cells);
        let index = rand::random::<u32>() as usize % self.legal_moves.len();
        self.legal_moves[index]
    }

    fn error(&mut self, err: PlayCellError) {
        panic!("invalid move chosen: {err}");
    }
}
