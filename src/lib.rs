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
        const EDGE_MASK: u16 = 0b010_101_010;
        self.field_mask() & EDGE_MASK != 0
    }

    pub const fn is_corner(self) -> bool {
        const CORNER_MASK: u16 = 0b101_000_101;
        self.field_mask() & CORNER_MASK != 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Player {
    X,
    O,
}

impl Player {
    pub const fn other(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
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

    /// For each field, the spaces outside the field which
    /// would complete a line if added to it.
    const WINNING_MOVES_TABLE: [u16; Field::COUNT] = {
        let mut table = [0; Field::COUNT];
        let mut field_bits = Field::EMPTY.0;
        while field_bits <= Field::FILLED.0 {
            let mut moves = 0;
            let mut bit_index = 0;
            while bit_index < 9 {
                let mask = 1 << bit_index;
                if field_bits & mask == 0 && Field(field_bits | mask).is_complete() {
                    moves |= mask;
                }
                bit_index += 1;
            }
            table[field_bits as usize] = moves;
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
        while bit_index < 9 {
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
    pub const fn from_player_matrix(states: [[Option<Player>; 3]; 3], check: Player) -> Self {
        let check = check as u8;
        let mut bits = 0;
        let mut bit_index = 0;
        while bit_index < 9 {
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

    pub const fn inverse(self) -> Self {
        Field::from_bits(!self.0)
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

    pub const fn is_empty(self) -> bool {
        self.0 == Field::EMPTY.0
    }

    pub const fn is_filled(self) -> bool {
        self.0 == Field::FILLED.0
    }

    pub const fn filled_spaces(self) -> FieldSpaces {
        FieldSpaces(self.0)
    }

    pub const fn unfilled_spaces(self) -> FieldSpaces {
        FieldSpaces(self.inverse().0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FieldSpaces(u16);

impl FieldSpaces {
    /// Returns unconsumed spaces as a field.
    pub const fn to_field(self) -> Field {
        Field(self.0)
    }

    pub const fn contains(self, space: BoardSpace) -> bool {
        let mask = space.field_mask();
        self.0 & mask == mask
    }
}

impl Iterator for FieldSpaces {
    type Item = BoardSpace;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit_index = self.0.trailing_zeros();
        let space = BoardSpace(bit_index as u8);
        self.0 &= !space.field_mask();
        Some(space)
    }
}

/// The state of a simple tic-tac-toe sub-board.
///
/// Represented by 2 packed 9-bit fields.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SubBoard(u32);

impl SubBoard {
    pub(crate) const X_FIELD_OFFSET: u8 = 0;
    pub(crate) const O_FIELD_OFFSET: u8 = 9;

    pub const fn new() -> Self {
        SubBoard(0)
    }

    /// Create a sub-board from the X and O fields.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). Overlaps
    /// are returned in an error.
    pub const fn from_fields(x_field: Field, o_field: Field) -> Result<Self, FieldSpaces> {
        SubBoard::from_fields_variable_player(Player::X, x_field, o_field)
    }

    /// Create a sub-board from the X and O fields.
    ///
    /// The player argument controls which field argument
    /// belongs to which player.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). Overlaps
    /// are returned in an error.
    pub const fn from_fields_variable_player(
        player: Player,
        player_field: Field,
        other_player_field: Field,
    ) -> Result<Self, FieldSpaces> {
        // Enforce no overlap between player fields.
        let player_field_overlap = player_field.bits() & other_player_field.bits();
        if player_field_overlap != 0 {
            return Err(FieldSpaces(player_field_overlap));
        }

        Ok(SubBoard::from_fields_unchecked(
            player,
            player_field,
            other_player_field,
        ))
    }

    pub(crate) const fn from_fields_unchecked(
        player: Player,
        player_field: Field,
        other_player_field: Field,
    ) -> Self {
        let player_1_field_bits =
            (player_field.bits() as u32) << SubBoard::player_field_offset(player);
        let player_2_field_bits =
            (other_player_field.bits() as u32) << SubBoard::player_field_offset(player.other());

        SubBoard(player_1_field_bits | player_2_field_bits)
    }

    pub const fn from_player_matrix(states: [[Option<Player>; 3]; 3]) -> Self {
        let x_field = Field::from_player_matrix(states, Player::X);
        let o_field = Field::from_player_matrix(states, Player::O);
        SubBoard::from_fields_unchecked(Player::X, x_field, o_field)
    }

    pub(crate) const fn player_field_offset(player: Player) -> u8 {
        match player {
            Player::X => SubBoard::X_FIELD_OFFSET,
            Player::O => SubBoard::O_FIELD_OFFSET,
        }
    }

    pub const fn to_player_matrix(self) -> [[Option<Player>; 3]; 3] {
        let mut matrix = [[None; 3]; 3];
        let mut i = 0;
        while i < 9 {
            let space = BoardSpace::ALL[i];
            matrix[space.row().value() as usize][space.col().value() as usize] =
                self.space_player(space);
            i += 1;
        }
        matrix
    }

    pub const fn player_field(self, player: Player) -> Field {
        let bits = self.0 >> SubBoard::player_field_offset(player);
        Field::from_bits(bits as u16)
    }

    pub const fn filled_field(self) -> Field {
        let bits = self.player_field(Player::X).bits() | self.player_field(Player::O).bits();
        Field(bits)
    }

    pub const fn is_space_occupied(self, space: BoardSpace) -> bool {
        self.filled_field().space(space)
    }

    pub const fn is_space_empty(self, space: BoardSpace) -> bool {
        !self.is_space_occupied(space)
    }

    pub const fn is_space_occupied_by(self, space: BoardSpace, player: Player) -> bool {
        self.player_field(player).space(space)
    }

    pub const fn space_player(self, space: BoardSpace) -> Option<Player> {
        if self.is_space_occupied_by(space, Player::X) {
            Some(Player::X)
        } else if self.is_space_occupied_by(space, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Replace the bit field for the X or O player. Set bits in the
    /// provided field 0 out bits in the other player's field, since only
    /// one player can occupy each space.
    pub const fn set_player_field(&mut self, player: Player, field: Field) {
        // Zero bits in other player's field.
        let mut other_player_field = self.player_field(player.other());
        other_player_field.0 &= !field.bits();

        *self = SubBoard::from_fields_unchecked(player, field, other_player_field)
    }

    /// Mark a space as occupied by a certain player.
    pub const fn set_space_played(&mut self, space: BoardSpace, player: Player) {
        let space_mask = space.field_mask() as u32;
        let player_field_offset = SubBoard::player_field_offset(player);
        let other_player_field_offset = SubBoard::player_field_offset(player.other());
        self.0 |= space_mask << player_field_offset;
        self.0 &= !(space_mask << other_player_field_offset);
    }

    pub const fn set_space_empty(&mut self, space: BoardSpace) {
        let space_mask = space.field_mask() as u32;
        self.0 &=
            !(space_mask << SubBoard::X_FIELD_OFFSET | space_mask << SubBoard::O_FIELD_OFFSET);
    }

    pub const fn played_spaces(self, player: Player) -> FieldSpaces {
        self.player_field(player).filled_spaces()
    }

    pub const fn filled_spaces(self) -> FieldSpaces {
        self.filled_field().filled_spaces()
    }

    pub const fn unfilled_spaces(self) -> FieldSpaces {
        self.filled_field().unfilled_spaces()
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
    pub const fn potential_field(self, player: Player) -> Field {
        let field_bits =
            self.player_field(player).bits() | !self.player_field(player.other()).bits();
        Field::from_bits(field_bits)
    }

    pub const fn can_win(self, player: Player) -> bool {
        self.potential_field(player).is_complete()
    }

    /// Returns true if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces.
    pub const fn is_cat(self) -> bool {
        !self.can_win(Player::X) && !self.can_win(Player::O)
    }

    /// Return which spaces, when filled by the given player,
    /// result in a winning game.
    ///
    /// Note: if the game is already won, all spaces will be treated
    /// as a winning space.
    pub const fn winning_spaces(self, player: Player) -> FieldSpaces {
        let winning_moves = Field::WINNING_MOVES_TABLE[self.player_field(player).bits() as usize];
        FieldSpaces(winning_moves & !self.filled_field().bits())
    }
}

impl Default for SubBoard {
    fn default() -> Self {
        Self::new()
    }
}

/// The state of a game board representing the results
/// of 9 subboards.
///
/// Represented by 3 packed 9-bit fields. The third field
/// is the "filled" field, which is used to represent
/// cat game states for the ultimate tic-tac-toe board.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResultsBoard(u32);

impl ResultsBoard {
    pub(crate) const X_FIELD_OFFSET: u8 = 0;
    pub(crate) const O_FIELD_OFFSET: u8 = 9;
    pub(crate) const FILLED_FIELD_OFFSET: u8 = 18;

    pub const fn new() -> Self {
        ResultsBoard(0)
    }

    /// Create a game board from the three composite fields.
    ///
    /// Whether omitted or included, the filled field will
    /// automatically include the X field and the O field.
    /// Additional set bits in the filled field indicate
    /// blocked spaces or cat games on the large board.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). Overlaps
    /// are returned in an error.
    pub const fn from_fields(
        x_field: Field,
        o_field: Field,
        filled_field: Option<Field>,
    ) -> Result<Self, FieldSpaces> {
        ResultsBoard::from_fields_variable_player(Player::X, x_field, o_field, filled_field)
    }

    /// Create a game board from the three composite fields.
    ///
    /// Whether omitted or included, the filled field will
    /// automatically include the X field and the O field.
    /// Additional set bits in the filled field indicate
    /// blocked spaces or cat games on the large board.
    ///
    /// The player argument controls which field argument
    /// belongs to which player.
    ///
    /// # Errors
    ///
    /// The X field and the O field must have no overlap
    /// (only one player can occupy each space). Overlaps
    /// are returned in an error.
    pub const fn from_fields_variable_player(
        player: Player,
        player_field: Field,
        other_player_field: Field,
        filled_field: Option<Field>,
    ) -> Result<Self, FieldSpaces> {
        // Enforce no overlap between player fields.
        let player_field_overlap = player_field.bits() & other_player_field.bits();
        if player_field_overlap != 0 {
            return Err(FieldSpaces(player_field_overlap));
        }

        Ok(ResultsBoard::from_fields_unchecked(
            player,
            player_field,
            other_player_field,
            filled_field,
        ))
    }

    pub(crate) const fn from_fields_unchecked(
        player: Player,
        player_field: Field,
        other_player_field: Field,
        filled_field: Option<Field>,
    ) -> Self {
        let filled_field_bits = if let Some(field) = filled_field {
            field.bits()
        } else {
            0
        };
        let filled_field_bits =
            ((player_field.bits() | other_player_field.bits() | filled_field_bits) as u32)
                << ResultsBoard::FILLED_FIELD_OFFSET;
        let player_1_field_bits =
            (player_field.bits() as u32) << ResultsBoard::player_field_offset(player);
        let player_2_field_bits =
            (other_player_field.bits() as u32) << ResultsBoard::player_field_offset(player.other());

        ResultsBoard(filled_field_bits | player_1_field_bits | player_2_field_bits)
    }

    pub(crate) const fn player_field_offset(player: Player) -> u8 {
        match player {
            Player::X => ResultsBoard::X_FIELD_OFFSET,
            Player::O => ResultsBoard::O_FIELD_OFFSET,
        }
    }

    pub const fn player_field(self, player: Player) -> Field {
        let bits = self.0 >> ResultsBoard::player_field_offset(player);
        Field::from_bits(bits as u16)
    }

    pub const fn filled_field(self) -> Field {
        let bits = self.0 >> ResultsBoard::FILLED_FIELD_OFFSET;
        Field::from_bits(bits as u16)
    }

    pub const fn is_space_filled(self, space: BoardSpace) -> bool {
        self.filled_field().space(space)
    }

    pub const fn is_space_empty(self, space: BoardSpace) -> bool {
        !self.is_space_filled(space)
    }

    pub const fn is_space_occupied_by(self, space: BoardSpace, player: Player) -> bool {
        self.player_field(player).space(space)
    }

    /// Whether the space is occupied by either X or O.
    pub const fn is_space_occupied(self, space: BoardSpace) -> bool {
        self.is_space_occupied_by(space, Player::X) || self.is_space_occupied_by(space, Player::O)
    }

    /// Whether the space is filled without being occupied by a player.
    pub const fn is_space_blocked(self, space: BoardSpace) -> bool {
        self.is_space_filled(space) && !self.is_space_occupied(space)
    }

    pub const fn space_player(self, space: BoardSpace) -> Option<Player> {
        if self.is_space_occupied_by(space, Player::X) {
            Some(Player::X)
        } else if self.is_space_occupied_by(space, Player::O) {
            Some(Player::O)
        } else {
            None
        }
    }

    /// Replace the bit field for the X or O player. Set bits in the
    /// provided field 0 out bits in the other player's field, since only
    /// one player can occupy each space.
    pub const fn set_player_field(&mut self, player: Player, field: Field) {
        // Unfill current player's bits.
        let old_player_field = self.player_field(player);
        let filled_field_bits = self.filled_field().bits() & !old_player_field.bits();
        let filled_field = Field::from_bits(filled_field_bits);

        // Zero bits in other player's field.
        let mut other_player_field = self.player_field(player.other());
        other_player_field.0 &= !field.bits();

        *self = ResultsBoard::from_fields_unchecked(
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
    pub const fn set_filled_field(&mut self, field: Field) {
        *self = ResultsBoard::from_fields_unchecked(
            Player::X,
            self.player_field(Player::X),
            self.player_field(Player::O),
            Some(field),
        )
    }

    /// Mark a space as occupied by a certain player. Automatically marks the
    /// space as filled.
    pub const fn set_space_played(&mut self, space: BoardSpace, player: Player) {
        let space_mask = space.field_mask() as u32;
        let player_field_offset = ResultsBoard::player_field_offset(player);
        let other_player_field_offset = ResultsBoard::player_field_offset(player.other());
        self.0 |=
            (space_mask << player_field_offset) | (space_mask << ResultsBoard::FILLED_FIELD_OFFSET);
        self.0 &= !(space_mask << other_player_field_offset);
    }

    /// Mark a space as blocked if unfilled. No-op if space is already filled.
    pub const fn set_space_filled(&mut self, space: BoardSpace) {
        let space_mask = space.field_mask() as u32;
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    /// Mark a space as blocked and remove existing player pieces.
    pub const fn set_space_blocked(&mut self, space: BoardSpace) {
        let space_mask = space.field_mask() as u32;
        self.0 &= !(space_mask << ResultsBoard::X_FIELD_OFFSET
            | space_mask << ResultsBoard::O_FIELD_OFFSET);
        self.0 |= space_mask << ResultsBoard::FILLED_FIELD_OFFSET;
    }

    pub const fn set_space_empty(&mut self, space: BoardSpace) {
        let space_mask = space.field_mask() as u32;
        self.0 &= !(space_mask << ResultsBoard::X_FIELD_OFFSET
            | space_mask << ResultsBoard::O_FIELD_OFFSET
            | space_mask << ResultsBoard::FILLED_FIELD_OFFSET);
    }

    pub const fn played_spaces(self, player: Player) -> FieldSpaces {
        self.player_field(player).filled_spaces()
    }

    pub const fn filled_spaces(self) -> FieldSpaces {
        self.filled_field().filled_spaces()
    }

    pub const fn unfilled_spaces(self) -> FieldSpaces {
        self.filled_field().unfilled_spaces()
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
    pub const fn potential_field(self, player: Player) -> Field {
        let field_bits = self.player_field(player).bits() | !self.filled_field().bits();
        Field::from_bits(field_bits)
    }

    pub const fn can_win(self, player: Player) -> bool {
        self.potential_field(player).is_complete()
    }

    /// Returns true if it is impossible for either X or O to win. The board may
    /// still be playable if there are unfilled spaces.
    pub const fn is_cat(self) -> bool {
        !self.can_win(Player::X) && !self.can_win(Player::O)
    }

    /// Return which spaces, when filled by the given player,
    /// result in a winning game.
    ///
    /// Note: if the game is already won, all spaces will be treated
    /// as a winning space.
    pub const fn winning_spaces(self, player: Player) -> FieldSpaces {
        let winning_moves = Field::WINNING_MOVES_TABLE[self.player_field(player).bits() as usize];
        FieldSpaces(winning_moves & !self.filled_field().bits())
    }
}

impl Default for ResultsBoard {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GameBoardSpace(u8);

impl GameBoardSpace {
    pub const fn from_indices(sub_board_index: BoardSpace, sub_board_space: BoardSpace) -> Self {
        GameBoardSpace(sub_board_index.0 * 9 + sub_board_space.0)
    }

    pub const fn sub_board_index(self) -> BoardSpace {
        BoardSpace(self.0 / 9)
    }

    pub const fn sub_board_space(self) -> BoardSpace {
        BoardSpace(self.0 % 9)
    }

    pub(crate) const fn field_mask(self) -> u128 {
        1 << self.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GameBoard {
    results: ResultsBoard,
    x_field: u128,
    o_field: u128,
}

impl GameBoard {
    pub const fn new() -> Self {
        GameBoard {
            results: ResultsBoard::new(),
            x_field: 0,
            o_field: 0,
        }
    }

    /// Return the tic-tac-toe board representing the results
    /// of each of the subboards. This in turn can be used to
    /// determine the winner of the overall game.
    pub const fn results(&self) -> ResultsBoard {
        self.results
    }

    const fn sub_field_from_int(field: u128, board_space: BoardSpace) -> Field {
        Field::from_bits((field >> (board_space.bit_index() * 9)) as u16)
    }

    pub const fn sub_field(&self, player: Player, sub_board_index: BoardSpace) -> Field {
        match player {
            Player::X => GameBoard::sub_field_from_int(self.x_field, sub_board_index),
            Player::O => GameBoard::sub_field_from_int(self.o_field, sub_board_index),
        }
    }

    const fn set_int_sub_field(field: &mut u128, sub_board_index: BoardSpace, sub_field: Field) {
        let offset = sub_board_index.bit_index() * 9;
        let sub_field_mask = !((Field::FILLED.bits() as u128) << offset);
        let sub_field_bits = (sub_field.bits() as u128) << offset;
        *field &= sub_field_mask;
        *field |= sub_field_bits;
    }

    pub const fn sub_board(&self, sub_board_index: BoardSpace) -> SubBoard {
        let x_field = self.sub_field(Player::X, sub_board_index);
        let o_field = self.sub_field(Player::O, sub_board_index);
        SubBoard::from_fields_unchecked(Player::X, x_field, o_field)
    }

    const fn update_sub_board_result(&mut self, sub_board_index: BoardSpace, sub_board: SubBoard) {
        match sub_board.winner() {
            Some(player) => self.results.set_space_played(sub_board_index, player),
            None if sub_board.is_filled() => self.results.set_space_blocked(sub_board_index),
            _ => self.results.set_space_empty(sub_board_index),
        }
    }

    pub const fn set_sub_board(&mut self, sub_board_index: BoardSpace, sub_board: SubBoard) {
        let x_field = sub_board.player_field(Player::X);
        let o_field = sub_board.player_field(Player::O);
        GameBoard::set_int_sub_field(&mut self.x_field, sub_board_index, x_field);
        GameBoard::set_int_sub_field(&mut self.o_field, sub_board_index, o_field);
        self.update_sub_board_result(sub_board_index, sub_board);
    }

    pub const fn set_space_played(&mut self, space: GameBoardSpace, player: Player) {
        let sub_board_index = space.sub_board_index();
        let sub_board_space = space.sub_board_space();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.set_space_played(sub_board_space, player);
        self.set_sub_board(sub_board_index, sub_board);
    }

    /// Assumes the space is empty and the sub-board is open.
    pub(crate) const fn set_space_played_unchecked(
        &mut self,
        space: GameBoardSpace,
        player: Player,
    ) {
        let field_mask = space.field_mask();
        match player {
            Player::X => self.x_field |= field_mask,
            Player::O => self.o_field |= field_mask,
        }
        let sub_board_index = space.sub_board_index();
        let sub_board = self.sub_board(sub_board_index);
        if sub_board.is_winner(player) {
            self.results.set_space_played(sub_board_index, player);
        } else if sub_board.is_filled() {
            self.results.set_space_blocked(sub_board_index);
        }
    }

    pub const fn set_space_empty(&mut self, space: GameBoardSpace) {
        let sub_board_index = space.sub_board_index();
        let sub_board_space = space.sub_board_space();
        let mut sub_board = self.sub_board(sub_board_index);
        sub_board.set_space_empty(sub_board_space);
        self.set_sub_board(sub_board_space, sub_board);
    }

    /// Return an iterator of the indices of all sub-boards with empty
    /// spaces, along with the empty spaces in each.
    ///
    /// This includes spaces on sub boards which have been completed,
    /// which are not playable under standard rules.
    pub fn empty_spaces(&self) -> impl Iterator<Item = (BoardSpace, FieldSpaces)> {
        // TODO improve with bit sets
        BoardSpace::ALL.iter().filter_map(|sub_board_index| {
            let sub_board = self.sub_board(*sub_board_index);
            if sub_board.is_filled() {
                None
            } else {
                Some((*sub_board_index, sub_board.unfilled_spaces()))
            }
        })
    }

    /// Return an iterator of the indices of all incomplete sub-boards,
    /// along with the empty spaces in each.
    ///
    /// This is an iterator of all playable spaces, assuming the player may play anywhere.
    pub fn playable_spaces(&self) -> impl Iterator<Item = (BoardSpace, FieldSpaces)> {
        // TODO improve with bit sets
        self.results().unfilled_spaces().map(|sub_board_index| {
            let sub_board = self.sub_board(sub_board_index);
            (sub_board_index, sub_board.unfilled_spaces())
        })
    }
}

impl Default for GameBoard {
    fn default() -> Self {
        Self::new()
    }
}

/// Set of flags for each of 81 game board spaces.
pub struct GameBoardSpaces(u128);

impl GameBoardSpaces {
    pub const fn contains(self, space: GameBoardSpace) -> bool {
        let mask = space.field_mask();
        self.0 & mask == mask
    }
}

impl Iterator for GameBoardSpaces {
    type Item = GameBoardSpace;

    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let bit_index = self.0.trailing_zeros();
        let space = GameBoardSpace(bit_index as u8);
        self.0 &= !space.field_mask();
        Some(space)
    }
}
