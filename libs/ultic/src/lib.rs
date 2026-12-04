//! High-performance engine for Ultimate Tic-Tac-Toe.

use std::{
    error::Error,
    fmt::{self, Debug, Display, Formatter},
    ops::{BitAnd, BitOr, BitXor, Not},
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
    pub const fn opp(self) -> Self {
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
    // Constants, constructors, and transformers.

    /// Valid small indices in order.
    pub const ALL: [Self; 3] = [Self(0), Self(1), Self(2)];

    /// Index of a small board's center row or column.
    pub const CENTER: Self = Self(1);

    /// Validates a row or column number (0-2).
    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 3 {
            Some(SmallIndex(value))
        } else {
            None
        }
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

/// Space on a small (3x3) board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SmallCell(u8);

impl SmallCell {
    // Constants, constructors, and transformers.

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

    /// All cells of a small board, in bitfield order,
    /// least significant to most significant.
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
            Some(Self::from_row_col(SmallIndex(row), SmallIndex(col)))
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

    /// Offset of this cell's bit in a [`SmallField`].
    pub const fn offset(self) -> u8 {
        self.0
    }

    /// Bitmask for this cell in a [`SmallField`].
    pub const fn mask(self) -> u16 {
        1 << self.0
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

    const FILLED_BITS: u16 = (1 << 9) - 1;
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

    /// Interprets a 9-bit number as a field.
    ///
    /// This function only takes the lowest 9 bits.
    pub const fn from_bits(bits: u16) -> Self {
        SmallField(bits & SmallField::FILLED_BITS)
    }

    /// Constructs a field from a matrix of true/false values representing
    /// filled/unfilled state.
    ///
    /// Argument matrix is indexed by row then column.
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
    /// Argument matrix is indexed by row then column.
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

    /// If this field is empty, instead returns the field
    /// returned by the provided function.
    pub fn or_else<F: FnMut() -> Self>(self, mut f: F) -> Self {
        if self.is_empty() { f() } else { self }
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

            // Already complete fields have no completion cells.
            if field.is_complete() {
                table[field_bits as usize] = SmallField::EMPTY;
                field_bits += 1;
                continue;
            }

            // For incomplete fields, test each
            // unoccupied cells.
            let mut completion_field = Self::EMPTY;
            let mut offset = 0;
            while offset < 9 {
                let cell = SmallCell(offset);
                // Already set cells are omitted from the completion field.
                if field.is_cell_set(cell) {
                    offset += 1;
                    continue;
                }
                // If field with cell set is complete, add cell to
                // completion field.
                let mut with_cell_set = field;
                with_cell_set.toggle_cell(cell);
                if with_cell_set.is_complete() {
                    completion_field.toggle_cell(cell);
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
    ///
    /// If this field is already complete, returns
    /// an empty field.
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
                if field.is_cell_set(cell) {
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

    /// The number of cells set in the field.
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
    pub const fn is_cell_set(self, cell: SmallCell) -> bool {
        self.0 & cell.mask() != 0
    }

    /// Returns [`true`] if all cells in `other` are present in `self`.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    // Mutation.

    /// Changes the state of a cell in the field.
    pub const fn set_cell(&mut self, cell: SmallCell, filled: bool) {
        if filled {
            self.0 |= cell.mask();
        } else {
            self.0 &= !cell.mask();
        }
    }

    /// Toggle the state of a cell in the field
    /// (set changes to unset and vice versa).
    pub const fn toggle_cell(&mut self, cell: SmallCell) {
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
    pub fn expand_cell_fn<F: FnMut(SmallCell) -> SmallField>(self, mut f: F) -> BigField {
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
    pub fn expand_state_fn<F: FnMut(SmallCell, bool) -> SmallField>(self, mut f: F) -> BigField {
        let mut bits = 0;
        for offset in 0..9 {
            let cell = SmallCell(offset);
            let is_set = self.is_cell_set(cell);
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
pub struct SmallOverlapEror(pub SmallField);

impl Display for SmallOverlapEror {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "both x and o bits set for cells {:?}", self.0)
    }
}

impl Error for SmallOverlapEror {}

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

    /// Creates a board from the X and O cells.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_xo_cells(
        x_cells: SmallField,
        o_cells: SmallField,
    ) -> Result<Self, SmallOverlapEror> {
        let overlap = x_cells.bits() & o_cells.bits();
        if overlap != 0 {
            return Err(SmallOverlapEror(SmallField(overlap)));
        }

        Ok(Self::from_xo_fields_unchecked(x_cells, o_cells))
    }

    /// Creates a board from the X and O cells.
    ///
    /// Which field argument is which is controlled by the
    /// `player` argument.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub const fn try_from_player_cells(
        player_1: Player,
        player_1_cells: SmallField,
        player_2_cells: SmallField,
    ) -> Result<Self, SmallOverlapEror> {
        match player_1 {
            Player::X => Self::try_from_xo_cells(player_1_cells, player_2_cells),
            Player::O => Self::try_from_xo_cells(player_2_cells, player_1_cells),
        }
    }

    /// Constructs a board from a 3x3 matrix of cell states: X, O, or [`None`].
    ///
    /// Argument matrix is indexed by row then by column.
    pub const fn from_occupant_matrix(occupants: [[Option<Player>; 3]; 3]) -> Self {
        let x_field = SmallField::from_occupant_matrix(occupants, Player::X);
        let o_field = SmallField::from_occupant_matrix(occupants, Player::O);
        Self::from_xo_fields_unchecked(x_field, o_field)
    }

    // Values and properties.

    /// Returns a [`SmallField`] of cells occupied by X.
    pub const fn x_cells(self) -> SmallField {
        SmallField::from_bits((self.0 >> Self::X_FIELD_OFFSET) as u16)
    }

    /// Returns a [`SmallField`] of cells occupied by O.
    pub const fn o_cells(self) -> SmallField {
        SmallField((self.0 >> Self::O_FIELD_OFFSET) as u16)
    }

    /// Returns a [`SmallField`] of cells occupied by the specified player.
    pub const fn player_cells(self, player: Player) -> SmallField {
        let bits = self.0 >> Self::player_field_offset(player);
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
        self.occupied_cells().is_cell_set(cell)
    }

    /// Returns [`true`] if the given cell is not occupied by either player.
    pub const fn is_cell_unoccupied(self, cell: SmallCell) -> bool {
        !self.is_cell_occupied(cell)
    }

    /// Returns [`true`] if the given cell is occupied by the given player.
    pub const fn is_cell_occupied_by(self, cell: SmallCell, player: Player) -> bool {
        self.player_cells(player).is_cell_set(cell)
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

    /// Returns [`true`] if any player has won or if the board is filled.
    pub const fn is_closed(self) -> bool {
        self.is_filled() || self.winner().is_some()
    }

    /// Returns cells which are either occupied by
    /// the given player or unoccupied (the player's potential occupancy).
    pub const fn player_potential(self, player: Player) -> SmallField {
        let player_bits = self.player_cells(player).0;
        let other_player_bits = self.player_cells(player.opp()).0;
        let field_bits = player_bits | !other_player_bits;
        SmallField::from_bits(field_bits)
    }

    /// Return which cells, when individually filled by the given player,
    /// result in a winning board for that player.
    ///
    /// If the board is already won by a player, returns an empty field.
    pub const fn player_winning_cells(self, player: Player) -> SmallField {
        let opp = player.opp();
        // completion_cells returns an empty field for already complete fields,
        // so we only need to check the other player for a win.
        if self.is_player_winner(opp) {
            return SmallField::EMPTY;
        }
        // Note: completion_cells has no awareness of opponent-occupied cells.
        // However, the only relevant cells occupied by opponents would be
        // potential completion cells. They are excluded below.
        let winning_cells = self.player_cells(player).completion_cells();
        SmallField(winning_cells.0 & !self.player_cells(opp).0)
    }

    /// Returns [`true`] if the specified player has the potential
    /// to get a completion on the board.
    ///
    /// Returns [`false`] for already complete boards.
    pub const fn player_can_win(self, player: Player) -> bool {
        !self.winner().is_some() && self.player_potential(player).is_complete()
    }

    /// Returns [`true`] if the specified player can win the board
    /// by playing a single cell.
    ///
    /// Returns [`false`] for already complete boards.
    pub const fn player_can_immediately_win(self, player: Player) -> bool {
        !self.player_winning_cells(player).is_empty()
    }

    /// Returns [`true`] if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces. Contrast [`is_filled`](Self::is_filled).
    pub const fn is_cat(self) -> bool {
        !self.player_potential(Player::X).is_complete()
            && !self.player_potential(Player::O).is_complete()
    }

    // Mutation.

    /// Changes the occupancy of the specified cell to X or O.
    pub const fn set_cell_occupied_by(&mut self, cell: SmallCell, occupant: Player) {
        self.0 |= (cell.mask() as u32) << Self::player_field_offset(occupant);
        self.0 &= !(cell.mask() as u32) << Self::player_field_offset(occupant.opp());
    }

    /// Changes the occupancy of the specified cell to X or O.
    ///
    /// This function requires that the specified cell was previously unoccupied.
    /// It is useful for high-performance game simulation where a move's
    /// legality is guaranteed.
    ///
    /// If the cell is already occupied:
    ///   - In debug builds, it will panic.
    ///   - In release builds, it will change the board state in unexpected ways.
    const fn set_cell_unchecked(&mut self, cell: SmallCell, occupant: Player) {
        debug_assert!(self.is_cell_unoccupied(cell));
        self.0 ^= (cell.mask() as u32) << Self::player_field_offset(occupant);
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
        let mut other_player_field = self.player_cells(player.opp());
        other_player_field.0 &= !occupied_cells.bits();

        *self = Self::from_player_fields_unchecked(player, occupied_cells, other_player_field)
    }

    // Converters.

    /// Returns a 3x3 matrix of the occupants of the board's cells: X, O, or [`None`].
    ///
    /// Indexed by row, then by column.
    pub const fn to_occupant_matrix(self) -> [[Option<Player>; 3]; 3] {
        let mut matrix = [[None; 3]; 3];
        let mut i = 0;
        while i < 9 {
            let cell = SmallCell::ALL[i];
            matrix[cell.row().value() as usize][cell.col().value() as usize] =
                self.cell_occupant(cell);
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

/// Index of a row or column on a big (9x9) board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BigIndex(u8);

impl BigIndex {
    // Constants, constructors, and transformers.

    /// Valid big indices inorder.
    pub const ALL: [Self; 9] = [
        BigIndex(0),
        BigIndex(1),
        BigIndex(2),
        BigIndex(3),
        BigIndex(4),
        BigIndex(5),
        BigIndex(6),
        BigIndex(7),
        BigIndex(8),
    ];

    /// Derive big board index from the index of the subboard and the
    /// index of the cell within the subboard.
    pub const fn from_small_indices(subboard_cell: SmallIndex, subcell: SmallIndex) -> Self {
        BigIndex(subboard_cell.0 * 3 + subcell.0)
    }

    /// Returns the index of the subboard of the big board.
    pub const fn subboard(self) -> SmallIndex {
        SmallIndex(self.0 / 3)
    }

    /// Returns the index of the cell within the subboard.
    pub const fn subcell(self) -> SmallIndex {
        SmallIndex(self.0 % 3)
    }

    /// Validates a row or column number (0-8).
    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 9 {
            Some(BigIndex(value))
        } else {
            None
        }
    }

    // Values and properties.

    pub const fn value(self) -> u8 {
        self.0
    }
}

/// Space on a big (9x9) board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BigCell(u8);

impl BigCell {
    // Constants, constructors, and transformers.

    /// All cells of a big board, in bitfield order,
    /// least significant to most significant.
    pub const ALL: [Self; 81] = {
        let mut arr = [Self(0); 81];
        let mut i = 0;
        while i < 81 {
            arr[i as usize] = Self(i);
            i += 1;
        }
        arr
    };

    /// Derive big board cell from the cell corresponding to the
    /// subboard and the cell within the subboard.
    pub const fn from_cells(subboard_cell: SmallCell, subcell: SmallCell) -> Self {
        BigCell(subboard_cell.0 * 9 + subcell.0)
    }

    /// Returns the cell with the given row and column index.
    pub const fn from_row_col(row: BigIndex, col: BigIndex) -> Self {
        let subboard = SmallCell::from_row_col(row.subboard(), col.subboard());
        let subcell = SmallCell::from_row_col(row.subcell(), col.subcell());
        BigCell::from_cells(subboard, subcell)
    }

    /// Returns the cell with the given row and column number.
    pub const fn try_from_row_col(row: u8, col: u8) -> Option<Self> {
        if row < 9 && col < 9 {
            Some(Self::from_row_col(BigIndex(row), BigIndex(col)))
        } else {
            None
        }
    }

    /// Returns the cell with the given bit offset in a [`BigField`].
    pub const fn try_from_offset(offset: u8) -> Option<Self> {
        if offset < 81 {
            Some(Self(offset))
        } else {
            None
        }
    }

    // Values and properties.

    /// The cell corresponding to the subboard this cell is in.
    pub const fn subboard(self) -> SmallCell {
        SmallCell(self.0 / 9)
    }

    /// Index of the cell's row.
    pub const fn row(self) -> BigIndex {
        BigIndex(self.subboard().row().0 * 3 + self.subcell().row().0)
    }

    /// The cell within the subboard this cell is in.
    pub const fn subcell(self) -> SmallCell {
        SmallCell(self.0 % 9)
    }

    /// Index of the cell's column.
    pub const fn col(self) -> BigIndex {
        BigIndex(self.subboard().col().0 * 3 + self.subcell().col().0)
    }

    /// Offset of this cell's bit in a [`BigField`].
    pub const fn offset(self) -> u8 {
        self.0
    }

    /// Bitmask for this cell in a [`BigField`].
    pub const fn mask(self) -> u128 {
        1 << self.0
    }

    // Converters.

    /// Returns a [`BigField`] with only the bit for this cell set.
    pub const fn to_field(self) -> BigField {
        BigField(self.mask())
    }
}

impl Debug for BigCell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let row = self.subboard().row().0 * 3 + self.subcell().row().0;
        let col = self.subboard().col().0 * 3 + self.subcell().col().0;
        write!(f, "r:{row} c:{col}")
    }
}

impl Display for BigCell {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let row = self.subboard().row().0 * 3 + self.subcell().row().0 + 1;
        let col = self.subboard().col().0 * 3 + self.subcell().col().0 + 1;
        write!(f, "row {row} col {col}")
    }
}

/// Set of cells on a big (9x9) board.
///
/// A field is represented using 81 packed bits. The internal
/// representation is 9 [`SmallField`] packed together. The
/// least significant 9 bits are the top-left subfield. Subfields
/// proceed by column, then by row.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BigField(u128);

impl BigField {
    // Constants, constructors, and transformers.

    /// Empty field; a set with no cells.
    pub const EMPTY: Self = BigField(0);

    const FILLED_BITS: u128 = (1 << 81) - 1;
    /// Filled field; a set with all cells on a big board.
    pub const FILLED: Self = Self(Self::FILLED_BITS);

    /// Interprets an 81-bit number as a field.
    ///
    /// This function only takes the lowest 81 bits.
    pub const fn from_bits(bits: u128) -> Self {
        Self(bits & Self::FILLED_BITS)
    }

    /// Returns a big field with one subfield set.
    pub const fn with_subfield(subfield_cell: SmallCell, subfield: SmallField) -> Self {
        let bits = (subfield.bits() as u128) << (subfield_cell.0 * 9);
        Self(bits)
    }

    /// Returns a big field with the given subfields, indexed by row then column.
    pub const fn from_subfield_matrix(subfields: [[SmallField; 3]; 3]) -> Self {
        let bits = subfields[0][0].0 as u128
            | (subfields[0][1].0 as u128) << 9
            | (subfields[0][2].0 as u128) << (9 * 2)
            | (subfields[1][0].0 as u128) << (9 * 3)
            | (subfields[1][1].0 as u128) << (9 * 4)
            | (subfields[1][2].0 as u128) << (9 * 5)
            | (subfields[2][0].0 as u128) << (9 * 6)
            | (subfields[2][1].0 as u128) << (9 * 7)
            | (subfields[2][2].0 as u128) << (9 * 8);
        Self(bits)
    }

    /// Constructs a field from a matrix of true/false values representing
    /// filled/unfilled state.
    ///
    /// Argument matrix is a 9x9 indexed by row then by column.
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

    /// Constructs a field from a matrix of true/false values representing
    /// filled/unfilled state.
    ///
    /// Argument is a 3x3 matrix of subboard 3x3 matrices, each
    /// indexed by row then by column.
    pub const fn from_nested_bool_matrices(states: [[[[bool; 3]; 3]; 3]; 3]) -> Self {
        let mut bits = 0u128;
        let mut board = 0;
        while board < 9 {
            let subfield = SmallField::from_bool_matrix(states[board / 3][board % 3]);
            bits |= (subfield.bits() as u128) << (board * 9);
            board += 1;
        }
        BigField(bits)
    }

    /// Constructs a field by checking a matrix of cell states
    /// for a target player (X or O).
    ///
    /// Argument matrix is a 9x9 indexed by row then by column.
    pub const fn from_occupant_matrix(occupants: [[Option<Player>; 9]; 9], check: Player) -> Self {
        let mut nested = [[[[None; 3]; 3]; 3]; 3];
        let mut row = 0;
        while row < 9 {
            let mut col = 0;
            while col < 9 {
                nested[row / 3][col / 3][row % 3][col % 3] = occupants[row][col];
                col += 1;
            }
            row += 1;
        }
        BigField::from_nested_occupant_matrices(nested, check)
    }

    /// Constructs a field by checking nested matrices of cell states
    /// for a target player (X or O).
    ///
    /// Argument is a 3x3 matrix of sub-board 3x3 matrices, each
    /// indexed by row then by column.
    pub const fn from_nested_occupant_matrices(
        occupants: [[[[Option<Player>; 3]; 3]; 3]; 3],
        check: Player,
    ) -> Self {
        let mut bits = 0u128;
        let mut board = 0;
        while board < 9 {
            let subfield = SmallField::from_occupant_matrix(occupants[board / 3][board % 3], check);
            bits |= (subfield.bits() as u128) << (board * 9);
            board += 1;
        }
        BigField(bits)
    }

    /// Returns this field with the set/unset cells swapped.
    pub const fn inverse(self) -> Self {
        Self::from_bits(!self.0)
    }

    /// Returns this field with only the specified subfield included.
    pub const fn select_subfield(self, subfield_cell: SmallCell) -> Self {
        let mask = (SmallField::FILLED_BITS as u128) << (subfield_cell.0 * 9);
        Self(self.0 & mask)
    }

    /// Returns this field with only the subfields set whose corresponding
    /// subfield cells are set in the mask.
    pub const fn mask_subfields(self, subfield_mask: SmallField) -> Self {
        let bits = self.0 & subfield_mask.expand().0;
        Self(bits)
    }

    /// Returns a new field with a transformation function
    /// applied to each subfield.
    pub fn map_subfields<F: FnMut(SmallField) -> SmallField>(self, mut f: F) -> Self {
        let mut mapped_field = Self::EMPTY;
        for subfield_cell in SmallCell::ALL {
            let subfield = self.subfield(subfield_cell);
            mapped_field.set_subfield(subfield_cell, f(subfield));
        }
        mapped_field
    }

    /// If this field is empty, instead returns the field
    /// returned by the provided function.
    pub fn or_else<F: FnMut() -> Self>(self, mut f: F) -> Self {
        if self.is_empty() { f() } else { self }
    }

    // Values and properties.

    /// The binary representation of the field.
    pub const fn bits(self) -> u128 {
        self.0
    }

    /// The number of cells set in the field.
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
    pub const fn is_cell_set(self, cell: BigCell) -> bool {
        self.0 & cell.mask() != 0
    }

    /// Returns [`true`] if all cells in `other` are present in `self`.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Returns the subfield corresponding to the specified cell.
    pub const fn subfield(self, subfield_cell: SmallCell) -> SmallField {
        let offset = subfield_cell.0 * 9;
        let bits = self.0 >> offset;
        SmallField::from_bits(bits as u16)
    }

    // Mutation.

    /// Changes the state of a cell in the field.
    pub const fn set_cell(&mut self, cell: BigCell, filled: bool) {
        if filled {
            self.0 |= cell.mask();
        } else {
            self.0 &= !cell.mask();
        }
    }

    /// Toggle the state of a cell in the field
    /// (set changes to unset and vice versa).
    pub const fn toggle_cell(&mut self, cell: BigCell) {
        self.0 ^= cell.mask();
    }

    /// Overwrites subfield corresponding to the specified cell.
    pub const fn set_subfield(&mut self, subfield_cell: SmallCell, subfield: SmallField) {
        let offset = subfield_cell.0 * 9;
        let subfield_mask = !((SmallField::FILLED_BITS as u128) << offset);
        let subfield_bits = (subfield.bits() as u128) << offset;
        self.0 &= subfield_mask;
        self.0 |= subfield_bits;
    }

    /// Empties subfield corresponding to the specified cell.
    pub const fn clear_subfield(&mut self, subfield_cell: SmallCell) {
        // TODO does compiler optimize away subfield_bits operations?
        self.set_subfield(subfield_cell, SmallField::EMPTY);
    }

    // Converters.

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Returned matrix is a 9x9 indexed by row then by column.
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
    /// indexed by row then by column.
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

    // TODO add a trait that is blanket implemented for functions
    // taking one argument and two arguments (two arguments implemented
    // below), see also BigBoard transformers.

    /// Run a function on each subfield in order.
    pub fn foreach_subfield<F: FnMut(SmallField, SmallCell)>(self, mut f: F) {
        for subfield_cell in SmallCell::ALL {
            let subfield = self.subfield(subfield_cell);
            f(subfield, subfield_cell);
        }
    }

    /// Runs a predicate on each subfield, returning a [`SmallField`] where
    /// the subfield cells for the subfields that pass the predicate are set
    /// and the rest are unset.
    pub fn filter_subfields<P: FnMut(SmallField, SmallCell) -> bool>(
        self,
        mut predicate: P,
    ) -> SmallField {
        let mut filter_field = SmallField::EMPTY;
        for subfield_cell in SmallCell::ALL {
            let subfield = self.subfield(subfield_cell);
            if predicate(subfield, subfield_cell) {
                filter_field.toggle_cell(subfield_cell);
            }
        }
        filter_field
    }

    // Misc.

    /// Sample a random set cell from this field.
    #[cfg(feature = "rand")]
    pub fn random(self) -> Option<BigCell> {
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

impl BitAnd<BigCell> for BigField {
    type Output = BigField;

    fn bitand(self, rhs: BigCell) -> Self::Output {
        self & rhs.to_field()
    }
}

impl BitOr for BigField {
    type Output = BigField;

    fn bitor(self, rhs: Self) -> Self::Output {
        BigField(self.0 | rhs.0)
    }
}

impl BitOr<BigCell> for BigField {
    type Output = BigField;

    fn bitor(self, rhs: BigCell) -> Self::Output {
        self | rhs.to_field()
    }
}

impl BitXor for BigField {
    type Output = BigField;

    fn bitxor(self, rhs: Self) -> Self::Output {
        BigField(self.0 ^ rhs.0)
    }
}

impl BitXor<BigCell> for BigField {
    type Output = BigField;

    fn bitxor(self, rhs: BigCell) -> Self::Output {
        self ^ rhs.to_field()
    }
}

impl Not for BigField {
    type Output = BigField;

    fn not(self) -> Self::Output {
        self.inverse()
    }
}

impl IntoIterator for BigField {
    type Item = BigCell;
    type IntoIter = BigFieldIter;

    fn into_iter(self) -> BigFieldIter {
        BigFieldIter(self.0)
    }
}

impl Debug for BigField {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for offset in 0..9 {
            let sub_board_index = SmallCell(offset);
            let sub_field = self.subfield(sub_board_index);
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
        for row in BigIndex::ALL {
            for col in BigIndex::ALL {
                let cell_index = BigCell::from_row_col(row, col);
                let symbol = if self.is_cell_set(cell_index) {
                    "1"
                } else {
                    "0"
                };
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
pub struct BigFieldIter(u128);

impl Iterator for BigFieldIter {
    type Item = BigCell;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit_index = self.0.trailing_zeros();
        // Clear the lowest set bit.
        self.0 &= self.0 - 1;
        Some(BigCell(bit_index as u8))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.0.count_ones() as usize;
        (len, Some(len))
    }
}

impl ExactSizeIterator for BigFieldIter {}

/// Error returned when the same bit is set
/// in the X and O field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BigOverlapError(pub BigField);

impl Display for BigOverlapError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "both x and o bits set for cells {:?}", self.0)
    }
}

impl Error for BigOverlapError {}

/// The state of a 9x9 ultimate tic-tac-toe board.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BigBoard {
    filled_subboards: SmallField,
    subboard_winners: SmallBoard,
    x_field: BigField,
    o_field: BigField,
}

impl BigBoard {
    // Constants, constructors, and transformers.

    /// Empty game board; all cells unoccupied.
    pub const EMPTY: Self = Self {
        filled_subboards: SmallField::EMPTY,
        subboard_winners: SmallBoard::EMPTY,
        x_field: BigField::EMPTY,
        o_field: BigField::EMPTY,
    };

    fn compute_results(&mut self) {
        self.subboard_winners = self.compress_subboards(|sb, _| sb.winner());
        self.filled_subboards = self.filter_subboards(|sb, _| sb.is_filled());
    }

    fn from_xo_fields_unchecked(x_field: BigField, o_field: BigField) -> Self {
        let mut board = Self {
            filled_subboards: SmallField::EMPTY,
            subboard_winners: SmallBoard::EMPTY,
            x_field,
            o_field,
        };
        board.compute_results();
        board
    }

    /// Creates a board from the X and O cells.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub fn try_from_xo_cells(
        x_cells: BigField,
        o_cells: BigField,
    ) -> Result<Self, BigOverlapError> {
        let overlap = x_cells.bits() & o_cells.bits();
        if overlap != 0 {
            return Err(BigOverlapError(BigField(overlap)));
        }

        Ok(Self::from_xo_fields_unchecked(x_cells, o_cells))
    }

    /// Creates a board from the X and O cells.
    ///
    /// Which field argument is which is controlled by the
    /// `player` argument.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). On error,
    /// the overlapping cells are returned in a field.
    pub fn try_from_player_cells(
        player_1: Player,
        player_1_cells: BigField,
        player_2_cells: BigField,
    ) -> Result<Self, BigOverlapError> {
        match player_1 {
            Player::X => Self::try_from_xo_cells(player_1_cells, player_2_cells),
            Player::O => Self::try_from_xo_cells(player_2_cells, player_1_cells),
        }
    }

    /// Constructs a board from a 9x9 matrix of cell states: X, O, or [`None`].
    ///
    /// Argument matrix is indexed by row then by column.
    pub fn from_occupant_matrix(occupants: [[Option<Player>; 9]; 9]) -> Self {
        let x_field = BigField::from_occupant_matrix(occupants, Player::X);
        let o_field = BigField::from_occupant_matrix(occupants, Player::O);
        Self::from_xo_fields_unchecked(x_field, o_field)
    }

    /// Constructs a board from a 3x3 matrix of 3x3 matrices
    /// of cell states: X, O, or [`None`].
    ///
    /// Each matrix is indexed by row then by column.
    pub fn from_nested_occupant_matrices(occupants: [[[[Option<Player>; 3]; 3]; 3]; 3]) -> Self {
        let x_field = BigField::from_nested_occupant_matrices(occupants, Player::X);
        let o_field = BigField::from_nested_occupant_matrices(occupants, Player::O);
        Self::from_xo_fields_unchecked(x_field, o_field)
    }

    // Values and properties.

    /// Returns a [`BigField`] of cells occupied by X.
    pub const fn x_cells(&self) -> BigField {
        self.x_field
    }

    /// Returns a [`BigField`] of cells occupied by O.
    pub const fn o_cells(&self) -> BigField {
        self.o_field
    }

    /// Returns a [`BigField`] of cells occupied by the specified player.
    pub const fn player_cells(&self, player: Player) -> BigField {
        match player {
            Player::X => self.x_field,
            Player::O => self.o_field,
        }
    }

    /// Returns a [`BigField`] of cells occupied by either player.
    pub const fn occupied_cells(self) -> BigField {
        let bits = self.x_field.0 | self.o_field.0;
        BigField(bits)
    }

    /// Returns a [`BigField`] of cells not occupied by either player. A more useful
    /// field is [`playable_cells`](Self::playable_cells).
    ///
    /// Subboards which have reached a result may have unoccupied cells.
    /// These cells are not playable.
    pub const fn unoccupied_cells(self) -> BigField {
        self.occupied_cells().inverse()
    }

    /// Returns [`true`] if the given cell is occupied by either player.
    pub const fn is_cell_occupied(self, cell: BigCell) -> bool {
        self.occupied_cells().is_cell_set(cell)
    }

    /// Returns [`true`] if the given cell is not occupied by either player.
    pub const fn is_cell_unoccupied(self, cell: BigCell) -> bool {
        !self.is_cell_occupied(cell)
    }

    /// Returns [`true`] if the given cell is occupied by the given player.
    pub const fn is_cell_occupied_by(self, cell: BigCell, player: Player) -> bool {
        self.player_cells(player).is_cell_set(cell)
    }

    /// Returns the state of a cell on the board: X, O, or [`None`].
    pub const fn cell_occupant(self, cell: BigCell) -> Option<Player> {
        if self.is_cell_occupied_by(cell, Player::X) {
            Some(Player::X)
        } else if self.is_cell_occupied_by(cell, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Returns [`true`] if no cell is occupied.
    pub const fn is_empty(self) -> bool {
        self.x_field.is_empty() && self.o_field.is_empty()
    }

    /// Returns [`true`] if every cell is occupied.
    pub const fn is_filled(self) -> bool {
        self.occupied_cells().is_filled()
    }

    /// Returns a subboard of the big board, corresponding to the
    /// specified cell of a small board.
    pub const fn subboard(self, subboard_cell: SmallCell) -> SmallBoard {
        let x_field = self.x_field.subfield(subboard_cell);
        let o_field = self.o_field.subfield(subboard_cell);
        SmallBoard::from_xo_fields_unchecked(x_field, o_field)
    }

    /// Returns the cells corresponding to subboards
    /// which are playable because they have unoccupied cells
    /// and a result has not been reached.
    pub const fn open_subboards(self) -> SmallField {
        self.closed_subboards().inverse()
    }

    /// Returns [`true`] if the subboard corresponding to
    /// the specified cell is playable because it has unoccupied
    /// cells and a result has not been reached.
    pub const fn is_subboard_open(self, subboard_cell: SmallCell) -> bool {
        !self.is_subboard_closed(subboard_cell)
    }

    /// Returns the cells corresponding to subboards
    /// which are not playable because they are completely occupied
    /// or a result has been reached.
    pub const fn closed_subboards(self) -> SmallField {
        let bits = self.filled_subboards.0 | self.subboard_winners.occupied_cells().0;
        SmallField(bits)
    }

    /// Returns [`true`] if the subboard corresponding to
    /// the specified cell is not playable because it is completely occupied
    /// or a result has been reached.
    pub const fn is_subboard_closed(self, subboard_cell: SmallCell) -> bool {
        self.is_subboard_filled(subboard_cell)
            || self.subboard_winners.is_cell_occupied(subboard_cell)
    }

    /// Returns the cells corresponding to subboards
    /// which are *completely filled*. A more useful
    /// field is [`closed_subboards`](Self::closed_subboards).
    pub const fn filled_subboards(self) -> SmallField {
        self.filled_subboards
    }

    /// Returns [`true`] if the subboard corresponding to
    /// the specified cell is *completely filled*. A more useful
    /// function is [`is_subboard_closed`](Self::is_subboard_closed).
    pub const fn is_subboard_filled(self, subboard_cell: SmallCell) -> bool {
        self.filled_subboards.is_cell_set(subboard_cell)
    }

    /// Returns the winners of the subboards structured
    /// as a [`SmallBoard`]. Cells in the small board
    /// correspond to subboards.
    ///
    /// Filled subboards correspond to empty cells
    /// in the returned board, and so are indistinguishable
    /// from open boards. See [`filled_subboards`]
    /// for the missing information.
    pub const fn subboard_winners(self) -> SmallBoard {
        self.subboard_winners
    }

    /// Returns the cells which it is legal for players
    /// to play in.
    ///
    /// These are the unoccupied cells in [open subboards](Self::open_subboards).
    pub const fn playable_cells(self) -> BigField {
        self.unoccupied_cells()
            .mask_subfields(self.open_subboards())
    }

    /// Returns [`true`] if the specified player has a win
    /// on the board.
    pub const fn is_player_winner(self, player: Player) -> bool {
        self.subboard_winners.is_player_winner(player)
    }

    /// If any player has a win on the board, returns
    /// the winning player. X is checked first. Returns [`None`] otherwise.
    pub const fn winner(self) -> Option<Player> {
        self.subboard_winners.winner()
    }

    /// Returns the cells corresponding to incomplete subboards
    /// which the specified player is capable of winning
    /// (see [`SmallBoard::player_can_win`]).
    pub fn player_winnable_subboards(self, player: Player) -> SmallField {
        self.filter_subboards(|sb, _| sb.player_can_win(player))
    }

    /// Returns subboards which are either won by the given
    /// player or the player is capable of winning.
    pub fn player_subboard_potential(self, player: Player) -> SmallField {
        self.subboard_winners.player_cells(player) | self.player_winnable_subboards(player)
    }

    /// Returns the cells corresponding to incomplete subboards
    /// which the specified player is capable of winning by playing
    /// a single cell (see [`SmallBoard::player_can_immediately_win`]).
    pub fn player_immediately_winnable_subboards(self, player: Player) -> SmallField {
        self.filter_subboards(|sb, _| sb.player_can_immediately_win(player))
    }

    /// Returns which subboards, when won by the given player,
    /// result in a winning game for that player. Includes only
    /// subboards the player can actually win.
    pub fn player_winning_subboards(self, player: Player) -> SmallField {
        // Subboards: if won, win the game.
        let winning_subboards = self
            .subboard_winners
            .player_cells(player)
            .completion_cells();
        // Subboards: can win. Includes only open subboards.
        let winnable_subboards = self.player_winnable_subboards(player);
        winning_subboards & winnable_subboards
    }

    /// Returns which cells on the board, when played,
    /// win their respective subboard for the given player.
    pub fn player_subboard_winning_cells(self, player: Player) -> BigField {
        self.map_subboards_to_fields(|subboard, subboard_cell| {
            if self.is_subboard_open(subboard_cell) {
                subboard.player_winning_cells(player)
            } else {
                SmallField::EMPTY
            }
        })
    }

    /// Returns which cells on the board, when player,
    /// immediately win the game for the given player.
    pub fn player_winning_cells(self, player: Player) -> BigField {
        self.player_subboard_winning_cells(player)
            .mask_subfields(self.player_winning_subboards(player))
    }

    /// Returns [`true`] if the specified player has the potential
    /// to win.
    pub fn player_can_win(self, player: Player) -> bool {
        self.player_subboard_potential(player).is_complete()
    }

    /// Returns [`true`] if the specified player has the potential
    /// to win by playing a single cell.
    pub fn player_can_immediately_win(self, player: Player) -> bool {
        !self.player_winning_cells(player).is_empty()
    }

    /// Returns [`true`] if it is impossible for either X or O to win.
    pub fn is_cat(self) -> bool {
        !self.player_can_win(Player::X) && !self.player_can_win(Player::O)
    }

    /// Returns the [playable cells](Self::playable_cells) which,
    /// when played, direct the opposing player to play in
    /// any of the specified subboards.
    pub fn directing_cells(self, subboards: SmallField) -> BigField {
        self.playable_cells() & subboards.replicate()
    }

    // Mutation.

    // Re-evaluate winner/filled state when a cell
    // is changed.
    const fn check_subboard(&mut self, subboard_cell: SmallCell) {
        let subboard = self.subboard(subboard_cell);

        // We cannot assume that the subboard previously had no
        // winner or was unfilled; a cell is possibly being emptied.
        let winner = subboard.winner();
        self.subboard_winners
            .set_cell_occupant(subboard_cell, winner);
        let is_filled = subboard.is_filled();
        self.filled_subboards.set_cell(subboard_cell, is_filled);
    }

    /// Changes the occupancy of the specified cell to X or O.
    pub const fn set_cell_occupied_by(&mut self, cell: BigCell, occupant: Player) {
        match occupant {
            Player::X => {
                self.x_field.set_cell(cell, true);
                self.o_field.set_cell(cell, false);
            }
            Player::O => {
                self.o_field.set_cell(cell, true);
                self.x_field.set_cell(cell, false);
            }
        }
        self.check_subboard(cell.subboard());
    }

    /// Changes the occupancy of the specified cell to X or O.
    ///
    /// This function requires that the specified cell was previously unoccupied.
    /// It is useful for high-performance game simulation where a move's
    /// legality is guaranteed.
    ///
    /// If the cell is already occupied:
    ///   - In debug builds, it will panic.
    ///   - In release builds, it will change the board state in unexpected ways.
    pub const fn set_cell_unchecked(&mut self, cell: BigCell, occupant: Player) {
        debug_assert!(self.is_cell_unoccupied(cell));
        match occupant {
            Player::X => self.x_field.toggle_cell(cell),
            Player::O => self.o_field.toggle_cell(cell),
        }
        let subboard_cell = cell.subboard();
        let subboard = self.subboard(subboard_cell);
        if subboard.is_filled() {
            self.filled_subboards.toggle_cell(subboard_cell);
        }
        if subboard.is_player_winner(occupant) {
            self.subboard_winners
                .set_cell_unchecked(subboard_cell, occupant);
        }
    }

    /// Clears X and O from occupying the specified cell.
    pub const fn clear_cell(&mut self, cell: BigCell) {
        self.x_field.set_cell(cell, false);
        self.o_field.set_cell(cell, false);
        self.check_subboard(cell.subboard());
    }

    /// Changes the occupancy of the specified cell to X, O, or [`None`].
    pub const fn set_cell_occupant(&mut self, cell: BigCell, occupant: Option<Player>) {
        if let Some(occupant) = occupant {
            self.set_cell_occupied_by(cell, occupant);
        } else {
            self.clear_cell(cell);
        }
    }

    /// Changes which cells are occupied by the X or O player.
    ///
    /// This function overrides cells which are already occupied.
    pub fn set_player_cells(&mut self, player: Player, occupied_cells: BigField) {
        match player {
            Player::X => {
                self.x_field.0 |= occupied_cells.0;
                self.o_field.0 &= !occupied_cells.0;
            }
            Player::O => {
                self.o_field.0 |= occupied_cells.0;
                self.x_field.0 &= !occupied_cells.0;
            }
        }
        self.compute_results();
    }

    /// Overwrites the subboard corresponding to the specified cell,
    /// adjusting results as appropriate.
    pub const fn set_subboard(&mut self, subboard_cell: SmallCell, subboard: SmallBoard) {
        self.x_field.set_subfield(subboard_cell, subboard.x_cells());
        self.o_field.set_subfield(subboard_cell, subboard.o_cells());
        self.check_subboard(subboard_cell);
    }

    /// Empties the subboard corresponding to the specified cell,
    /// adjusting results as appropriate.
    pub const fn clear_subboard(&mut self, subboard_cell: SmallCell) {
        self.x_field.clear_subfield(subboard_cell);
        self.o_field.clear_subfield(subboard_cell);
    }

    // Converters.

    /// Returns a 9x9 matrix of the occupants of the board's cells: X, O, or [`None`].
    ///
    /// Indexed by row, then by column.
    pub const fn to_occupant_matrix(self) -> [[Option<Player>; 9]; 9] {
        let mut matrix = [[None; 9]; 9];
        let mut i = 0;
        while i < 81 {
            let cell = BigCell::ALL[i];
            matrix[cell.row().value() as usize][cell.col().value() as usize] =
                self.cell_occupant(cell);
            i += 1;
        }
        matrix
    }

    /// Returns a 3x3 matrix of 3x3 subboard matrices of
    /// the occupants of the board's cells: X, O, or [`None`].
    ///
    /// Both matrices indexed by row, then by column.
    pub const fn to_nested_occupant_matrices(self) -> [[[[Option<Player>; 3]; 3]; 3]; 3] {
        let mut matrix = [[[[None; 3]; 3]; 3]; 3];
        let mut offset = 0;
        while offset < 9 {
            let subboard_cell = SmallCell(offset);
            matrix[subboard_cell.row().value() as usize][subboard_cell.col().value() as usize] =
                self.subboard(subboard_cell).to_occupant_matrix();
            offset += 1;
        }
        matrix
    }

    /// Runs a predicate on each subboard, returning a [`SmallField`] where
    /// the subboard cells for the subboard that pass the predicate are set
    /// and the rest are unset.
    pub fn filter_subboards<P: FnMut(SmallBoard, SmallCell) -> bool>(
        self,
        mut predicate: P,
    ) -> SmallField {
        let mut filter_field = SmallField::EMPTY;
        for subboard_cell in SmallCell::ALL {
            let subboard = self.subboard(subboard_cell);
            if predicate(subboard, subboard_cell) {
                filter_field.toggle_cell(subboard_cell);
            }
        }
        filter_field
    }

    /// Transforms each subboard, returning a single occupant
    /// (X, O, or [`None`]) for each subboard in a [`SmallBoard`].
    pub fn compress_subboards<F: FnMut(SmallBoard, SmallCell) -> Option<Player>>(
        self,
        mut f: F,
    ) -> SmallBoard {
        let mut compressed_board = SmallBoard::EMPTY;
        for subboard_cell in SmallCell::ALL {
            let subboard = self.subboard(subboard_cell);
            let occupant = f(subboard, subboard_cell);
            compressed_board.set_cell_occupant(subboard_cell, occupant);
        }
        compressed_board
    }

    /// Run a function on each subboard in order.
    pub fn foreach_subboard<F: FnMut(SmallBoard, SmallCell)>(self, mut f: F) {
        for subboard_cell in SmallCell::ALL {
            let subboard = self.subboard(subboard_cell);
            f(subboard, subboard_cell);
        }
    }

    /// Returns a [`BigField`] where a function is applied to each subboard
    /// that returns a [`SmallField`].
    pub fn map_subboards_to_fields<F: FnMut(SmallBoard, SmallCell) -> SmallField>(
        self,
        mut f: F,
    ) -> BigField {
        let mut mapped_field = BigField::EMPTY;
        for subboard_cell in SmallCell::ALL {
            let subboard = self.subboard(subboard_cell);
            mapped_field.set_subfield(subboard_cell, f(subboard, subboard_cell));
        }
        mapped_field
    }
}

impl Default for BigBoard {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Debug for BigBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for offset in 0..9 {
            let subboard_cell = SmallCell(offset);
            let subboard = self.subboard(subboard_cell);
            write!(f, "{subboard:?}")?;
            if offset != 8 {
                write!(f, " - ")?;
            }
        }
        Ok(())
    }
}

impl Display for BigBoard {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for row in BigIndex::ALL {
            for col in BigIndex::ALL {
                let cell = BigCell::from_row_col(row, col);
                match self.cell_occupant(cell) {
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

/// Error for a player attempting to play in a cell.
#[derive(Clone, Copy, Debug)]
pub enum PlayCellError {
    /// The specified cell is already occupied.
    Occupied(BigCell),
    /// The subboard that the cell is in is closed.
    /// It is either won or filled.
    Closed(SmallCell),
    /// The incorrect subboard was played.
    Subboard {
        /// The cell corresponding to the played subboard.
        played: SmallCell,
        /// The cell corresponding to the required subboard.
        required: SmallCell,
    },
}

impl Display for PlayCellError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            PlayCellError::Occupied(index) => write!(f, "cell {index:?} is occupied"),
            PlayCellError::Closed(index) => write!(f, "sub-board {index:?} is complete"),
            PlayCellError::Subboard { played, required } => {
                write!(f, "must play in sub-board {required:?}, not {played:?}")
            }
        }
    }
}

impl Error for PlayCellError {}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Game {
    board: BigBoard,
    pub turn: Player,
    required_subboard: Option<SmallCell>,
}

impl Game {
    // Constants, constructors, and transformers.

    pub const START: Self = Self {
        board: BigBoard::EMPTY,
        turn: Player::X,
        required_subboard: None,
    };

    // TODO new with state.

    // Values and properties.

    pub const fn board(&self) -> &BigBoard {
        &self.board
    }

    pub const fn required_subboard(&self) -> Option<SmallCell> {
        self.required_subboard
    }

    pub const fn winner(&self) -> Option<Player> {
        self.board.winner()
    }

    pub fn is_cat(&self) -> bool {
        self.board.is_cat()
    }

    pub fn is_game_over(&self) -> bool {
        self.winner().is_some() || self.is_cat()
    }

    /// Returns the cells in which the current
    /// player can legally play.
    ///
    /// If there is a required subboard, the
    /// cells are confined to that subboard. Otherwise,
    /// they are all playable cells.
    pub const fn legal_cells(&self) -> BigField {
        let playable = self.board.playable_cells();
        if let Some(subboard) = self.required_subboard {
            playable.select_subfield(subboard)
        } else {
            playable
        }
    }

    pub const fn is_cell_legal(&self, cell: BigCell) -> bool {
        if self.board.is_cell_occupied(cell) {
            return false;
        }
        if let Some(subboard) = self.required_subboard {
            cell.subboard().0 == subboard.0
        } else {
            true
        }
    }

    /// Determines cause of illegal cell.
    const fn play_cell_error(&self, cell: BigCell) -> PlayCellError {
        let played_subboard = cell.subboard();
        if let Some(required_subboard) = self.required_subboard
            && played_subboard.0 != required_subboard.0
        {
            PlayCellError::Subboard {
                played: played_subboard,
                required: required_subboard,
            }
        } else if self.board.is_subboard_closed(played_subboard) {
            PlayCellError::Closed(played_subboard)
        } else {
            PlayCellError::Occupied(cell)
        }
    }

    pub const fn check_cell_legal(&self, cell_index: BigCell) -> Result<(), PlayCellError> {
        if self.is_cell_legal(cell_index) {
            Ok(())
        } else {
            Err(self.play_cell_error(cell_index))
        }
    }

    // Mutation.

    // TODO more mutation in line with constructor todos.

    pub const fn next_turn(&mut self) {
        self.turn = self.turn.opp()
    }

    /// Fills a cell on the game board. Automatically adjust
    /// the next required sub-board and advances the turn.
    ///
    /// If the cell is illegal:
    ///   - In debug builds, it will panic.
    ///   - In release builds, it will change the game state in unexpected ways.
    pub const fn play_cell_unchecked(&mut self, cell: BigCell) {
        debug_assert!(self.is_cell_legal(cell));
        self.board.set_cell_unchecked(cell, self.turn);
        let next_subboard = cell.subcell();
        self.required_subboard = if self.board.is_subboard_open(next_subboard) {
            Some(next_subboard)
        } else {
            None
        };
        self.next_turn();
    }

    /// Fills a cell on the game board. Automatically adjust the next required sub-board.
    ///
    /// # Errors
    ///
    /// Returns an error if the move is invalid based on the cell being occupied or
    /// the cell not being in the required sub-board.
    pub const fn play_cell(&mut self, cell_index: BigCell) -> Result<(), PlayCellError> {
        if self.is_cell_legal(cell_index) {
            self.play_cell_unchecked(cell_index);
            return Ok(());
        }
        Err(self.play_cell_error(cell_index))
    }

    // Strategic fields.

    /// Returns the legal cells which, when played, direct
    /// the oppositing player to play in any of the
    /// specified subboards.
    pub fn directing_cells(self, subboards: SmallField) -> BigField {
        let playable = self.board.playable_cells();
        let legal: BigField;
        let directing: BigField;
        if let Some(subboard) = self.required_subboard {
            legal = playable.select_subfield(subboard);
            directing = BigField::with_subfield(subboard, subboards);
        } else {
            legal = playable;
            directing = subboards.replicate();
        }
        legal & directing
    }

    pub fn strategy(&self) -> StrategicFields<'_> {
        let strategy = if let Some(subboard) = self.required_subboard {
            Strategy::WithSubboard(StrategyWithSubboard::new(self, subboard))
        } else {
            Strategy::SansSubboard(StrategySansSubboard::new(self))
        };
        StrategicFields {
            game: self,
            strategy,
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::START
    }
}

impl Display for Game {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let required_row = self.required_subboard.map(|sb| sb.row().0);
        let required_col = self.required_subboard.map(|sb| sb.col().0);

        let horizontal_border = match required_col {
            /*         " . . .  . . .  . . . "*/
            Some(0) => ":::::::",
            Some(1) => "       :::::::",
            Some(2) => "              :::::::",
            _ => "",
        };

        for row in BigIndex::ALL {
            let is_block_start_row = row.0 == 0 || row.0 == 3 || row.0 == 6;
            let is_block_end_row = row.0 == 2 || row.0 == 5 || row.0 == 8;
            let is_border_row = Some(row.subboard().0) == required_row;

            // Pre-block border.
            if is_block_start_row {
                if is_border_row {
                    writeln!(f, "{horizontal_border}")?;
                } else {
                    writeln!(f)?;
                }
            }

            for col in BigIndex::ALL {
                let is_block_start_col = col.0 == 0 || col.0 == 3 || col.0 == 6;
                let is_block_end_col = col.0 == 2 || col.0 == 5 || col.0 == 8;
                let is_border_col = Some(col.subboard().0) == required_col;

                // Pre-block border.
                if is_block_start_col {
                    if is_border_col && is_border_row {
                        write!(f, ":")?;
                    } else {
                        write!(f, " ")?;
                    }
                }

                let cell = BigCell::from_row_col(row, col);
                let subboard_cell = cell.subboard();
                let subcell = cell.subcell();
                let subboard = self.board.subboard(subboard_cell);

                // If sub-board is complete, only one center symbol is drawn.
                // Otherwise, draw each cell in the sub-board.
                if let Some(winner) = subboard.winner() {
                    if subcell == SmallCell::CENTER {
                        write!(f, "{winner}")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else if subboard.is_filled() {
                    // Cat game.
                    if subcell == SmallCell::CENTER {
                        write!(f, "C")?;
                    } else {
                        write!(f, " ")?;
                    }
                } else {
                    if let Some(occupant) = subboard.cell_occupant(subcell) {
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

struct StrategySansSubboard {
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
            .mask_subfields(game.board.player_winning_subboards(game.turn))
    }

    fn game_blocking(&mut self, game: &Game) -> BigField {
        self.subboard_blocking(game)
            .mask_subfields(game.board.player_winning_subboards(game.turn.opp()))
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

struct StrategyWithSubboard {
    subboard_cell: SmallCell,
    subboard: SmallBoard,
    closed_subboards: Option<SmallField>,
    subboard_winning: Option<BigField>,
    opp_subboard_winning: Option<BigField>,
}

impl StrategyWithSubboard {
    fn new(game: &Game, subboard_cell: SmallCell) -> Self {
        Self {
            subboard_cell,
            subboard: game.board.subboard(subboard_cell),
            closed_subboards: None,
            subboard_winning: None,
            opp_subboard_winning: None,
        }
    }

    fn subboard_winning(&mut self, game: &Game) -> BigField {
        *self.subboard_winning.get_or_insert_with(|| {
            // Get subboard winning cells.
            let winning_cells = self.subboard.player_winning_cells(game.turn);
            // Set in big field.
            BigField::with_subfield(self.subboard_cell, winning_cells)
        })
    }

    fn subboard_blocking(&mut self, game: &Game) -> BigField {
        *self.opp_subboard_winning.get_or_insert_with(|| {
            // Get opponent's subboard winning cells.
            let winning_cells = self.subboard.player_winning_cells(game.turn.opp());
            // Set in big field.
            BigField::with_subfield(self.subboard_cell, winning_cells)
        })
    }

    fn game_winning(&mut self, game: &Game) -> BigField {
        // Suppose this subboard is won by the player to
        // determine if the board is game-winning.
        let mut subboard_winners = game.board.subboard_winners;
        subboard_winners.set_cell_occupied_by(self.subboard_cell, game.turn);
        if !subboard_winners.is_player_winner(game.turn) {
            // Subboard is not game-winning.
            // No cells in this subboard are game-winning.
            return BigField::EMPTY;
        }

        // Cells that win this subboard win the game.
        self.subboard_winning(game)
    }

    fn game_blocking(&mut self, game: &Game) -> BigField {
        let opp = game.turn.opp();
        // Suppose this subboard is won by the opponent to
        // determine if the board is game-winning for them.
        let mut subboard_winners = game.board.subboard_winners;
        subboard_winners.set_cell_occupied_by(self.subboard_cell, game.turn);
        if !subboard_winners.is_player_winner(opp) {
            // Subboard does not win game for opponent.
            // No cells in this subboard are game-blocking.
            return BigField::EMPTY;
        }

        // Cells that block this subboard block the game.
        self.subboard_blocking(game)
    }

    fn directing(&self, subboards: SmallField) -> BigField {
        let playable = self.subboard.unoccupied_cells() & subboards;
        BigField::with_subfield(self.subboard_cell, playable)
    }

    fn closed_subboards(&mut self, game: &Game) -> SmallField {
        *self
            .closed_subboards
            .get_or_insert_with(|| game.board.closed_subboards())
    }

    fn directing_closed_subboards(&mut self, game: &Game) -> BigField {
        let closed_subboards = self.closed_subboards(game);
        self.directing(closed_subboards)
    }

    fn iter_directing_subboards<F: FnMut(SmallBoard, SmallCell)>(
        &mut self,
        game: &Game,
        closed_subboards: &mut SmallField,
        mut f: F,
    ) {
        game.board.foreach_subboard(|mut subboard, subboard_cell| {
            if self.subboard.is_cell_occupied(subboard_cell) {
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
            f(subboard, subboard_cell);
        });
    }

    fn subboard_losing(&mut self, game: &Game) -> BigField {
        // Consider opponent-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards(game);
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if subboard.player_can_immediately_win(game.turn.opp()) {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return BigField::EMPTY;
        }
        BigField::with_subfield(self.subboard_cell, closed_subboards | winnable_subboards)
    }

    fn subboard_self_blocking(&mut self, game: &Game) -> BigField {
        // Consider self-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards(game);
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if subboard.player_can_immediately_win(game.turn) {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return BigField::EMPTY;
        }
        BigField::with_subfield(self.subboard_cell, closed_subboards | winnable_subboards)
    }

    fn game_losing(&mut self, game: &Game) -> BigField {
        let opp = game.turn.opp();
        let winning_subboards = game
            .board
            .subboard_winners
            .player_cells(opp)
            .completion_cells();
        // Consider opponent-winnable subboards and closed subboards
        // (allows opponent to play in any winnable subboard).
        // Manual computation is most efficient.
        let mut closed_subboards = self.closed_subboards(game);
        let mut winnable_subboards = SmallField::EMPTY;
        self.iter_directing_subboards(game, &mut closed_subboards, |subboard, subboard_cell| {
            if winning_subboards.is_cell_set(subboard_cell)
                && subboard.player_can_immediately_win(opp)
            {
                winnable_subboards.toggle_cell(subboard_cell);
            }
        });
        if winnable_subboards.is_empty() {
            return BigField::EMPTY;
        }
        BigField::with_subfield(self.subboard_cell, closed_subboards | winnable_subboards)
    }

    fn game_self_blocking(&mut self, game: &Game) -> BigField {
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
            return BigField::EMPTY;
        }
        BigField::with_subfield(self.subboard_cell, closed_subboards | winnable_subboards)
    }
}

enum Strategy {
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
/// Fields returned from strategy fields include only legal cells.s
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
            Strategy::WithSubboard(strat) => strat.subboard_winning(self.game),
            Strategy::SansSubboard(strat) => strat.subboard_winning(self.game),
        }
    }

    /// Returns the cells which, if played by the opponent,
    /// would win them a subboard.
    pub fn subboard_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.subboard_blocking(self.game),
            Strategy::SansSubboard(strat) => strat.subboard_blocking(self.game),
        }
    }

    /// Returns the cells which immediately win the game.
    pub fn game_winning(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.game_winning(self.game),
            Strategy::SansSubboard(strat) => strat.game_winning(self.game),
        }
    }

    /// Returns the cells which, if played by the opponent,
    /// would win them the game.
    pub fn game_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.game_blocking(self.game),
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
            Strategy::WithSubboard(strat) => strat.directing(subboards),
            Strategy::SansSubboard(strat) => strat.directing(subboards),
        }
    }

    /// Returns the cells which, if played, would direct the opponent to
    /// a closed subboard, allowing them to play anywhere.
    pub fn directing_closed_subboards(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.directing_closed_subboards(self.game),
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
            Strategy::WithSubboard(strat) => strat.subboard_losing(self.game),
            Strategy::SansSubboard(strat) => strat.subboard_losing(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can block a win in that subboard, or allow
    /// them to play anywhere when such subboards exist.
    pub fn subboard_self_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.subboard_self_blocking(self.game),
            Strategy::SansSubboard(strat) => strat.subboard_self_blocking(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can immediately win the game, or allow
    /// them to play anywhere when winning cells exist.
    pub fn game_losing(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.game_losing(self.game),
            Strategy::SansSubboard(strat) => strat.game_losing(self.game),
        }
    }

    /// Returns the cells which send the opponent to a subboard
    /// in which they can block a cell which would win
    /// this player the game, or allow them to
    /// play anywhere when such cells exist.
    pub fn game_self_blocking(&mut self) -> BigField {
        match &mut self.strategy {
            Strategy::WithSubboard(strat) => strat.game_self_blocking(self.game),
            Strategy::SansSubboard(strat) => strat.game_self_blocking(self.game),
        }
    }
}
