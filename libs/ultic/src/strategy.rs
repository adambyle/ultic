//! Helper structs for game-playing AI to make strategic decisions.
//!
//! This module needs to be rewritten for correctness and to instead
//! use precomputed fields, since in almost all cases all fields are
//! relevant to decision-making.

// temp
#![allow(unused)]
use super::*;

pub struct StrategySansSubboard {
    legal_cells: BigField,
    subboard_winning: Option<BigField>,
    opp_subboard_winning: Option<BigField>,
}

impl StrategySansSubboard {
    fn new(game: &Game) -> Self {
        Self {
            legal_cells: game.legal_cells(),
            subboard_winning: None,
            opp_subboard_winning: None,
        }
    }

    fn subboard_winning(&mut self, game: &Game) -> BigField {
        // All cells from this function are legal.
        *self
            .subboard_winning
            .get_or_insert_with(|| game.board.player_subboard_winning_cells(game.turn))
    }

    fn subboard_blocking(&mut self, game: &Game) -> BigField {
        // All cells from this function are legal.
        *self
            .opp_subboard_winning
            .get_or_insert_with(|| game.board.player_subboard_winning_cells(game.turn.opp()))
    }

    fn game_winning(&mut self, game: &Game) -> BigField {
        self.subboard_winning(game)
            .select_subfields(game.board.player_winning_subboards(game.turn))
    }

    fn game_blocking(&mut self, game: &Game) -> BigField {
        self.subboard_blocking(game)
            .select_subfields(game.board.player_winning_subboards(game.turn.opp()))
    }

    fn directing(&self, subboards: SmallField) -> BigField {
        self.legal_cells & subboards.expand()
    }

    fn directing_closed_subboards(&self, game: &Game) -> BigField {
        let closed_subboards = game.board.closed_subboards();
        self.legal_cells & closed_subboards.replicate()
    }

    fn subboard_losing(&self, game: &Game) -> BigField {
        let opp = game.turn.opp();
        let losing_sends = game
            .board
            .player_subboard_winning_cells(opp)
            .filter_subfields(|sf, _| !sf.is_empty());
        // If no subboards are winnable, no consequence
        // to playing anywhere.
        if losing_sends.is_empty() {
            return BigField::EMPTY;
        }
        let closed_subboards = game.board.closed_subboards();
        let losing_field = losing_sends | closed_subboards;
        losing_field.replicate()
    }

    fn subboard_self_blocking(&self, game: &Game) -> BigField {
        let blocking_sends = game
            .board
            .player_subboard_winning_cells(game.turn)
            .filter_subfields(|sf, _| !sf.is_empty());
        // If no subboards are winnable, no consequence
        // to playing anywhere.
        if blocking_sends.is_empty() {
            return BigField::EMPTY;
        }
        let closed_subboards = game.board.closed_subboards();
        let losing_field = blocking_sends | closed_subboards;
        losing_field.replicate()
    }

    fn game_losing(&self, game: &Game) -> BigField {
        let opp = game.turn.opp();
        let losing_sends = game
            .board
            .player_winning_cells(opp)
            .filter_subfields(|sf, _| !sf.is_empty());
        // If no subboards cause a win, no consequence
        // to playing anywhere.
        if losing_sends.is_empty() {
            return BigField::EMPTY;
        }
        let closed_subboards = game.board.closed_subboards();
        let losing_field = losing_sends | closed_subboards;
        losing_field.replicate()
    }

    fn game_self_blocking(&self, game: &Game) -> BigField {
        let blocking_sends = game
            .board
            .player_winning_cells(game.turn)
            .filter_subfields(|sf, _| !sf.is_empty());
        // If no subboards cause a win, no consequence
        // to playing anywhere.
        if blocking_sends.is_empty() {
            return BigField::EMPTY;
        }
        let closed_subboards = game.board.closed_subboards();
        let losing_field = blocking_sends | closed_subboards;
        losing_field.replicate()
    }
}

pub struct StrategyWithSubboard {
    subboard_cell: SmallCell,
    subboard: SmallBoard,
    occupied_cells: SmallField,
    closed_subboards: SmallField,
    subboard_winning: SmallField,
    opp_subboard_winning: SmallField,
}

impl StrategyWithSubboard {
    fn new(game: &Game, subboard_cell: SmallCell) -> Self {
        let subboard = game.board.subboard(subboard_cell);
        Self {
            subboard_cell,
            subboard,
            occupied_cells: subboard.occupied_cells(),
            closed_subboards: game.board.closed_subboards(),
            subboard_winning: subboard.player_winning_cells(game.turn),
            opp_subboard_winning: subboard.player_winning_cells(game.turn.opp()),
        }
    }

    fn expand(&self, small_field: SmallField) -> BigField {
        BigField::with_subfield(self.subboard_cell, small_field)
    }

    fn game_winning(&mut self, game: &Game) -> SmallField {
        // Suppose this subboard is won by the player to
        // determine if the board is game-winning.
        let mut subboard_winners = game.board.subboard_winners;
        subboard_winners.set_cell_occupied_by(self.subboard_cell, game.turn);
        if !subboard_winners.is_player_winner(game.turn) {
            // Subboard is not game-winning.
            // No cells in this subboard are game-winning.
            return SmallField::EMPTY;
        }

        // Cells that win this subboard win the game.
        self.subboard_winning
    }

    fn game_blocking(&mut self, game: &Game) -> SmallField {
        let opp = game.turn.opp();
        // Suppose this subboard is won by the opponent to
        // determine if the board is game-winning for them.
        let mut subboard_winners = game.board.subboard_winners;
        subboard_winners.set_cell_occupied_by(self.subboard_cell, opp);
        if !subboard_winners.is_player_winner(opp) {
            // Subboard does not win game for opponent.
            // No cells in this subboard are game-blocking.
            return SmallField::EMPTY;
        }

        // Cells that block this subboard block the game.
        self.opp_subboard_winning
    }

    fn directing(&self, subboards: SmallField) -> SmallField {
        !self.occupied_cells & subboards
    }

    fn directing_closed_subboards(&self) -> SmallField {
        self.directing(self.closed_subboards)
    }

    fn iter_directing_subboards<F: FnMut(SmallBoard, SmallCell)>(
        &mut self,
        game: &Game,
        closed_subboards: &mut SmallField,
        mut check_winnable: F,
    ) {
        game.board.foreach_subboard(|mut subboard, subboard_cell| {
            if self.occupied_cells.is_cell_set(subboard_cell) {
                check_winnable(subboard, subboard_cell);
                return;
            }
            // If this is self-directing, must treat this cell
            // as filled.
            let is_closed: bool;
            if subboard_cell == self.subboard_cell {
                subboard.set_cell_occupied_by(subboard_cell, game.turn);
                is_closed = subboard.is_closed();
                if is_closed {
                    closed_subboards.toggle_cell(subboard_cell);
                }
            } else {
                is_closed = closed_subboards.is_cell_set(subboard_cell);
            };
            if is_closed {
                return;
            }
            check_winnable(subboard, subboard_cell);
        });
    }

    fn subboard_losing(&mut self, game: &Game) -> SmallField {
        // Consider opponent-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards;
        let mut winnable_subboards = SmallField::EMPTY;
        game.board.foreach_subboard(|mut subboard, subboard_cell| {
            if subboard_cell == self.subboard_cell {
                subboard.set_cell_occupied_by(subboard_cell, game.turn);
                if subboard.is_closed() {
                    closed_subboards.toggle_cell(subboard_cell);
                }
            }
            if subboard.player_can_immediately_win(game.turn.opp()) {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return SmallField::EMPTY;
        }
        closed_subboards | winnable_subboards
    }

    fn subboard_self_blocking(&mut self, game: &Game) -> SmallField {
        // Consider self-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards;
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if subboard.player_can_immediately_win(game.turn) {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return SmallField::EMPTY;
        }
        closed_subboards | winnable_subboards
    }

    fn game_losing(&mut self, game: &Game) -> SmallField {
        let opp = game.turn.opp();
        let winning_subboards = game
            .board
            .subboard_winners
            .player_cells(opp)
            .completion_cells();
        // Consider opponent-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards;
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if winning_subboards.is_cell_set(subboard_cell)
                && subboard.player_can_immediately_win(opp)
            {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return SmallField::EMPTY;
        }
        closed_subboards | winnable_subboards
    }

    fn game_self_blocking(&mut self, game: &Game) -> SmallField {
        let winning_subboards = game
            .board
            .subboard_winners
            .player_cells(game.turn)
            .completion_cells();
        // Consider self-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = SmallField::EMPTY;
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if winning_subboards.is_cell_set(subboard_cell)
                && subboard.player_can_immediately_win(game.turn)
            {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return SmallField::EMPTY;
        }
        closed_subboards | winnable_subboards
    }
}

pub enum Strategy {
    SansSubboard(StrategySansSubboard),
    WithSubboard(StrategyWithSubboard),
}

/// A helper type wrapping [`Game`] which returns useful fields for
/// the player whose turn it currently is.
///
/// This struct caches certain
/// computations to speed up decision making. For best performance,
/// each strategic field should only be retrieved once.
///
/// Fields returned from strategy fields include only legal cells.
pub struct StrategicFields<'a> {
    game: &'a Game,
    strategy: Strategy,
}

impl StrategicFields<'_> {
    /// Returns the cells in which the current
    /// player can legally play.
    pub fn legal_cells(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(_) => self.game.legal_cells(),
            Strategy::SansSubboard(strat) => strat.legal_cells,
        }
    }

    /// Returns the cells which immediately win a subboard.
    pub fn subboard_winning(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.expand(strat.subboard_winning),
            Strategy::SansSubboard(strat) => strat.subboard_winning(self.game),
        }
    }

    /// Returns the cells which, if played by the opponent,
    /// would win them a subboard.
    pub fn subboard_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.expand(strat.opp_subboard_winning),
            Strategy::SansSubboard(strat) => strat.subboard_blocking(self.game),
        }
    }

    /// Returns the cells which immediately win the game.
    pub fn game_winning(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.game_winning(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.game_winning(self.game),
        }
    }

    /// Returns the cells which, if played by the opponent,
    /// would win them the game.
    pub fn game_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.game_blocking(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.game_blocking(self.game),
        }
    }

    /// Returns the cells which direct the opposing player to
    /// play in any of the specified subboards.
    ///
    /// This function does not take into consideration closed subboards. If
    /// the opponent is directed to a closed subboard, they can
    /// play anywhere, including in any of the specified subboards.
    /// See [`directing_closed_subboards`](Self::directing_closed_subboards).
    pub fn subboard_directing(&mut self, subboards: SmallField) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.directing(subboards);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.directing(subboards),
        }
    }

    /// Returns the cells which, if played, would direct the opponent to
    /// a closed subboard, allowing them to play anywhere.
    pub fn directing_closed_subboards(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.expand(strat.directing_closed_subboards()),
            Strategy::SansSubboard(strat) => strat.directing_closed_subboards(self.game),
        }
    }

    // TODO there are errors in these functions when
    // playing in the subboard being directed to.
    //
    // They also include occupied spaces. See directing unused.

    /// Returns the cells which send the opponent to a subboard
    /// in which they can immediately win, or allow them
    /// to play anywhere when subboard winning cells exist.
    pub fn subboard_losing(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.subboard_losing(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.subboard_losing(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can block a win in that subboard, or allow
    /// them to play anywhere when such subboards exist.
    pub fn subboard_self_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.subboard_self_blocking(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.subboard_self_blocking(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can immediately win the game, or allow
    /// them to play anywhere when winning cells exist.
    pub fn game_losing(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.game_losing(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.game_losing(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can block a cell which would win
    /// this player the game, or allow them to
    /// play anywhere when such cells exist.
    pub fn game_self_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => {
                let field = strat.game_self_blocking(self.game);
                strat.expand(field)
            }
            Strategy::SansSubboard(strat) => strat.game_self_blocking(self.game),
        }
    }
}
