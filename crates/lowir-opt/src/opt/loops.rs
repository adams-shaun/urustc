use std::cell::Cell;

use super::lowir_instruction_h::{BlockId, Value, kNoId};
use crate::compat::indexed::{IndexSpace, OwnedLoopIntervals};

// Natural loops: back edges into a dominating header, reverse latch search,
// nesting by containment. Handler loops and excess memberships are omitted.
#[repr(C)]
#[derive(Default)]
pub struct Loop {
    pub header: BlockId,
    // Use Rust field destruction to release scratch in the original order.
    pub latches: Vec<BlockId>,
    pub blocks: Vec<BlockId>, // header first
    pub preheader: BlockId,
    pub parent: u32,
}

pub struct LoopForest {
    // Use Rust field destruction to release scratch in the original order
    // (OwnedLoopIntervals drops leave, enter, dropped, innermost).
    pub mark: Vec<u32>,
    pub partial: bool,
    pub innermost: OwnedLoopIntervals,
    pub loops: Vec<Loop>,
    /// Loops of another function, for the room in their lists.
    pub idle: Vec<Loop>,
    pub epoch: u32,
}

/// What a thread keeps of a forest for the next one: most passes make one for
/// each function.
#[derive(Default)]
struct Kept {
    mark: Vec<u32>,
    epoch: u32,
    innermost: OwnedLoopIntervals,
    idle: Vec<Loop>,
}

/// The most blocks and loops that it keeps the room of.
const KEPT_BLOCKS: usize = 1 << 16;
const KEPT_LOOPS: usize = 1024;

thread_local! {
    static KEPT: Cell<Option<Kept>> = const { Cell::new(None) };
}

impl Default for LoopForest {
    fn default() -> Self {
        let mut kept = KEPT.take().unwrap_or_default();
        // It is in no loop until they are found.
        IndexSpace::with(0, |none| drop(kept.innermost.begin_build(none)));
        Self {
            mark: kept.mark,
            partial: false,
            innermost: kept.innermost,
            loops: Vec::new(),
            idle: kept.idle,
            epoch: kept.epoch,
        }
    }
}

impl Drop for LoopForest {
    fn drop(&mut self) {
        // (Marks are only good while the epoch has not come round.)
        let is_kept = (1..=KEPT_BLOCKS).contains(&self.mark.len()) && self.epoch < u32::MAX / 2;
        if !is_kept {
            return;
        }
        let mut idle = std::mem::take(&mut self.idle);
        idle.append(&mut self.loops);
        idle.truncate(KEPT_LOOPS);
        let kept = Kept {
            mark: std::mem::take(&mut self.mark),
            epoch: self.epoch,
            innermost: std::mem::take(&mut self.innermost),
            idle,
        };
        // (The thread may be ending.)
        let _ = KEPT.try_with(|cell| cell.set(Some(kept)));
    }
}

// An address root and a constant byte offset through index/addr/pointer copies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Located {
    pub root: Value,
    pub offset: i64,
    pub known: bool,
}

// The source's default member initializers for this independent address fact.
#[derive(Clone, Copy)]
pub struct Strided {
    pub base: Value,
    pub offset: i64,
    pub stride: u64,
}
impl Default for Strided {
    fn default() -> Self {
        Self {
            base: Value::none(),
            offset: 0,
            stride: 0,
        }
    }
}
// Additional free declarations retain their separate loops_cpp definitions:
// rare_float_path, make_loop_preheader, make_loop_latch, separate_nested_loop,
// claim_loop, loop_claimed,
// locate_steps, address_object, index_upper_bound,
// strided_address, strided_apart, same_place, read_before_loop, table_entry,
// read_in_preheader, fold_header_phis, counted_trips.
// The separate loop_unrolling_cpp owns the loop-copy helpers, including
// from_induction, indexes_local_array, has_contiguous_float_work,
// loop_uses_vectors, indirect_word_reduction, straighten_single_pass_loop,
// unrolled_size and clone_counted_loop.

// A second signed 32-bit bound of a counted loop.
#[derive(Clone, Copy)]
pub struct CountedUnrollGuard {
    pub block: BlockId,
    pub exit: BlockId,
    pub start: Value,
    pub bound: Value,
}

impl Default for CountedUnrollGuard {
    fn default() -> Self {
        Self {
            block: kNoId,
            exit: kNoId,
            start: Value::none(),
            bound: Value::none(),
        }
    }
}
