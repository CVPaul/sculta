//! O(log N) refinement bookkeeping; numerical cell evaluation stays in `super`.

use super::{
    integrate_cell, DiffuseCoefficient, GeometryError, IntegralCell,
    DIFFUSE_ABSOLUTE_ERROR_TOLERANCE, DIFFUSE_RELATIVE_ERROR_TOLERANCE,
};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

const MAX_LEAF_CELLS: usize = 65_536;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug)]
struct CellSlot {
    serial: u64,
    cell: IntegralCell,
}

/// Priority is the original total error order, then the *current* physical Vec slot.
/// Iterator::max_by selects the later slot on an equal comparison.
#[derive(Clone, Copy, Debug)]
struct QueueEntry {
    error: f64,
    physical_slot: usize,
    serial: u64,
}

impl QueueEntry {
    fn new(physical_slot: usize, slot: CellSlot) -> Self {
        Self {
            error: slot.cell.error_estimate(),
            physical_slot,
            serial: slot.serial,
        }
    }
}

impl PartialEq for QueueEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for QueueEntry {}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.error
            .total_cmp(&other.error)
            .then_with(|| self.physical_slot.cmp(&other.physical_slot))
            .then_with(|| self.serial.cmp(&other.serial))
    }
}

/// Simulates the original Vec's physical slots. A swap-removal creates one stale heap item;
/// its (slot, serial) no longer matches and it is discarded only when popped.
struct CellStore {
    slots: Vec<CellSlot>,
    queue: BinaryHeap<QueueEntry>,
    next_serial: u64,
}

impl CellStore {
    fn new(initial: IntegralCell) -> Self {
        let mut store = Self {
            slots: Vec::new(),
            queue: BinaryHeap::new(),
            next_serial: 0,
        };
        store.push(initial);
        store
    }

    fn push(&mut self, cell: IntegralCell) {
        let slot = CellSlot {
            serial: self.next_serial,
            cell,
        };
        self.next_serial += 1;
        let physical_slot = self.slots.len();
        self.slots.push(slot);
        self.queue.push(QueueEntry::new(physical_slot, slot));
    }

    fn pop_largest_error(&mut self) -> (usize, IntegralCell) {
        let split_index = loop {
            let entry = self
                .queue
                .pop()
                .expect("a nonconverged integral always has a cell to split");
            if self.slots.get(entry.physical_slot).is_some_and(|slot| {
                slot.serial == entry.serial
                    && slot.cell.error_estimate().to_bits() == entry.error.to_bits()
            }) {
                break entry.physical_slot;
            }
        };
        let removed = self.slots.swap_remove(split_index);
        if split_index < self.slots.len() {
            let moved = self.slots[split_index];
            self.queue.push(QueueEntry::new(split_index, moved));
        }
        (split_index, removed.cell)
    }
}

/// Neumaier compensated accumulation permits deletion of a split parent and insertion of
/// its children without rescanning. Rounding is intentionally not claimed to match the old
/// left-to-right Vec sum; trace tests measure resulting late-refinement differences.
#[derive(Clone, Copy, Debug, Default)]
struct CompensatedSum {
    sum: f64,
    compensation: f64,
}

impl CompensatedSum {
    fn new(initial: f64) -> Self {
        Self {
            sum: initial,
            compensation: 0.0,
        }
    }

    fn add(&mut self, term: f64) {
        let updated = self.sum + term;
        if self.sum.abs() >= term.abs() {
            self.compensation += (self.sum - updated) + term;
        } else {
            self.compensation += (term - updated) + self.sum;
        }
        self.sum = updated;
    }

    fn total(self) -> f64 {
        self.sum + self.compensation
    }
}

#[allow(dead_code, reason = "split-trace tests read these fields")]
#[derive(Clone, Copy, Debug)]
struct SplitStep {
    physical_slot: usize,
    parent: IntegralCell,
    left: IntegralCell,
    right: IntegralCell,
}

pub(super) fn refine(
    initial: IntegralCell,
    effective_height: f64,
    source_range: f64,
    uniform_visibility: f64,
) -> Result<DiffuseCoefficient, GeometryError> {
    refine_observed(
        initial,
        effective_height,
        source_range,
        uniform_visibility,
        |_| {},
    )
}

fn refine_observed<F>(
    initial: IntegralCell,
    effective_height: f64,
    source_range: f64,
    uniform_visibility: f64,
    mut observe: F,
) -> Result<DiffuseCoefficient, GeometryError>
where
    F: FnMut(SplitStep),
{
    let mut cells = CellStore::new(initial);
    let mut value_sum = CompensatedSum::new(initial.value());
    let mut error_sum = CompensatedSum::new(initial.error_estimate());
    loop {
        let value = value_sum.total();
        let error_estimate = error_sum.total();
        if !value.is_finite() || !error_estimate.is_finite() {
            return Err(GeometryError::NonFinite("diffuse coefficient"));
        }
        if error_estimate
            <= DIFFUSE_ABSOLUTE_ERROR_TOLERANCE + DIFFUSE_RELATIVE_ERROR_TOLERANCE * value
        {
            return Ok(DiffuseCoefficient {
                value,
                estimated_absolute_error: error_estimate,
                leaf_cells: cells.slots.len(),
            });
        }
        if cells.slots.len() >= MAX_LEAF_CELLS {
            return Err(GeometryError::IntegrationDidNotConverge);
        }

        let (physical_slot, parent) = cells.pop_largest_error();
        let (left, right) = split_cell(
            parent,
            effective_height,
            source_range,
            uniform_visibility,
        )?;
        value_sum.add(-parent.value());
        error_sum.add(-parent.error_estimate());
        for child in [left, right] {
            value_sum.add(child.value());
            error_sum.add(child.error_estimate());
            cells.push(child);
        }
        observe(SplitStep {
            physical_slot,
            parent,
            left,
            right,
        });
    }
}

fn split_cell(
    cell: IntegralCell,
    effective_height: f64,
    source_range: f64,
    uniform_visibility: f64,
) -> Result<(IntegralCell, IntegralCell), GeometryError> {
    if cell.x1 - cell.x0 >= cell.y1 - cell.y0 {
        let middle = cell.x0 + 0.5 * (cell.x1 - cell.x0);
        Ok((
            integrate_cell(
                cell.x0,
                middle,
                cell.y0,
                cell.y1,
                effective_height,
                source_range,
                uniform_visibility,
            )?,
            integrate_cell(
                middle,
                cell.x1,
                cell.y0,
                cell.y1,
                effective_height,
                source_range,
                uniform_visibility,
            )?,
        ))
    } else {
        let middle = cell.y0 + 0.5 * (cell.y1 - cell.y0);
        Ok((
            integrate_cell(
                cell.x0,
                cell.x1,
                cell.y0,
                middle,
                effective_height,
                source_range,
                uniform_visibility,
            )?,
            integrate_cell(
                cell.x0,
                cell.x1,
                middle,
                cell.y1,
                effective_height,
                source_range,
                uniform_visibility,
            )?,
        ))
    }
}
