mod small_field {
    use crate::*;

    const COMPLETE_FIELDS: [SmallField; 10] = [
        SmallField::FILLED,
        SmallField(0b111_111_000),
        SmallField(0b101_010_101),
        SmallField(0b111_010_010),
        SmallField(0b001_001_111),
        SmallField(0b100_110_111),
        SmallField(0b011_011_011),
        SmallField(0b111_000_001),
        SmallField(0b010_111_010),
        SmallField(0b110_010_011),
    ];

    const INCOMPLETE_FIELDS: [SmallField; 10] = [
        SmallField::EMPTY,
        SmallField(0b000_000_001),
        SmallField(0b110_110_000),
        SmallField(0b101_000_101),
        SmallField(0b101_101_010),
        SmallField(0b010_101_010),
        SmallField(0b001_001_010),
        SmallField(0b100_010_100),
        SmallField(0b110_000_011),
        SmallField(0b011_000_110),
    ];

    const T: bool = true;
    const F: bool = false;
    const X: Option<Player> = Some(Player::X);
    const O: Option<Player> = Some(Player::O);
    const N: Option<Player> = None;

    // Matrices matching SmallField::COMPLETIONS, indexed by row then column.
    const COMPLETION_BOOLS: [[[bool; 3]; 3]; 8] = [
        [[T, T, T], [F, F, F], [F, F, F]],
        [[F, F, F], [T, T, T], [F, F, F]],
        [[F, F, F], [F, F, F], [T, T, T]],
        [[T, F, F], [T, F, F], [T, F, F]],
        [[F, T, F], [F, T, F], [F, T, F]],
        [[F, F, T], [F, F, T], [F, F, T]],
        [[T, F, F], [F, T, F], [F, F, T]],
        [[F, F, T], [F, T, F], [T, F, F]],
    ];

    // Matrices matching COMPLETE_FIELDS, indexed by row then column.
    const COMPLETE_FIELD_BOOLS: [[[bool; 3]; 3]; 10] = [
        [[T, T, T], [T, T, T], [T, T, T]],
        [[F, F, F], [T, T, T], [T, T, T]],
        [[T, F, T], [F, T, F], [T, F, T]],
        [[F, T, F], [F, T, F], [T, T, T]],
        [[T, T, T], [T, F, F], [T, F, F]],
        [[T, T, T], [F, T, T], [F, F, T]],
        [[T, T, F], [T, T, F], [T, T, F]],
        [[T, F, F], [F, F, F], [T, T, T]],
        [[F, T, F], [T, T, T], [F, T, F]],
        [[T, T, F], [F, T, F], [F, T, T]],
    ];

    // Matrices matching INCOMPLETE_FIELDS, indexed by row then column.
    const INCOMPLETE_FIELD_BOOLS: [[[bool; 3]; 3]; 10] = [
        [[F, F, F], [F, F, F], [F, F, F]],
        [[T, F, F], [F, F, F], [F, F, F]],
        [[F, F, F], [F, T, T], [F, T, T]],
        [[T, F, T], [F, F, F], [T, F, T]],
        [[F, T, F], [T, F, T], [T, F, T]],
        [[F, T, F], [T, F, T], [F, T, F]],
        [[F, T, F], [T, F, F], [T, F, F]],
        [[F, F, T], [F, T, F], [F, F, T]],
        [[T, T, F], [F, F, F], [F, T, T]],
        [[F, T, T], [F, F, F], [T, T, F]],
    ];

    // Occupants matching SmallField::COMPLETIONS.
    // Indexed by row then column. Field cells are X. The other cells are
    // all unoccupied (1-1 with the field), all O, or a mix of both
    // (the latter two are often impossible states).
    const COMPLETION_XS: [[[Option<Player>; 3]; 3]; 8] = [
        [[X, X, X], [N, N, N], [N, N, N]],
        [[O, O, O], [X, X, X], [O, O, O]],
        [[O, N, O], [N, O, N], [X, X, X]],
        [[X, N, N], [X, N, N], [X, N, N]],
        [[O, X, O], [O, X, O], [O, X, O]],
        [[N, O, X], [N, O, X], [N, O, X]],
        [[X, N, N], [N, X, N], [N, N, X]],
        [[O, O, X], [O, X, O], [X, O, O]],
    ];

    // Occupants matching COMPLETE_FIELDS.
    // Indexed by row then column. Field cells are X. The other cells are
    // all unoccupied (1-1 with the field), all O, or a mix of both
    // (the latter two are often impossible states).
    const COMPLETE_FIELD_XS: [[[Option<Player>; 3]; 3]; 10] = [
        [[X, X, X], [X, X, X], [X, X, X]],
        [[O, O, O], [X, X, X], [X, X, X]],
        [[X, O, X], [N, X, O], [X, N, X]],
        [[N, X, N], [N, X, N], [X, X, X]],
        [[X, X, X], [X, O, O], [X, O, O]],
        [[X, X, X], [N, X, X], [O, N, X]],
        [[X, X, N], [X, X, N], [X, X, N]],
        [[X, O, O], [O, O, O], [X, X, X]],
        [[O, X, N], [X, X, X], [O, X, N]],
        [[X, X, N], [N, X, N], [N, X, X]],
    ];

    // Occupants matching INCOMPLETE_FIELDS.
    // Indexed by row then column. Field cells are X. The other cells are
    // all unoccupied (1-1 with the field), all O, or a mix of both
    // (the latter two are often impossible states).
    const INCOMPLETE_FIELD_XS: [[[Option<Player>; 3]; 3]; 10] = [
        [[N, N, N], [N, N, N], [N, N, N]],
        [[X, O, O], [O, O, O], [O, O, O]],
        [[O, N, O], [N, X, X], [O, X, X]],
        [[X, N, X], [N, N, N], [X, N, X]],
        [[O, X, O], [X, O, X], [X, O, X]],
        [[N, X, O], [X, N, X], [O, X, N]],
        [[N, X, N], [X, N, N], [X, N, N]],
        [[O, O, X], [O, X, O], [O, O, X]],
        [[X, X, O], [N, O, N], [O, X, X]],
        [[N, X, X], [N, N, N], [X, X, N]],
    ];

    // Occupants matching SmallField::COMPLETIONS.
    // Indexed by row then column. Field cells are O. The other cells are
    // all unoccupied (1-1 with the field), all X, or a mix of both
    // (the latter two are often impossible states).
    const COMPLETION_OS: [[[Option<Player>; 3]; 3]; 8] = [
        [[O, O, O], [X, X, X], [X, X, X]],
        [[N, X, N], [O, O, O], [X, N, X]],
        [[N, N, N], [N, N, N], [O, O, O]],
        [[O, X, X], [O, X, X], [O, X, X]],
        [[X, O, N], [X, O, N], [X, O, N]],
        [[N, N, O], [N, N, O], [N, N, O]],
        [[O, X, X], [X, O, X], [X, X, O]],
        [[N, X, O], [N, O, X], [O, N, X]],
    ];

    // Occupants matching COMPLETE_FIELDS.
    // Indexed by row then column. Field cells are O. The other cells are
    // all unoccupied (1-1 with the field), all X, or a mix of both
    // (the latter two are often impossible states).
    const COMPLETE_FIELD_OS: [[[Option<Player>; 3]; 3]; 10] = [
        [[O, O, O], [O, O, O], [O, O, O]],
        [[N, X, N], [O, O, O], [O, O, O]],
        [[O, N, O], [N, O, N], [O, N, O]],
        [[X, O, X], [X, O, X], [O, O, O]],
        [[O, O, O], [O, X, N], [O, X, N]],
        [[O, O, O], [N, O, O], [N, N, O]],
        [[O, O, X], [O, O, X], [O, O, X]],
        [[O, N, X], [N, X, N], [O, O, O]],
        [[N, O, N], [O, O, O], [N, O, N]],
        [[O, O, X], [X, O, X], [X, O, O]],
    ];

    // Occupants matching INCOMPLETE_FIELDS.
    // Indexed by row then column. Field cells are O. The other cells are
    // all unoccupied (1-1 with the field), all X, or a mix of both
    // (the latter two are often impossible states).
    const INCOMPLETE_FIELD_OS: [[[Option<Player>; 3]; 3]; 10] = [
        [[X, X, X], [X, X, X], [X, X, X]],
        [[O, N, X], [N, X, N], [X, N, X]],
        [[N, N, N], [N, O, O], [N, O, O]],
        [[O, X, O], [X, X, X], [O, X, O]],
        [[X, O, N], [O, X, O], [O, N, O]],
        [[N, O, N], [O, N, O], [N, O, N]],
        [[X, O, X], [O, X, X], [O, X, X]],
        [[N, X, O], [N, O, X], [N, X, O]],
        [[O, O, N], [N, N, N], [N, O, O]],
        [[X, O, O], [X, X, X], [O, O, X]],
    ];

    #[test]
    fn test_expanded_cell_eq_field() {
        for cell in SmallCell::ALL {
            assert_eq!(cell.to_expanded_field(), cell.to_field().expand())
        }
    }

    #[test]
    fn test_replicated_cell_eq_field() {
        for cell in SmallCell::ALL {
            assert_eq!(cell.to_replicated_field(), cell.to_field().replicate())
        }
    }

    #[test]
    fn test_bool_matrices() {
        let fields = SmallField::COMPLETIONS
            .into_iter()
            .chain(COMPLETE_FIELDS)
            .chain(INCOMPLETE_FIELDS);
        let matrices = COMPLETION_BOOLS
            .into_iter()
            .chain(COMPLETE_FIELD_BOOLS)
            .chain(INCOMPLETE_FIELD_BOOLS);
        for (field, matrix) in fields.zip(matrices) {
            assert_eq!(field, SmallField::from_bool_matrix(matrix));
            assert_eq!(field.to_bool_matrix(), matrix);
        }
    }

    #[test]
    fn test_occupant_matrices() {
        let fields = SmallField::COMPLETIONS
            .into_iter()
            .chain(COMPLETE_FIELDS)
            .chain(INCOMPLETE_FIELDS);
        let x_matrices = COMPLETION_XS
            .into_iter()
            .chain(COMPLETE_FIELD_XS)
            .chain(INCOMPLETE_FIELD_XS);
        let o_matrices = COMPLETION_OS
            .into_iter()
            .chain(COMPLETE_FIELD_OS)
            .chain(INCOMPLETE_FIELD_OS);
        for (field, matrix) in fields.clone().zip(x_matrices) {
            assert_eq!(field, SmallField::from_occupant_matrix(matrix, Player::X));
        }
        for (field, matrix) in fields.zip(o_matrices) {
            assert_eq!(field, SmallField::from_occupant_matrix(matrix, Player::O));
        }
    }

    #[test]
    fn test_is_complete() {
        for field in SmallField::COMPLETIONS.into_iter().chain(COMPLETE_FIELDS) {
            assert!(field.is_complete())
        }
        for field in INCOMPLETE_FIELDS {
            assert!(!field.is_complete())
        }
    }

    #[test]
    fn test_completion_cells() {
        for field in SmallField::all() {
            if field.is_complete() {
                assert!(field.completion_cells().is_empty());
                continue;
            }

            let completion_cells = field.completion_cells();
            // Completion cells should complete field.
            for cell in completion_cells {
                let mut with_cell_set = field;
                with_cell_set.toggle_cell(cell);
                assert!(
                    with_cell_set.is_complete(),
                    "completions = {completion_cells:?}\n\
                        field = {field:?}\ncell = {cell:?}"
                );
            }
            // Non-completion cells should not complete field.
            for cell in !completion_cells {
                if field.is_cell_set(cell) {
                    continue;
                }
                let mut with_cell_set = field;
                with_cell_set.toggle_cell(cell);
                assert!(
                    !with_cell_set.is_complete(),
                    "completions = {completion_cells:?}\n\
                        field = {field:?}\ncell = {cell:?}"
                );
            }
        }
    }

    #[test]
    fn test_expand() {
        for field in SmallField::all() {
            let expanded = field.expand();
            expanded.foreach_subfield(|sf, sc| {
                if field.is_cell_set(sc) {
                    assert!(sf.is_filled(), "subfield {sc:?} should be filled")
                } else {
                    assert!(sf.is_empty(), "subfield {sc:?} should be empty");
                }
            });
        }
    }

    #[test]
    fn test_replicate() {
        for field in SmallField::all() {
            let replicated = field.replicate();
            replicated.foreach_subfield(|sf, sc| assert_eq!(sf, field, "subfield {sc:?}"));
        }
    }
}

mod small_board {
    use crate::*;

    #[test]
    fn test_from_fields() {
        for x_cells in SmallField::all() {
            for o_cells in SmallField::all() {
                let result = SmallBoard::try_from_xo_cells(x_cells, o_cells);
                if x_cells.overlaps(o_cells) {
                    assert!(result.is_err());
                    assert_eq!(result.unwrap_err().0, x_cells & o_cells);
                } else {
                    let board = result.unwrap();
                    assert_eq!(board.x_cells(), x_cells);
                    assert_eq!(board.o_cells(), o_cells);
                }
            }
        }
    }

    #[test]
    fn test_matrix() {
        for board in SmallBoard::all() {
            let matrix = board.to_occupant_matrix();
            assert_eq!(board, SmallBoard::from_occupant_matrix(matrix));
            assert_eq!(
                board.x_cells(),
                SmallField::from_occupant_matrix(matrix, Player::X)
            );
            assert_eq!(
                board.o_cells(),
                SmallField::from_occupant_matrix(matrix, Player::O)
            );
        }
    }

    #[test]
    fn test_occupancy() {
        for board in SmallBoard::all() {
            let occupied = board.occupied_cells();

            // Basic occupancy operations for redundancy.
            assert_eq!(occupied, board.x_cells() | board.o_cells());
            assert!(occupied.contains(board.x_cells()));
            assert!(occupied.contains(board.o_cells()));
            for cell in occupied {
                assert!(board.is_cell_occupied(cell));
            }
            for cell in !occupied {
                assert!(board.is_cell_unoccupied(cell));
            }

            // Player occupancy matches basic occupancy.
            for cell in SmallCell::ALL {
                let occupant = board.cell_occupant(cell);
                if let Some(occupant) = occupant {
                    assert!(board.is_cell_occupied(cell));
                    assert!(board.is_cell_occupied_by(cell, occupant));
                    assert!(!board.is_cell_occupied_by(cell, !occupant));
                } else {
                    assert!(board.is_cell_unoccupied(cell));
                    assert!(!board.is_cell_occupied_by(cell, Player::X));
                    assert!(!board.is_cell_occupied_by(cell, Player::O));
                }
            }
        }
    }

    #[test]
    fn test_winner() {
        // Redundancy tests.
        for board in SmallBoard::all() {
            if let Some(winner) = board.winner() {
                assert!(board.player_cells(winner).is_complete());
                assert!(board.is_player_winner(winner));

                // Other player's state is irrelevant. Multiple
                // players can be winner on ill-formed boards.
            } else {
                assert!(!board.player_cells(Player::X).is_complete());
                assert!(!board.player_cells(Player::O).is_complete());
                assert!(!board.is_player_winner(Player::X));
                assert!(!board.is_player_winner(Player::O));
            }
        }
    }

    #[test]
    fn test_player_winning_cells() {
        for board in SmallBoard::all() {
            if board.winner().is_some() {
                assert!(board.player_winning_cells(Player::X).is_empty());
                assert!(board.player_winning_cells(Player::O).is_empty());
                continue;
            }

            for player in Player::EACH {
                let winning_cells = board.player_winning_cells(player);
                for cell in winning_cells {
                    let mut with_cell_occ = board;
                    with_cell_occ.set_cell_occupied_by(cell, player);
                    assert!(
                        with_cell_occ.is_player_winner(player),
                        "board = {board:?}\nwinning cell = {cell:?}"
                    );
                }
                for cell in !winning_cells & board.unoccupied_cells() {
                    let mut with_cell_occ = board;
                    with_cell_occ.set_cell_occupied_by(cell, player);
                    assert!(
                        !with_cell_occ.is_player_winner(player),
                        "board = {board:?}\nnon-winning cell = {cell:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn test_cat() {
        // Redundancy test.
        for board in SmallBoard::all() {
            if board.winner().is_some() {
                continue;
            }
            let x_winnable = board.player_can_win(Player::X);
            let o_winnable = board.player_can_win(Player::O);
            if x_winnable || o_winnable {
                assert!(
                    !board.is_cat(),
                    "x can win: {x_winnable}\no can win: {o_winnable}\nboard = {board:?}"
                );
            } else {
                assert!(
                    board.is_cat(),
                    "x can win: {x_winnable}\no can win: {o_winnable}\nboard = {board:?}"
                );
            }
        }
    }

    #[test]
    fn test_change_cell() {
        // Brute force correctness using matrices.
        for board in SmallBoard::all() {
            let matrix = board.to_occupant_matrix();
            for cell in SmallCell::ALL {
                let mut matrix_with_change = matrix;
                matrix_with_change[cell.row().0 as usize][cell.col().0 as usize] = Some(Player::X);
                let mut board_with_change = board;
                board_with_change.set_cell_occupied_by(cell, Player::X);
                assert_eq!(
                    board_with_change.cell_occupant(cell),
                    Some(Player::X),
                    "board = {board:?}\nchanged = {board_with_change:?}\ncell = {cell:?}"
                );
                assert_eq!(
                    board_with_change.to_occupant_matrix(),
                    matrix_with_change,
                    "matrix = {matrix:?}\ncell = {cell:?}"
                );

                let mut matrix_with_change = matrix;
                matrix_with_change[cell.row().0 as usize][cell.col().0 as usize] = Some(Player::O);
                let mut board_with_change = board;
                board_with_change.set_cell_occupied_by(cell, Player::O);
                assert_eq!(
                    board_with_change.cell_occupant(cell),
                    Some(Player::O),
                    "board = {board:?}\nchanged = {board_with_change:?}\ncell = {cell:?}"
                );
                assert_eq!(
                    board_with_change.to_occupant_matrix(),
                    matrix_with_change,
                    "matrix = {matrix:?}\ncell = {cell:?}"
                );

                let mut matrix_with_change = matrix;
                matrix_with_change[cell.row().0 as usize][cell.col().0 as usize] = None;
                let mut board_with_change = board;
                board_with_change.clear_cell(cell);
                assert_eq!(
                    board_with_change.cell_occupant(cell),
                    None,
                    "board = {board:?}\nchanged = {board_with_change:?}\ncell = {cell:?}"
                );
                assert_eq!(
                    board_with_change.to_occupant_matrix(),
                    matrix_with_change,
                    "matrix = {matrix:?}\ncell = {cell:?}"
                );
            }
        }
    }

    #[test]
    #[ignore = "slow brute-force test"]
    fn slow_test_set_field() {
        // Brute force correctness using matrices.
        for board in SmallBoard::all() {
            for field in SmallField::all() {
                for player in Player::EACH {
                    let opp = !player;
                    let mut board_with_field = board;
                    board_with_field.set_player_cells(player, field);
                    assert_eq!(board_with_field.player_cells(player), field);
                    assert!(!board_with_field.player_cells(opp).overlaps(field));
                }
            }
        }
    }
}

mod big_field {
    use crate::*;

    #[test]
    fn test_subfield_matrix() {
        let mut subfields = [[SmallField::EMPTY; 3]; 3];
        for cell in SmallCell::ALL {
            subfields[cell.row().0 as usize][cell.col().0 as usize] = cell.to_field();
        }
        let field = BigField::from_subfield_matrix(subfields);
        field.foreach_subfield(|sf, sc| {
            assert_eq!(sc.to_field(), sf);
        });
        assert_eq!(field.to_subfield_matrix(), subfields);
    }

    #[test]
    fn test_bool_matrix() {
        const F: bool = false;
        const T: bool = true;
        const MATRIX: [[bool; 9]; 9] = [
            [T, F, F, F, T, F, F, F, T],
            [F, F, F, F, F, F, F, F, F],
            [F, F, F, F, F, F, F, F, F],
            [F, F, F, F, F, F, F, F, F],
            [T, F, F, F, T, F, F, F, T],
            [F, F, F, F, F, F, F, F, F],
            [F, F, F, F, F, F, F, F, F],
            [F, F, F, F, F, F, F, F, F],
            [T, F, F, F, T, F, F, F, T],
        ];
        let field = BigField::from_bool_matrix(MATRIX);
        field.foreach_subfield(|sf, sc| {
            assert_eq!(sc.to_field(), sf);
        });
        assert_eq!(field.to_bool_matrix(), MATRIX);
    }

    #[test]
    fn test_nested_bool_matrices() {
        let mut matrix = [[[[false; 3]; 3]; 3]; 3];
        for cell in SmallCell::ALL {
            matrix[cell.row().0 as usize][cell.col().0 as usize] =
                cell.to_field().inverse().to_bool_matrix();
        }
        let field = BigField::from_nested_bool_matrices(matrix);
        field.foreach_subfield(|sf, sc| {
            assert_eq!(!sc.to_field(), sf);
        });
        assert_eq!(field.to_nested_bool_matrices(), matrix);
    }

    // We omit occupant matrix tests for simplicity.
    // BigBoard::from_occupant_matrix tests will cover that code.
}

mod big_board {}

mod game {}
