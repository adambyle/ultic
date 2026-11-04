//! API for quickly and conveniently running playouts of
//! ultimate tic-tac-toe games.

use std::{error::Error, fmt::Display};

use crate::{GameCellField, GameCellIndex, GameState, PlayCellError, Player};

/// Built-in agents.
pub mod agents;

#[derive(Clone, Copy, Debug)]
pub enum PlayoutOutcome {
    Cat,
    Win {
        winner: Player,
    },
    Forfeit {
        winner: Player,
        play_cell_error: PlayCellError,
    },
}

impl Display for PlayoutOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayoutOutcome::Cat => write!(f, "Cat"),
            PlayoutOutcome::Win { winner } => write!(f, "Winner: {winner}"),
            PlayoutOutcome::Forfeit {
                winner,
                play_cell_error,
            } => write!(f, "Winner: {winner} by forfeit due to {play_cell_error}"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlayoutSnapshot {
    turn_index: usize,
    game_state: GameState,
    legal_cells: GameCellField,
}

impl PlayoutSnapshot {
    pub const fn new() -> Self {
        let game_state = GameState::new();
        PlayoutSnapshot {
            turn_index: 0,
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub const fn with_game_state(game_state: GameState) -> Self {
        let turn_index = game_state.board().filled_cells().len();
        PlayoutSnapshot {
            turn_index,
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub const fn turn_index(&self) -> usize {
        self.turn_index
    }

    pub const fn game_state(&self) -> &GameState {
        &self.game_state
    }

    pub const fn legal_cells(&self) -> GameCellField {
        self.legal_cells
    }

    pub const fn check_cell_legal(&self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if self.legal_cells.cell(cell_index) {
            Ok(())
        } else {
            Err(self.game_state.play_cell_error(cell_index))
        }
    }

    pub fn play_cell(&mut self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if !self.legal_cells.cell(cell_index) {
            let err = self.game_state.play_cell(cell_index).unwrap_err();
            return Err(err);
        }

        self.game_state.play_cell_unchecked(cell_index);
        self.turn_index += 1;
        self.legal_cells = self.game_state.legal_cells();

        Ok(())
    }
}

impl Default for PlayoutSnapshot {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HistoryFromPlaysError {
    pub game_state: GameState,
    pub turn_index: usize,
    pub played_cell: GameCellIndex,
    pub play_error: PlayCellError,
}

impl Display for HistoryFromPlaysError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "play {} ({}) illegal: {}",
            self.turn_index, self.played_cell, self.play_error
        )
    }
}

impl Error for HistoryFromPlaysError {}

#[derive(Clone, Debug)]
pub struct PlayoutHistory {
    played_cells: Vec<GameCellIndex>,
    game_state: GameState,
    legal_cells: GameCellField,
}

impl PlayoutHistory {
    pub fn new() -> Self {
        let game_state = GameState::new();
        PlayoutHistory {
            played_cells: Vec::with_capacity(81),
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub fn from_played_cells_unchecked(played_cells: Vec<GameCellIndex>) -> Self {
        let mut game_state = GameState::new();
        for cell_index in &played_cells {
            game_state.play_cell_unchecked(*cell_index);
        }
        PlayoutHistory {
            played_cells,
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub fn from_played_cells(
        played_cells: Vec<GameCellIndex>,
    ) -> Result<Self, HistoryFromPlaysError> {
        let mut game_state = GameState::new();
        for (turn_index, cell_index) in played_cells.iter().enumerate() {
            game_state
                .play_cell(*cell_index)
                .map_err(|err| HistoryFromPlaysError {
                    play_error: err,
                    game_state,
                    turn_index,
                    played_cell: *cell_index,
                })?;
        }
        Ok(PlayoutHistory {
            played_cells,
            game_state,
            legal_cells: game_state.legal_cells(),
        })
    }

    pub fn prior_states_len(&self) -> usize {
        self.played_cells.len()
    }

    pub fn game_state(&self) -> &GameState {
        &self.game_state
    }

    pub fn legal_cells(&self) -> GameCellField {
        self.legal_cells
    }

    pub const fn check_cell_legal(&self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if self.legal_cells.cell(cell_index) {
            Ok(())
        } else {
            Err(self.game_state.play_cell_error(cell_index))
        }
    }

    pub fn latest(&self) -> PlayoutSnapshot {
        PlayoutSnapshot {
            turn_index: self.prior_states_len(),
            game_state: self.game_state,
            legal_cells: self.legal_cells,
        }
    }

    pub fn snapshots(&self) -> Snapshots<'_> {
        self.into_iter()
    }

    pub fn played_cells(&self) -> &[GameCellIndex] {
        &self.played_cells
    }

    /// Returns all snapshots except the latest snapshot, zipped with the index
    /// of the cell played after each snapshot.
    pub fn leadup_snapshots(
        &self,
    ) -> impl ExactSizeIterator<Item = (PlayoutSnapshot, GameCellIndex)> {
        self.snapshots().zip(self.played_cells.iter().cloned())
    }

    pub fn snapshot(&self, turn_index: usize) -> Option<PlayoutSnapshot> {
        if turn_index == self.prior_states_len() {
            Some(self.latest())
        } else {
            self.snapshots().nth(turn_index)
        }
    }

    pub fn play_cell(&mut self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if !self.legal_cells.cell(cell_index) {
            let error = self.game_state.play_cell_error(cell_index);
            return Err(error);
        }

        self.played_cells.push(cell_index);
        self.game_state.play_cell_unchecked(cell_index);
        self.legal_cells = self.game_state.legal_cells();

        Ok(())
    }
}

impl Default for PlayoutHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> IntoIterator for &'a PlayoutHistory {
    type IntoIter = Snapshots<'a>;
    type Item = PlayoutSnapshot;

    fn into_iter(self) -> Self::IntoIter {
        Snapshots {
            history: self,
            game_state: GameState::new(),
            index: 0,
        }
    }
}

pub struct Snapshots<'a> {
    history: &'a PlayoutHistory,
    game_state: GameState,
    index: usize,
}

impl Iterator for Snapshots<'_> {
    type Item = PlayoutSnapshot;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index > self.history.prior_states_len() {
            return None;
        }
        let snapshot = PlayoutSnapshot {
            game_state: self.game_state,
            legal_cells: self.game_state.legal_cells(),
            turn_index: self.index,
        };
        if self.index < self.history.prior_states_len() {
            self.game_state
                .play_cell_unchecked(self.history.played_cells[self.index]);
        }
        self.index += 1;
        Some(snapshot)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let size = self.history.prior_states_len() + 1 - self.index;
        (size, Some(size))
    }
}

impl ExactSizeIterator for Snapshots<'_> {}

pub trait Agent {
    /// Request a move based on the current state of the game.
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex;

    /// Request a move based on the current state and play history of the game.
    fn choose_cell_from_history(&mut self, history: &PlayoutHistory) -> GameCellIndex {
        self.choose_cell_from_snapshot(&history.latest())
    }

    /// Receive notification that the agent made an illegal move.
    ///
    /// Default behavior is to do nothing, although the agent will receive another request
    /// to make a move.
    fn illegal_move(&mut self, err: PlayCellError) {
        _ = err;
    }

    /// Receive notification that the game is complete, including the game's final state.
    /// The option wraps whether the agent won, and [`None`] in the event of a tie.
    ///
    /// No default behavior, but the agent may "learn" in this way.
    fn complete(&mut self, final_state: &PlayoutSnapshot, me: Player, outcome: PlayoutOutcome) {
        _ = final_state;
        _ = me;
        _ = outcome;
    }

    /// Receive notification that the game is complete, including the game's history.
    /// The option wraps whether the agent won, and [`None`] in the event of a tie.
    ///
    /// Default behavior is to call [`complete`](Self::complete) with the final snapshot.
    ///
    /// In a playout with history, only [`complete_with_history`] is called, but not [`complete`].
    fn complete_with_history(
        &mut self,
        history: &PlayoutHistory,
        me: Player,
        outcome: PlayoutOutcome,
    ) {
        self.complete(&history.latest(), me, outcome);
    }
}

impl Agent for Box<dyn Agent> {
    fn choose_cell_from_history(&mut self, history: &PlayoutHistory) -> GameCellIndex {
        (**self).choose_cell_from_history(history)
    }

    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> GameCellIndex {
        (**self).choose_cell_from_snapshot(state)
    }

    fn complete(&mut self, final_state: &PlayoutSnapshot, me: Player, outcome: PlayoutOutcome) {
        (**self).complete(final_state, me, outcome);
    }

    fn complete_with_history(
        &mut self,
        history: &PlayoutHistory,
        me: Player,
        outcome: PlayoutOutcome,
    ) {
        (**self).complete_with_history(history, me, outcome);
    }
}

/// A bundle of game state with one agent each for the
/// X player and the O player.
pub struct Playout<'a, Ax: Agent, Ao: Agent, State> {
    pub x_agent: &'a mut Ax,
    pub o_agent: &'a mut Ao,
    pub before_turn: Option<fn(state: &State)>,
    state: State,
}

impl<'a, Ax: Agent, Ao: Agent> Playout<'a, Ax, Ao, PlayoutSnapshot> {
    pub fn new(x_agent: &'a mut Ax, o_agent: &'a mut Ao) -> Self {
        Playout {
            x_agent,
            o_agent,
            before_turn: None,
            state: PlayoutSnapshot::new(),
        }
    }
}

impl<'a, Ax: Agent, Ao: Agent> Playout<'a, Ax, Ao, PlayoutHistory> {
    pub fn new_with_history(x_agent: &'a mut Ax, o_agent: &'a mut Ao) -> Self {
        Playout {
            x_agent,
            o_agent,
            before_turn: None,
            state: PlayoutHistory::new(),
        }
    }

    pub fn history(&self) -> &PlayoutHistory {
        &self.state
    }
}

impl<'a, Ax: Agent, Ao: Agent, State> Playout<'a, Ax, Ao, State> {
    pub fn before_turn(mut self, before_turn: fn(state: &State)) -> Self {
        self.before_turn = Some(before_turn);
        self
    }
}

pub trait Simulate {
    fn game_state(&self) -> &GameState;

    /// Request a move from the agent whose turn it is
    /// and execute that move.
    fn advance(&mut self) -> Result<(), PlayCellError>;

    fn update_agents(&mut self, outcome: PlayoutOutcome);

    /// Play out a game by requesting moves from agents. If an agent
    /// makes an illegal move, it forfeits.
    fn play_to_end(&mut self) -> PlayoutOutcome {
        let outcome = 'outcome: {
            while !self.game_state().is_game_over() {
                if let Err(err) = self.advance() {
                    break 'outcome PlayoutOutcome::Forfeit {
                        winner: self.game_state().turn.other(),
                        play_cell_error: err,
                    };
                }
            }
            let winner = self.game_state().winner();
            match winner {
                Some(winner) => PlayoutOutcome::Win { winner },
                None => PlayoutOutcome::Cat,
            }
        };
        self.update_agents(outcome);
        outcome
    }
}

impl<Ax: Agent, Ao: Agent> Simulate for Playout<'_, Ax, Ao, PlayoutSnapshot> {
    fn game_state(&self) -> &GameState {
        &self.state.game_state
    }

    fn advance(&mut self) -> Result<(), PlayCellError> {
        if let Some(before_turn) = self.before_turn {
            before_turn(&self.state);
        }
        match self.game_state().turn {
            Player::X => {
                let cell_index = self.x_agent.choose_cell_from_snapshot(&self.state);
                if let Err(err) = self.state.play_cell(cell_index) {
                    self.x_agent.illegal_move(err);
                    return Err(err);
                };
            }
            Player::O => {
                let cell_index = self.o_agent.choose_cell_from_snapshot(&self.state);
                if let Err(err) = self.state.play_cell(cell_index) {
                    self.o_agent.illegal_move(err);
                    return Err(err);
                };
            }
        }
        Ok(())
    }

    fn update_agents(&mut self, outcome: PlayoutOutcome) {
        self.x_agent.complete(&self.state, Player::X, outcome);
        self.o_agent.complete(&self.state, Player::O, outcome);
    }
}

impl<Ax: Agent, Ao: Agent> Simulate for Playout<'_, Ax, Ao, PlayoutHistory> {
    fn game_state(&self) -> &GameState {
        &self.state.game_state
    }

    fn advance(&mut self) -> Result<(), PlayCellError> {
        match self.game_state().turn {
            Player::X => {
                let cell_index = self.x_agent.choose_cell_from_history(&self.state);
                if let Err(err) = self.state.play_cell(cell_index) {
                    self.x_agent.illegal_move(err);
                    return Err(err);
                };
            }
            Player::O => {
                let cell_index = self.o_agent.choose_cell_from_history(&self.state);
                if let Err(err) = self.state.play_cell(cell_index) {
                    self.o_agent.illegal_move(err);
                    return Err(err);
                };
            }
        }
        Ok(())
    }

    fn update_agents(&mut self, outcome: PlayoutOutcome) {
        self.x_agent
            .complete_with_history(&self.state, Player::X, outcome);
        self.o_agent
            .complete_with_history(&self.state, Player::O, outcome);
    }
}
