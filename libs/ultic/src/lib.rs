//! High-performance ultimate tic-tac-toe implementation.
//!
//! Terms used in the codebase:
//!   - _player_: X or O
//!   - _cell_: A single occupable space on a game board.
//!     The overall results board also has 9 cells.
//!   - _field_: A bitfield representing a single player's occupied cells.
//!   - _sub-board_: A regular-sized tic-tac-toe board.
//!   - _game board_: The full 81x81 board.
//!   - _results board_: A regular-sized tic-tac-toe board representing the
//!     result of each sub board (no winner, X, O, or cat). The result of this
//!     determines the overall result.
//!
//! A cell is assumed to be on a 3x3 sub-board, and can also represent an
//! index into sub-boards of a game board. A game cell is on a 9x9 game board.

use std::{
    error::Error,
    fmt::{Debug, Display},
    ops::{BitAnd, BitOr, BitXor, Not},
};

pub mod playout;

pub use playout::{Playout, PlayoutOutcome, Simulate, agents};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Player {
    X,
    O,
}

impl Player {
    pub const EACH: [Self; 2] = [Player::X, Player::O];

    pub const fn other(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

impl Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

/// A row or column index (0-2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct LineIndex(u8);

impl LineIndex {
    pub const ALL: [Self; 3] = [LineIndex(0), LineIndex(1), LineIndex(2)];
    pub const CENTER: Self = LineIndex(1);

    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 3 {
            Some(LineIndex(value))
        } else {
            None
        }
    }

    pub const fn value(self) -> u8 {
        self.0
    }

    pub const fn is_outer(self) -> bool {
        self.0 == 0 || self.0 == 2
    }

    pub const fn is_center(self) -> bool {
        self.0 == 1
    }
}

/// An index into a 3x3 game board.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellIndex(u8);

impl CellIndex {
    pub const CENTER: Self = CellIndex::from_row_col(LineIndex(1), LineIndex(1));
    pub const CORNERS: [Self; 4] = [
        CellIndex::from_row_col(LineIndex(0), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(0), LineIndex(2)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(2)),
    ];
    pub const EDGES: [Self; 4] = [
        CellIndex::from_row_col(LineIndex(0), LineIndex(1)),
        CellIndex::from_row_col(LineIndex(1), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(1), LineIndex(2)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(1)),
    ];

    pub const ALL: [Self; 9] = [
        CellIndex::from_row_col(LineIndex(0), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(0), LineIndex(1)),
        CellIndex::from_row_col(LineIndex(0), LineIndex(2)),
        CellIndex::from_row_col(LineIndex(1), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(1), LineIndex(1)),
        CellIndex::from_row_col(LineIndex(1), LineIndex(2)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(0)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(1)),
        CellIndex::from_row_col(LineIndex(2), LineIndex(2)),
    ];

    pub const fn from_row_col(row: LineIndex, col: LineIndex) -> Self {
        CellIndex(3 * row.value() + col.value())
    }

    /// Derive the cell index from the bit offset into a cell field.
    pub const fn try_from_field_offset(field_offset: u8) -> Option<Self> {
        if field_offset < 9 {
            Some(CellIndex(field_offset))
        } else {
            None
        }
    }

    /// The index of this cell in a bitfield (lower index = lower significance).
    pub const fn field_offset(self) -> u8 {
        self.0
    }

    pub(crate) const fn field_mask(self) -> u16 {
        1 << self.field_offset()
    }

    pub const fn row(self) -> LineIndex {
        LineIndex(self.0 / 3)
    }

    pub const fn col(self) -> LineIndex {
        LineIndex(self.0 % 3)
    }

    /// Whether the cell is on the outside of the board (includes corners).
    pub const fn is_outer(self) -> bool {
        self.0 != CellIndex::CENTER.0
    }

    /// Whether the cell is in the center of one of the board's edges (excludes corners).
    pub const fn is_edge(self) -> bool {
        const EDGE_MASK: u16 = 0b010_101_010;
        self.field_mask() & EDGE_MASK != 0
    }

    pub const fn is_corner(self) -> bool {
        const CORNER_MASK: u16 = 0b101_000_101;
        self.field_mask() & CORNER_MASK != 0
    }
}

impl Debug for CellIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r:{} c:{}", self.row().0, self.col().0)
    }
}

impl Display for CellIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "row {} col {}", self.row().0 + 1, self.col().0 + 1)
    }
}

/// 9-bit representation of player-agnostic board state
/// (1=filled, 0=unfilled).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct CellField(u16);

impl CellField {
    const COUNT: usize = 1 << 9;

    pub(crate) const FILLED_BITS: u16 = 0b111_111_111;
    pub const EMPTY: Self = CellField(0);
    pub const FILLED: Self = CellField(CellField::FILLED_BITS);

    pub const COMPLETIONS: [Self; 8] = [
        CellField(0b000_000_111), // rows
        CellField(0b000_111_000),
        CellField(0b111_000_000),
        CellField(0b001_001_001), // cols
        CellField(0b010_010_010),
        CellField(0b100_100_100),
        CellField(0b100_010_001), // diagonals
        CellField(0b001_010_100),
    ];

    const COMPLETE_TABLE: [bool; CellField::COUNT] = {
        let mut table = [false; CellField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= CellField::FILLED_BITS {
            let field = CellField(bits);
            // Cache whether field represents a line completion.
            table[bits as usize] = field.compute_is_complete();
            bits += 1;
        }
        table
    };

    /// For each field, the cells outside the field which
    /// would complete a line if added to it.
    const WINNING_CELLS_TABLE: [u16; CellField::COUNT] = {
        let mut table = [0; CellField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= CellField::FILLED_BITS {
            let mut cells = 0;
            let mut offset = 0;
            // For each cell:
            while offset < 9 {
                let mask = 1 << offset;
                // If cell is empty and would create a winning field,
                // cache as such.
                if bits & mask == 0 && CellField(bits | mask).is_complete() {
                    cells |= mask;
                }
                offset += 1;
            }
            table[bits as usize] = cells;
            bits += 1;
        }
        table
    };

    pub const fn from_set_cell(cell_index: CellIndex) -> Self {
        Self(cell_index.field_mask())
    }

    pub const fn from_bits(bits: u16) -> Self {
        CellField(bits & CellField::FILLED_BITS)
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_bool_matrix(states: [[bool; 3]; 3]) -> Self {
        let mut bits = 0;
        let mut offset = 0;
        while offset < 9 {
            let row = offset / 3;
            let col = offset % 3;
            let bit = states[row][col] as u16;
            bits |= bit << offset;
            offset += 1;
        }
        CellField(bits)
    }

    /// Construct a field by checking a matrix of cell states
    /// for a target cell state (usually X or O).
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_player_matrix(players: [[Option<Player>; 3]; 3], check: Player) -> Self {
        let check = check as u8;
        let mut bits = 0;
        let mut offset = 0;
        while offset < 9 {
            let row = offset / 3;
            let col = offset % 3;
            let player = players[row][col];
            if let Some(player) = player
                && player as u8 == check
            {
                bits |= 1 << offset;
            }
            offset += 1;
        }
        CellField(bits)
    }

    pub const fn inverse(self) -> Self {
        CellField::from_bits(!self.0)
    }

    const fn compute_is_complete(self) -> bool {
        let mut i = 0;
        while i < CellField::COMPLETIONS.len() {
            let line_bits = CellField::COMPLETIONS[i].0;
            if self.0 & line_bits == line_bits {
                return true;
            }
            i += 1;
        }
        false
    }

    pub const fn is_set(self, cell_index: CellIndex) -> bool {
        self.0 & cell_index.field_mask() != 0
    }

    pub const fn set(&mut self, cell_index: CellIndex, filled: bool) {
        if filled {
            self.0 |= cell_index.field_mask();
        } else {
            self.0 &= !cell_index.field_mask();
        }
    }

    pub const fn toggle(&mut self, cell_index: CellIndex) {
        self.0 ^= cell_index.field_mask();
    }

    pub const fn to_bool_matrix(self) -> [[bool; 3]; 3] {
        let mut matrix = [[false; 3]; 3];
        let mut bits = self.0;
        let mut row = 0;
        while row < 3 {
            let mut col = 0;
            while col < 3 {
                if bits & 1 == 1 {
                    matrix[row][col] = true;
                }
                bits >>= 1;
                col += 1;
            }
            row += 1;
        }
        matrix
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    /// Whether one or more win states (row, column, or diagonal) are present on the field.
    pub const fn is_complete(self) -> bool {
        CellField::COMPLETE_TABLE[self.0 as usize]
    }

    /// The cells outside this field which would complete a line
    /// if added to it. Does not account for cells that are
    /// unavailable for other reasons (e.g. occupied by the opponent).
    pub const fn winning_cells(self) -> CellField {
        CellField(CellField::WINNING_CELLS_TABLE[self.0 as usize])
    }

    /// The number of cells set in the field.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn is_filled(self) -> bool {
        self.0 == CellField::FILLED_BITS
    }

    #[cfg(feature = "rand")]
    pub fn random(self) -> Option<CellIndex> {
        if self.0 == 0 {
            return None;
        }
        let index = rand::random::<u32>() as usize % self.len();
        self.into_iter().nth(index)
    }
}

impl BitAnd for CellField {
    type Output = CellField;

    fn bitand(self, rhs: Self) -> Self::Output {
        CellField(self.0 & rhs.0)
    }
}

impl BitOr for CellField {
    type Output = CellField;

    fn bitor(self, rhs: Self) -> Self::Output {
        CellField(self.0 | rhs.0)
    }
}

impl BitXor for CellField {
    type Output = CellField;

    fn bitxor(self, rhs: Self) -> Self::Output {
        CellField(self.0 ^ rhs.0)
    }
}

impl Not for CellField {
    type Output = CellField;

    fn not(self) -> Self::Output {
        self.inverse()
    }
}

impl IntoIterator for CellField {
    type Item = CellIndex;
    type IntoIter = CellFieldIter;

    fn into_iter(self) -> CellFieldIter {
        CellFieldIter(self.0)
    }
}

impl Debug for CellField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let top_line = self.0 >> 6;
        let mid_line = (self.0 >> 3) & 0b111;
        let bot_line = self.0 & 0b111;
        write!(f, "{top_line:b}-{mid_line:b}-{bot_line:b}")
    }
}

impl Display for CellField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let rev = self.0.reverse_bits();
        let top_line = rev >> 13;
        let mid_line = (rev >> 10) & 0b111;
        let bot_line = (rev >> 7) & 0b111;
        write!(f, "{top_line:b}\n{mid_line:b}\n{bot_line:b}\n")
    }
}

/// Iterator over the set cells of a [`CellField`], lowest index first.
#[derive(Clone, Default, Debug)]
pub struct CellFieldIter(u16);

impl Iterator for CellFieldIter {
    type Item = CellIndex;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let offset = self.0.trailing_zeros();
        // Clear the lowest set bit.
        self.0 &= self.0 - 1;
        Some(CellIndex(offset as u8))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl ExactSizeIterator for CellFieldIter {}

/// Error returned when the same bit is set
/// in the X and O field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlayerOverlapError(pub CellIndex);

impl Display for PlayerOverlapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "both x and o bits set for cell {:?}", self.0)
    }
}

impl Error for PlayerOverlapError {}

/// The state of a simple tic-tac-toe sub-board.
///
/// Represented by 2 packed 9-bit fields.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubBoard(u32);

impl SubBoard {
    pub(crate) const X_FIELD_OFFSET: u8 = 0;
    pub(crate) const O_FIELD_OFFSET: u8 = 9;

    pub(crate) const fn player_field_offset(player: Player) -> u8 {
        match player {
            Player::X => SubBoard::X_FIELD_OFFSET,
            Player::O => SubBoard::O_FIELD_OFFSET,
        }
    }

    pub const EMPTY: Self = SubBoard(0);

    pub(crate) const fn from_xo_fields_unchecked(x_field: CellField, o_field: CellField) -> Self {
        let x_bits = (x_field.bits() as u32) << SubBoard::X_FIELD_OFFSET;
        let o_bits = (o_field.bits() as u32) << SubBoard::O_FIELD_OFFSET;
        SubBoard(x_bits | o_bits)
    }

    pub(crate) const fn from_player_fields_unchecked(
        player_1: Player,
        field_1: CellField,
        field_2: CellField,
    ) -> Self {
        match player_1 {
            Player::X => SubBoard::from_xo_fields_unchecked(field_1, field_2),
            Player::O => SubBoard::from_xo_fields_unchecked(field_2, field_1),
        }
    }

    /// Create a sub-board from the X and O fields.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_xo_fields(
        x_field: CellField,
        o_field: CellField,
    ) -> Result<Self, PlayerOverlapError> {
        let overlap = x_field.bits() & o_field.bits();
        if overlap != 0 {
            return Err(PlayerOverlapError(
                CellIndex(overlap.trailing_zeros() as u8),
            ));
        }

        Ok(SubBoard::from_xo_fields_unchecked(x_field, o_field))
    }

    /// Create a sub-board from the player fields.
    ///
    /// Which field argument is which is controlled by the
    /// `player` argument.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_player_fields(
        player_1: Player,
        field_1: CellField,
        field_2: CellField,
    ) -> Result<Self, PlayerOverlapError> {
        match player_1 {
            Player::X => SubBoard::try_from_xo_fields(field_1, field_2),
            Player::O => SubBoard::try_from_xo_fields(field_2, field_1),
        }
    }

    pub const fn try_from_bits(bits: u32) -> Result<Self, PlayerOverlapError> {
        let x_field = CellField::from_bits((bits >> SubBoard::X_FIELD_OFFSET) as u16);
        let o_field = CellField::from_bits((bits >> SubBoard::O_FIELD_OFFSET) as u16);
        SubBoard::try_from_xo_fields(x_field, o_field)
    }

    pub const fn from_player_matrix(players: [[Option<Player>; 3]; 3]) -> Self {
        let x_field = CellField::from_player_matrix(players, Player::X);
        let o_field = CellField::from_player_matrix(players, Player::O);
        SubBoard::from_xo_fields_unchecked(x_field, o_field)
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn to_player_matrix(self) -> [[Option<Player>; 3]; 3] {
        let mut matrix = [[None; 3]; 3];
        let mut i = 0;
        while i < 9 {
            let space = CellIndex::ALL[i];
            matrix[space.row().value() as usize][space.col().value() as usize] =
                self.cell_player(space);
            i += 1;
        }
        matrix
    }

    pub const fn x_field(self) -> CellField {
        CellField::from_bits(self.0 as u16)
    }

    pub const fn o_field(self) -> CellField {
        CellField((self.0 >> SubBoard::O_FIELD_OFFSET) as u16)
    }

    pub const fn player_field(self, player: Player) -> CellField {
        let bits = self.0 >> SubBoard::player_field_offset(player);
        CellField::from_bits(bits as u16)
    }

    pub const fn filled_cells(self) -> CellField {
        let bits = self.x_field().bits() | self.o_field().bits();
        CellField(bits)
    }

    pub const fn unfilled_cells(self) -> CellField {
        let bits = !(self.x_field().bits() | self.o_field().bits());
        CellField::from_bits(bits)
    }

    pub const fn is_cell_occupied(self, cell_index: CellIndex) -> bool {
        self.filled_cells().is_set(cell_index)
    }

    pub const fn is_cell_empty(self, cell_index: CellIndex) -> bool {
        !self.is_cell_occupied(cell_index)
    }

    pub const fn is_cell_occupied_by(self, cell_index: CellIndex, player: Player) -> bool {
        self.player_field(player).is_set(cell_index)
    }

    pub const fn cell_player(self, cell_index: CellIndex) -> Option<Player> {
        if self.is_cell_occupied_by(cell_index, Player::X) {
            Some(Player::X)
        } else if self.is_cell_occupied_by(cell_index, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Replace the bit field for the X or O player. Set bits in the
    /// provided field 0 out bits in the other player's field, since only
    /// one player can occupy each space.
    pub const fn set_player_field(&mut self, player: Player, field: CellField) {
        // Zero bits in other player's field.
        let mut other_player_field = self.player_field(player.other());
        other_player_field.0 &= !field.bits();

        *self = SubBoard::from_player_fields_unchecked(player, field, other_player_field)
    }

    /// Mark a space as occupied by a certain player.
    pub const fn set_cell_played(&mut self, cell_index: CellIndex, player: Player) {
        let mask = cell_index.field_mask() as u32;
        let player_field_offset = SubBoard::player_field_offset(player);
        let other_player_field_offset = SubBoard::player_field_offset(player.other());
        self.0 |= mask << player_field_offset;
        self.0 &= !(mask << other_player_field_offset);
    }

    pub const fn set_cell_empty(&mut self, cell_index: CellIndex) {
        let mask = cell_index.field_mask() as u32;
        self.0 &= !(mask | (mask << SubBoard::O_FIELD_OFFSET));
    }

    pub const fn is_filled(self) -> bool {
        self.filled_cells().is_filled()
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn is_winner(self, player: Player) -> bool {
        self.player_field(player).is_complete()
    }

    pub const fn winner(self) -> Option<Player> {
        if self.is_winner(Player::X) {
            Some(Player::X)
        } else if self.is_winner(Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Return a field of spaces which are either occupied by
    /// the given player or unoccupied.
    pub const fn player_potential(self, player: Player) -> CellField {
        let field_bits =
            self.player_field(player).bits() | !self.player_field(player.other()).bits();
        CellField::from_bits(field_bits)
    }

    pub const fn player_can_win(self, player: Player) -> bool {
        self.player_potential(player).is_complete()
    }

    /// Returns true if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces.
    pub const fn is_cat(self) -> bool {
        !self.player_can_win(Player::X) && !self.player_can_win(Player::O)
    }

    /// Return which spaces, when filled by the given player,
    /// result in a winning game.
    ///
    /// Note: if the game is already won, all spaces will be treated
    /// as a winning space.
    pub const fn player_winning_spaces(self, player: Player) -> CellField {
        let winning_cells = self.player_field(player).winning_cells();
        CellField(winning_cells.bits() & !self.filled_cells().bits())
    }
}

impl Default for SubBoard {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Debug for SubBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut players = [None; 9];
        for x_cell in self.x_field() {
            players[x_cell.0 as usize] = Some(Player::X);
        }
        for o_cell in self.o_field() {
            players[o_cell.0 as usize] = Some(Player::O);
        }
        for (i, player) in players.iter().enumerate() {
            if let Some(player) = player {
                write!(f, "{player}")?;
            } else {
                write!(f, ".")?;
            }
            if i == 2 || i == 5 {
                write!(f, "-")?;
            }
        }
        Ok(())
    }
}

impl Display for SubBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut players = [None; 9];
        for x_cell in self.x_field() {
            players[x_cell.0 as usize] = Some(Player::X);
        }
        for o_cell in self.o_field() {
            players[o_cell.0 as usize] = Some(Player::O);
        }
        for (i, player) in players.iter().enumerate() {
            if let Some(player) = player {
                write!(f, "{player}")?;
            } else {
                write!(f, ".")?;
            }
            if (i + 1) % 3 == 0 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// The state of a game board representing the results
/// of 9 sub-boards.
///
/// Represented by 3 packed 9-bit fields. The third field
/// is the "filled" field, which is used to represent
/// cat game states for the ultimate tic-tac-toe board.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResultsBoard(u32);

impl ResultsBoard {
    pub(crate) const X_FIELD_OFFSET: u8 = 0;
    pub(crate) const O_FIELD_OFFSET: u8 = 9;
    pub(crate) const FILLED_FIELD_OFFSET: u8 = 18;

    pub(crate) const fn player_field_offset(player: Player) -> u8 {
        match player {
            Player::X => ResultsBoard::X_FIELD_OFFSET,
            Player::O => ResultsBoard::O_FIELD_OFFSET,
        }
    }

    pub const EMPTY: Self = ResultsBoard(0);

    pub(crate) const fn from_xo_fields_unchecked(
        x_field: CellField,
        o_field: CellField,
        filled_field: Option<CellField>,
    ) -> Self {
        let filled_field_bits = if let Some(field) = filled_field {
            field.bits()
        } else {
            0
        };
        let filled_bits = (x_field.bits() | o_field.bits() | filled_field_bits) as u32;
        let x_bits = (x_field.bits() as u32) << ResultsBoard::X_FIELD_OFFSET;
        let o_bits = (o_field.bits() as u32) << ResultsBoard::O_FIELD_OFFSET;
        let filled_bits = filled_bits << ResultsBoard::FILLED_FIELD_OFFSET;
        ResultsBoard(x_bits | o_bits | filled_bits)
    }

    pub(crate) const fn from_player_fields_unchecked(
        player_1: Player,
        field_1: CellField,
        field_2: CellField,
        filled_field: Option<CellField>,
    ) -> Self {
        match player_1 {
            Player::X => ResultsBoard::from_xo_fields_unchecked(field_1, field_2, filled_field),
            Player::O => ResultsBoard::from_xo_fields_unchecked(field_2, field_1, filled_field),
        }
    }

    /// Create a results board from the X, O, and filled fields.
    ///
    /// Whether omitted or included, the filled field will
    /// automatically include the X field and the O field.
    /// Additional set bits in the filled field indicate
    /// blocked spaces or cat games on the large board.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_xo_fields(
        x_field: CellField,
        o_field: CellField,
        filled_field: Option<CellField>,
    ) -> Result<Self, PlayerOverlapError> {
        let overlap = x_field.bits() & o_field.bits();
        if overlap != 0 {
            return Err(PlayerOverlapError(
                CellIndex(overlap.trailing_zeros() as u8),
            ));
        }

        Ok(ResultsBoard::from_xo_fields_unchecked(
            x_field,
            o_field,
            filled_field,
        ))
    }

    /// Create a results board from the player fields and the
    /// filled field.
    ///
    /// Which field argument is which is controlled by the
    /// `player_1` argument. Whether omitted or included, the
    /// filled field will automatically include both player fields.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_player_fields(
        player_1: Player,
        field_1: CellField,
        field_2: CellField,
        filled_field: Option<CellField>,
    ) -> Result<Self, PlayerOverlapError> {
        match player_1 {
            Player::X => ResultsBoard::try_from_xo_fields(field_1, field_2, filled_field),
            Player::O => ResultsBoard::try_from_xo_fields(field_2, field_1, filled_field),
        }
    }

    pub const fn try_from_bits(bits: u32) -> Result<Self, PlayerOverlapError> {
        let x_field = CellField::from_bits(bits as u16);
        let o_field = CellField::from_bits((bits >> ResultsBoard::O_FIELD_OFFSET) as u16);
        let filled_field = CellField::from_bits((bits >> ResultsBoard::FILLED_FIELD_OFFSET) as u16);
        ResultsBoard::try_from_xo_fields(x_field, o_field, Some(filled_field))
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn x_field(self) -> CellField {
        CellField(self.0 as u16)
    }

    pub const fn o_field(self) -> CellField {
        CellField((self.0 >> ResultsBoard::O_FIELD_OFFSET) as u16)
    }

    pub const fn player_field(self, player: Player) -> CellField {
        let bits = self.0 >> ResultsBoard::player_field_offset(player);
        CellField::from_bits(bits as u16)
    }

    pub const fn filled_field(self) -> CellField {
        let bits = self.0 >> ResultsBoard::FILLED_FIELD_OFFSET;
        CellField::from_bits(bits as u16)
    }

    pub const fn blocked_cells(self) -> CellField {
        let mut blocked = self.filled_field();
        blocked.0 &= !(self.x_field().0);
        blocked.0 &= !(self.o_field().0);
        blocked
    }

    pub const fn is_cell_filled(self, space: CellIndex) -> bool {
        self.filled_field().is_set(space)
    }

    pub const fn is_cell_empty(self, space: CellIndex) -> bool {
        !self.is_cell_filled(space)
    }

    pub const fn is_cell_occupied_by(self, space: CellIndex, player: Player) -> bool {
        self.player_field(player).is_set(space)
    }

    /// Whether the space is occupied by either X or O.
    pub const fn is_cell_occupied(self, space: CellIndex) -> bool {
        self.is_cell_occupied_by(space, Player::X) || self.is_cell_occupied_by(space, Player::O)
    }

    /// Whether the space is filled without being occupied by a player.
    pub const fn is_cell_blocked(self, space: CellIndex) -> bool {
        self.is_cell_filled(space) && !self.is_cell_occupied(space)
    }

    pub const fn cell_player(self, space: CellIndex) -> Option<Player> {
        if self.is_cell_occupied_by(space, Player::X) {
            Some(Player::X)
        } else if self.is_cell_occupied_by(space, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Replace the bit field for the X or O player. Set bits in the
    /// provided field 0 out bits in the other player's field, since only
    /// one player can occupy each space.
    pub const fn set_player_field(&mut self, player: Player, field: CellField) {
        // Unfill current player's bits.
        let old_player_field = self.player_field(player);
        let filled_field_bits = self.filled_field().bits() & !old_player_field.bits();
        let filled_field = CellField::from_bits(filled_field_bits);

        // Zero bits in other player's field.
        let mut other_player_field = self.player_field(player.other());
        other_player_field.0 &= !field.bits();

        *self = ResultsBoard::from_player_fields_unchecked(
            player,
            field,
            other_player_field,
            Some(filled_field),
        )
    }

    /// Replace the bit field for filled board spaces. This is all
    /// player-occupied spaces (X and O) as well as blocked spaces,
    /// or cat games for the large board.
    ///
    /// The passed field is automatically ORed with the X and O fields.
    pub const fn set_filled_field(&mut self, field: CellField) {
        *self = ResultsBoard::from_player_fields_unchecked(
            Player::X,
            self.player_field(Player::X),
            self.player_field(Player::O),
            Some(field),
        )
    }

    /// Mark a space as occupied by a certain player. Automatically marks the
    /// space as filled.
    pub const fn set_cell_played(&mut self, space: CellIndex, player: Player) {
        let space_mask = space.field_mask() as u32;
        let player_field_offset = ResultsBoard::player_field_offset(player);
        let other_player_field_offset = ResultsBoard::player_field_offset(player.other());
        self.0 |=
            (space_mask << player_field_offset) | (space_mask << ResultsBoard::FILLED_FIELD_OFFSET);
        self.0 &= !(space_mask << other_player_field_offset);
    }

    /// Mark a space as blocked if unfilled. No-op if space is already filled.
    pub const fn set_cell_filled(&mut self, space: CellIndex) {
        let space_mask = space.field_mask() as u32;
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    /// Mark a space as blocked and remove existing player pieces.
    pub const fn set_cell_blocked(&mut self, space: CellIndex) {
        let space_mask = space.field_mask() as u32;
        self.0 &= !(space_mask << ResultsBoard::X_FIELD_OFFSET
            | space_mask << ResultsBoard::O_FIELD_OFFSET);
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    pub const fn set_cell_empty(&mut self, space: CellIndex) {
        let space_mask = space.field_mask() as u32;
        self.0 &= !(space_mask << ResultsBoard::X_FIELD_OFFSET
            | space_mask << ResultsBoard::O_FIELD_OFFSET
            | space_mask << ResultsBoard::FILLED_FIELD_OFFSET);
    }

    pub const fn is_filled(self) -> bool {
        self.filled_field().is_filled()
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn is_winner(self, player: Player) -> bool {
        self.player_field(player).is_complete()
    }

    pub const fn winner(self) -> Option<Player> {
        if self.is_winner(Player::X) {
            Some(Player::X)
        } else if self.is_winner(Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Return a field of spaces which are either occupied by
    /// the given player or unoccupied.
    pub const fn player_potential(self, player: Player) -> CellField {
        let field_bits = self.player_field(player).bits() | !self.filled_field().bits();
        CellField::from_bits(field_bits)
    }

    pub const fn player_can_win(self, player: Player) -> bool {
        self.player_potential(player).is_complete()
    }

    /// Returns true if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces.
    pub const fn is_cat(self) -> bool {
        !self.player_can_win(Player::X) && !self.player_can_win(Player::O)
    }

    /// Return which spaces, when filled by the given player,
    /// result in a winning game.
    ///
    /// Note: if the game is already won, all spaces will be treated
    /// as a winning space.
    pub const fn player_winning_spaces(self, player: Player) -> CellField {
        let winning_cells = self.player_field(player).winning_cells();
        CellField(winning_cells.bits() & !self.filled_field().bits())
    }
}

impl Default for ResultsBoard {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Debug for ResultsBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[derive(Clone, Copy)]
        enum Result {
            None,
            Cat,
            Player(Player),
        }

        let mut results = [Result::None; 9];
        for c_cell in self.filled_field() {
            results[c_cell.0 as usize] = Result::Cat;
        }
        // X and O may overwrite cat cells.
        for x_cell in self.x_field() {
            results[x_cell.0 as usize] = Result::Player(Player::X);
        }
        for o_cell in self.o_field() {
            results[o_cell.0 as usize] = Result::Player(Player::O);
        }
        for (i, result) in results.iter().enumerate() {
            match result {
                Result::None => write!(f, "."),
                Result::Cat => write!(f, "C"),
                Result::Player(player) => write!(f, "{player:?}"),
            }?;
            if i == 2 || i == 5 {
                write!(f, "-")?;
            }
        }
        Ok(())
    }
}

impl Display for ResultsBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[derive(Clone, Copy)]
        enum Result {
            None,
            Cat,
            Player(Player),
        }

        let mut results = [Result::None; 9];
        for c_cell in self.filled_field() {
            results[c_cell.0 as usize] = Result::Cat;
        }
        // X and O may overwrite cat cells.
        for x_cell in self.x_field() {
            results[x_cell.0 as usize] = Result::Player(Player::X);
        }
        for o_cell in self.o_field() {
            results[o_cell.0 as usize] = Result::Player(Player::O);
        }
        for (i, result) in results.iter().enumerate() {
            match result {
                Result::None => write!(f, "."),
                Result::Cat => write!(f, "C"),
                Result::Player(player) => write!(f, "{player:?}"),
            }?;
            if (i + 1) % 3 == 0 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// A row or column index on the larger game board (0-8).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GameLineIndex(u8);

impl GameLineIndex {
    pub const ALL: [Self; 9] = [
        GameLineIndex(0),
        GameLineIndex(1),
        GameLineIndex(2),
        GameLineIndex(3),
        GameLineIndex(4),
        GameLineIndex(5),
        GameLineIndex(6),
        GameLineIndex(7),
        GameLineIndex(8),
    ];

    pub const fn from_board_cell_indices(board_index: LineIndex, cell_index: LineIndex) -> Self {
        GameLineIndex(board_index.0 * 3 + cell_index.0)
    }

    pub const fn board_index(self) -> LineIndex {
        LineIndex(self.0 / 3)
    }

    pub const fn cell_index(self) -> LineIndex {
        LineIndex(self.0 % 3)
    }

    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 9 {
            Some(GameLineIndex(value))
        } else {
            None
        }
    }

    pub const fn value(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameCellIndex(u8);

impl GameCellIndex {
    pub const fn from_sub_indices(sub_board_index: CellIndex, sub_cell_index: CellIndex) -> Self {
        GameCellIndex(sub_board_index.0 * 9 + sub_cell_index.0)
    }

    pub const fn sub_board_index(self) -> CellIndex {
        CellIndex(self.0 / 9)
    }

    pub const fn sub_cell_index(self) -> CellIndex {
        CellIndex(self.0 % 9)
    }

    pub const fn from_row_col(row: GameLineIndex, col: GameLineIndex) -> Self {
        let sub_board_index = CellIndex::from_row_col(row.board_index(), col.board_index());
        let sub_cell_index = CellIndex::from_row_col(row.cell_index(), col.cell_index());
        GameCellIndex::from_sub_indices(sub_board_index, sub_cell_index)
    }

    pub const fn row(self) -> GameLineIndex {
        GameLineIndex(self.sub_board_index().row().0 * 3 + self.sub_cell_index().row().0)
    }

    pub const fn col(self) -> GameLineIndex {
        GameLineIndex(self.sub_board_index().col().0 * 3 + self.sub_cell_index().col().0)
    }

    pub const fn field_offset(self) -> u8 {
        self.0
    }

    pub(crate) const fn field_mask(self) -> u128 {
        1 << self.0
    }
}

impl Debug for GameCellIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let row = self.sub_board_index().row().0 * 3 + self.sub_cell_index().row().0;
        let col = self.sub_board_index().col().0 * 3 + self.sub_cell_index().col().0;
        write!(f, "r:{row} c:{col}")
    }
}

impl Display for GameCellIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let row = self.sub_board_index().row().0 * 3 + self.sub_cell_index().row().0 + 1;
        let col = self.sub_board_index().col().0 * 3 + self.sub_cell_index().col().0 + 1;
        write!(f, "row {row} col {col}")
    }
}

/// An 81-bit field representing all of a player's occupied cells.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GameCellField(u128);

impl GameCellField {
    pub const WIDTH: u8 = 81;
    pub const EMPTY: Self = GameCellField(0);
    pub(crate) const FILLED_BITS: u128 = (1 << GameCellField::WIDTH) - 1;

    // Maps cell fields to game cell fields, with the set cells in the cell field
    // representing filled sub-boards on the game field.
    const EXPANSION_TABLE: [GameCellField; CellField::COUNT] = {
        let mut table = [GameCellField::EMPTY; CellField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= CellField::FILLED_BITS {
            let mut unexpanded_bits = bits;
            let mut expanded_bits = 0;
            while unexpanded_bits & CellField::FILLED_BITS != 0 {
                expanded_bits <<= 9;
                if unexpanded_bits & 0b100_000_000 != 0 {
                    expanded_bits |= CellField::FILLED_BITS as u128;
                }
                unexpanded_bits <<= 1;
            }
            table[bits as usize] = GameCellField(expanded_bits);
            bits += 1;
        }
        table
    };

    // Maps cell fields to game cell fields, with the set cells in the cell field
    // representing set sub-cells in each sub-board on the game field.
    const REPLICATION_TABLE: [GameCellField; CellField::COUNT] = {
        let mut table = [GameCellField::EMPTY; CellField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= CellField::FILLED_BITS as u128 {
            let expanded_bits = bits
                | bits << 9
                | bits << (9 * 2)
                | bits << (9 * 3)
                | bits << (9 * 4)
                | bits << (9 * 5)
                | bits << (9 * 6)
                | bits << (9 * 7)
                | bits << (9 * 8);

            table[bits as usize] = GameCellField(expanded_bits);
            bits += 1;
        }
        table
    };

    pub const fn from_set_game_cell(game_cell_index: GameCellIndex) -> Self {
        GameCellField(game_cell_index.field_mask())
    }

    pub const fn from_sub_field(sub_board_index: CellIndex, sub_field: CellField) -> Self {
        let bits = (sub_field.bits() as u128) << (sub_board_index.field_offset() * 9);
        GameCellField(bits)
    }

    pub const fn from_filled_sub_field(sub_board_index: CellIndex) -> Self {
        GameCellField::from_sub_field(sub_board_index, CellField::FILLED)
    }

    pub const fn from_filled_sub_fields(sub_board_field: CellField) -> Self {
        GameCellField::EXPANSION_TABLE[sub_board_field.0 as usize]
    }

    pub const fn from_set_sub_cell(sub_cell_index: CellIndex) -> Self {
        Self::from_set_sub_cells(CellField(sub_cell_index.field_mask()))
    }

    pub const fn from_set_sub_cells(sub_cell_field: CellField) -> Self {
        Self::REPLICATION_TABLE[sub_cell_field.0 as usize]
    }

    pub const fn from_bits(bits: u128) -> Self {
        GameCellField(bits & GameCellField::FILLED_BITS)
    }

    pub fn from_index_fn<F: Fn(CellIndex) -> CellField>(f: F) -> GameCellField {
        let mut bits = 0;
        for offset in 0..9 {
            bits |= (f(CellIndex(offset)).0 as u128) << (offset * 9);
        }
        GameCellField(bits)
    }

    pub fn from_field_fn<F: Fn(CellIndex, bool) -> CellField>(
        cell_field: CellField,
        f: F,
    ) -> GameCellField {
        let mut bits = 0;
        for offset in 0..9 {
            let index = CellIndex(offset);
            let is_set = cell_field.is_set(index);
            bits |= (f(index, is_set).0 as u128) << (offset * 9);
        }
        GameCellField(bits)
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Argument matrix is a 9x9 ordered by row then by column.
    pub const fn from_bool_matrix(states: [[bool; 3 * 3]; 3 * 3]) -> Self {
        let mut nested = [[[[false; 3]; 3]; 3]; 3];
        let mut row = 0;
        while row < 9 {
            let mut col = 0;
            while col < 9 {
                nested[row / 3][col / 3][row % 3][col % 3] = states[row][col];
                col += 1;
            }
            row += 1;
        }
        GameCellField::from_nested_bool_matrices(nested)
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Argument is a 3x3 matrix of sub-board 3x3 matrices, each
    /// ordered by row then by column.
    pub const fn from_nested_bool_matrices(states: [[[[bool; 3]; 3]; 3]; 3]) -> Self {
        let mut bits = 0u128;
        let mut board = 0;
        while board < 9 {
            let sub_field = CellField::from_bool_matrix(states[board / 3][board % 3]);
            bits |= (sub_field.bits() as u128) << (board * 9);
            board += 1;
        }
        GameCellField(bits)
    }

    /// Construct a field by checking a matrix of cell states
    /// for a target cell state (usually X or O).
    ///
    /// Argument matrix is a 9x9 ordered by row then by column.
    pub const fn from_player_matrix(players: [[Option<Player>; 9]; 9], check: Player) -> Self {
        let mut nested = [[[[None; 3]; 3]; 3]; 3];
        let mut row = 0;
        while row < 9 {
            let mut col = 0;
            while col < 9 {
                nested[row / 3][col / 3][row % 3][col % 3] = players[row][col];
                col += 1;
            }
            row += 1;
        }
        GameCellField::from_nested_player_matrices(nested, check)
    }

    /// Construct a field by checking nested matrices of cell states
    /// for a target cell state (usually X or O).
    ///
    /// Argument is a 3x3 matrix of sub-board 3x3 matrices, each
    /// ordered by row then by column.
    pub const fn from_nested_player_matrices(
        players: [[[[Option<Player>; 3]; 3]; 3]; 3],
        check: Player,
    ) -> Self {
        let mut bits = 0u128;
        let mut board = 0;
        while board < 9 {
            let sub_field = CellField::from_player_matrix(players[board / 3][board % 3], check);
            bits |= (sub_field.bits() as u128) << (board * 9);
            board += 1;
        }
        GameCellField(bits)
    }

    pub const fn bits(self) -> u128 {
        self.0
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Returned matrix is a 9x9 ordered by row then by column.
    pub const fn to_bool_matrix(self) -> [[bool; 9]; 9] {
        let nested = self.to_nested_bool_matrices();
        let mut matrix = [[false; 9]; 9];
        let mut row = 0;
        while row < 9 {
            let mut col = 0;
            while col < 9 {
                matrix[row][col] = nested[row / 3][col / 3][row % 3][col % 3];
                col += 1;
            }
            row += 1;
        }
        matrix
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Returned matrix is a 3x3 matrix of sub-board 3x3 matrices, each
    /// ordered by row then by column.
    pub const fn to_nested_bool_matrices(self) -> [[[[bool; 3]; 3]; 3]; 3] {
        let mut matrices = [[[[false; 3]; 3]; 3]; 3];
        let mut board = 0;
        while board < 9 {
            let sub_field = CellField::from_bits((self.0 >> (board * 9)) as u16);
            matrices[board / 3][board % 3] = sub_field.to_bool_matrix();
            board += 1;
        }
        matrices
    }

    pub const fn sub_field(self, sub_board_index: CellIndex) -> CellField {
        let offset = sub_board_index.field_offset() * 9;
        let bits = self.0 >> offset;
        CellField::from_bits(bits as u16)
    }

    pub const fn set_sub_field(&mut self, sub_board_index: CellIndex, sub_field: CellField) {
        let offset = sub_board_index.field_offset() * 9;
        let sub_field_mask = !((CellField::FILLED_BITS as u128) << offset);
        let sub_field_bits = (sub_field.bits() as u128) << offset;
        self.0 &= sub_field_mask;
        self.0 |= sub_field_bits;
    }

    pub const fn inverse(self) -> Self {
        GameCellField::from_bits(!self.0)
    }

    pub const fn cell(self, cell_index: GameCellIndex) -> bool {
        self.0 & cell_index.field_mask() != 0
    }

    pub const fn set_cell(&mut self, cell_index: GameCellIndex, filled: bool) {
        if filled {
            self.0 |= cell_index.field_mask();
        } else {
            self.0 &= !cell_index.field_mask();
        }
    }

    pub const fn toggle_cell(&mut self, cell_index: GameCellIndex) {
        self.0 ^= cell_index.field_mask();
    }

    /// The number of cells set in the field.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[cfg(feature = "rand")]
    pub fn random(self) -> Option<GameCellIndex> {
        if self.0 == 0 {
            return None;
        }
        let index = rand::random::<u32>() as usize % self.len();
        self.into_iter().nth(index)
    }
}

impl BitAnd for GameCellField {
    type Output = GameCellField;

    fn bitand(self, rhs: Self) -> Self::Output {
        GameCellField(self.0 & rhs.0)
    }
}

impl BitOr for GameCellField {
    type Output = GameCellField;

    fn bitor(self, rhs: Self) -> Self::Output {
        GameCellField(self.0 | rhs.0)
    }
}

impl BitXor for GameCellField {
    type Output = GameCellField;

    fn bitxor(self, rhs: Self) -> Self::Output {
        GameCellField(self.0 ^ rhs.0)
    }
}

impl Not for GameCellField {
    type Output = GameCellField;

    fn not(self) -> Self::Output {
        self.inverse()
    }
}

impl IntoIterator for GameCellField {
    type Item = GameCellIndex;
    type IntoIter = GameCellFieldIter;

    fn into_iter(self) -> GameCellFieldIter {
        GameCellFieldIter(self.0)
    }
}

impl Debug for GameCellField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for offset in 0..9 {
            let sub_board_index = CellIndex(offset);
            let sub_field = self.sub_field(sub_board_index);
            write!(f, "{sub_field:?}")?;
            if offset != 8 {
                write!(f, " - ")?;
            }
        }
        Ok(())
    }
}

impl Display for GameCellField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in GameLineIndex::ALL {
            for col in GameLineIndex::ALL {
                let cell_index = GameCellIndex::from_row_col(row, col);
                let symbol = if self.cell(cell_index) { "1" } else { "0" };
                write!(f, "{symbol}")?;
                if col.0 == 2 || col.0 == 5 {
                    write!(f, " ")?;
                }
            }
            writeln!(f)?;
            if row.0 == 2 || row.0 == 5 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// Iterator over the set cells of a [`GameCellField`], lowest index first.
#[derive(Clone, Debug)]
pub struct GameCellFieldIter(u128);

impl Iterator for GameCellFieldIter {
    type Item = GameCellIndex;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit_index = self.0.trailing_zeros();
        // Clear the lowest set bit.
        self.0 &= self.0 - 1;
        Some(GameCellIndex(bit_index as u8))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl ExactSizeIterator for GameCellFieldIter {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameBoard {
    results: ResultsBoard,
    x_field: GameCellField,
    o_field: GameCellField,
}

impl GameBoard {
    pub const fn new() -> Self {
        GameBoard {
            results: ResultsBoard::EMPTY,
            x_field: GameCellField::EMPTY,
            o_field: GameCellField::EMPTY,
        }
    }

    /// Return the tic-tac-toe board representing the results
    /// of each of the subboards. This in turn can be used to
    /// determine the winner of the overall game.
    pub const fn results(&self) -> ResultsBoard {
        self.results
    }

    pub const fn x_field(&self) -> GameCellField {
        self.x_field
    }

    pub const fn o_field(&self) -> GameCellField {
        self.o_field
    }

    pub const fn player_field(&self, player: Player) -> GameCellField {
        match player {
            Player::X => self.x_field,
            Player::O => self.o_field,
        }
    }

    pub const fn sub_board(&self, sub_board_index: CellIndex) -> SubBoard {
        let x_field = self.x_field.sub_field(sub_board_index);
        let o_field = self.o_field.sub_field(sub_board_index);
        SubBoard::from_xo_fields_unchecked(x_field, o_field)
    }

    const fn update_sub_board_result(&mut self, sub_board_index: CellIndex, sub_board: SubBoard) {
        match sub_board.winner() {
            Some(player) => self.results.set_cell_played(sub_board_index, player),
            None if sub_board.is_filled() => self.results.set_cell_blocked(sub_board_index),
            _ => self.results.set_cell_empty(sub_board_index),
        }
    }

    pub const fn set_sub_board(&mut self, sub_board_index: CellIndex, sub_board: SubBoard) {
        self.x_field
            .set_sub_field(sub_board_index, sub_board.x_field());
        self.o_field
            .set_sub_field(sub_board_index, sub_board.o_field());
        self.update_sub_board_result(sub_board_index, sub_board);
    }

    pub const fn set_cell_played(&mut self, cell_index: GameCellIndex, player: Player) {
        let sub_board_index = cell_index.sub_board_index();
        let sub_board_space = cell_index.sub_cell_index();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.set_cell_played(sub_board_space, player);
        self.set_sub_board(sub_board_index, sub_board);
    }

    /// Assumes the space is empty and the sub-board is open.
    pub(crate) const fn set_cell_played_unchecked(
        &mut self,
        cell_index: GameCellIndex,
        player: Player,
    ) {
        match player {
            Player::X => self.x_field.toggle_cell(cell_index),
            Player::O => self.o_field.toggle_cell(cell_index),
        }
        let sub_board_index = cell_index.sub_board_index();
        let sub_board = self.sub_board(sub_board_index);
        if sub_board.is_winner(player) {
            self.results.set_cell_played(sub_board_index, player);
        } else if sub_board.is_filled() {
            self.results.set_cell_blocked(sub_board_index);
        }
    }

    pub const fn set_cell_empty(&mut self, cell_index: GameCellIndex) {
        let sub_board_index = cell_index.sub_board_index();
        let sub_board_space = cell_index.sub_cell_index();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.set_cell_empty(sub_board_space);
        self.set_sub_board(sub_board_index, sub_board);
    }

    pub const fn filled_cells(&self) -> GameCellField {
        GameCellField(self.x_field.0 | self.o_field.0)
    }

    pub const fn unfilled_cells(&self) -> GameCellField {
        GameCellField::from_bits(!(self.x_field.0 | self.o_field.0))
    }

    pub const fn is_cell_occupied(self, cell_index: GameCellIndex) -> bool {
        self.filled_cells().cell(cell_index)
    }

    /// Whether the cell is not occupied by either player, discounting
    /// whether the corresponding sub-board is open.
    pub const fn is_cell_unoccupied(self, cell_index: GameCellIndex) -> bool {
        !self.is_cell_occupied(cell_index)
    }

    /// Whether the cell is open and legal to play in; that is,
    /// the sub-board is open.
    pub const fn is_cell_open(self, cell_index: GameCellIndex) -> bool {
        self.results.is_cell_empty(cell_index.sub_board_index())
            && self.is_cell_unoccupied(cell_index)
    }

    pub const fn is_cell_occupied_by(self, cell_index: GameCellIndex, player: Player) -> bool {
        self.player_field(player).cell(cell_index)
    }

    pub const fn cell_player(self, cell_index: GameCellIndex) -> Option<Player> {
        if self.is_cell_occupied_by(cell_index, Player::X) {
            Some(Player::X)
        } else if self.is_cell_occupied_by(cell_index, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Returns a field of all playable cells, assuming the player may play anywhere.
    /// That is, this returns all open cells in open sub-boards.
    pub const fn open_cells(&self) -> GameCellField {
        let empty_spaces = !(self.x_field.0 | self.o_field.0);

        // Expand the open boards bits.
        let sub_boards_bits = self.results.filled_field().inverse().bits();
        // Reverse and shift to build expanded bitfield in correct order.
        let mut sub_boards_bits = sub_boards_bits.reverse_bits() >> (16 - 9);
        let mut sub_boards_mask = 0;
        let mut i = 0;
        while i < 9 {
            sub_boards_mask <<= 9;
            if sub_boards_bits & 1 == 1 {
                sub_boards_mask |= CellField::FILLED_BITS as u128;
            }
            sub_boards_bits >>= 1;
            i += 1;
        }

        GameCellField(empty_spaces & sub_boards_mask)
    }
}

impl Default for GameBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl Debug for GameBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for offset in 0..9 {
            let sub_board_index = CellIndex(offset);
            let sub_board = self.sub_board(sub_board_index);
            write!(f, "{sub_board:?}")?;
            if offset != 8 {
                write!(f, " - ")?;
            }
        }
        Ok(())
    }
}

impl Display for GameBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in GameLineIndex::ALL {
            for col in GameLineIndex::ALL {
                let cell_index = GameCellIndex::from_row_col(row, col);
                match self.cell_player(cell_index) {
                    Some(player) => write!(f, "{player}"),
                    None => write!(f, "."),
                }?;
                if col.0 == 2 || col.0 == 5 {
                    write!(f, " ")?;
                }
            }
            writeln!(f)?;
            if row.0 == 2 || row.0 == 5 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// Error returned when a player is required to play in
/// a filled sub-board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SubBoardClosedError(pub CellIndex);

impl Display for SubBoardClosedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "sub-board {:?} is filled and cannot be played in",
            self.0
        )
    }
}

impl Error for SubBoardClosedError {}

#[derive(Clone, Copy, Debug)]
pub enum PlayCellError {
    Occupied(GameCellIndex),
    Filled(CellIndex),
    SubBoard {
        played: CellIndex,
        required: CellIndex,
    },
}

impl Display for PlayCellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayCellError::Occupied(index) => write!(f, "cell {index:?} is occupied"),
            PlayCellError::Filled(index) => write!(f, "sub-board {index:?} is complete"),
            PlayCellError::SubBoard { played, required } => {
                write!(f, "must play in sub-board {required:?}, not {played:?}")
            }
        }
    }
}

impl Error for PlayCellError {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameState {
    board: GameBoard,
    pub turn: Player,
    required_sub_board: Option<CellIndex>,
}

impl GameState {
    pub const fn new() -> Self {
        GameState {
            board: GameBoard::new(),
            turn: Player::X,
            required_sub_board: None,
        }
    }

    pub const fn next_turn(&mut self) {
        self.turn = self.turn.other()
    }

    pub const fn board(&self) -> &GameBoard {
        &self.board
    }

    pub const fn is_sub_board_open(&self, sub_board_index: CellIndex) -> bool {
        self.board.results.is_cell_empty(sub_board_index)
    }

    pub const fn is_sub_board_closed(&self, sub_board_index: CellIndex) -> bool {
        self.board.results.is_cell_filled(sub_board_index)
    }

    pub const fn is_sub_board_cat(&self, sub_board_index: CellIndex) -> bool {
        self.board.results.is_cell_blocked(sub_board_index)
    }

    pub const fn closed_sub_boards(&self) -> CellField {
        self.board.results.filled_field()
    }

    pub const fn open_sub_boards(&self) -> CellField {
        self.closed_sub_boards().inverse()
    }

    pub const fn is_winner(&self, player: Player) -> bool {
        self.board.results.is_winner(player)
    }

    pub const fn winner(&self) -> Option<Player> {
        self.board.results.winner()
    }

    pub const fn is_cat(&self) -> bool {
        self.board.results.is_cat()
    }

    pub const fn player_can_win(self, player: Player) -> bool {
        self.board.results.player_can_win(player)
    }

    pub const fn is_game_over(&self) -> bool {
        self.winner().is_some() || self.is_cat()
    }

    /// Overwrite the game board for this game state.
    ///
    /// Doing so may change `required_sub_board` to [`None`] if the
    /// sub-board in question is filled.
    pub const fn set_board(&mut self, board: GameBoard) {
        self.board = board;

        let Some(sub_board_index) = self.required_sub_board else {
            // No adjustment needed.
            return;
        };
        if self.is_sub_board_closed(sub_board_index) {
            self.required_sub_board = None;
        }
    }

    /// The sub-board the current player must play in.
    /// If [`None`], they may choose.
    pub const fn required_sub_board(&self) -> Option<CellIndex> {
        self.required_sub_board
    }

    // TODO improve other Results to have Error types.

    /// Change which sub-board the current player must play in.
    ///
    /// # Errors
    ///
    /// It is an error to require a player to play in a filled sub-board.
    pub const fn set_required_sub_board(
        &mut self,
        sub_board_index: Option<CellIndex>,
    ) -> Result<(), SubBoardClosedError> {
        if let Some(sub_board_index) = sub_board_index
            && self.is_sub_board_closed(sub_board_index)
        {
            return Err(SubBoardClosedError(sub_board_index));
        }

        self.required_sub_board = sub_board_index;
        Ok(())
    }

    pub const fn cell_player(&self, cell_index: GameCellIndex) -> Option<Player> {
        self.board.cell_player(cell_index)
    }

    pub const fn is_cell_open(&self, cell_index: GameCellIndex) -> bool {
        self.board.is_cell_open(cell_index)
    }

    pub const fn is_cell_legal(&self, cell_index: GameCellIndex) -> bool {
        if let Some(required_sub_board) = self.required_sub_board {
            cell_index.sub_board_index().0 == required_sub_board.0
                && self.board.is_cell_unoccupied(cell_index)
        } else {
            self.is_cell_open(cell_index)
        }
    }

    pub const fn check_cell_legal(&self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if self.is_cell_legal(cell_index) {
            Ok(())
        } else {
            Err(self.play_cell_error(cell_index))
        }
    }

    /// Returns a field of all playable cells, assuming the player may play anywhere.
    /// That is, this returns all open cells in open sub-boards.
    pub const fn open_cells(&self) -> GameCellField {
        self.board.open_cells()
    }

    /// Returns a field of all legally playable cells, based on the required sub-board.
    pub const fn legal_cells(&self) -> GameCellField {
        let Some(required_sub_board) = self.required_sub_board else {
            return self.open_cells();
        };

        let sub_board = self.board.sub_board(required_sub_board);
        let open_cells_bits = sub_board.filled_cells().inverse().0 as u128;

        GameCellField(open_cells_bits << (required_sub_board.0 * 9))
    }

    /// Fills a cell on the game board. Automatically adjust the next required sub-board
    /// and advances the turn.
    ///
    /// Assumes the specified cell is empty and the sub-board is open. It is safe to call
    /// this function with any game cell in the field [`legal_cells`](Self::legal_cells).
    pub const fn play_cell_unchecked(&mut self, cell_index: GameCellIndex) {
        self.board.set_cell_played_unchecked(cell_index, self.turn);
        let next_sub_board = cell_index.sub_cell_index();
        self.required_sub_board = if self.is_sub_board_closed(next_sub_board) {
            None
        } else {
            Some(next_sub_board)
        };
        self.next_turn();
    }

    // Determine cause of illegal cell.
    pub(crate) const fn play_cell_error(&self, cell_index: GameCellIndex) -> PlayCellError {
        let played_sub_board = cell_index.sub_board_index();
        if let Some(required_sub_board) = self.required_sub_board
            && played_sub_board.0 != required_sub_board.0
        {
            PlayCellError::SubBoard {
                played: played_sub_board,
                required: required_sub_board,
            }
        } else if self.board.results.is_cell_filled(played_sub_board) {
            PlayCellError::Filled(played_sub_board)
        } else {
            PlayCellError::Occupied(cell_index)
        }
    }

    /// Fills a cell on the game board. Automatically adjust the next required sub-board.
    ///
    /// # Errors
    ///
    /// Returns an error if the move is invalid based on the cell being occupied or
    /// the cell not being in the required sub-board.
    pub const fn play_cell(&mut self, cell_index: GameCellIndex) -> Result<(), PlayCellError> {
        if self.is_cell_legal(cell_index) {
            self.play_cell_unchecked(cell_index);
            return Ok(());
        }
        Err(self.play_cell_error(cell_index))
    }

    pub fn sub_winning(self, player: Player) -> GameCellField {
        GameCellField::from_index_fn(|index| {
            self.board.sub_board(index).player_winning_spaces(player)
        })
    }

    pub const fn free_play(self) -> GameCellField {
        GameCellField::from_set_sub_cells(self.board.results.filled_field())
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for GameState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let required_row = self.required_sub_board.map(|sb| sb.row().0);
        let required_col = self.required_sub_board.map(|sb| sb.col().0);

        let horizontal_border = match required_col {
            /*         " . . .  . . .  . . . "*/
            Some(0) => ":::::::",
            Some(1) => "       :::::::",
            Some(2) => "              :::::::",
            _ => "",
        };

        for row in GameLineIndex::ALL {
            let is_block_start_row = row.0 == 0 || row.0 == 3 || row.0 == 6;
            let is_block_end_row = row.0 == 2 || row.0 == 5 || row.0 == 8;
            let is_border_row = Some(row.board_index().0) == required_row;

            // Pre-block border.
            if is_block_start_row {
                if is_border_row {
                    writeln!(f, "{horizontal_border}")?;
                } else {
                    writeln!(f)?;
                }
            }

            for col in GameLineIndex::ALL {
                let is_block_start_col = col.0 == 0 || col.0 == 3 || col.0 == 6;
                let is_block_end_col = col.0 == 2 || col.0 == 5 || col.0 == 8;
                let is_border_col = Some(col.board_index().0) == required_col;

                // Pre-block border.
                if is_block_start_col {
                    if is_border_col && is_border_row {
                        write!(f, ":")?;
                    } else {
                        write!(f, " ")?;
                    }
                }

                let cell_index = GameCellIndex::from_row_col(row, col);
                let sub_board_index = cell_index.sub_board_index();
                let sub_cell_index = cell_index.sub_cell_index();
                let sub_board = self.board.sub_board(sub_board_index);

                // If sub-board is complete, only one center symbol is drawn.
                // Otherwise, draw each cell in the sub-board.
                if let Some(winner) = sub_board.winner() {
                    if sub_cell_index == CellIndex::CENTER {
                        write!(f, "{winner}")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else if sub_board.is_filled() {
                    // Cat game.
                    if sub_cell_index == CellIndex::CENTER {
                        write!(f, "C")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else {
                    if let Some(occupant) = sub_board.cell_player(sub_cell_index) {
                        write!(f, "{occupant}")?;
                    } else {
                        write!(f, ".")?;
                    }
                }

                // Post-block border.
                if is_block_end_col && is_border_col && is_border_row {
                    write!(f, ":")?;
                } else {
                    write!(f, " ")?;
                }

                // Last column: newline.
                if col.0 == 8 {
                    writeln!(f)?;
                }
            }

            // Post-block border.
            if is_block_end_row {
                if is_border_row {
                    writeln!(f, "{horizontal_border}")?;
                } else {
                    writeln!(f)?;
                }
            }
        }
        Ok(())
    }
}

/// Useful fields for game-playing logic.
pub struct UsefulFields {
    /// When played, wins the game.
    pub winning: GameCellField,
    /// When played, prevents opponent from winning in the same cell.
    pub blocking: GameCellField,
    /// If played, allows opponent to immediately win.
    pub losing: GameCellField,
    /// When played, wins a sub-board.
    pub sub_winning: GameCellField,
    /// When played, prevents opponent from winning
    /// a sub-board in the same cell.
    pub sub_blocking: GameCellField,
    /// If played, allows opponent to immediately win a sub-board.
    pub sub_losing: GameCellField,
    /// If played, lets the opponent play anywhere.
    pub free_play: GameCellField,
}
