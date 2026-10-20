use super::*;

#[test]
fn line_index_out_of_range() {
    assert!(LineIndex::try_from_value(0).is_some());
    assert!(LineIndex::try_from_value(2).is_some());
    assert!(LineIndex::try_from_value(3).is_none());
}

#[test]
fn cell_index_offset_round_trip() {
    for offset in 0..9 {
        let Some(cell_index) = CellIndex::try_from_field_offset(offset) else {
            panic!("Valid cell index {offset} failed");
        };
        assert_eq!(cell_index.field_offset(), offset);
    }
}

#[test]
fn cell_index_row_col_round_trip() {
    for row in LineIndex::ALL {
        for col in LineIndex::ALL {
            let cell_index = CellIndex::from_row_col(row, col);
            assert_eq!(cell_index.row(), row);
            assert_eq!(cell_index.col(), col);
        }
    }
}

#[test]
fn cell_index_row_col_match_offset() {
    // Rows.
    assert_eq!(CellIndex(0).row(), LineIndex(0));
    assert_eq!(CellIndex(1).row(), LineIndex(0));
    assert_eq!(CellIndex(2).row(), LineIndex(0));
    assert_eq!(CellIndex(3).row(), LineIndex(1));
    assert_eq!(CellIndex(4).row(), LineIndex(1));
    assert_eq!(CellIndex(5).row(), LineIndex(1));
    assert_eq!(CellIndex(6).row(), LineIndex(2));
    assert_eq!(CellIndex(7).row(), LineIndex(2));
    assert_eq!(CellIndex(8).row(), LineIndex(2));

    // Cols.
    assert_eq!(CellIndex(0).col(), LineIndex(0));
    assert_eq!(CellIndex(1).col(), LineIndex(1));
    assert_eq!(CellIndex(2).col(), LineIndex(2));
    assert_eq!(CellIndex(3).col(), LineIndex(0));
    assert_eq!(CellIndex(4).col(), LineIndex(1));
    assert_eq!(CellIndex(5).col(), LineIndex(2));
    assert_eq!(CellIndex(6).col(), LineIndex(0));
    assert_eq!(CellIndex(7).col(), LineIndex(1));
    assert_eq!(CellIndex(8).col(), LineIndex(2));

    // Offsets.
    assert_eq!(
        CellIndex::from_row_col(LineIndex(0), LineIndex(0)).field_offset(),
        0
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(0), LineIndex(1)).field_offset(),
        1
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(0), LineIndex(2)).field_offset(),
        2
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(1), LineIndex(0)).field_offset(),
        3
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(1), LineIndex(1)).field_offset(),
        4
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(1), LineIndex(2)).field_offset(),
        5
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(2), LineIndex(0)).field_offset(),
        6
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(2), LineIndex(1)).field_offset(),
        7
    );
    assert_eq!(
        CellIndex::from_row_col(LineIndex(2), LineIndex(2)).field_offset(),
        8
    );
}

#[test]
fn cell_field_bools_round_trip() {
    for bits in 0..=CellField::FILLED_BITS {
        let matrix = CellField(bits).to_bool_matrix();
        let cell_field = CellField::from_bool_matrix(matrix);
        assert_eq!(cell_field, CellField(bits));
    }
}

#[test]
fn cell_field_bools_match_bits() {
    let cases = [
        (
            [
                [false, false, false],
                [false, false, false],
                [false, false, false],
            ],
            0,
        ),
        (
            [
                [true, false, false],
                [false, false, false],
                [false, false, false],
            ],
            1,
        ),
        (
            [
                [false, true, false],
                [false, false, false],
                [false, false, false],
            ],
            0b10,
        ),
        (
            [
                [false, false, true],
                [false, false, false],
                [false, false, false],
            ],
            0b100,
        ),
        (
            [
                [false, false, false],
                [false, true, false],
                [false, false, false],
            ],
            0b010_000,
        ),
        (
            [
                [true, false, false],
                [false, true, false],
                [false, false, true],
            ],
            0b100_010_001,
        ),
        (
            [
                [false, true, true],
                [false, true, false],
                [true, false, false],
            ],
            0b001_010_110,
        ),
        (
            [[true, true, true], [true, true, true], [true, true, true]],
            0b111_111_111,
        ),
    ];

    for (matrix, bits) in cases {
        let cell_field = CellField::from_bool_matrix(matrix);
        assert_eq!(cell_field, CellField(bits))
    }
}

#[test]
fn cell_field_players_match_bits() {
    // Test both players.
    let n = None;
    for player in Player::ALL {
        let p = Some(player);
        let o = Some(player.other());

        let cases = [
            // Corollary to bool matrices.
            ([[n, n, n], [n, n, n], [n, n, n]], 0),
            ([[p, n, n], [n, n, n], [n, n, n]], 1),
            ([[n, p, n], [n, n, n], [n, n, n]], 0b10),
            ([[n, n, p], [n, n, n], [n, n, n]], 0b100),
            ([[n, n, n], [n, p, n], [n, n, n]], 0b010_000),
            ([[p, n, n], [n, p, n], [n, n, p]], 0b100_010_001),
            ([[n, p, p], [n, p, n], [p, n, n]], 0b001_010_110),
            ([[p, p, p], [p, p, p], [p, p, p]], 0b111_111_111),
            // With other players.
            ([[p, o, p], [o, o, p], [p, o, o]], 0b001_100_101),
            ([[n, o, p], [n, n, p], [p, o, o]], 0b001_100_100),
            ([[o, n, o], [n, o, o], [n, o, o]], 0),
        ];

        for (matrix, bits) in cases {
            let cell_field = CellField::from_player_matrix(matrix, player);
            assert_eq!(cell_field, CellField(bits))
        }
    }
}

#[test]
fn cell_field_inverse_high_bits_unset() {
    for bits in 0..=CellField::FILLED_BITS {
        let inverse = CellField(bits).inverse();
        assert_eq!(inverse.bits() >> 9, 0);
    }
}

#[test]
fn cell_field_single_bit_offset() {
    let cases = [
        (0b000_000_001, 0),
        (0b000_000_010, 1),
        (0b000_000_100, 2),
        (0b000_001_000, 3),
        (0b000_010_000, 4),
        (0b000_100_000, 5),
        (0b001_000_000, 6),
        (0b010_000_000, 7),
        (0b100_000_000, 8),
    ];

    for (bits, offset) in cases {
        // Bit at offset is 1.
        let cell_field = CellField(bits);
        assert!(cell_field.cell(CellIndex(offset)));

        // All other bits are 0.
        for other_offset in 0..9 {
            if other_offset == offset {
                continue;
            }
            assert!(!cell_field.cell(CellIndex(other_offset)));
        }
    }
}

#[test]
fn cell_field_mixed_bits() {
    let cell_field = CellField(0b101_010_011);

    assert!(cell_field.cell(CellIndex(0)));
    assert!(cell_field.cell(CellIndex(1)));
    assert!(!cell_field.cell(CellIndex(2)));
    assert!(!cell_field.cell(CellIndex(3)));
    assert!(cell_field.cell(CellIndex(4)));
    assert!(!cell_field.cell(CellIndex(5)));
    assert!(cell_field.cell(CellIndex(6)));
    assert!(!cell_field.cell(CellIndex(7)));
    assert!(cell_field.cell(CellIndex(8)));
}

#[test]
fn cell_field_set() {
    for offset in 0..9 {
        let mut cell_field = CellField(0);
        let cell_index = CellIndex(offset);
        cell_field.set_cell(cell_index, true);
        assert!(cell_field.cell(cell_index));

        // Check other bits unchanged.
        for other_offset in 0..9 {
            if offset == other_offset {
                continue;
            }
            assert!(!cell_field.cell(CellIndex(other_offset)));
        }
    }
}

#[test]
fn cell_field_unset() {
    for offset in 0..9 {
        let mut cell_field = CellField(0b111_111_111);
        let cell_index = CellIndex(offset);
        cell_field.set_cell(cell_index, false);
        assert!(!cell_field.cell(cell_index));

        // Check other bits unchanged.
        for other_offset in 0..9 {
            if offset == other_offset {
                continue;
            }
            assert!(cell_field.cell(CellIndex(other_offset)));
        }
    }
}

#[test]
fn cell_field_toggle() {
    let cell_field = CellField(0b101_010_011);
    let inverse = cell_field.inverse();
    for offset in 0..9 {
        let mut cell_field = cell_field;
        let cell_index = CellIndex(offset);
        cell_field.toggle_cell(cell_index);
        assert_eq!(cell_field.cell(cell_index), inverse.cell(cell_index));
    }
}

#[test]
fn cell_field_complete() {
    for bits in 0..=CellField::FILLED_BITS {
        let cell_field = CellField(bits);

        // Test if is complete via brute force.
        // Assumption: CellField::LINES are correct.
        let is_complete = 'c: {
            for line in CellField::LINES {
                if cell_field.bits() & line.bits() == line.bits() {
                    break 'c true;
                }
            }

            false
        };

        assert_eq!(is_complete, cell_field.is_complete());
    }
}

#[test]
fn cell_field_winning_cells() {
    for bits in 0..=CellField::FILLED_BITS {
        let cell_field = CellField(bits);
        let winning_cells = cell_field.winning_cells();
        if cell_field.is_complete() {
            // ALL bits not in field should still say win.
            assert_eq!(winning_cells, cell_field.inverse());
        } else {
            for index in winning_cells {
                let mut winning_field = cell_field;
                winning_field.set_cell(index, true);
                assert!(winning_field.is_complete());
            }
            for index in winning_cells.inverse() {
                let mut losing_field = cell_field;
                losing_field.set_cell(index, true);
                assert!(!losing_field.is_complete());
            }
        }
    }
}
