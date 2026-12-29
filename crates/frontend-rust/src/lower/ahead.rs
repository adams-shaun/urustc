//! Bodies lowered ahead of their turn, on several threads.
//!
//! A body's code depends on the body alone, but it names things that the
//! unit numbers as they are first asked for: the globals of constants, the
//! shims of virtual calls, the procedures to lower next. So a thread lowers
//! a body against the state before the first procedure, notes in order what
//! the body asks for ([`Want`]) and lets it name stand-ins. In the body's
//! turn one thread asks for the same in the same order, which has every
//! effect that lowering the body then would have, and puts the numbers it
//! gets in the stand-ins' places.
//!
//! A body whose code depends on what came before it, such as one that takes
//! a foreign function's linker name, is refused here and lowered in its
//! turn, as is one that fails.

use super::consteval::Value;
use super::data::{Data, Target};
use super::object::Objects;
use super::{Demand, LResult, Lower, compact, func, helperids};
use crate::bodies::{Bodies, BodyKind, Rvalue};
use crate::lowered::convert::Piece;
use crate::lowered::refs::Ref;
use crate::lowered::{Program, SYM_VIRTUAL, Sym, is_virtual};
use crate::names::{Crate, FxMap, NONE};
use crate::types::Typed;
use crate::types::ty::TyId;
use std::sync::{Mutex, PoisonError};
use urc_common::compat::threads::Threads;
use urc_common::in_order::in_order;

/// The first stand-ins: of globals, and of shims among their symbols.
const GLOBAL: u32 = 1 << 30;
const SHIM: Sym = SYM_VIRTUAL + (1 << 28);

/// How many statements are worth a thread and its copy of the state.
const STATEMENTS: usize = 20_000;

/// How many bodies a thread lowers before it asks for more.
const RUN: usize = 8;

/// What a body asks the unit for.
pub(super) enum Want {
    /// Procedures to lower or declare.
    Procedure(Sym),
    Destructor(Sym),
    Special(Sym),
    /// Glue, and whether glue asks.
    Glue(u32, bool),
    /// A memory function the unit may call, as the body took for granted.
    Memory(Sym),
    /// The global of a constant or static, of a text, of the location of a
    /// call or check or of a definition, of a table, of a promoted value.
    Global(u32),
    Text(Box<[u8]>),
    Site((u32, u32), bool),
    DefinitionSite(u32),
    Table(u32, TyId),
    Value(Value, TyId),
    /// The shims [`Lower::virtual_shim`] and [`Lower::callable_virtual`]
    /// give.
    Virtual((TyId, u32), TyId),
    Callable(TyId, u32, (TyId, TyId, u8)),
}

/// What the body being lowered ahead asked for so far.
#[derive(Default)]
pub(super) struct Ahead {
    wants: Vec<Want>,
    /// How many of them have a stand-in.
    named: u32,
    refused: bool,
}

/// A body lowered ahead by the thread whose targets are in table `table`.
struct Body {
    wants: Vec<Want>,
    piece: Piece,
    table: usize,
}

/// The targets a thread added to those of the state it began with, and
/// what each is in the unit's table, or [`NONE`].
#[derive(Default)]
struct Targets {
    made: Vec<Target>,
    moved: Vec<u32>,
}

/// The bodies lowered ahead whose turn is yet to come.
pub(super) struct Early {
    bodies: FxMap<u32, Body>,
    tables: Vec<Targets>,
    /// The number of targets the threads began with.
    first: u32,
}

/// The state before the first procedure, which every thread copies.
struct Base<'a, 'b> {
    k: &'a Crate,
    typed: &'a Typed,
    b: &'a Bodies,
    promoted: &'a FxMap<u64, ()>,
    plan: &'a crate::drops::Plan,
    mono: &'a crate::monomorphization::Mono,
    frames: &'a crate::frames::Frames,
    sites: Option<&'a super::caller::ImportedSites>,
    hints: &'a FxMap<u32, u8>,
    program: (crate::configuration::Platform, bool),
    features: crate::isa::features::Features,
    /// [`Lower::word`] and the flags after it.
    word: crate::lowered::Ty,
    flags: [bool; 3],
    slice_len: Option<u32>,
    body_of: &'b [u32],
    init_of: &'b [u32],
    closure_body: &'b [u32],
    data: &'b Data,
    objects: &'b Objects,
    named: &'b FxMap<Sym, String>,
}

/// One thread's lowering, whose targets go to `tables` in the end.
struct Lowering<'a> {
    lower: Lower<'a>,
    first: usize,
    table: usize,
    tables: &'a Mutex<Vec<Targets>>,
}

impl Drop for Lowering<'_> {
    fn drop(&mut self) {
        let made = self.lower.data.targets.split_off(self.first);
        let moved = vec![NONE; made.len()];
        let mut tables = self.tables.lock().unwrap_or_else(PoisonError::into_inner);
        tables[self.table] = Targets { made, moved };
    }
}

impl<'a> Base<'a, '_> {
    fn lower(&self) -> Lower<'a> {
        let (platform, object_view) = self.program;
        let [unwind, core, unchecked] = self.flags;
        let mut p = Program {
            platform,
            object_view,
            native: Some(Box::default()),
            ..Program::default()
        };
        p.symbols.named.clone_from(self.named);
        Lower {
            k: self.k,
            typed: self.typed,
            b: self.b,
            p,
            demand: Demand::default(),
            body_of: self.body_of.to_vec(),
            init_of: self.init_of.to_vec(),
            initialized: Vec::new(),
            closure_body: self.closure_body.to_vec(),
            data: self.data.clone(),
            f: func::Scratch::default(),
            promoted: self.promoted,
            plan: self.plan,
            mono: self.mono,
            frames: self.frames,
            objects: self.objects.clone(),
            helpers: helperids::Helpers::default(),
            published_statics: Vec::new(),
            source_statics: Vec::new(),
            linker: FxMap::default(),
            linked: FxMap::default(),
            link_error: None,
            foreign_alias: FxMap::default(),
            clashing: FxMap::default(),
            c_reprs: FxMap::default(),
            reprs: compact::Reprs::new(self.typed.types.len()),
            unpinned: Default::default(),
            pinned: Default::default(),
            c_checked: FxMap::default(),
            sites: self.sites,
            hints: self.hints,
            expansion: None,
            lines: Default::default(),
            platform,
            features: self.features,
            word: self.word,
            unwind,
            slice_len: self.slice_len,
            core,
            unchecked,
            wrapping: unchecked,
            tolerant: false,
            faulty: FxMap::default(),
            external: FxMap::default(),
            failed: Vec::new(),
            broken: Vec::new(),
            ahead: Some(Box::default()),
            early: None,
            given: Default::default(),
        }
    }
}

impl Lowering<'_> {
    /// Lowers body `at`, unless that has to wait for its turn.
    fn body(&mut self, at: u32) -> Option<Body> {
        let lower = &mut self.lower;
        let lowered = lower.body(at as usize);
        let ahead = lower.ahead.as_deref_mut().map(std::mem::take)?;
        if lowered.is_err() || ahead.refused {
            lower.p.drop_piece();
            lower.f = func::Scratch::default();
            return None;
        }
        Some(Body {
            wants: ahead.wants,
            piece: lower.p.take_piece(),
            table: self.table,
        })
    }
}

impl<'a> Lower<'a> {
    /// Notes `want`, which gives nothing, if the body is lowered ahead.
    pub(super) fn wants(&mut self, want: Want) -> bool {
        let Some(ahead) = &mut self.ahead else {
            return false;
        };
        ahead.wants.push(want);
        true
    }

    /// Notes a want in a body lowered ahead, and gives the stand-in for the
    /// global that its turn gives.
    pub(super) fn ask(&mut self, want: impl FnOnce() -> Want) -> Option<u32> {
        let ahead = self.ahead.as_mut()?;
        ahead.wants.push(want());
        ahead.named += 1;
        Some(GLOBAL + ahead.named - 1)
    }

    /// [`Self::ask`] for a shim.
    pub(super) fn ask_shim(&mut self, want: impl FnOnce() -> Want) -> Option<Sym> {
        self.ask(want).map(|global| SHIM + (global - GLOBAL))
    }

    /// Whether the body is lowered ahead, which it then cannot be: what
    /// follows depends on its turn. What the caller goes on with is not
    /// used.
    pub(super) fn refuse(&mut self) -> bool {
        if let Some(ahead) = &mut self.ahead {
            ahead.refused = true;
        }
        self.ahead.is_some()
    }

    /// The global of a promoted temporary's `value`.
    pub(super) fn promoted_global(&mut self, value: Value, ty: TyId) -> u32 {
        if self.ahead.is_some() {
            return self.ask(|| Want::Value(value, ty)).unwrap_or(NONE);
        }
        // A value that points to others is made of new ones each time.
        match self.given.pop_front() {
            Some(global) => global,
            None => self.shared_global(value, ty),
        }
    }

    /// Lowers the unit's bodies ahead, if `threads` are worth it.
    pub(super) fn lower_ahead(&mut self, threads: Threads) {
        let threads = threads.for_load(self.b.stmts.len(), STATEMENTS);
        if threads == Threads::ONE || self.p.native.is_none() {
            return;
        }
        let bodies = self.concrete_bodies();
        self.data.spare = Vec::new();
        let base = Base {
            k: self.k,
            typed: self.typed,
            b: self.b,
            promoted: self.promoted,
            plan: self.plan,
            mono: self.mono,
            frames: self.frames,
            sites: self.sites,
            hints: self.hints,
            program: (self.platform, self.p.object_view),
            features: self.features,
            word: self.word,
            flags: [self.unwind, self.core, self.unchecked],
            slice_len: self.slice_len,
            body_of: &self.body_of,
            init_of: &self.init_of,
            closure_body: &self.closure_body,
            data: &self.data,
            objects: &self.objects,
            named: &self.p.symbols.named,
        };
        let first = self.data.targets.len();
        let tables = Mutex::new(Vec::new());
        let start = || {
            let mut all = tables.lock().unwrap_or_else(PoisonError::into_inner);
            all.push(Targets::default());
            let table = all.len() - 1;
            drop(all);
            Lowering {
                lower: base.lower(),
                first,
                table,
                tables: &tables,
            }
        };
        let mut early = FxMap::default();
        let lowered = in_order(
            threads,
            bodies.len().div_ceil(RUN),
            start,
            |lowering, run, made: &mut Vec<(u32, Body)>| {
                let from = run * RUN;
                let run = &bodies[from..bodies.len().min(from + RUN)];
                made.extend(run.iter().filter_map(|&at| Some((at, lowering.body(at)?))));
            },
            |_, made| {
                early.extend(made.drain(..));
                Ok::<(), std::convert::Infallible>(())
            },
        );
        let Ok(()) = lowered;
        self.early = Some(Box::new(Early {
            bodies: early,
            tables: tables.into_inner().unwrap_or_else(PoisonError::into_inner),
            first: first as u32,
        }));
    }

    /// The function bodies the unit has procedures of, wanted or not.
    fn concrete_bodies(&self) -> Vec<u32> {
        let instances = self.mono.instances.iter().map(|i| i.body);
        let own = self.body_of.iter().chain(&self.closure_body).copied();
        let mut out: Vec<u32> = (own.chain(instances))
            .filter(|&at| {
                at != NONE && matches!(self.b.bodies[at as usize].kind, BodyKind::Function { .. })
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Makes the procedure of body `at`, whose turn it is.
    pub(super) fn body_in_turn(&mut self, at: usize) -> LResult<()> {
        if !self.faulty.is_empty() {
            self.check_named(at)?;
        }
        if let Some(mut early) = self.early.take() {
            let settled = match early.bodies.remove(&(at as u32)) {
                Some(body) => self.settle(at, body, &mut early),
                None => false,
            };
            self.early = Some(early);
            if settled {
                return Ok(());
            }
        }
        let lowered = self.body(at);
        self.given.clear();
        lowered
    }

    /// The error of an inline constant that function body `at` names,
    /// whether or not it reads it.
    #[cold]
    fn check_named(&self, at: usize) -> LResult<()> {
        let [_, values, ..] = self.b.ranges(at);
        let mut errors = self.b.values[values].iter().filter_map(|v| match v.rvalue {
            Rvalue::Constant(def) => self.faulty.get(&def),
            _ => None,
        });
        errors.next().map_or(Ok(()), |error| Err(error.clone()))
    }

    /// Asks for what `body`, lowered ahead, wants and adds it to the unit.
    /// Returns whether that was all given. If not, lowering the body now
    /// asks for the same again, finds what was given and tells why.
    /// `given` keeps what is not found by asking again.
    fn settle(&mut self, at: usize, body: Body, early: &mut Early) -> bool {
        self.f.body = at;
        let table = &mut early.tables[body.table];
        let mut names = Vec::new();
        for want in body.wants {
            let promoted = matches!(want, Want::Value(..));
            let called = match want {
                Want::Procedure(sym) | Want::Special(sym) => sym,
                _ => NONE,
            };
            let Some(name) = self.give(want, (early.first, table)) else {
                return false;
            };
            // One whose name another has is called through its address.
            if self.clashing.contains_key(&called) {
                return false;
            }
            if let (true, Some(Ref::Data(global))) = (promoted, name) {
                self.given.push_back(global);
            }
            names.extend(name);
        }
        self.given.clear();
        self.p.add_piece(body.piece, |name| match name {
            Ref::Data(id) if id & GLOBAL != 0 => names[(id - GLOBAL) as usize],
            Ref::Sym(sym) if is_virtual(sym) && sym >= SHIM => names[(sym - SHIM) as usize],
            name => name,
        });
        true
    }

    /// Gives a body's want: the name asked for, if it is of one, or `None`
    /// if the body must be lowered in its turn.
    fn give(&mut self, want: Want, targets: (u32, &mut Targets)) -> Option<Option<Ref>> {
        let global = match want {
            Want::Procedure(sym) => {
                self.demand_proc(sym);
                return Some(None);
            }
            Want::Destructor(sym) => {
                self.demand_destructor(sym);
                return Some(None);
            }
            Want::Special(sym) => {
                self.demand_special(sym);
                return Some(None);
            }
            Want::Glue(recipe, deferred) => {
                self.demand_glue(recipe, deferred);
                return Some(None);
            }
            Want::Memory(sym) => return self.demand_memory(sym).then_some(None),
            Want::Virtual(slot, signature) => {
                return Some(Some(Ref::Sym(self.virtual_shim(slot, signature))));
            }
            Want::Callable(object, borrows, signature) => {
                let sym = self.callable_virtual(object, borrows, signature);
                return Some(Some(Ref::Sym(sym)));
            }
            Want::Global(def) => self.def_global(def).ok()?,
            Want::Text(bytes) => self.text_global(&bytes),
            Want::Site(key, call) => self.site_global(key, call).ok()?,
            Want::DefinitionSite(def) => self.definition_site(def).ok()?,
            Want::Table(source, object) => self.materialize_table(source, object),
            Want::Value(value, ty) => {
                let value = self.move_value(&value, targets.0, targets.1)?;
                self.shared_global(value, ty)
            }
        };
        Some(Some(Ref::Data(global)))
    }

    /// `value` with a thread's targets as the unit's.
    fn move_value(&mut self, value: &Value, first: u32, from: &mut Targets) -> Option<Value> {
        if value.iter().all(|w| w.pointer().is_none()) {
            return Some(value.clone());
        }
        let mut writes = value.to_vec();
        for w in &mut writes {
            let Some(target) = w.pointer() else {
                continue;
            };
            // What it may write is numbered by the thread too.
            if w.permit().view().is_some() {
                return None;
            }
            *w = w.pointing_to(self.move_target(target, first, from)?);
        }
        Some(Value::new(writes))
    }

    fn move_target(&mut self, target: u32, first: u32, from: &mut Targets) -> Option<u32> {
        let Some(at) = target.checked_sub(first).map(|at| at as usize) else {
            return Some(target);
        };
        if from.moved[at] != NONE {
            return Some(from.moved[at]);
        }
        let made = from.made[at].clone();
        let Target::Object(value, ty) = made else {
            from.moved[at] = self.target(made);
            return Some(from.moved[at]);
        };
        // The object may lead back to itself.
        let id = self.target(Target::Object(Value::default(), ty));
        from.moved[at] = id;
        let value = self.move_value(&value, first, from)?;
        self.data.targets[id as usize] = Target::Object(value, ty);
        Some(id)
    }
}
