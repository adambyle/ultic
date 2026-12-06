//! API for quickly and conveniently running playouts of
//! ultimate tic-tac-toe games.

use std::{error::Error, fmt::Display};

use crate::{BigCell, BigField, Game, PlayCellError, Player};

/// Built-in agents.
pub mod agents;

/// The result of a playout, including cat games,
/// wins, and forfeits due to illegal moves.
#[derive(Clone, Copy, Debug)]
pub enum PlayoutOutcome {
    /// Draw by victory impossible.
    Cat,
    /// Victory by completion.
    Win { winner: Player },
    /// Victory by opponent's forfeit having made
    /// an illegal move.
    Forfeit {
        winner: Player,
        /// The losing player made this error on their last move,
        /// causing a forfeit.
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

/// The state of a playout of a single game, with the history
/// of the game state being untracked.
#[derive(Clone, Copy, Debug)]
pub struct PlayoutSnapshot {
    turn_index: usize,
    game: Game,
    legal_cells: BigField,
}

impl PlayoutSnapshot {
    /// Creates a snapshot of a playout at the start of a game.
    pub const fn new() -> Self {
        let game = Game::START;
        PlayoutSnapshot {
            turn_index: 0,
            game,
            legal_cells: game.legal_cells(),
        }
    }

    /// Creates a snapshot of a playout with the provided game state.
    pub const fn with_game_state(game: Game) -> Self {
        let turn_index = game.board().occupied_cells().len();
        PlayoutSnapshot {
            turn_index,
            game,
            legal_cells: game.legal_cells(),
        }
    }

    /// Returns the number of turns that have been
    /// completed before this one.
    ///
    /// X's first turn has index 0, and so on.
    pub const fn turn_index(&self) -> usize {
        self.turn_index
    }

    /// Returns the game state at the point of this snapshot.
    pub const fn game_state(&self) -> &Game {
        &self.game
    }

    /// Returns the cells legally playable by the player whose turn it is.
    pub const fn legal_cells(&self) -> BigField {
        self.legal_cells
    }

    /// Verifies the legality of the current player making the provided move.
    pub const fn check_cell_legal(&self, cell: BigCell) -> Result<(), PlayCellError> {
        if self.legal_cells.is_cell_set(cell) {
            Ok(())
        } else {
            Err(self.game.play_cell_error(cell))
        }
    }

    /// Advances the snapshot forward a turn by having the current player
    /// make a move in the specified cell.
    pub fn play_cell(&mut self, cell: BigCell) -> Result<(), PlayCellError> {
        if !self.legal_cells.is_cell_set(cell) {
            let err = self.game.play_cell_error(cell);
            return Err(err);
        }

        self.game.play_cell_unchecked(cell);
        self.turn_index += 1;
        self.legal_cells = self.game.legal_cells();

        Ok(())
    }
}

impl Default for PlayoutSnapshot {
    fn default() -> Self {
        Self::new()
    }
}

/// An error that occurs reconstructing [`PlayoutHistory`] from
/// a sequence of moves made in a game.
#[derive(Clone, Copy, Debug)]
pub struct HistoryFromPlaysError {
    /// The state of the game at the time of the error.
    pub game_state: Game,
    /// The number of turns played before the turn
    /// the error occurred.
    pub turn_index: usize,
    /// The cell illegally played.
    pub played_cell: BigCell,
    /// The reason the move was illegal.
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

/// The state of a playout of a single game, with
/// the moves leading up to the current game
/// state being tracked.
#[derive(Clone, Debug)]
pub struct PlayoutHistory {
    played_cells: Vec<BigCell>,
    game_state: Game,
    legal_cells: BigField,
}

impl PlayoutHistory {
    pub fn new() -> Self {
        let game_state = Game::START;
        PlayoutHistory {
            played_cells: Vec::with_capacity(81),
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub fn from_played_cells_unchecked(played_cells: Vec<BigCell>) -> Self {
        let mut game_state = Game::START;
        for cell_index in &played_cells {
            game_state.play_cell_unchecked(*cell_index);
        }
        PlayoutHistory {
            played_cells,
            game_state,
            legal_cells: game_state.legal_cells(),
        }
    }

    pub fn from_played_cells(played_cells: Vec<BigCell>) -> Result<Self, HistoryFromPlaysError> {
        let mut game_state = Game::START;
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

    pub fn game_state(&self) -> &Game {
        &self.game_state
    }

    pub fn legal_cells(&self) -> BigField {
        self.legal_cells
    }

    pub const fn check_cell_legal(&self, cell: BigCell) -> Result<(), PlayCellError> {
        if self.legal_cells.is_cell_set(cell) {
            Ok(())
        } else {
            Err(self.game_state.play_cell_error(cell))
        }
    }

    pub fn latest(&self) -> PlayoutSnapshot {
        PlayoutSnapshot {
            turn_index: self.prior_states_len(),
            game: self.game_state,
            legal_cells: self.legal_cells,
        }
    }

    pub fn snapshots(&self) -> Snapshots<'_> {
        self.into_iter()
    }

    pub fn played_cells(&self) -> &[BigCell] {
        &self.played_cells
    }

    /// Returns all snapshots except the latest snapshot, zipped with the index
    /// of the cell played after each snapshot.
    pub fn leadup_snapshots(&self) -> impl ExactSizeIterator<Item = (PlayoutSnapshot, BigCell)> {
        self.snapshots().zip(self.played_cells.iter().cloned())
    }

    pub fn snapshot(&self, turn_index: usize) -> Option<PlayoutSnapshot> {
        if turn_index == self.prior_states_len() {
            Some(self.latest())
        } else {
            self.snapshots().nth(turn_index)
        }
    }

    pub fn play_cell(&mut self, cell: BigCell) -> Result<(), PlayCellError> {
        if !self.legal_cells.is_cell_set(cell) {
            let error = self.game_state.play_cell_error(cell);
            return Err(error);
        }

        self.played_cells.push(cell);
        self.game_state.play_cell_unchecked(cell);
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
            game_state: Game::START,
            index: 0,
        }
    }
}

pub struct Snapshots<'a> {
    history: &'a PlayoutHistory,
    game_state: Game,
    index: usize,
}

impl Iterator for Snapshots<'_> {
    type Item = PlayoutSnapshot;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index > self.history.prior_states_len() {
            return None;
        }
        let snapshot = PlayoutSnapshot {
            game: self.game_state,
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
    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell;

    /// Request a move based on the current state and play history of the game.
    fn choose_cell_from_history(&mut self, history: &PlayoutHistory) -> BigCell {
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
    /// In a playout with history, only `complete_with_history` is called,
    /// but not [`complete`](Self::complete).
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
    fn choose_cell_from_history(&mut self, history: &PlayoutHistory) -> BigCell {
        (**self).choose_cell_from_history(history)
    }

    fn choose_cell_from_snapshot(&mut self, state: &PlayoutSnapshot) -> BigCell {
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
    fn game_state(&self) -> &Game;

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
                        winner: self.game_state().turn.opp(),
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
    fn game_state(&self) -> &Game {
        &self.state.game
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
    fn game_state(&self) -> &Game {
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
