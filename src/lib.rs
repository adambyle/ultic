/// A row or column index (0-2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct BoardIndex(u8);

impl BoardIndex {
    pub const MIN: Self = BoardIndex(0);
    pub const CENTER: Self = BoardIndex(1);
    pub const MAX: Self = BoardIndex(2);

    pub const ALL: [Self; 3] = [BoardIndex(0), BoardIndex(1), BoardIndex(2)];

    pub const fn try_from_value(value: u8) -> Option<Self> {
        if value < 3 {
            Some(BoardIndex(value))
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
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BoardSpace(u8);

impl BoardSpace {
    pub const CENTER: Self = BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::CENTER);
    pub const CORNERS: [Self; 4] = [
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::MAX),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::MAX),
    ];
    pub const EDGES: [Self; 4] = [
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::CENTER),
        BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::MAX),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::CENTER),
    ];

    pub const ALL: [Self; 9] = [
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::CENTER),
        BoardSpace::from_indices(BoardIndex::MIN, BoardIndex::MAX),
        BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::CENTER),
        BoardSpace::from_indices(BoardIndex::CENTER, BoardIndex::MAX),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::MIN),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::CENTER),
        BoardSpace::from_indices(BoardIndex::MAX, BoardIndex::MAX),
    ];

    pub const fn from_indices(row: BoardIndex, col: BoardIndex) -> Self {
        BoardSpace(3 * row.value() + col.value())
    }

    pub const fn try_from_bit_index(bit_index: u8) -> Option<Self> {
        if bit_index < 9 {
            Some(BoardSpace(bit_index))
        } else {
            None
        }
    }

    /// The index of this space in a bitfield (lower index = lower significance).
    pub const fn bit_index(self) -> u8 {
        self.0
    }

    pub(crate) const fn field_mask(self) -> u16 {
        1 << self.bit_index()
    }

    pub const fn row(self) -> BoardIndex {
        BoardIndex(self.0 / 3)
    }

    pub const fn col(self) -> BoardIndex {
        BoardIndex(self.0 % 3)
    }

    /// Whether the space is on the outside of the board (includes corners).
    pub const fn is_outer(self) -> bool {
        self.0 != BoardSpace::CENTER.0
    }

    /// Whether the space is in the center of one of the board's edges (excludes corners).
    pub const fn is_edge(self) -> bool {
        let mut i = 0;
        while i < BoardSpace::EDGES.len() {
            if self.0 == BoardSpace::EDGES[i].0 {
                return true;
            }
            i += 1;
        }
        false
    }

    pub const fn is_corner(self) -> bool {
        let mut i = 0;
        while i < BoardSpace::CORNERS.len() {
            if self.0 == BoardSpace::CORNERS[i].0 {
                return true;
            }
            i += 1;
        }
        false
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Player {
    X = 1,
    O = 2,
}

/// 9-bit representation of player-agnostic board state
/// (1=filled, 0=unfilled).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Field(u16);

impl Field {
    pub const EMPTY: Self = Field(0b000_000_000);
    pub const FILLED: Self = Field(0b111_111_111);

    pub const LINES: [Self; 8] = [
        Field(0b000_000_111), // rows
        Field(0b000_111_000),
        Field(0b111_000_000),
        Field(0b001_001_001), // cols
        Field(0b010_010_010),
        Field(0b100_100_100),
        Field(0b100_010_001), // diagonals
        Field(0b001_010_100),
    ];

    const COUNT: usize = 2usize.pow(9);

    const COMPLETE_TABLE: [bool; Field::COUNT] = {
        let mut table = [false; Field::COUNT];
        let mut field_bits = Field::EMPTY.0;
        while field_bits <= Field::FILLED.0 {
            let field = Field(field_bits);
            table[field_bits as usize] = field.manual_check_is_complete();
            field_bits += 1;
        }
        table
    };

    pub const fn from_bits(bits: u16) -> Self {
        Field(bits & Field::FILLED.0)
    }

    /// Matrix of true/false values representing filled/unfilled state.
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_bool_matrix(states: [[bool; 3]; 3]) -> Self {
        let mut bits = 0;
        let mut bit_index = 0;
        while bit_index <= 9 {
            let space = BoardSpace::try_from_bit_index(bit_index).unwrap();
            let bit = states[space.row().value() as usize][space.col().value() as usize] as u16;
            bits |= bit << bit_index;
            bit_index += 1;
        }
        Field(bits)
    }

    /// Construct a field by checking a matrix of space states
    /// for a target space state (usually X or O).
    ///
    /// Argument matrix is ordered by row then by column.
    pub const fn from_space_state_matrix(states: [[Option<Player>; 3]; 3], check: Player) -> Self {
        let check = check as u8;
        let mut bits = 0;
        let mut bit_index = 0;
        while bit_index <= 9 {
            let space = BoardSpace::ALL[bit_index];
            let state = states[space.row().value() as usize][space.col().value() as usize];
            if let Some(state) = state
                && state as u8 == check
            {
                bits |= 1 << bit_index;
            }
            bit_index += 1;
        }
        Field(bits)
    }

    const fn manual_check_is_complete(self) -> bool {
        let mut i = 0;
        while i < Field::LINES.len() {
            let line_bits = Field::LINES[i].0;
            if self.0 & line_bits == line_bits {
                return true;
            }
            i += 1;
        }
        false
    }

    pub const fn space(self, board_space: BoardSpace) -> bool {
        self.0 & board_space.field_mask() != 0
    }

    pub const fn set_space(&mut self, board_space: BoardSpace, filled: bool) {
        if filled {
            self.0 |= board_space.field_mask();
        } else {
            self.0 &= !board_space.field_mask();
        }
    }

    pub const fn toggle_space(&mut self, board_space: BoardSpace) {
        self.0 ^= board_space.field_mask();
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
        Field::COMPLETE_TABLE[self.0 as usize]
    }
}

/// The state of a single tic-tac-toe game board.
///
/// Represented by 3 packed fields. The third field
/// is the "filled" field, which is used to represent
/// cat game states for the ultimate tic-tac-toe board.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GameBoard(u32);

impl GameBoard {
    pub const fn new() -> Self {
        GameBoard(0)
    }
}

impl Default for GameBoard {
    fn default() -> Self {
        Self::new()
    }
}
