//! High-performance engine for Ultimate Tic-Tac-Toe.

use std::{
    error::Error,
    fmt::{self, Debug, Display, Formatter},
    ops::{BitAnd, BitOr, BitXor, Index, Not},
};

pub mod playout;

pub use playout::{Playout, PlayoutOutcome, Simulate, agents};

#[cfg(test)]
mod tests;

/// Cell occupant or turn-taker: X or O.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Player {
    X,
    O,
}

impl Player {
    /// Array of X then O.
    pub const EACH: [Self; 2] = [Self::X, Self::O];

    /// The opposing player.
    pub const fn other(self) -> Self {
        match self {
            Self::X => Self::O,
            Self::O => Self::X,
        }
    }
}

impl Display for Player {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// Index of a row or column on a small (3x3) board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SmallIndex(u8);

impl SmallIndex {
    // Constants, constructors and transformers.

    /// Validates a row or column number (0-2).
    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 3 {
            Some(SmallIndex(value))
        } else {
            None
        }
    }

    /// Valid small indices in order.
    pub const ALL: [Self; 3] = [Self(0), Self(1), Self(2)];

    /// Index of a small board's center row or column.
    pub const CENTER: Self = Self(1);

    /// Mirror image row or column index.
    pub const fn opposite(self) -> Self {
        Self(2 - self.0)
    }

    // Values and properties.

    /// Row or column number.
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns [`true`] if index describes edge row or columns.
    pub const fn is_outer(self) -> bool {
        self.0 == 0 || self.0 == 2
    }

    /// Returns [`true`] if the index is [`SmallIndex::CENTER`].
    pub const fn is_center(self) -> bool {
        self.0 == 1
    }
}

/// Space in a small (3x3) board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SmallCell(u8);

impl SmallCell {
    // Constants, constructors and transformers.

    /// Center cell of a small board.
    pub const CENTER: Self = Self::from_row_col(SmallIndex::CENTER, SmallIndex::CENTER);

    /// All corner cells of a small board.
    pub const CORNERS: [Self; 4] = [
        Self::from_row_col(SmallIndex(0), SmallIndex(0)),
        Self::from_row_col(SmallIndex(0), SmallIndex(2)),
        Self::from_row_col(SmallIndex(2), SmallIndex(0)),
        Self::from_row_col(SmallIndex(2), SmallIndex(2)),
    ];

    /// All edge cells of a small board (excludes corners).
    pub const EDGES: [Self; 4] = [
        Self::from_row_col(SmallIndex::CENTER, SmallIndex(0)),
        Self::from_row_col(SmallIndex::CENTER, SmallIndex(2)),
        Self::from_row_col(SmallIndex(0), SmallIndex::CENTER),
        Self::from_row_col(SmallIndex(2), SmallIndex::CENTER),
    ];

    /// All cells of a small board, in row then column order.
    pub const ALL: [Self; 9] = [
        Self::from_row_col(SmallIndex(0), SmallIndex(0)),
        Self::from_row_col(SmallIndex(0), SmallIndex(1)),
        Self::from_row_col(SmallIndex(0), SmallIndex(2)),
        Self::from_row_col(SmallIndex(1), SmallIndex(0)),
        Self::from_row_col(SmallIndex(1), SmallIndex(1)),
        Self::from_row_col(SmallIndex(1), SmallIndex(2)),
        Self::from_row_col(SmallIndex(2), SmallIndex(0)),
        Self::from_row_col(SmallIndex(2), SmallIndex(1)),
        Self::from_row_col(SmallIndex(2), SmallIndex(2)),
    ];

    /// Returns the cell with the given row and column index.
    pub const fn from_row_col(row: SmallIndex, col: SmallIndex) -> Self {
        Self(3 * row.value() + col.value())
    }

    /// Returns the cell with the given row and column number.
    pub const fn try_from_row_col(row: u8, col: u8) -> Option<Self> {
        if row < 3 && col < 3 {
            Some(Self(row * 3 + col))
        } else {
            None
        }
    }

    /// Returns the cell with the given bit offset in a [`SmallField`].
    pub const fn try_from_offset(offset: u8) -> Option<Self> {
        if offset < 9 { Some(Self(offset)) } else { None }
    }

    // Values and properties.

    /// Index of the cell's row.
    pub const fn row(self) -> SmallIndex {
        SmallIndex(self.0 / 3)
    }

    /// Index of the cell's column.
    pub const fn col(self) -> SmallIndex {
        SmallIndex(self.0 % 3)
    }

    /// Returns [`true`] if the cell is on the outside of a small board.
    ///
    /// This includes edges and corners (all cells except the center).
    pub const fn is_outer(self) -> bool {
        self.0 != SmallCell::CENTER.0
    }

    /// Returns [`true`] if the cell is on the edge of a small board
    /// (excludes corners).
    pub const fn is_edge(self) -> bool {
        const EDGE_MASK: u16 = 0b010_101_010;
        self.mask() & EDGE_MASK != 0
    }

    /// Returns [`true`] if the cell is on the corner of a small board.
    pub const fn is_corner(self) -> bool {
        const CORNER_MASK: u16 = 0b101_000_101;
        self.mask() & CORNER_MASK != 0
    }

    /// Returns [`true`] if the cell is [`SmallCell::CENTER`].
    pub const fn is_center(self) -> bool {
        self.0 == Self::CENTER.0
    }

    /// Offset of this cell's bit in a [`SmallField`].
    pub const fn offset(self) -> u8 {
        self.0
    }

    /// Mask for this cell in a [`SmallField`].
    pub const fn mask(self) -> u16 {
        1 << self.0
    }

    // Converters.

    /// Returns a [`SmallField`] with only the bit for this cell set.
    pub const fn to_field(self) -> SmallField {
        SmallField(self.mask())
    }

    /// Returns a [`BigField`] with the corresponding subfield to this
    /// cell entirely filled (see [`SmallField::expand`]).
    pub const fn to_expanded_field(self) -> BigField {
        let bits = (SmallField::FILLED_BITS as u128) << (self.0 * 9);
        BigField(bits)
    }

    /// Returns a [`BigField`] with this cell set in each of the
    /// subfields (see [`SmallField::replicate`]).
    pub const fn to_replicated_field(self) -> BigField {
        const MASK: u128 = 1
            | 1 << 9
            | 1 << (9 * 2)
            | 1 << (9 * 3)
            | 1 << (9 * 4)
            | 1 << (9 * 5)
            | 1 << (9 * 6)
            | 1 << (9 * 7)
            | 1 << (9 * 8);
        let bits = MASK << self.0;
        BigField(bits)
    }
}

impl Debug for SmallCell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "r:{} c:{}", self.row().0, self.col().0)
    }
}

impl Display for SmallCell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "row {} col {}", self.row().0 + 1, self.col().0 + 1)
    }
}

/// Set of cells on a small (3x3) board.
///
/// A field is represented using 9 packed bits. The least significant bit
/// is the top-left corner. Bits proceed by column, then by row.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SmallField(u16);

impl SmallField {
    // Constants, constructors, and transformers.

    /// Number of distinct fields.
    pub const COUNT: usize = 1 << 9;

    /// Empty field; a set with no cells.
    pub const EMPTY: Self = Self(0);

    const FILLED_BITS: u16 = 0b111_111_111;
    /// Filled field; a set with all cells on a small board.
    pub const FILLED: Self = Self(Self::FILLED_BITS);

    /// Masks for field completions, or board placements
    /// that would give a player a win.
    pub const COMPLETIONS: [Self; 8] = [
        Self(0b000_000_111), // rows
        Self(0b000_111_000),
        Self(0b111_000_000),
        Self(0b001_001_001), // cols
        Self(0b010_010_010),
        Self(0b100_100_100),
        Self(0b100_010_001), // diagonals
        Self(0b001_010_100),
    ];

    /// Creates a field from its binary representation.
    ///
    /// This function only takes the lowest 9 bits.
    pub const fn from_bits(bits: u16) -> Self {
        SmallField(bits & SmallField::FILLED_BITS)
    }

    /// Constructs a field from a matrix of true/false values representing
    /// filled/unfilled state.
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_bool_matrix(set_cells: [[bool; 3]; 3]) -> Self {
        let mut bits = 0;
        let mut offset = 0;
        while offset < 9 {
            let row = offset / 3;
            let col = offset % 3;
            let bit = set_cells[row][col] as u16;
            bits |= bit << offset;
            offset += 1;
        }
        Self(bits)
    }

    /// Constructs a field by checking a matrix of cell states
    /// for a target player (X or O).
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_occupant_matrix(occupants: [[Option<Player>; 3]; 3], check: Player) -> Self {
        let check = check as u8;
        let mut bits = 0;
        let mut offset = 0;
        while offset < 9 {
            let row = offset / 3;
            let col = offset % 3;
            let player = occupants[row][col];
            if let Some(player) = player
                && player as u8 == check
            {
                bits |= 1 << offset;
            }
            offset += 1;
        }
        Self(bits)
    }

    /// Returns a field with the set/unset cells swapped.
    pub const fn inverse(self) -> Self {
        Self::from_bits(!self.0)
    }

    // Lookup tables.

    // Private table, indexed by field,
    // returns whether a completion is present.
    const IS_COMPLETE: [bool; Self::COUNT] = {
        // Helper function for manually checking field
        // bits against completion masks.
        const fn is_complete(field: SmallField) -> bool {
            let mut i = 0;
            // Iterate all masks and check for a completion.
            while i < SmallField::COMPLETIONS.len() {
                let completion = SmallField::COMPLETIONS[i];
                if field.contains(completion) {
                    return true;
                }
                i += 1;
            }
            false
        }

        let mut table = [false; Self::COUNT];
        let mut field_bits = 0;
        // For all bit combinations:
        while field_bits <= Self::FILLED_BITS {
            // Cache whether field represents a line completion.
            table[field_bits as usize] = is_complete(Self(field_bits));
            field_bits += 1;
        }
        table
    };

    /// Returns [`true`] if the field contains at least
    /// one [completion](Self::COMPLETIONS).
    pub const fn is_complete(self) -> bool {
        Self::IS_COMPLETE[self.0 as usize]
    }

    // Private table, indexed by field, returns a field
    // of cells which result in a completion.
    //
    // If any cell in the field of completion cells were set, it
    // would result in a completion.
    const COMPLETION_CELLS: [Self; Self::COUNT] = {
        let mut table = [Self::EMPTY; Self::COUNT];
        let mut field_bits = 0;
        // For all bit combinations:
        while field_bits <= Self::FILLED_BITS {
            let field = Self(field_bits);
            let mut completion_field = Self::EMPTY;
            let mut offset = 0;
            // For each cell:
            while offset < 9 {
                let cell = SmallCell(offset);
                // Already set cells are omitted from the completion field.
                if field.is_set(cell) {
                    offset += 1;
                    continue;
                }
                // If field with cell set is complete, add cell to
                // completion field.
                let mut with_cell_set = field;
                with_cell_set.toggle(cell);
                if with_cell_set.is_complete() {
                    completion_field.toggle(cell);
                }
                offset += 1;
            }
            table[field_bits as usize] = completion_field;
            field_bits += 1;
        }
        table
    };

    /// The unset cells in this field which would result
    /// in a completion if individually set.
    pub const fn completion_cells(self) -> Self {
        Self::COMPLETION_CELLS[self.0 as usize]
    }

    // Private table, indexed by field, returns a big field
    // of cells with the small field expanded.
    const EXPAND: [BigField; Self::COUNT] = {
        let mut table = [BigField::EMPTY; Self::COUNT];
        let mut field_bits = 0;
        // For all bit combinations:
        while field_bits <= Self::FILLED_BITS {
            let field = Self(field_bits);

            // Build expanded field.
            let mut big_field_bits = 0;
            let mut offset = 0;
            // For each cell:
            while offset < 9 {
                let cell = SmallCell(offset);
                if field.is_set(cell) {
                    big_field_bits |= (Self::FILLED_BITS as u128) << (offset * 9);
                }
                offset += 1;
            }

            table[field_bits as usize] = BigField(big_field_bits);
            field_bits += 1;
        }
        table
    };

    /// Returns a [`BigField`] where the set cells in this field
    /// correspond to filled subfields and the unset cells correspond
    /// to empty subfields.
    pub const fn expand(self) -> BigField {
        Self::EXPAND[self.0 as usize]
    }

    // Private table, indexed by field, returns a big field
    // with the small field replicated as each of the subfields.
    const REPLICATE: [BigField; Self::COUNT] = {
        let mut table = [BigField::EMPTY; Self::COUNT];
        let mut small_field_bits = 0;
        // For all bit combinations:
        while small_field_bits <= Self::FILLED_BITS {
            // Build distributed field.
            let mut big_field_bits = 0;
            let mut offset = 0;
            // For each cell:
            while offset < 9 {
                big_field_bits |= (small_field_bits as u128) << (offset * 9);
                offset += 1;
            }

            table[small_field_bits as usize] = BigField(big_field_bits);
            small_field_bits += 1;
        }
        table
    };

    /// Returns a [`BigField`] with this field as each of the subfields.
    pub const fn replicate(self) -> BigField {
        Self::REPLICATE[self.0 as usize]
    }

    // Values and properties.

    /// The binary representation of the field.
    pub const fn bits(self) -> u16 {
        self.0
    }

    /// The number of set cells set in the field.
    pub const fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Returns [`true`] if the field contains no cells.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns [`true`] if all cells on a small board are present
    /// in the set.
    pub const fn is_filled(self) -> bool {
        self.0 == Self::FILLED_BITS
    }

    /// Returns [`true`] if the cell is set in the field.
    pub const fn is_set(self, cell: SmallCell) -> bool {
        self.0 & cell.mask() != 0
    }

    /// Returns [`true`] if all cells in `other` are present in `self`.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    // Mutation.

    /// Changes the state of a cell in the field.
    pub const fn set(&mut self, cell: SmallCell, filled: bool) {
        if filled {
            self.0 |= cell.mask();
        } else {
            self.0 &= !cell.mask();
        }
    }

    /// Toggle the state of a cell in the field
    /// (set changes to unset and vice versa).
    pub const fn toggle(&mut self, cell: SmallCell) {
        self.0 ^= cell.mask();
    }

    // Converters.

    /// Returns a 3x3 matrix of [`bool`] values corresponding
    /// to set and unset cells in this field.
    ///
    /// Ordered by row, then by column.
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

    /// Maps a function onto the set cells in this field to produce a [`BigField`].
    ///
    /// The function takes each set cell in the field, in order,
    /// and it returns a [`SmallField`]. That field becomes the subfield
    /// in the big field corresponding to the cell.
    pub fn map_set_cells<F: FnMut(SmallCell) -> SmallField>(self, mut f: F) -> BigField {
        let mut bits = 0;
        for cell in self {
            let small_field_bits = f(cell).0 as u128;
            bits |= small_field_bits << (cell.offset() * 9);
        }
        BigField(bits)
    }

    /// Maps a function onto the cells in this field to produce a [`BigField`].
    ///
    /// The function takes the cell and whether the cell is set as arguments,
    /// and it returns a [`SmallField`]. That field becomes the subfield
    /// in the big field corresponding to the cell.
    pub fn map<F: FnMut(SmallCell, bool) -> SmallField>(self, mut f: F) -> BigField {
        let mut bits = 0;
        for offset in 0..9 {
            let cell = SmallCell(offset);
            let is_set = self.is_set(cell);
            let small_field_bits = f(cell, is_set).0 as u128;
            bits |= small_field_bits << (offset * 9);
        }
        BigField(bits)
    }

    // Misc.

    /// Sample a random set cell from this field.
    #[cfg(feature = "rand")]
    pub fn random(self) -> Option<SmallCell> {
        if self.0 == 0 {
            return None;
        }
        let index = rand::random::<u32>() as usize % self.len();
        self.into_iter().nth(index)
    }
}

impl BitAnd for SmallField {
    type Output = SmallField;

    fn bitand(self, rhs: Self) -> Self::Output {
        SmallField(self.0 & rhs.0)
    }
}

impl BitAnd<SmallCell> for SmallField {
    type Output = SmallField;

    fn bitand(self, rhs: SmallCell) -> Self::Output {
        self & rhs.to_field()
    }
}

impl BitOr for SmallField {
    type Output = SmallField;

    fn bitor(self, rhs: Self) -> Self::Output {
        SmallField(self.0 | rhs.0)
    }
}

impl BitOr<SmallCell> for SmallField {
    type Output = SmallField;

    fn bitor(self, rhs: SmallCell) -> Self::Output {
        self | rhs.to_field()
    }
}

impl BitXor for SmallField {
    type Output = SmallField;

    fn bitxor(self, rhs: Self) -> Self::Output {
        SmallField(self.0 ^ rhs.0)
    }
}

impl BitXor<SmallCell> for SmallField {
    type Output = SmallField;

    fn bitxor(self, rhs: SmallCell) -> Self::Output {
        self ^ rhs.to_field()
    }
}

impl Not for SmallField {
    type Output = SmallField;

    fn not(self) -> Self::Output {
        self.inverse()
    }
}

impl IntoIterator for SmallField {
    type Item = SmallCell;
    type IntoIter = SmallFieldIter;

    fn into_iter(self) -> SmallFieldIter {
        SmallFieldIter(self.0)
    }
}

impl Debug for SmallField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let top_line = self.0 >> 6;
        let mid_line = (self.0 >> 3) & 0b111;
        let bot_line = self.0 & 0b111;
        write!(f, "{top_line:b}-{mid_line:b}-{bot_line:b}")
    }
}

impl Display for SmallField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let rev = self.0.reverse_bits();
        let top_line = rev >> 13;
        let mid_line = (rev >> 10) & 0b111;
        let bot_line = (rev >> 7) & 0b111;
        write!(f, "{top_line:b}\n{mid_line:b}\n{bot_line:b}\n")
    }
}

/// Iterator over the set cells of a [`SmallField`].
///
/// Iterates first by column, then by row.
#[derive(Clone, Default, Debug)]
pub struct SmallFieldIter(u16);

impl Iterator for SmallFieldIter {
    type Item = SmallCell;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let offset = self.0.trailing_zeros();
        // Clear the lowest set bit.
        self.0 &= self.0 - 1;
        Some(SmallCell(offset as u8))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl ExactSizeIterator for SmallFieldIter {}

/// Error returned when the same bit is set
/// in the X and O field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlayerOverlapError(pub SmallField);

impl Display for PlayerOverlapError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "both x and o bits set for cells {:?}", self.0)
    }
}

impl Error for PlayerOverlapError {}

/// The state of a 3x3 tic-tac-toe board.
///
/// Represented by 2 packed 9-bit fields (see [`SmallField`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SmallBoard(u32);

impl SmallBoard {
    // Constants, constructors, and transformers.

    const X_FIELD_OFFSET: u8 = 0;
    const O_FIELD_OFFSET: u8 = 9;

    const fn player_field_offset(player: Player) -> u8 {
        match player {
            Player::X => Self::X_FIELD_OFFSET,
            Player::O => Self::O_FIELD_OFFSET,
        }
    }

    /// Empty board; all cells unoccupied.
    pub const EMPTY: Self = Self(0);

    const fn from_xo_fields_unchecked(x_field: SmallField, o_field: SmallField) -> Self {
        let x_bits = (x_field.0 as u32) << Self::X_FIELD_OFFSET;
        let o_bits = (o_field.0 as u32) << Self::O_FIELD_OFFSET;
        Self(x_bits | o_bits)
    }

    const fn from_player_fields_unchecked(
        player_1: Player,
        field_1: SmallField,
        field_2: SmallField,
    ) -> Self {
        match player_1 {
            Player::X => Self::from_xo_fields_unchecked(field_1, field_2),
            Player::O => Self::from_xo_fields_unchecked(field_2, field_1),
        }
    }

    /// Creates a board from the X and O fields.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_xo_fields(
        x_field: SmallField,
        o_field: SmallField,
    ) -> Result<Self, PlayerOverlapError> {
        let overlap = x_field.bits() & o_field.bits();
        if overlap != 0 {
            return Err(PlayerOverlapError(SmallField(overlap)));
        }

        Ok(Self::from_xo_fields_unchecked(x_field, o_field))
    }

    /// Creates a board from the player fields.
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
        field_1: SmallField,
        field_2: SmallField,
    ) -> Result<Self, PlayerOverlapError> {
        match player_1 {
            Player::X => SmallBoard::try_from_xo_fields(field_1, field_2),
            Player::O => SmallBoard::try_from_xo_fields(field_2, field_1),
        }
    }

    /// Constructs a board from a matrix of cell states: X, O, or [`None`].
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_occupant_matrix(players: [[Option<Player>; 3]; 3]) -> Self {
        let x_field = SmallField::from_occupant_matrix(players, Player::X);
        let o_field = SmallField::from_occupant_matrix(players, Player::O);
        SmallBoard::from_xo_fields_unchecked(x_field, o_field)
    }

    // Values and properties.

    /// Returns a [`SmallField`] of cells occupied by X.
    pub const fn x_cells(self) -> SmallField {
        SmallField::from_bits((self.0 >> SmallBoard::X_FIELD_OFFSET) as u16)
    }

    /// Returns a [`SmallField`] of cells occupied by O.
    pub const fn o_cells(self) -> SmallField {
        SmallField((self.0 >> SmallBoard::O_FIELD_OFFSET) as u16)
    }

    /// Returns a [`SmallField`] of cells occupied by the specified player.
    pub const fn player_cells(self, player: Player) -> SmallField {
        let bits = self.0 >> SmallBoard::player_field_offset(player);
        SmallField::from_bits(bits as u16)
    }

    /// Returns a [`SmallField`] of cells occupied by either player.
    pub const fn occupied_cells(self) -> SmallField {
        let bits = self.x_cells().bits() | self.o_cells().bits();
        SmallField(bits)
    }

    /// Returns a [`SmallField`] of cells not occupied by either player.
    pub const fn unoccupied_cells(self) -> SmallField {
        self.occupied_cells().inverse()
    }

    /// Returns [`true`] if the given cell is occupied by either player.
    pub const fn is_cell_occupied(self, cell: SmallCell) -> bool {
        self.occupied_cells().is_set(cell)
    }

    /// Returns [`true`] if the given cell is not occupied by either player.
    pub const fn is_cell_unoccupied(self, cell: SmallCell) -> bool {
        !self.is_cell_occupied(cell)
    }

    /// Returns [`true`] if the given cell is occupied by the given player.
    pub const fn is_cell_occupied_by(self, cell: SmallCell, player: Player) -> bool {
        self.player_cells(player).is_set(cell)
    }

    /// Returns the state of a cell on the board: X, O, or [`None`].
    pub const fn cell_occupant(self, cell: SmallCell) -> Option<Player> {
        if self.is_cell_occupied_by(cell, Player::X) {
            Some(Player::X)
        } else if self.is_cell_occupied_by(cell, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    // Mutation.

    /// Changes the occupancy of the specified cell to X or O.
    pub const fn set_cell_occupied_by(&mut self, cell: SmallCell, occupant: Player) {
        self.0 |= (cell.mask() as u32) << Self::player_field_offset(occupant);
        self.0 &= !(cell.mask() as u32) << Self::player_field_offset(occupant.other());
    }

    /// Clears X and O from occupying the specified cell.
    pub const fn clear_cell(&mut self, cell: SmallCell) {
        const MASK: u32 = !0b1_000_000_001;
        self.0 &= MASK << cell.offset();
    }

    /// Changes the occupancy of the specified cell to X, O, or [`None`].
    pub const fn set_cell_occupant(&mut self, cell: SmallCell, occupant: Option<Player>) {
        if let Some(occupant) = occupant {
            self.set_cell_occupied_by(cell, occupant);
        } else {
            self.clear_cell(cell);
        }
    }

    /// Changes which cells are occupied by the X or O player.
    ///
    /// This function overrides cells which are already occupied.
    pub const fn set_player_cells(&mut self, player: Player, occupied_cells: SmallField) {
        // Zero bits in other player's field.
        let mut other_player_field = self.player_cells(player.other());
        other_player_field.0 &= !occupied_cells.bits();

        *self = SmallBoard::from_player_fields_unchecked(player, occupied_cells, other_player_field)
    }

    /// Returns [`true`] if no cell is occupied.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns [`true`] if every cell is occupied.
    pub const fn is_filled(self) -> bool {
        self.occupied_cells().is_filled()
    }

    /// Returns [`true`] if the specified player has a completion
    /// on the board.
    pub const fn is_player_winner(self, player: Player) -> bool {
        self.player_cells(player).is_complete()
    }

    /// If any player has a completion on the board, returns
    /// the winning player. X is checked first. Returns [`None`] otherwise.
    pub const fn winner(self) -> Option<Player> {
        if self.is_player_winner(Player::X) {
            Some(Player::X)
        } else if self.is_player_winner(Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Returns cells which are either occupied by
    /// the given player or unoccupied (the player's potential occupancy).
    pub const fn player_potential(self, player: Player) -> SmallField {
        let field_bits = self.player_cells(player).0 | !self.player_cells(player.other()).0;
        SmallField::from_bits(field_bits)
    }

    /// Returns [`true`] if the specified player has the potential
    /// to get a completion on the board.
    pub const fn player_can_win(self, player: Player) -> bool {
        self.player_potential(player).is_complete()
    }

    /// Return which cells, when filled by the given player,
    /// result in a winning game for that player.
    ///
    /// If the board is already won by the player, all empty spaces will be treated
    /// as a winning space.
    ///
    /// If the board is already won by the opponent, this function still returns the
    /// cells which result in a completion by the specified player.
    pub const fn player_winning_cells(self, player: Player) -> SmallField {
        let winning_cells = self.player_cells(player).completion_cells();
        SmallField(winning_cells.0 & !self.occupied_cells().0)
    }

    /// Returns true if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces. Contrast [`is_filled`](Self::is_filled).
    pub const fn is_cat(self) -> bool {
        !self.player_can_win(Player::X) && !self.player_can_win(Player::O)
    }

    // Converters.

    /// Return a 3x3 matrix of the occupants of the board's cells: X, O, or [`None`].
    ///
    /// Ordered by row, then by column.
    pub const fn to_occupant_matrix(self) -> [[Option<Player>; 3]; 3] {
        let mut matrix = [[None; 3]; 3];
        let mut i = 0;
        while i < 9 {
            let space = SmallCell::ALL[i];
            matrix[space.row().value() as usize][space.col().value() as usize] =
                self.cell_occupant(space);
            i += 1;
        }
        matrix
    }
}

impl Default for SmallBoard {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Debug for SmallBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut players = [None; 9];
        for x_cell in self.x_cells() {
            players[x_cell.0 as usize] = Some(Player::X);
        }
        for o_cell in self.o_cells() {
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

impl Display for SmallBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut players = [None; 9];
        for x_cell in self.x_cells() {
            players[x_cell.0 as usize] = Some(Player::X);
        }
        for o_cell in self.o_cells() {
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
        x_field: SmallField,
        o_field: SmallField,
        filled_field: Option<SmallField>,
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
        field_1: SmallField,
        field_2: SmallField,
        filled_field: Option<SmallField>,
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
        x_field: SmallField,
        o_field: SmallField,
        filled_field: Option<SmallField>,
    ) -> Result<Self, PlayerOverlapError> {
        let overlap = x_field.bits() & o_field.bits();
        if overlap != 0 {
            return Err(PlayerOverlapError(SmallField(overlap)));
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
        field_1: SmallField,
        field_2: SmallField,
        filled_field: Option<SmallField>,
    ) -> Result<Self, PlayerOverlapError> {
        match player_1 {
            Player::X => ResultsBoard::try_from_xo_fields(field_1, field_2, filled_field),
            Player::O => ResultsBoard::try_from_xo_fields(field_2, field_1, filled_field),
        }
    }

    pub const fn try_from_bits(bits: u32) -> Result<Self, PlayerOverlapError> {
        let x_field = SmallField::from_bits(bits as u16);
        let o_field = SmallField::from_bits((bits >> ResultsBoard::O_FIELD_OFFSET) as u16);
        let filled_field =
            SmallField::from_bits((bits >> ResultsBoard::FILLED_FIELD_OFFSET) as u16);
        ResultsBoard::try_from_xo_fields(x_field, o_field, Some(filled_field))
    }

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn x_field(self) -> SmallField {
        SmallField(self.0 as u16)
    }

    pub const fn o_field(self) -> SmallField {
        SmallField((self.0 >> ResultsBoard::O_FIELD_OFFSET) as u16)
    }

    pub const fn player_field(self, player: Player) -> SmallField {
        let bits = self.0 >> ResultsBoard::player_field_offset(player);
        SmallField::from_bits(bits as u16)
    }

    pub const fn filled_field(self) -> SmallField {
        let bits = self.0 >> ResultsBoard::FILLED_FIELD_OFFSET;
        SmallField::from_bits(bits as u16)
    }

    pub const fn blocked_cells(self) -> SmallField {
        let mut blocked = self.filled_field();
        blocked.0 &= !(self.x_field().0);
        blocked.0 &= !(self.o_field().0);
        blocked
    }

    pub const fn is_cell_filled(self, space: SmallCell) -> bool {
        self.filled_field().is_set(space)
    }

    pub const fn is_cell_empty(self, space: SmallCell) -> bool {
        !self.is_cell_filled(space)
    }

    pub const fn is_cell_occupied_by(self, space: SmallCell, player: Player) -> bool {
        self.player_field(player).is_set(space)
    }

    /// Whether the space is occupied by either X or O.
    pub const fn is_cell_occupied(self, space: SmallCell) -> bool {
        self.is_cell_occupied_by(space, Player::X) || self.is_cell_occupied_by(space, Player::O)
    }

    /// Whether the space is filled without being occupied by a player.
    pub const fn is_cell_blocked(self, space: SmallCell) -> bool {
        self.is_cell_filled(space) && !self.is_cell_occupied(space)
    }

    pub const fn cell_player(self, space: SmallCell) -> Option<Player> {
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
    pub const fn set_player_field(&mut self, player: Player, field: SmallField) {
        // Unfill current player's bits.
        let old_player_field = self.player_field(player);
        let filled_field_bits = self.filled_field().bits() & !old_player_field.bits();
        let filled_field = SmallField::from_bits(filled_field_bits);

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
    pub const fn set_filled_field(&mut self, field: SmallField) {
        *self = ResultsBoard::from_player_fields_unchecked(
            Player::X,
            self.player_field(Player::X),
            self.player_field(Player::O),
            Some(field),
        )
    }

    /// Mark a space as occupied by a certain player. Automatically marks the
    /// space as filled.
    pub const fn set_cell_played(&mut self, space: SmallCell, player: Player) {
        let space_mask = space.mask() as u32;
        let player_field_offset = ResultsBoard::player_field_offset(player);
        let other_player_field_offset = ResultsBoard::player_field_offset(player.other());
        self.0 |=
            (space_mask << player_field_offset) | (space_mask << ResultsBoard::FILLED_FIELD_OFFSET);
        self.0 &= !(space_mask << other_player_field_offset);
    }

    /// Mark a space as blocked if unfilled. No-op if space is already filled.
    pub const fn set_cell_filled(&mut self, space: SmallCell) {
        let space_mask = space.mask() as u32;
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    /// Mark a space as blocked and remove existing player pieces.
    pub const fn set_cell_blocked(&mut self, space: SmallCell) {
        let space_mask = space.mask() as u32;
        self.0 &= !(space_mask << ResultsBoard::X_FIELD_OFFSET
            | space_mask << ResultsBoard::O_FIELD_OFFSET);
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    pub const fn set_cell_empty(&mut self, space: SmallCell) {
        let space_mask = space.mask() as u32;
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
    pub const fn player_potential(self, player: Player) -> SmallField {
        let field_bits = self.player_field(player).bits() | !self.filled_field().bits();
        SmallField::from_bits(field_bits)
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
    pub const fn player_winning_spaces(self, player: Player) -> SmallField {
        let winning_cells = self.player_field(player).completion_cells();
        SmallField(winning_cells.bits() & !self.filled_field().bits())
    }
}

impl Default for ResultsBoard {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Debug for ResultsBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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

    pub const fn from_board_cell_indices(board_index: SmallIndex, cell_index: SmallIndex) -> Self {
        GameLineIndex(board_index.0 * 3 + cell_index.0)
    }

    pub const fn board_index(self) -> SmallIndex {
        SmallIndex(self.0 / 3)
    }

    pub const fn cell_index(self) -> SmallIndex {
        SmallIndex(self.0 % 3)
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
    pub const fn from_sub_indices(sub_board_index: SmallCell, sub_cell_index: SmallCell) -> Self {
        GameCellIndex(sub_board_index.0 * 9 + sub_cell_index.0)
    }

    pub const fn sub_board_index(self) -> SmallCell {
        SmallCell(self.0 / 9)
    }

    pub const fn sub_cell_index(self) -> SmallCell {
        SmallCell(self.0 % 9)
    }

    pub const fn from_row_col(row: GameLineIndex, col: GameLineIndex) -> Self {
        let sub_board_index = SmallCell::from_row_col(row.board_index(), col.board_index());
        let sub_cell_index = SmallCell::from_row_col(row.cell_index(), col.cell_index());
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
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let row = self.sub_board_index().row().0 * 3 + self.sub_cell_index().row().0;
        let col = self.sub_board_index().col().0 * 3 + self.sub_cell_index().col().0;
        write!(f, "r:{row} c:{col}")
    }
}

impl Display for GameCellIndex {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let row = self.sub_board_index().row().0 * 3 + self.sub_cell_index().row().0 + 1;
        let col = self.sub_board_index().col().0 * 3 + self.sub_cell_index().col().0 + 1;
        write!(f, "row {row} col {col}")
    }
}

/// An 81-bit field representing all of a player's occupied cells.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BigField(u128);

impl BigField {
    pub const WIDTH: u8 = 81;
    pub const EMPTY: Self = BigField(0);
    pub(crate) const FILLED_BITS: u128 = (1 << BigField::WIDTH) - 1;

    // Maps cell fields to game cell fields, with the set cells in the cell field
    // representing filled sub-boards on the game field.
    const EXPANSION_TABLE: [BigField; SmallField::COUNT] = {
        let mut table = [BigField::EMPTY; SmallField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= SmallField::FILLED_BITS {
            let mut unexpanded_bits = bits;
            let mut expanded_bits = 0;
            while unexpanded_bits & SmallField::FILLED_BITS != 0 {
                expanded_bits <<= 9;
                if unexpanded_bits & 0b100_000_000 != 0 {
                    expanded_bits |= SmallField::FILLED_BITS as u128;
                }
                unexpanded_bits <<= 1;
            }
            table[bits as usize] = BigField(expanded_bits);
            bits += 1;
        }
        table
    };

    // Maps cell fields to game cell fields, with the set cells in the cell field
    // representing set sub-cells in each sub-board on the game field.
    const REPLICATION_TABLE: [BigField; SmallField::COUNT] = {
        let mut table = [BigField::EMPTY; SmallField::COUNT];
        let mut bits = 0;
        // For all bit combinations:
        while bits <= SmallField::FILLED_BITS as u128 {
            let expanded_bits = bits
                | bits << 9
                | bits << (9 * 2)
                | bits << (9 * 3)
                | bits << (9 * 4)
                | bits << (9 * 5)
                | bits << (9 * 6)
                | bits << (9 * 7)
                | bits << (9 * 8);

            table[bits as usize] = BigField(expanded_bits);
            bits += 1;
        }
        table
    };

    pub const fn from_set_game_cell(game_cell_index: GameCellIndex) -> Self {
        BigField(game_cell_index.field_mask())
    }

    pub const fn from_sub_field(sub_board_index: SmallCell, sub_field: SmallField) -> Self {
        let bits = (sub_field.bits() as u128) << (sub_board_index.0 * 9);
        BigField(bits)
    }

    pub const fn from_filled_sub_field(sub_board_index: SmallCell) -> Self {
        BigField::from_sub_field(sub_board_index, SmallField::FILLED)
    }

    pub const fn from_filled_sub_fields(sub_board_field: SmallField) -> Self {
        BigField::EXPANSION_TABLE[sub_board_field.0 as usize]
    }

    pub const fn from_set_sub_cell(sub_cell_index: SmallCell) -> Self {
        Self::from_set_sub_cells(SmallField(sub_cell_index.mask()))
    }

    pub const fn from_set_sub_cells(sub_cell_field: SmallField) -> Self {
        Self::REPLICATION_TABLE[sub_cell_field.0 as usize]
    }

    pub const fn from_bits(bits: u128) -> Self {
        BigField(bits & BigField::FILLED_BITS)
    }

    pub fn from_index_fn<F: Fn(SmallCell) -> SmallField>(f: F) -> BigField {
        let mut bits = 0;
        for offset in 0..9 {
            bits |= (f(SmallCell(offset)).0 as u128) << (offset * 9);
        }
        BigField(bits)
    }

    pub fn from_field_fn<F: Fn(SmallCell, bool) -> SmallField>(
        cell_field: SmallField,
        f: F,
    ) -> BigField {
        let mut bits = 0;
        for offset in 0..9 {
            let index = SmallCell(offset);
            let is_set = cell_field.is_set(index);
            bits |= (f(index, is_set).0 as u128) << (offset * 9);
        }
        BigField(bits)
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
        BigField::from_nested_bool_matrices(nested)
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Argument is a 3x3 matrix of sub-board 3x3 matrices, each
    /// ordered by row then by column.
    pub const fn from_nested_bool_matrices(states: [[[[bool; 3]; 3]; 3]; 3]) -> Self {
        let mut bits = 0u128;
        let mut board = 0;
        while board < 9 {
            let sub_field = SmallField::from_bool_matrix(states[board / 3][board % 3]);
            bits |= (sub_field.bits() as u128) << (board * 9);
            board += 1;
        }
        BigField(bits)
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
        BigField::from_nested_player_matrices(nested, check)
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
            let sub_field = SmallField::from_occupant_matrix(players[board / 3][board % 3], check);
            bits |= (sub_field.bits() as u128) << (board * 9);
            board += 1;
        }
        BigField(bits)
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
            let sub_field = SmallField::from_bits((self.0 >> (board * 9)) as u16);
            matrices[board / 3][board % 3] = sub_field.to_bool_matrix();
            board += 1;
        }
        matrices
    }

    pub const fn sub_field(self, sub_board_index: SmallCell) -> SmallField {
        let offset = sub_board_index.0 * 9;
        let bits = self.0 >> offset;
        SmallField::from_bits(bits as u16)
    }

    pub const fn set_sub_field(&mut self, sub_board_index: SmallCell, sub_field: SmallField) {
        let offset = sub_board_index.0 * 9;
        let sub_field_mask = !((SmallField::FILLED_BITS as u128) << offset);
        let sub_field_bits = (sub_field.bits() as u128) << offset;
        self.0 &= sub_field_mask;
        self.0 |= sub_field_bits;
    }

    pub const fn inverse(self) -> Self {
        BigField::from_bits(!self.0)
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

impl BitAnd for BigField {
    type Output = BigField;

    fn bitand(self, rhs: Self) -> Self::Output {
        BigField(self.0 & rhs.0)
    }
}

impl BitOr for BigField {
    type Output = BigField;

    fn bitor(self, rhs: Self) -> Self::Output {
        BigField(self.0 | rhs.0)
    }
}

impl BitXor for BigField {
    type Output = BigField;

    fn bitxor(self, rhs: Self) -> Self::Output {
        BigField(self.0 ^ rhs.0)
    }
}

impl Not for BigField {
    type Output = BigField;

    fn not(self) -> Self::Output {
        self.inverse()
    }
}

impl IntoIterator for BigField {
    type Item = GameCellIndex;
    type IntoIter = GameCellFieldIter;

    fn into_iter(self) -> GameCellFieldIter {
        GameCellFieldIter(self.0)
    }
}

impl Debug for BigField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for offset in 0..9 {
            let sub_board_index = SmallCell(offset);
            let sub_field = self.sub_field(sub_board_index);
            write!(f, "{sub_field:?}")?;
            if offset != 8 {
                write!(f, " - ")?;
            }
        }
        Ok(())
    }
}

impl Display for BigField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
    x_field: BigField,
    o_field: BigField,
}

impl GameBoard {
    pub const fn new() -> Self {
        GameBoard {
            results: ResultsBoard::EMPTY,
            x_field: BigField::EMPTY,
            o_field: BigField::EMPTY,
        }
    }

    /// Return the tic-tac-toe board representing the results
    /// of each of the subboards. This in turn can be used to
    /// determine the winner of the overall game.
    pub const fn results(&self) -> ResultsBoard {
        self.results
    }

    pub const fn x_field(&self) -> BigField {
        self.x_field
    }

    pub const fn o_field(&self) -> BigField {
        self.o_field
    }

    pub const fn player_field(&self, player: Player) -> BigField {
        match player {
            Player::X => self.x_field,
            Player::O => self.o_field,
        }
    }

    pub const fn sub_board(&self, sub_board_index: SmallCell) -> SmallBoard {
        let x_field = self.x_field.sub_field(sub_board_index);
        let o_field = self.o_field.sub_field(sub_board_index);
        SmallBoard::from_xo_fields_unchecked(x_field, o_field)
    }

    const fn update_sub_board_result(&mut self, sub_board_index: SmallCell, sub_board: SmallBoard) {
        match sub_board.winner() {
            Some(player) => self.results.set_cell_played(sub_board_index, player),
            None if sub_board.is_filled() => self.results.set_cell_blocked(sub_board_index),
            _ => self.results.set_cell_empty(sub_board_index),
        }
    }

    pub const fn set_sub_board(&mut self, sub_board_index: SmallCell, sub_board: SmallBoard) {
        self.x_field
            .set_sub_field(sub_board_index, sub_board.x_cells());
        self.o_field
            .set_sub_field(sub_board_index, sub_board.o_cells());
        self.update_sub_board_result(sub_board_index, sub_board);
    }

    pub const fn set_cell_played(&mut self, cell_index: GameCellIndex, player: Player) {
        let sub_board_index = cell_index.sub_board_index();
        let sub_board_space = cell_index.sub_cell_index();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.set_cell_occupied_by(sub_board_space, player);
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
        if sub_board.is_player_winner(player) {
            self.results.set_cell_played(sub_board_index, player);
        } else if sub_board.is_filled() {
            self.results.set_cell_blocked(sub_board_index);
        }
    }

    pub const fn set_cell_empty(&mut self, cell_index: GameCellIndex) {
        let sub_board_index = cell_index.sub_board_index();
        let sub_board_space = cell_index.sub_cell_index();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.clear_cell(sub_board_space);
        self.set_sub_board(sub_board_index, sub_board);
    }

    pub const fn filled_cells(&self) -> BigField {
        BigField(self.x_field.0 | self.o_field.0)
    }

    pub const fn unfilled_cells(&self) -> BigField {
        BigField::from_bits(!(self.x_field.0 | self.o_field.0))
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
    pub const fn open_cells(&self) -> BigField {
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
                sub_boards_mask |= SmallField::FILLED_BITS as u128;
            }
            sub_boards_bits >>= 1;
            i += 1;
        }

        BigField(empty_spaces & sub_boards_mask)
    }
}

impl Default for GameBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl Debug for GameBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for offset in 0..9 {
            let sub_board_index = SmallCell(offset);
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
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
pub struct SubBoardClosedError(pub SmallCell);

impl Display for SubBoardClosedError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
    Filled(SmallCell),
    SubBoard {
        played: SmallCell,
        required: SmallCell,
    },
}

impl Display for PlayCellError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
    required_sub_board: Option<SmallCell>,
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

    pub const fn is_sub_board_open(&self, sub_board_index: SmallCell) -> bool {
        self.board.results.is_cell_empty(sub_board_index)
    }

    pub const fn is_sub_board_closed(&self, sub_board_index: SmallCell) -> bool {
        self.board.results.is_cell_filled(sub_board_index)
    }

    pub const fn is_sub_board_cat(&self, sub_board_index: SmallCell) -> bool {
        self.board.results.is_cell_blocked(sub_board_index)
    }

    pub const fn closed_sub_boards(&self) -> SmallField {
        self.board.results.filled_field()
    }

    pub const fn open_sub_boards(&self) -> SmallField {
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
    pub const fn required_sub_board(&self) -> Option<SmallCell> {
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
        sub_board_index: Option<SmallCell>,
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
    pub const fn open_cells(&self) -> BigField {
        self.board.open_cells()
    }

    /// Returns a field of all legally playable cells, based on the required sub-board.
    pub const fn legal_cells(&self) -> BigField {
        let Some(required_sub_board) = self.required_sub_board else {
            return self.open_cells();
        };

        let sub_board = self.board.sub_board(required_sub_board);
        let open_cells_bits = sub_board.occupied_cells().inverse().0 as u128;

        BigField(open_cells_bits << (required_sub_board.0 * 9))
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

    pub fn sub_winning(self, player: Player) -> BigField {
        BigField::from_index_fn(|index| self.board.sub_board(index).player_winning_cells(player))
    }

    pub const fn free_play(self) -> BigField {
        BigField::from_set_sub_cells(self.board.results.filled_field())
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for GameState {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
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
                    if sub_cell_index == SmallCell::CENTER {
                        write!(f, "{winner}")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else if sub_board.is_filled() {
                    // Cat game.
                    if sub_cell_index == SmallCell::CENTER {
                        write!(f, "C")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else {
                    if let Some(occupant) = sub_board.cell_occupant(sub_cell_index) {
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
    pub winning: BigField,
    /// When played, prevents opponent from winning in the same cell.
    pub blocking: BigField,
    /// If played, allows opponent to immediately win.
    pub losing: BigField,
    /// When played, wins a sub-board.
    pub sub_winning: BigField,
    /// When played, prevents opponent from winning
    /// a sub-board in the same cell.
    pub sub_blocking: BigField,
    /// If played, allows opponent to immediately win a sub-board.
    pub sub_losing: BigField,
    /// If played, lets the opponent play anywhere.
    pub free_play: BigField,
}
