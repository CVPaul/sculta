use super::*;

fn cell(error: f64, tag: f64) -> IntegralCell {
    IntegralCell {
        x0: tag,
        x1: tag + 0.25,
        y0: 0.0,
        y1: 0.5,
        coarse: 0.0,
        fine: error,
    }
}

fn store(cells: &[IntegralCell]) -> CellStore {
    let mut store = CellStore::new(cells[0]);
    for &next in &cells[1..] {
        store.push(next);
    }
    store
}

fn assert_same_layout(store: &CellStore, reference: &[IntegralCell]) {
    assert_eq!(store.slots.len(), reference.len());
    for (actual, expected) in store.slots.iter().zip(reference) {
        assert_cell_bits(actual.cell, *expected);
    }
}

fn assert_cell_bits(actual: IntegralCell, expected: IntegralCell) {
    let actual_values = [
        actual.x0,
        actual.x1,
        actual.y0,
        actual.y1,
        actual.coarse,
        actual.fine,
    ];
    let expected_values = [
        expected.x0,
        expected.x1,
        expected.y0,
        expected.y1,
        expected.coarse,
        expected.fine,
    ];
    for (actual, expected) in actual_values.into_iter().zip(expected_values) {
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn queue_selects_beginning_middle_end_and_later_ties() {
    for (name, errors, expected) in [
        ("beginning", [3.0, 1.0, 2.0], 0),
        ("middle", [1.0, 3.0, 2.0], 1),
        ("end", [1.0, 2.0, 3.0], 2),
    ] {
        let cells = errors
            .into_iter()
            .enumerate()
            .map(|(index, error)| cell(error, index as f64))
            .collect::<Vec<_>>();
        let mut store = store(&cells);
        let (selected, _) = store.pop_largest_error();
        assert_eq!(selected, expected, "{name}");
    }

    let tied = [2.0, 1.0, 2.0, 2.0]
        .into_iter()
        .enumerate()
        .map(|(index, error)| cell(error, index as f64))
        .collect::<Vec<_>>();
    let mut store = store(&tied);
    for expected_slot in [3, 2, 0] {
        let (actual, _) = store.pop_largest_error();
        assert_eq!(actual, expected_slot, "later max_by tie must win");
    }
}

#[test]
fn queue_matches_max_by_swap_remove_over_repeated_tied_refinements() {
    let initial = [2.0, 1.0, 2.0, 2.0]
        .into_iter()
        .enumerate()
        .map(|(index, error)| cell(error, index as f64))
        .collect::<Vec<_>>();
    let mut queued = store(&initial);
    let mut scanned = initial;
    let errors = [1.0, 1.0, 2.0, 0.0, 0.5, 2.0, 1.0, 0.25];
    let mut saw_beginning = false;
    let mut saw_middle = false;
    let mut saw_end = false;
    let mut saw_tie = false;

    for generation in 0..128_usize {
        assert_same_layout(&queued, &scanned);
        let (expected_slot, expected_cell) = scanned
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| {
                left.error_estimate().total_cmp(&right.error_estimate())
            })
            .expect("test population is nonempty");
        let maximum = expected_cell.error_estimate();
        let tied_count = scanned
            .iter()
            .filter(|item| item.error_estimate().to_bits() == maximum.to_bits())
            .count();
        saw_tie |= tied_count > 1;
        saw_beginning |= expected_slot == 0;
        saw_middle |= expected_slot > 0 && expected_slot + 1 < scanned.len();
        saw_end |= expected_slot + 1 == scanned.len();

        let (actual_slot, _) = queued.pop_largest_error();
        assert_eq!(actual_slot, expected_slot, "generation {generation}");
        scanned.swap_remove(expected_slot);
        let tag = 100.0 + 2.0 * generation as f64;
        let left = cell(errors[(2 * generation) % errors.len()], tag);
        let right = cell(errors[(2 * generation + 1) % errors.len()], tag + 1.0);
        queued.push(left);
        queued.push(right);
        scanned.push(left);
        scanned.push(right);
    }
    assert_same_layout(&queued, &scanned);
    assert!(saw_beginning && saw_middle && saw_end && saw_tie);
}

#[test]
fn equal_error_right_new_child_has_the_later_slot() {
    let mut queued = CellStore::new(cell(3.0, 0.0));
    let (slot, _) = queued.pop_largest_error();
    assert_eq!(slot, 0);
    queued.push(cell(2.0, 1.0));
    queued.push(cell(2.0, 2.0));
    let (slot, child) = queued.pop_largest_error();
    assert_eq!(slot, 1);
    assert_cell_bits(child, cell(2.0, 2.0));
}

fn initial_for_case(rx: f64, ry: f64, width: f64, depth: f64, source_height: f64) -> IntegralCell {
    integrate_cell(
        -0.5 * width - rx,
        0.5 * width - rx,
        ry - 0.5 * depth,
        ry + 0.5 * depth,
        source_height - 0.02,
        6.0,
        1.0,
    )
    .expect("finite test initial cell")
}

fn reference_refine(
    initial: IntegralCell,
    effective_height: f64,
) -> (Result<DiffuseCoefficient, GeometryError>, Vec<SplitStep>) {
    // Deliberately transcribed from the pristine loop: two physical-order scans, max_by,
    // swap_remove, then push(left), push(right). It is an ordering oracle, not the midpoint
    // mathematical-convergence oracle (which remains in tests/diffuse_coefficient.rs).
    let mut cells = vec![initial];
    let mut trace = Vec::new();
    let result = loop {
        let value = cells.iter().map(|cell| cell.value()).sum::<f64>();
        let error_estimate = cells.iter().map(|cell| cell.error_estimate()).sum::<f64>();
        if !value.is_finite() || !error_estimate.is_finite() {
            break Err(GeometryError::NonFinite("diffuse coefficient"));
        }
        if error_estimate
            <= DIFFUSE_ABSOLUTE_ERROR_TOLERANCE + DIFFUSE_RELATIVE_ERROR_TOLERANCE * value
        {
            break Ok(DiffuseCoefficient {
                value,
                estimated_absolute_error: error_estimate,
                leaf_cells: cells.len(),
            });
        }
        if cells.len() >= MAX_LEAF_CELLS {
            break Err(GeometryError::IntegrationDidNotConverge);
        }
        let (physical_slot, _) = cells
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| {
                left.error_estimate().total_cmp(&right.error_estimate())
            })
            .expect("a nonconverged integral always has a cell to split");
        let parent = cells.swap_remove(physical_slot);
        let (left, right) = split_cell(parent, effective_height, 6.0, 1.0)
            .expect("finite test split");
        trace.push(SplitStep {
            physical_slot,
            parent,
            left,
            right,
        });
        cells.push(left);
        cells.push(right);
    };
    (result, trace)
}

#[test]
fn actual_refinement_traces_match_original_scan_cell_for_cell() {
    let cases = [
        ("near centre", 0.0, 0.0, 0.27),
        ("scene near edge", 0.205, 0.020, 0.08),
        ("direct high leaf", 0.31, -0.05, 0.08),
        ("displaced close", 0.31, -0.043, 0.06),
        ("far field", 0.0, 0.0, 8.02),
    ];
    for (name, rx, ry, source_height) in cases {
        let initial = initial_for_case(rx, ry, 0.40, 0.035, source_height);
        let (reference, expected_trace) = reference_refine(initial, source_height - 0.02);
        let mut actual_trace = Vec::new();
        let candidate = refine_observed(
            initial,
            source_height - 0.02,
            6.0,
            1.0,
            |step| actual_trace.push(step),
        );
        let reference = reference.expect("reference converged");
        let candidate = candidate.expect("candidate converged");
        assert_eq!(actual_trace.len(), expected_trace.len(), "{name}: split count");
        for (iteration, (actual, expected)) in actual_trace
            .into_iter()
            .zip(expected_trace)
            .enumerate()
        {
            assert_eq!(actual.physical_slot, expected.physical_slot, "{name} split {iteration}");
            assert_cell_bits(actual.parent, expected.parent);
            assert_cell_bits(actual.left, expected.left);
            assert_cell_bits(actual.right, expected.right);
        }
        assert_eq!(candidate.leaf_cells, reference.leaf_cells, "{name}");
        println!(
            "{name}: old={:.17e}/{:.17e}/{} new={:.17e}/{:.17e}/{} delta_value={:.3e} delta_error={:.3e}",
            reference.value,
            reference.estimated_absolute_error,
            reference.leaf_cells,
            candidate.value,
            candidate.estimated_absolute_error,
            candidate.leaf_cells,
            candidate.value - reference.value,
            candidate.estimated_absolute_error - reference.estimated_absolute_error,
        );
    }
}

#[test]
fn real_bridge_headline_trace_matches_original_cell_for_cell() {
    // Exact core make_box bottom at z=.08 has u=+Y and v=+X. For receiver
    // (.305,-.045,0), its unshifted local limits therefore are as below. The
    // common 0.02 stand-off changes only effective height in this parallel case.
    let source_height = 0.08;
    let initial = integrate_cell(
        -0.0175 + 0.045,
        0.0175 + 0.045,
        -0.20 - 0.305,
        0.20 - 0.305,
        source_height - 0.02,
        6.0,
        1.0,
    )
    .expect("finite real headline initial cell");
    let (reference, expected_trace) = reference_refine(initial, source_height - 0.02);
    let reference = reference.expect("reference converged");
    assert_eq!(reference.leaf_cells, 3758);
    assert_eq!(reference.value.to_bits(), 0x3f4b_4c84_5875_936f);
    assert_eq!(reference.estimated_absolute_error.to_bits(), 0x3d37_72d8_b438_0000);

    let mut actual_trace = Vec::new();
    let candidate = refine_observed(
        initial,
        source_height - 0.02,
        6.0,
        1.0,
        |step| actual_trace.push(step),
    )
    .expect("candidate converged");
    assert_eq!(actual_trace.len(), expected_trace.len());
    for (iteration, (actual, expected)) in actual_trace
        .into_iter()
        .zip(expected_trace)
        .enumerate()
    {
        assert_eq!(actual.physical_slot, expected.physical_slot, "split {iteration}");
        assert_cell_bits(actual.parent, expected.parent);
        assert_cell_bits(actual.left, expected.left);
        assert_cell_bits(actual.right, expected.right);
    }
    assert_eq!(candidate.leaf_cells, reference.leaf_cells);
    println!(
        "real headline trace: old={:.17e}/{:.17e}/{} new={:.17e}/{:.17e}/{} splits={}",
        reference.value,
        reference.estimated_absolute_error,
        reference.leaf_cells,
        candidate.value,
        candidate.estimated_absolute_error,
        candidate.leaf_cells,
        reference.leaf_cells - 1,
    );
}
