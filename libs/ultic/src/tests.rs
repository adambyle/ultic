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
        for field in SmallField::COMPLETIONS.into_iter().chain(COMPLETE_FIELDS) {
            assert!(field.completion_cells().is_empty())
        }
        for field in INCOMPLETE_FIELDS {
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
        for field in SmallField::COMPLETIONS
            .into_iter()
            .chain(COMPLETE_FIELDS)
            .chain(INCOMPLETE_FIELDS)
        {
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
        for field in SmallField::COMPLETIONS
            .into_iter()
            .chain(COMPLETE_FIELDS)
            .chain(INCOMPLETE_FIELDS)
        {
            let replicated = field.replicate();
            replicated.foreach_subfield(|sf, sc| assert_eq!(sf, field, "subfield {sc:?}"));
        }
    }
}
