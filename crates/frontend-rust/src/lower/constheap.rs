//! The memory that a constant's evaluation allocates (`const_heap`), as
//! rustc's machine does it: `const_allocate` makes an object of
//! uninitialized bytes, `const_deallocate` ends it, and `const_make_global`
//! turns it into memory of the program that nothing writes any more. A
//! constant whose value reaches an object that is neither is refused, as one
//! that reaches a local is. When the program runs, the first returns null
//! and the others do nothing: these are the fallback bodies of `core`.
//!
//! An object has the type that says its size and alignment, so blocks of
//! another shape than an integer's are outside the profile.

use super::Lower;
use super::consteval::{EResult, Eval, Stop, Value, bits_of};
use super::data::{Target, Write};
use crate::literal::IntTy;
use crate::types::ty::{self, TyId};

const ALIGNMENT: &str = "constant allocation requires an alignment that is a power of two";
const NOT_ALLOCATED: &str = "constant pointer is not to the start of allocated memory";
const OTHER_LAYOUT: &str = "constant deallocation has another size or alignment";

/// Whether the machine runs intrinsic `name` in place of its fallback body.
pub(super) fn is_heap_call(name: &str) -> bool {
    matches!(
        name,
        "const_allocate" | "const_deallocate" | "const_make_global"
    )
}

impl Lower<'_> {
    /// The value of a call of heap intrinsic `name` ([`is_heap_call`]) with
    /// the arguments `args`.
    pub(super) fn ev_heap(&mut self, e: &Eval, name: &str, args: &[u32]) -> EResult<Value> {
        let arg = |at: usize| {
            args.get(at)
                .and_then(|&v| e.vals.get(v))
                .ok_or(Stop::Unsupported)
        };
        if name == "const_allocate" {
            return self.allocate([bits_of(arg(0)?) as u64, bits_of(arg(1)?) as u64]);
        }
        let pointer = arg(0)?.clone();
        let object = pointer.iter().find_map(Write::target);
        let object = object.filter(|&(t, at)| at == 0 && self.data.heap.contains(&t));
        if name == "const_make_global" {
            let (target, _) = object.ok_or(Stop::Fault(NOT_ALLOCATED))?;
            self.data.heap.remove(&target);
            self.data.expiring.remove(&target);
            self.data.writable.remove(&target);
            self.data.frozen.insert(target, ());
            return Ok(pointer);
        }
        let layout = [bits_of(arg(1)?) as u64, bits_of(arg(2)?) as u64];
        // (Nothing was allocated for no bytes.)
        if layout[0] == 0 && object.is_none() {
            return Ok(Value::default());
        }
        let (target, _) = object.ok_or(Stop::Fault(NOT_ALLOCATED))?;
        let shape = self.object_shape(target)?;
        if [shape.0, shape.1] != layout {
            return Err(Stop::Fault(OTHER_LAYOUT));
        }
        self.data.heap.remove(&target);
        self.data.dead.insert(target, ());
        Ok(Value::default())
    }

    /// A pointer to new uninitialized memory of this size and alignment.
    fn allocate(&mut self, [size, align]: [u64; 2]) -> EResult<Value> {
        if !align.is_power_of_two() {
            return Err(Stop::Fault(ALIGNMENT));
        }
        // No bytes are at a dangling address.
        if size == 0 {
            return Ok(self.word_value(align));
        }
        let shaped = |t: &TyId| {
            let layout = self.typed.layouts.get(*t);
            layout.size == size && u64::from(layout.align) == align
        };
        let ints = [IntTy::U8, IntTy::U16, IntTy::U32, IntTy::U64, IntTy::U128];
        let ty = (ints.map(ty::int_ty).into_iter()).find(shaped);
        let ty = ty.ok_or(Stop::Unsupported)?;
        let memory = Value::new(vec![Write::uninit(0, size)]);
        let target = self.target(Target::Object(memory, ty));
        self.data.heap.insert(target);
        self.data.expiring.insert(target, ());
        self.make_writable(target);
        Ok(Value::new(vec![Write::reloc(0, target, 0, self.platform)]))
    }
}
