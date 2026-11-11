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
    for player in Player::EACH {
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
        assert!(cell_field.is_set(CellIndex(offset)));

        // All other bits are 0.
        for other_offset in 0..9 {
            if other_offset == offset {
                continue;
            }
            assert!(!cell_field.is_set(CellIndex(other_offset)));
        }
    }
}

#[test]
fn cell_field_mixed_bits() {
    let cell_field = CellField(0b101_010_011);

    assert!(cell_field.is_set(CellIndex(0)));
    assert!(cell_field.is_set(CellIndex(1)));
    assert!(!cell_field.is_set(CellIndex(2)));
    assert!(!cell_field.is_set(CellIndex(3)));
    assert!(cell_field.is_set(CellIndex(4)));
    assert!(!cell_field.is_set(CellIndex(5)));
    assert!(cell_field.is_set(CellIndex(6)));
    assert!(!cell_field.is_set(CellIndex(7)));
    assert!(cell_field.is_set(CellIndex(8)));
}

#[test]
fn cell_field_set() {
    for offset in 0..9 {
        let mut cell_field = CellField(0);
        let cell_index = CellIndex(offset);
        cell_field.set(cell_index, true);
        assert!(cell_field.is_set(cell_index));

        // Check other bits unchanged.
        for other_offset in 0..9 {
            if offset == other_offset {
                continue;
            }
            assert!(!cell_field.is_set(CellIndex(other_offset)));
        }
    }
}

#[test]
fn cell_field_unset() {
    for offset in 0..9 {
        let mut cell_field = CellField(0b111_111_111);
        let cell_index = CellIndex(offset);
        cell_field.set(cell_index, false);
        assert!(!cell_field.is_set(cell_index));

        // Check other bits unchanged.
        for other_offset in 0..9 {
            if offset == other_offset {
                continue;
            }
            assert!(cell_field.is_set(CellIndex(other_offset)));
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
        cell_field.toggle(cell_index);
        assert_eq!(cell_field.is_set(cell_index), inverse.is_set(cell_index));
    }
}

#[test]
fn cell_field_complete() {
    for bits in 0..=CellField::FILLED_BITS {
        let cell_field = CellField(bits);

        // Test if is complete via brute force.
        // Assumption: CellField::LINES are correct.
        let is_complete = 'c: {
            for line in CellField::COMPLETIONS {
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
                winning_field.set(index, true);
                assert!(winning_field.is_complete());
            }
            for index in winning_cells.inverse() {
                let mut losing_field = cell_field;
                losing_field.set(index, true);
                assert!(!losing_field.is_complete());
            }
        }
    }
}

#[test]
fn sub_board_xo_fields_round_trip() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Bit overlap invalid.
            if x_bits & o_bits != 0 {
                continue;
            }

            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let sub_board = SubBoard::from_xo_fields_unchecked(x_field, o_field);
            assert_eq!(sub_board.x_field(), x_field);
            assert_eq!(sub_board.o_field(), o_field);
        }
    }
}

#[test]
fn sub_board_player_fields_eq_xo_fields() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Bit overlap invalid.
            if x_bits & o_bits != 0 {
                continue;
            }

            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);

            assert_eq!(
                SubBoard::from_xo_fields_unchecked(x_field, o_field),
                SubBoard::from_player_fields_unchecked(Player::X, x_field, o_field)
            );
            assert_eq!(
                SubBoard::from_xo_fields_unchecked(x_field, o_field),
                SubBoard::from_player_fields_unchecked(Player::O, o_field, x_field)
            );
        }
    }
}

#[test]
fn sub_board_reject_overlapping_fields() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let result_xo = SubBoard::try_from_xo_fields(x_field, o_field);
            let result_px = SubBoard::try_from_player_fields(Player::X, x_field, o_field);
            let result_po = SubBoard::try_from_player_fields(Player::O, o_field, x_field);

            if x_bits & o_bits == 0 {
                // No overlap; ok.
                assert!(result_xo.is_ok());
                assert!(result_px.is_ok());
                assert!(result_po.is_ok());
            } else {
                // Overlap; err.
                assert!(result_xo.is_err());
                assert!(result_px.is_err());
                assert!(result_po.is_err());
            }
        }
    }
}

#[test]
fn sub_board_reject_invalid_bits() {
    for bits in 0..(1 << 18) {
        // Only condition for valid sub-board bits:
        // X and O field bits cannot overlap.
        let x_bits = bits & 0b111_111_111;
        let o_bits = bits >> 9;
        let result = SubBoard::try_from_bits(bits);

        let overlap = x_bits & o_bits;
        if let Ok(sub_board) = result {
            assert_eq!(overlap, 0);
            assert_eq!(sub_board.x_field().0, x_bits as u16);
            assert_eq!(sub_board.o_field().0, o_bits as u16);
        } else {
            assert_ne!(overlap, 0);
        }
    }
}

#[test]
fn sub_board_player_matrix_round_trip() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            let player_matrix = sub_board.to_player_matrix();
            let from_matrix = SubBoard::from_player_matrix(player_matrix);
            assert_eq!(sub_board, from_matrix);
        }
    }
}

#[test]
fn sub_board_player_matrix_from_bits() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            // Correctness of these functions verified in another test.
            let player_matrix = sub_board.to_player_matrix();
            let x_bool_matrix = x_field.to_bool_matrix();
            let o_bool_matrix = o_field.to_bool_matrix();

            // Compare player matrix to bool matrices.
            for row in 0..3 {
                for col in 0..3 {
                    let x = x_bool_matrix[row][col];
                    let o = o_bool_matrix[row][col];
                    let p = player_matrix[row][col];
                    match p {
                        None => assert!(!x && !o),
                        Some(Player::X) => assert!(x && !o),
                        Some(Player::O) => assert!(!x && o),
                    }
                }
            }
        }
    }
}

#[test]
fn sub_board_variable_player_field() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            assert_eq!(sub_board.player_field(Player::X), x_field);
            assert_eq!(sub_board.player_field(Player::O), o_field);
        }
    }
}

#[test]
fn sub_board_filled_cells() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            let filled_bits = x_bits | o_bits;
            assert_eq!(sub_board.filled_cells().0, filled_bits);
        }
    }
}

#[test]
fn sub_board_unfilled_cells() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            let unfilled_bits = !(x_bits | o_bits) & CellField::FILLED_BITS;
            assert_eq!(sub_board.unfilled_cells().0, unfilled_bits);
        }
    }
}

#[test]
fn sub_board_cell_occupancy() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            for offset in 0..9 {
                // Manual offset/mask check.
                let cell_index = CellIndex(offset);
                let mask = 1 << offset;
                let is_x = x_bits & mask != 0;
                let is_o = o_bits & mask != 0;

                if is_x {
                    assert!(sub_board.is_cell_occupied(cell_index));
                    assert!(!sub_board.is_cell_empty(cell_index));
                    assert!(sub_board.is_cell_occupied_by(cell_index, Player::X));
                    assert!(!sub_board.is_cell_occupied_by(cell_index, Player::O));
                    assert!(sub_board.cell_player(cell_index) == Some(Player::X));
                } else if is_o {
                    assert!(sub_board.is_cell_occupied(cell_index));
                    assert!(!sub_board.is_cell_empty(cell_index));
                    assert!(!sub_board.is_cell_occupied_by(cell_index, Player::X));
                    assert!(sub_board.is_cell_occupied_by(cell_index, Player::O));
                    assert!(sub_board.cell_player(cell_index) == Some(Player::O));
                } else {
                    assert!(!sub_board.is_cell_occupied(cell_index));
                    assert!(sub_board.is_cell_empty(cell_index));
                    assert!(!sub_board.is_cell_occupied_by(cell_index, Player::X));
                    assert!(!sub_board.is_cell_occupied_by(cell_index, Player::O));
                    assert!(sub_board.cell_player(cell_index).is_none());
                }
            }
        }
    }
}

#[test]
fn sub_board_set_field() {
    for field_bits in 0..=CellField::FILLED_BITS {
        for player in Player::EACH {
            let field = CellField(field_bits);

            // Completely zero out other field.
            let mut sub_board =
                SubBoard::from_player_fields_unchecked(player, field, CellField::EMPTY);
            sub_board.set_player_field(player.other(), field);
            assert_eq!(sub_board.player_field(player), CellField::EMPTY);
            assert_eq!(sub_board.player_field(player.other()), field);
            assert_eq!(sub_board.filled_cells(), field);

            // Zero out part of other field.
            let mut sub_board =
                SubBoard::from_player_fields_unchecked(player, CellField::FILLED, CellField::EMPTY);
            sub_board.set_player_field(player.other(), field);
            assert_eq!(sub_board.player_field(player), field.inverse());
            assert_eq!(sub_board.player_field(player.other()), field);
            assert_eq!(sub_board.filled_cells(), CellField::FILLED);

            // Complementary fields create filled sub board.
            let mut sub_board =
                SubBoard::from_player_fields_unchecked(player, field, CellField::EMPTY);
            sub_board.set_player_field(player.other(), field.inverse());
            assert_eq!(sub_board.player_field(player), field);
            assert_eq!(sub_board.player_field(player.other()), field.inverse());
            assert_eq!(sub_board.filled_cells(), CellField::FILLED);
        }
    }
}

#[test]
fn sub_board_set_cell_played() {
    todo!();
}

#[test]
fn sub_board_set_cell_empty() {
    todo!();
}

#[test]
fn sub_board_is_filled() {
    for x_bits in 0..=CellField::FILLED_BITS {
        for o_bits in 0..=CellField::FILLED_BITS {
            // Only valid boards tested.
            let x_field = CellField(x_bits);
            let o_field = CellField(o_bits);
            let Ok(sub_board) = SubBoard::try_from_xo_fields(x_field, o_field) else {
                continue;
            };

            if x_bits | o_bits == 0b111_111_111 {
                assert!(sub_board.is_filled());
                assert!(!sub_board.is_empty());
            } else if x_bits | o_bits == 0 {
                assert!(!sub_board.is_filled());
                assert!(sub_board.is_empty());
            } else {
                assert!(!sub_board.is_filled());
                assert!(!sub_board.is_empty());
            }
        }
    }
}
