use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::check;
use crate::error::{Error, Result};

#[derive(Default)]
struct CWriter {
    out: String,
    depth: usize,
}

impl CWriter {
    fn line(&mut self, text: &str) {
        for _ in 0..self.depth {
            self.out.push_str("    ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn blank(&mut self) {
        self.out.push('\n');
    }

    fn open(&mut self, header: &str) {
        if header.is_empty() {
            self.line("{");
        } else {
            self.line(&format!("{} {{", header));
        }
        self.depth += 1;
    }

    fn close_with(&mut self, trailer: &str) {
        self.depth = self.depth.saturating_sub(1);
        self.line(&format!("}}{}", trailer));
    }

    fn close(&mut self) {
        self.close_with("");
    }

    fn reopen(&mut self, keyword: &str) {
        self.close_with(&format!(" {} {{", keyword));
        self.depth += 1;
    }
}

/// The most arms a `when` of plain conditions is written as an `else if`
/// chain in C, which a C compiler nests (see `Generator::gen_when`).
const ELSE_IF_ARMS: usize = 64;

/// Cleanup emitted on every exit path from an active SafeBlock.
#[derive(Clone)]
enum SafeCleanup {
    /// General sorted/deduped `vela__rt__safelock_req_t` array and length.
    Reqs(String, String),
    /// Specialized non-fallible, non-region single lock and compile-time write flag.
    Single(String, bool),
    /// Specialized non-fallible, non-region dual lock (`lk2` may be `NULL` if deduplicated).
    Dual(String, String),
    /// Decrements a map's active snapshot-iteration depth so superseded tables can free again.
    MapIter(String),
}

/// Generates ISO C11 from the checked AST; multi-statement expressions emit preludes prior to their host statement.
pub struct Generator {
    quiet: bool,
    test_harness: bool,
    w: CWriter,
    temp_counter: u64,
    /// An expression written as other C than its own while a value is made:
    /// the item a step reads, `m[k]` in `m[k] += 1`, read through the
    /// address it was found at (see the `Assign` arm of `gen_stmt`).
    replaced: Option<(*const Expr, String)>,
    piped: Vec<String>,
    kinds: HashMap<String, KindDef>,
    actors: HashMap<String, ActorDef>,
    events: HashMap<String, EventDef>,
    shapes: HashMap<String, ShapeDef>,
    copied_through: HashSet<String>,
    ret: Type,
    regions: Vec<Vec<String>>,
    results: Vec<String>,
    task: String,
    altering: HashSet<String>,
    pointers: HashSet<String>,
    hidden: HashSet<String>,
    hidden_params: HashMap<String, Vec<bool>>,
    shown: Vec<String>,
    adapted: HashSet<String>,
    place: Option<String>,
    loops: Vec<LoopLabels>,
    loop_name: Option<String>,
    loop_giving: Option<Giving>,
    /// Named variables of shape types with `on drop` events, per open block,
    /// dropped (innermost block first) where the block ends.
    block_vars: Vec<Vec<(String, String)>>,
    /// In-task events activated at their declaration, per open block; they
    /// fire for the rest of the block that declares them.
    block_events: Vec<Vec<String>>,
    /// The event whose body is being generated, so a read event's own reads of
    /// its watched field don't fire it again.
    current_event: Option<String>,
    /// In-task event bodies: the enclosing task's locals they capture, renamed
    /// to their pointer parameters (`name -> (param, is_region)`).
    renames: HashMap<String, (String, bool)>,
    /// Maps an in-task event declaration's place to its key in `self.events`.
    event_keys: HashMap<(usize, usize, usize), String>,
    /// In-task events whose declaration the generation has passed: they fire
    /// until the block that declares them ends.
    active_events: HashSet<String>,
    /// Variables and parameters whose C type is `const`-qualified.
    const_vars: HashSet<String>,
    /// Enclosing task identity while generating its body (`None` in events).
    current_task_name: Option<String>,
    current_task_owner: Option<String>,
    current_task_has_this: bool,
    block_commitments: Vec<Option<String>>,
    commit_var_scopes: HashMap<String, String>,
    pending_commit_scope: Option<String>,
    doing_helpers: Vec<String>,
    safe_vars: HashSet<String>,
    safe_shared: HashSet<String>,
    safe_regions: HashSet<String>,
    safe_params: HashMap<String, Vec<bool>>,
    block_safe_vars: Vec<Vec<String>>,
    block_safe_arrays: Vec<Vec<(String, u64, bool)>>,
    safe_cleanups: Vec<Vec<SafeCleanup>>,
    global_vars: HashSet<String>,
    /// Local variables whose address is captured by a local reference binding,
    /// a ref-capturing closure, or an in-task event anywhere in the current
    /// task/handler/event body, so they may be aliased/mutated indirectly.
    escaped_locals: HashSet<String>,
    /// Inside the fast version of a guarded `each` loop, maps slice/array
    /// index expressions whose bounds and index arithmetic were proved safe
    /// at the loop preheader to their unchecked C indexing expressions.
    fast_indices: HashMap<*const Expr, FastIndex>,
    /// True while emitting the checked fallback branch of a versioned `each`
    /// loop, avoiding nested versioning blowup inside cold fallback code.
    in_fast_fallback: bool,
    /// Proven inclusive `i64` intervals for immutable `each` loop variables
    /// in scope, used to elide constant `[T#N]` bounds checks and overflow
    /// traps on proven-safe index arithmetic.
    int_ranges: HashMap<String, (i64, i64)>,
    /// Local slice bindings initialized once from a fresh `new [T](...)`
    /// array/repeat allocation whose backing buffer never escapes, aliases,
    /// or reallocates anywhere in the current task.
    fresh_unique_slices: HashSet<String>,
    /// Integer `Add` expression pointers inside `loop` induction steps whose
    /// lack of `i64` overflow has been proven by the loop bound or preheader.
    unchecked_adds: HashSet<*const Expr>,
}

enum LoopIndPlan<'a> {
    UncheckedStep {
        step_add_ptr: *const Expr,
    },
    Versioned {
        ind_name: String,
        inclusive: bool,
        bound_expr: &'a Expr,
        step_expr: &'a Expr,
        step_add_ptr: *const Expr,
        guards: Vec<(String, Option<u64>)>,
        indices: Vec<(*const Expr, FastIndex)>,
    },
}

#[derive(Clone, Eq, PartialEq, Hash)]
enum FastOffset {
    Var(String),
    Const(i64),
}

impl FastOffset {
    fn to_c(&self) -> String {
        match self {
            FastOffset::Var(name) => c_ident(name),
            FastOffset::Const(i64::MIN) => "(-INT64_C(9223372036854775807) - 1)".to_string(),
            FastOffset::Const(n) => format!("INT64_C({})", n),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Hash)]
enum FastIndexKind {
    Direct,
    Add(FastOffset),
    Sub(FastOffset),
    SubFrom(FastOffset),
}

#[derive(Clone, Eq, PartialEq, Hash)]
struct FastGuardKey {
    base: String,
    array_len: Option<u64>,
    kind: FastIndexKind,
}

#[derive(Clone)]
struct FastIndex {
    base: String,
    is_array: bool,
    elem_c_ty: Option<String>,
    items_alias: Option<String>,
    index_expr: String,
}

struct FastLoopPlan {
    guards: Vec<FastGuardKey>,
    indices: Vec<(*const Expr, FastIndex)>,
}

#[derive(Clone)]
struct MapAcc {
    acc_name: String,
    coll_ty: Type,
    pass_ty: Type,
    region: Option<String>,
    idx_name: String,
}

#[derive(Clone)]
struct Giving {
    result: String,
    ty: Type,
    gives: bool,
    map_acc: Option<MapAcc>,
}

/// A loop being generated, which `break` and `continue` leave with a `goto`:
/// its name, if it has one, how many blocks of regions were open around it,
/// and its labels, the one after it and the one at the end of a pass, each
/// written only where something goes to it, since C warns about a label
/// nothing goes to.
#[derive(Clone)]
struct LoopLabels {
    name: Option<String>,
    giving: Option<Giving>,
    depth: usize,
    stop: String,
    next: String,
    ran: Option<String>,
    pass_ok: Option<String>,
    stopped: bool,
    continued: bool,
}

impl Default for Generator {
    fn default() -> Self {
        Generator {
            quiet: false,
            test_harness: false,
            w: CWriter::default(),
            temp_counter: 0,
            kinds: HashMap::new(),
            actors: HashMap::new(),
            events: HashMap::new(),
            shapes: HashMap::new(),
            copied_through: HashSet::new(),
            ret: Type::Nothing,
            regions: Vec::new(),
            results: Vec::new(),
            task: String::new(),
            altering: HashSet::new(),
            pointers: HashSet::new(),
            replaced: None,
            piped: Vec::new(),
            hidden: HashSet::new(),
            hidden_params: HashMap::new(),
            shown: Vec::new(),
            adapted: HashSet::new(),
            place: None,
            loops: Vec::new(),
            loop_name: None,
            loop_giving: None,
            block_vars: Vec::new(),
            block_events: Vec::new(),
            current_event: None,
            renames: HashMap::new(),
            event_keys: HashMap::new(),
            active_events: HashSet::new(),
            const_vars: HashSet::new(),
            current_task_name: None,
            current_task_owner: None,
            current_task_has_this: false,
            block_commitments: Vec::new(),
            commit_var_scopes: HashMap::new(),
            pending_commit_scope: None,
            doing_helpers: Vec::new(),
            safe_vars: HashSet::new(),
            safe_shared: HashSet::new(),
            safe_regions: HashSet::new(),
            safe_params: HashMap::new(),
            block_safe_vars: Vec::new(),
            block_safe_arrays: Vec::new(),
            safe_cleanups: Vec::new(),
            global_vars: HashSet::new(),
            escaped_locals: HashSet::new(),
            fast_indices: HashMap::new(),
            in_fast_fallback: false,
            int_ranges: HashMap::new(),
            fresh_unique_slices: HashSet::new(),
            unchecked_adds: HashSet::new(),
        }
    }
}

impl Generator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_notices(mut self, notices: bool) -> Self {
        self.quiet = !notices;
        self
    }

    pub fn with_test_harness(mut self, test_harness: bool) -> Self {
        self.test_harness = test_harness;
        self
    }

    fn sorted_events(&self) -> Vec<EventDef> {
        let mut list: Vec<EventDef> = self.events.values().cloned().collect();
        list.sort_by(|a, b| (a.span.line, a.span.col, &a.name).cmp(&(b.span.line, b.span.col, &b.name)));
        list
    }

    pub fn generate(&mut self, items: &[Item]) -> Result<String> {
        let filtered = filter_live_items(items, self.test_harness);
        let items = filtered.as_deref().unwrap_or(items);
        self.kinds.clear();
        self.shapes.clear();
        self.events.clear();
        self.altering.clear();
        self.global_vars.clear();
        self.escaped_locals.clear();
        self.fast_indices.clear();
        self.in_fast_fallback = false;
        self.int_ranges.clear();
        self.fresh_unique_slices.clear();
        self.unchecked_adds.clear();
        for item in items {
            if let Item::Task(t) = item
                && t.owner.as_ref().is_some_and(|owner| owner.alters)
            {
                self.altering.insert(t.name.clone());
            }
            match item {
                Item::Kind(k) if k.types.is_empty() => {
                    self.kinds.insert(k.name.clone(), k.clone());
                }
                Item::Kind(_) => {}
                Item::Shape(s) if s.types.is_empty() => {
                    self.shapes.insert(s.name.clone(), s.clone());
                }
                Item::Shape(_) => {}
                Item::Actor(a) => {
                    self.actors.insert(a.name.clone(), a.clone());
                }
                Item::Event(e) => {
                    self.events.insert(Self::event_key(e), e.clone());
                }
                Item::Task(t) => {
                    // Events declared in the task's body fire only within it;
                    // they belong in the event table before shapes are written
                    // (a listenable event adds the mask field to the struct).
                    for e in events_in_task(&t.body) {
                        let mut e = e.clone();
                        e.in_task = Some(t.name.clone());
                        self.event_keys
                            .insert(e.span.place_key(), Self::event_key(&e));
                        self.events.insert(Self::event_key(&e), e);
                    }
                }
                Item::Macro(_) | Item::GlobalRegion(_) => {}
            }
        }
        self.hidden_params.clear();
        self.safe_params.clear();
        self.safe_shared.clear();
        for item in items {
            match item {
                Item::Task(t) => {
                    let alters = self.altering.contains(&t.name);
                    let hidden = t
                        .params
                        .iter()
                        .map(|p| self.is_hidden(t, p, alters))
                        .collect();
                    self.hidden_params.insert(t.name.clone(), hidden);
                    let safe_flags: Vec<bool> =
                        t.params.iter().map(|p| p.passing.is_safe()).collect();
                    if safe_flags.iter().any(|&f| f) {
                        self.safe_params.insert(t.name.clone(), safe_flags);
                    }
                }
                Item::Shape(s) if s.types.is_empty() => {
                    for member in &s.shared {
                        if member.safe {
                            self.safe_shared
                                .insert(shared_name(&s.name, &member.field.name));
                        }
                    }
                }
                _ => {}
            }
        }
        self.copied_through = check::regional_types(items);
        self.copied_through.extend(check::textual_types(items));
        let used = UsedTypes::collect(items);

        self.w = CWriter::default();
        let selective = filtered.is_some();
        let mut needs_safeblocks =
            used.uses_safeblocks || !self.safe_shared.is_empty() || !self.safe_params.is_empty();
        let mut needs_files = false;
        let mut needs_int512 = false;
        let mut needs_sockets = false;
        let mut needs_text_extra = false;
        let mut needs_sys = used.uses_sys
            || !used.sys_flags.is_empty()
            || !used.sys_env_parsed.is_empty()
            || !used.sys_envs.is_empty()
            || !used.sys_os_envs.is_empty();
        let mut needs_time = false;
        let mut needs_random = false;
        let mut needs_gui = false;
        let mut needs_sched = used.uses_sched
            || !used.channels.is_empty()
            || !used.commitments.is_empty()
            || !used.maybe_commitments.is_empty();
        for item in items {
            match item {
                Item::Actor(_) => needs_sched = true,
                Item::Shape(s) if s.types.is_empty() => {
                    if s.shared.iter().any(|m| m.safe) {
                        needs_safeblocks = true;
                    }
                }
                Item::Task(t) if t.native => {
                    if t.name.starts_with("std/files.") {
                        needs_files = true;
                    } else if t.name.starts_with("std/int512.") {
                        needs_int512 = true;
                    } else if t.name.starts_with("std/web.") {
                        needs_sockets = true;
                        if t.name == "std/web.native_stop_poll" {
                            needs_sched = true;
                        }
                    } else if t.name.starts_with("std/txt.") {
                        needs_text_extra = true;
                    } else if t.name.starts_with("std/sys.") {
                        needs_sys = true;
                    } else if t.name.starts_with("std/time.") {
                        needs_time = true;
                    } else if t.name.starts_with("std/random.") {
                        needs_random = true;
                    } else if t.name.starts_with("std/gui.") {
                        needs_gui = true;
                    }
                }
                _ => {}
            }
        }
        if selective {
            self.w.line("#define VELA_RT_SELECTIVE 1");
            if needs_safeblocks {
                self.w.line("#define VELA_RT_NEED_SAFEBLOCKS 1");
            }
            if needs_files {
                self.w.line("#define VELA_RT_NEED_FILES 1");
            }
            if needs_int512 {
                self.w.line("#define VELA_RT_NEED_INT512 1");
            }
            if needs_sockets {
                self.w.line("#define VELA_RT_NEED_SOCKETS 1");
            }
            if needs_text_extra {
                self.w.line("#define VELA_RT_NEED_TEXT_EXTRA 1");
            }
            if needs_sys {
                self.w.line("#define VELA_RT_NEED_SYS 1");
            }
            if needs_time {
                self.w.line("#define VELA_RT_NEED_TIME 1");
            }
            if needs_random {
                self.w.line("#define VELA_RT_NEED_RANDOM 1");
            }
            if needs_gui {
                self.w.line("#define VELA_RT_NEED_GUI 1");
            }
            if needs_sched {
                self.w.line("#define VELA_RT_NEED_SCHED 1");
            }
        }
        self.w.line("#include \"vela_rt.h\"");
        self.w.blank();

        let mut defined = false;
        for item in items {
            if let Item::Macro(m) = item {
                let value = self.macro_value(&m.value)?;
                self.w
                    .line(&format!("#define {} {}", macro_name(&m.name), value));
                defined = true;
            }
        }
        if defined {
            self.w.blank();
        }

        // Emit typedefs, tag enums, then topologically ordered struct bodies so C self-references and embeddings compile.
        for item in items {
            if let Some(name) = type_name(item) {
                self.w
                    .line(&format!("typedef struct {0} {0};", mangle(name)));
            }
            if let Item::Actor(a) = item {
                self.w
                    .line(&format!("typedef struct {0} {0};", mangle(&format!("{}Msg", a.name))));
            }
        }
        for ty in &used.compounds {
            self.w
                .line(&format!("typedef struct {0} {0};", compound_name(ty)));
        }
        for ty in &used.tasks {
            self.gen_task_type(ty);
        }
        let mut actor_msgs = Vec::new();
        for item in items {
            if let Item::Kind(k) = item
                && k.types.is_empty()
            {
                self.gen_tag_enum(k);
            }
            if let Item::Actor(a) = item {
                let msg_kind = KindDef {
                    name: format!("{}Msg", a.name),
                    types: Vec::new(),
                    given: Vec::new(),
                    variants: a.handlers.iter().map(|h| Variant {
                        tag: h.name.clone(),
                        payload: h.params.clone(),
                        span: h.span,
                    }).collect(),
                    follows: Vec::new(),
                    imitates: Vec::new(),
                    imitated: 0,
                    private: a.private,
                    span: a.span,
                };
                self.kinds.insert(msg_kind.name.clone(), msg_kind.clone());
                self.gen_tag_enum(&msg_kind);
                actor_msgs.push(msg_kind);
            }
        }
        for def in type_order(items, &actor_msgs, &used.compounds.list)? {
            match def {
                TypeDef::Item(Item::Shape(s)) => self.gen_shape(s),
                TypeDef::Item(Item::Kind(k)) | TypeDef::ActorMsg(k) => self.gen_kind(k),
                TypeDef::Item(Item::Task(_) | Item::Macro(_) | Item::GlobalRegion(_) | Item::Actor(_) | Item::Event(_)) => {}
                TypeDef::Compound(ty) => self.gen_compound(ty),
            }
        }
        for ty in &used.read {
            self.gen_read_number(ty);
        }
        for ty in &used.scanned {
            self.gen_scan_number(ty);
        }
        self.gen_sys_helpers(&used)?;
        self.gen_item_helpers(&used);
        self.gen_map_helpers(&used);
        self.gen_channel_helpers(&used);
        self.gen_compares(&used)?;
        self.gen_widens(&used)?;
        let mut copied = used.copied.list.clone();
        for slice in used
            .slice_copied
            .list
            .iter()
            .filter(|slice| self.copies_deep(slice))
        {
            if !copied.contains(slice) {
                copied.push(slice.clone());
            }
        }
        for slice in used
            .slice_concat
            .list
            .iter()
            .chain(&used.slice_append.list)
            .chain(&used.slice_prepend.list)
            .filter(|slice| self.copies_deep(slice))
        {
            if !copied.contains(slice) {
                copied.push(slice.clone());
            }
        }
        self.gen_copies(&copied);
        self.gen_join_helpers(&used);
        self.gen_closure_helpers(&used);
        self.w.blank();

        let shared: Vec<(String, &SharedField)> = items
            .iter()
            .filter_map(|item| match item {
                Item::Shape(s) if s.types.is_empty() => Some(s),
                _ => None,
            })
            .flat_map(|s| {
                s.shared
                    .iter()
                    .map(move |member| (shared_name(&s.name, &member.field.name), member))
            })
            .collect();
        for (name, member) in &shared {
            if member.safe {
                self.w.line(&format!(
                    "static {} {};",
                    c_type(&Type::Safe(Box::new(member.field.ty.clone()))),
                    name
                ));
            } else {
                self.w
                    .line(&format!("static {} {};", c_type(&member.field.ty), name));
            }
        }
        if !shared.is_empty() {
            self.w.blank();
        }

        for item in items {
            if let Item::Task(t) = item
                && t.types.is_empty()
            {
                self.w.line(&format!(
                    "{};",
                    signature(
                        t,
                        self.altering.contains(&t.name),
                        self.hidden_of(&t.name),
                        &|name| self.shapes.contains_key(name)
                    )
                ));
            }
        }
        for item in items {
            if let Item::Actor(a) = item {
                let actor_name = c_name(&a.name);
                let spawn_params: Vec<String> = a
                    .fields
                    .iter()
                    .map(|f| format!("{} {}", c_type(&f.ty), c_ident(&f.name)))
                    .collect();
                let spawn_sig = if spawn_params.is_empty() {
                    format!("static int64_t {}__spawn(void)", actor_name)
                } else {
                    format!("static int64_t {}__spawn({})", actor_name, spawn_params.join(", "))
                };
                self.w.line(&format!("static void {}__step(void*);", actor_name));
                self.w.line(&format!("{};", spawn_sig));
            }
        }
        self.w.blank();
        self.adapted.clear();
        for name in &used.task_values {
            self.gen_adapter(items, name);
        }
        for (name, ty) in &used.kept_tasks {
            self.w.line(&format!(
                "static {} {} = {};",
                ty,
                kept_task_name(name),
                self.task_value(name)
            ));
        }
        self.gen_writers(&used)?;
        self.gen_json_writers(&used)?;

        if let Some(Item::GlobalRegion(g)) = items.iter().find(|i| matches!(i, Item::GlobalRegion(_))) {
            let layout = Layout {
                shapes: &self.shapes,
                kinds: &self.kinds,
            };
            let mut static_bytes: usize = 0;
            for stmt in &g.stmts {
                if let StmtKind::Binding { names, mode, .. } = &stmt.kind
                    && *mode != Mode::Bind
                {
                    for b in names {
                        if let Some(ty) = &b.ty {
                            static_bytes = static_bytes.saturating_add(layout.of(ty).0);
                        }
                    }
                }
            }
            self.w.blank();
            self.w.line(&format!(
                "static struct {{\n    struct vela__rt__chunk* previous;\n    size_t size;\n    size_t used;\n    _Alignas(max_align_t) unsigned char data[{}];\n}} vela__global_storage = {{\n    .previous = NULL,\n    .size = {},\n    .used = {},\n    .data = {{0}}\n}};",
                g.capacity, g.capacity, static_bytes
            ));
            self.w.line(&format!(
                "static vela__rt__region vela__global_region[1] = {{{{\n    .newest = (vela__rt__chunk*)(void*)&vela__global_storage,\n    .closers = NULL,\n    .fixed_cap = {}\n}}}};",
                g.capacity
            ));
            for stmt in &g.stmts {
                if let StmtKind::Binding { names, safe, .. } = &stmt.kind {
                    for bound in names {
                        let ty = bound.ty.as_ref().ok_or_else(|| {
                            Error::internal_at(
                                bound.span,
                                format!("global variable '{}' has no type", bound.name),
                            )
                        })?;
                        for leaf in bound.leaves() {
                            self.global_vars.insert(leaf.name.clone());
                        }
                        if *safe {
                            let wrap_ty = Type::Safe(Box::new(ty.clone()));
                            self.w
                                .line(&format!("static {} {};", c_type(&wrap_ty), c_ident(&bound.name)));
                            self.safe_vars.insert(bound.name.clone());
                        } else {
                            self.w.line(&format!("static {} {};", c_type(ty), c_ident(&bound.name)));
                        }
                    }
                }
            }
        }

        for e in self.sorted_events() {
            if e.owner.is_some() && !e.shared {
                self.w.line(&format!(
                    "VELA__RT__MAYBE_UNUSED static void {}(struct {}* vela__this);",
                    Self::event_fn_name(&e),
                    mangle(e.owner.as_deref().unwrap_or_default())
                ));
            } else {
                let params = Self::capture_params(&e.captures);
                self.w.line(&format!("VELA__RT__MAYBE_UNUSED static void {}({});", Self::event_fn_name(&e), params));
            }
        }

        for item in items {
            if let Item::Actor(a) = item {
                self.gen_actor(a)?;
            }
            if let Item::Event(e) = item {
                self.gen_event(e)?;
            }
            if let Item::Task(t) = item {
                for e in events_in_task(&t.body) {
                    let mut owned = e.clone();
                    owned.in_task = Some(t.name.clone());
                    self.gen_event(&owned)?;
                }
            }
        }

        let doing_mark = self.w.out.len();
        let mut has_main = false;
        for item in items {
            if let Item::Task(t) = item
                && t.types.is_empty()
            {
                if t.name == "main" {
                    has_main = true;
                }
                self.gen_task(t)?;
            }
        }
        if !self.doing_helpers.is_empty() {
            let helpers = format!("{}\n", self.doing_helpers.join("\n"));
            self.w.out.insert_str(doing_mark, &helpers);
            self.doing_helpers.clear();
        }

        if self.test_harness {
            let tests: Vec<&TaskDef> = items
                .iter()
                .filter_map(|i| match i {
                    Item::Task(t) if t.is_test && !t.name.contains(MODULE_SEPARATOR) => Some(t),
                    _ => None,
                })
                .collect();
            let needs_sys = used.uses_sys
                || items.iter().any(
                    |i| matches!(i, Item::Task(t) if t.native && t.name.starts_with("std/sys.")),
                );
            self.w.blank();
            self.w.open("int main(int argc, char** argv)");
            if needs_sys {
                self.w.line("vela__rt__sys_init(argc, argv);");
            }
            if let Some(Item::GlobalRegion(g)) = items.iter().find(|i| matches!(i, Item::GlobalRegion(_))) {
                for stmt in &g.stmts {
                    self.gen_global_binding_init(stmt)?;
                }
            }
            for (name, member) in &shared {
                self.gen_shared_member_init(name, member)?;
            }
            for item in items {
                if let Item::Task(t) = item
                    && is_startup(&t.name)
                {
                    self.w.line(&format!("{}();", mangle(&t.name)));
                }
            }
            self.w.open("if (argc >= 2 && strcmp(argv[1], \"--list\") == 0)");
            for t in &tests {
                self.w.line(&format!("puts(\"{}\");", escape_c_string(&t.name)));
            }
            if !selective || needs_sched {
                self.w.line("vela__rt__sched_stop();");
            }
            self.w.line("return 0;");
            self.w.close();
            self.w.open("if (argc >= 2 && strncmp(argv[1], \"--run=\", 6) == 0)");
            self.w.line("long idx = strtol(argv[1] + 6, NULL, 10);");
            self.w.line("int test_status = 0;");
            for ev in self.sorted_events() {
                if ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Start) {
                    self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
                }
            }
            self.w.open("switch (idx)");
            for (idx, t) in tests.iter().enumerate() {
                self.w.open(&format!("case {}:", idx));
                match &t.ret {
                    Type::Or(_, error) => {
                        let ty = c_type(&t.ret);
                        self.w.line(&format!("{} res = {}();", ty, mangle(&t.name)));
                        self.w.open("if (!res.ok)");
                        self.w.line("vela__rt__region r[1] = { VELA__RT__REGION_EMPTY };");
                        self.w.line(&format!(
                            "vela__rt__text why = {}(r, res.error);",
                            text_function(error)
                        ));
                        self.w.line("fprintf(stderr, \"test failed: %.*s\\n\", (int)why.len, why.bytes);");
                        self.w.line("vela__rt__region_free(r);");
                        self.w.line("test_status = 1;");
                        self.w.close();
                    }
                    Type::Nothing => {
                        self.w.line(&format!("{}();", mangle(&t.name)));
                    }
                    _ => {
                        self.w.line(&format!("(void){}();", mangle(&t.name)));
                    }
                }
                self.w.line("break;");
                self.w.close();
            }
            self.w.open("default:");
            self.w.line("test_status = 2;");
            self.w.line("break;");
            self.w.close();
            self.w.close();
            for ev in self.sorted_events() {
                if ev.trigger == EventTrigger::Lifecycle(LifecycleKind::End) {
                    self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
                }
            }
            if !selective || needs_sched {
                self.w.line("vela__rt__sched_stop();");
            }
            self.w.line("return test_status;");
            self.w.close();
            if !selective || needs_sched {
                self.w.line("vela__rt__sched_stop();");
            }
            self.w.line("return 2;");
            self.w.close();
        } else if has_main {
            let needs_sys = used.uses_sys
                || items.iter().any(
                    |i| matches!(i, Item::Task(t) if t.native && t.name.starts_with("std/sys.")),
                );
            self.w.blank();
            // Output is C's usual: line by line to a terminal, in blocks to a
            // pipe or a file. `scan` flushes before it reads, and the runtime
            // flushes before it stops a program.
            if needs_sys {
                self.w.open("int main(int argc, char** argv)");
                self.w.line("vela__rt__sys_init(argc, argv);");
            } else {
                self.w.open("int main(void)");
            }
            if let Some(Item::GlobalRegion(g)) = items.iter().find(|i| matches!(i, Item::GlobalRegion(_))) {
                for stmt in &g.stmts {
                    self.gen_global_binding_init(stmt)?;
                }
            }
            for (name, member) in &shared {
                self.gen_shared_member_init(name, member)?;
            }
            for item in items {
                if let Item::Task(t) = item
                    && is_startup(&t.name)
                {
                    self.w.line(&format!("{}();", mangle(&t.name)));
                }
            }
            for ev in self.sorted_events() {
                if ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Start) {
                    self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
                }
            }
            self.w.line("vela_main();");
            for ev in self.sorted_events() {
                if ev.trigger == EventTrigger::Lifecycle(LifecycleKind::End) {
                    self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
                }
            }
            if !selective || needs_sched {
                self.w.line("vela__rt__sched_stop();");
            }
            self.w.line("return 0;");
            self.w.close();
        }

        Ok(std::mem::take(&mut self.w.out))
    }

    fn gen_repeat_fill_inplace(&mut self, dest: &str, ty: &Type, item: &Expr) -> Result<bool> {
        let Type::Array(elem, count) = ty else {
            return Ok(false);
        };
        if matches!(elem.as_ref(), Type::Safe(_)) {
            return Ok(false);
        }
        let val = self.gen_expr(item)?;
        let val_tmp = self.fresh_temp("fill");
        self.w
            .line(&format!("{} {} = {};", c_type(elem), val_tmp, val));
        self.w.open(&format!(
            "for (int64_t vela__fi = 0; vela__fi < INT64_C({}); vela__fi++)",
            count
        ));
        self.w.line(&format!("{}.items[vela__fi] = {};", dest, val_tmp));
        self.w.close();
        Ok(true)
    }

    fn gen_global_binding_init(&mut self, stmt: &Stmt) -> Result<()> {
        let StmtKind::Binding { names, safe, init, .. } = &stmt.kind else {
            return Ok(());
        };
        if let ([bound], [init_expr]) = (names.as_slice(), init.as_slice())
            && bound.parts.is_empty()
            && bound.name != DISCARD
            && let ExprKind::Repeat { value: item, .. } = &init_expr.kind
            && let Some(ty) = init_expr.ty.as_ref()
            && !matches!(ty, Type::Array(elem, _) if matches!(elem.as_ref(), Type::Safe(_)))
            && matches!(ty, Type::Array(_, _))
        {
            let name = c_ident(&bound.name);
            let dest = if *safe {
                self.w.line(&format!("vela__rt__safelock_init(&{}.lock);", name));
                format!("{}.value", name)
            } else {
                name
            };
            self.gen_repeat_fill_inplace(&dest, ty, item)?;
            return Ok(());
        }
        let values = self.gen_value_list(names.len(), init, stmt.span)?;
        for (bound, value) in names.iter().zip(values) {
            if *safe {
                self.w.line(&format!(
                    "vela__rt__safelock_init(&{}.lock);",
                    c_ident(&bound.name)
                ));
                self.w
                    .line(&format!("{}.value = {};", c_ident(&bound.name), value));
            } else {
                self.w.line(&format!("{} = {};", c_ident(&bound.name), value));
            }
        }
        Ok(())
    }

    fn gen_shared_member_init(&mut self, name: &str, member: &SharedField) -> Result<()> {
        let Some(value_expr) = &member.field.default else {
            return Err(Error::internal_at(
                member.field.span,
                "a shared field without its first value",
            ));
        };
        self.place = member.start.clone();
        if let ExprKind::Repeat { value: item, .. } = &value_expr.kind
            && let Some(ty) = value_expr.ty.as_ref()
            && !matches!(ty, Type::Array(elem, _) if matches!(elem.as_ref(), Type::Safe(_)))
            && matches!(ty, Type::Array(_, _))
        {
            let dest = if member.safe {
                self.w.line(&format!("vela__rt__safelock_init(&{}.lock);", name));
                format!("{}.value", name)
            } else {
                name.to_string()
            };
            self.gen_repeat_fill_inplace(&dest, ty, item)?;
            self.place = None;
            return Ok(());
        }
        let value = self.gen_expr(value_expr)?;
        self.place = None;
        if member.safe {
            self.w
                .line(&format!("vela__rt__safelock_init(&{}.lock);", name));
            self.w.line(&format!("{}.value = {};", name, value));
        } else {
            self.w.line(&format!("{} = {};", name, value));
        }
        Ok(())
    }

    fn hidden_of_type(&self, task: &TaskType) -> Vec<bool> {
        task.params
            .iter()
            .zip(&task.taken)
            .map(|(param, how)| {
                matches!(how, Taken::Value | Taken::Flex | Taken::Bind)
                    && self.c_layout(param).0 > HIDDEN_ABOVE
            })
            .collect()
    }

    fn gen_task_type(&mut self, ty: &Type) {
        if let Type::Closure(closure) = ty {
            let task = &closure.task;
            let hidden = self.hidden_of_type(task);
            let params: Vec<String> = std::iter::once("void*".to_string())
                .chain(
                    task.params
                        .iter()
                        .zip(&task.taken)
                        .zip(&hidden)
                        .map(|((param, how), hidden)| task_param_c(param, how, *hidden)),
                )
                .collect();
            self.w.line(&format!(
                "typedef struct {{ {} (*call)({}); void* kept; }} {};",
                c_type(&task.ret),
                params.join(", "),
                c_type(ty)
            ));
            return;
        }
        let Type::Task(task) = ty else { return };
        let hidden = self.hidden_of_type(task);
        let params: Vec<String> = task
            .params
            .iter()
            .zip(&task.taken)
            .zip(&hidden)
            .map(|((param, how), hidden)| task_param_c(param, how, *hidden))
            .collect();
        let params = if params.is_empty() {
            "void".to_string()
        } else {
            params.join(", ")
        };
        self.w.line(&format!(
            "typedef {} (*{})({});",
            c_type(&task.ret),
            c_type(ty),
            params
        ));
    }

    fn gen_closure_helpers(&mut self, used: &UsedTypes) {
        for ty in &used.tasks {
            let Type::Closure(closure) = ty else { continue };
            let task = &closure.task;
            let hidden = self.hidden_of_type(task);
            let params: Vec<String> = task
                .params
                .iter()
                .zip(&task.taken)
                .zip(&hidden)
                .enumerate()
                .map(|(i, ((param, how), hidden))| {
                    format!("{} v{}", task_param_c(param, how, *hidden), i)
                })
                .collect();
            let args: Vec<String> = (0..task.params.len()).map(|i| format!("v{}", i)).collect();
            let send = if task.ret == Type::Nothing {
                ""
            } else {
                "return "
            };
            let ret = c_type(&task.ret);
            let word = type_word(ty);
            let given = std::iter::once(format!("{} f", c_type(ty)))
                .chain(params.iter().cloned())
                .collect::<Vec<_>>()
                .join(", ");
            let passed = std::iter::once("f.kept".to_string())
                .chain(args.iter().cloned())
                .collect::<Vec<_>>()
                .join(", ");
            self.w.line(&format!(
                "static inline {} vela__call__{}({}) {{ {}f.call({}); }}",
                ret, word, given, send, passed
            ));
            let plain = c_type(&Type::Task(Box::new(task.clone())));
            let kept = std::iter::once("void* kept".to_string())
                .chain(params)
                .collect::<Vec<_>>()
                .join(", ");
            self.w.line(&format!(
                "static inline {} vela__plain__{}({}) {{ {}(*({}*)kept)({}); }}",
                ret,
                word,
                kept,
                send,
                plain,
                args.join(", ")
            ));
        }
    }

    /// Emits an ABI wrapper when a named task with hidden-ptr or native ABI is used as a function value.
    fn gen_adapter(&mut self, items: &[Item], name: &str) {
        let Some(t) = items.iter().find_map(|item| match item {
            Item::Task(t) if t.name == name => Some(t),
            _ => None,
        }) else {
            return;
        };
        let alters = self.altering.contains(name);
        let taken = t
            .params
            .iter()
            .map(|param| {
                if param.ty == Type::Region {
                    Taken::Region(param.name.clone())
                } else if param.passing.is_ref() {
                    Taken::Place(param.passing)
                } else if alters && param.name == THIS {
                    Taken::Place(Passing::FlexRef)
                } else {
                    Taken::Value
                }
            })
            .collect();
        let task = TaskType {
            params: t.params.iter().map(|param| param.ty.clone()).collect(),
            taken,
            ret: t.ret.clone(),
        };
        let wanted = self.hidden_of_type(&task);
        let own = self.hidden_of(name).to_vec();
        if wanted == own {
            return;
        }
        let params: Vec<String> = task
            .params
            .iter()
            .zip(&task.taken)
            .zip(&wanted)
            .enumerate()
            .map(|(i, ((param, how), hidden))| {
                format!("{} v{}", task_param_c(param, how, *hidden), i)
            })
            .collect();
        let args: Vec<String> = wanted
            .iter()
            .zip(own.iter().chain(std::iter::repeat(&false)))
            .enumerate()
            .map(|(i, (wanted, own))| match (wanted, own) {
                (true, false) => format!("*v{}", i),
                (false, true) => format!("&v{}", i),
                _ => format!("v{}", i),
            })
            .collect();
        let (params, args): (Vec<String>, Vec<String>) = match t.kept {
            Some(_) => (
                std::iter::once(format!("void* {}", KEPT_PARAM))
                    .chain(params)
                    .collect(),
                std::iter::once(KEPT_PARAM.to_string())
                    .chain(args)
                    .collect(),
            ),
            None => (params, args),
        };
        let params = if params.is_empty() {
            "void".to_string()
        } else {
            params.join(", ")
        };
        let call = format!("{}({})", mangle(name), args.join(", "));
        self.w.open(&format!(
            "static {} {}({})",
            c_type(&t.ret),
            adapter_name(name),
            params
        ));
        self.w.line(&if t.ret == Type::Nothing {
            format!("{};", call)
        } else {
            format!("return {};", call)
        });
        self.w.close();
        self.adapted.insert(name.to_string());
    }

    fn task_value(&self, name: &str) -> String {
        if self.adapted.contains(name) {
            adapter_name(name)
        } else {
            mangle(name)
        }
    }

    fn gen_closure(&mut self, e: &Expr, lambda: &str, region: &str) -> Result<String> {
        let kept = kept_name(lambda);
        let fields: Vec<Field> = self
            .shapes
            .get(&kept)
            .map(|shape| shape.fields.clone())
            .ok_or_else(|| {
                Error::internal_at(
                    e.span,
                    format!("no block for what lambda '{}' keeps", lambda),
                )
            })?;
        let mut values = Vec::new();
        for field in &fields {
            let value = if field.ty == Type::Region {
                c_ident(&field.name)
            } else if field.passing.is_safe() {
                let mut var = Expr::new(ExprKind::Var(field.name.clone()), e.span);
                var.ty = field.ty.ptr_inner().cloned();
                format!("({})({})", c_type(&field.ty), self.gen_safe_wrapper_ptr(&var)?)
            } else if field.passing.is_ref() {
                let mut var = Expr::new(ExprKind::Var(field.name.clone()), e.span);
                var.ty = field.ty.ptr_inner().cloned();
                format!("({})({})", c_type(&field.ty), self.gen_address(&var)?)
            } else {
                let mut var = Expr::new(ExprKind::Var(field.name.clone()), e.span);
                var.ty = Some(field.ty.clone());
                self.gen_expr(&var)?
            };
            values.push(format!(".{} = {}", c_ident(&field.name), value));
        }
        Ok(format!(
            "(({0}){{ {1}, vela__rt__new({2}, &({3}){{ {4} }}, sizeof({3}), _Alignof({3})) }})",
            c_type(e.ty()?),
            self.task_value(lambda),
            c_ident(region),
            mangle(&kept),
            values.join(", ")
        ))
    }

    fn gen_invoke(&mut self, e: &Expr, callee: &Expr, args: &[Expr]) -> Result<String> {
        let (task, call) = match callee.ty()? {
            Type::Task(task) => (task.as_ref(), None),
            Type::Closure(closure) => (
                &closure.task,
                Some(format!("vela__call__{}", type_word(callee.ty()?))),
            ),
            _ => {
                return Err(Error::internal_at(
                    e.span,
                    "a call of a value that holds no task",
                ));
            }
        };
        let task = &task.clone();
        let mut safe_mask = vec![false];
        safe_mask.extend((0..task.params.len()).map(|i| task.passing(i).is_safe()));
        let mut hidden = vec![false];
        hidden.extend(self.hidden_of_type(task));
        let operands: Vec<&Expr> = std::iter::once(callee).chain(args).collect();
        let values = if safe_mask.contains(&true) || hidden.contains(&true) {
            self.gen_call_operands_with_safe(&operands, &safe_mask, &hidden, true)?
        } else {
            self.gen_operands(&operands)?
        };
        let Some((function, values)) = values.split_first() else {
            return Err(Error::internal_at(
                e.span,
                "a call without the value it calls",
            ));
        };
        if let Some(call) = call {
            let given: Vec<String> = std::iter::once(function.clone())
                .chain(values.iter().cloned())
                .collect();
            return Ok(format!("{}({})", call, given.join(", ")));
        }
        Ok(format!("({})({})", function, values.join(", ")))
    }

    fn hidden_of(&self, task: &str) -> &[bool] {
        self.hidden_params.get(task).map_or(&[], Vec::as_slice)
    }

    fn is_hidden(&self, t: &TaskDef, p: &Field, alters: bool) -> bool {
        !t.native
            && p.passing == Passing::Copy
            && p.ty != Type::Region
            && !(alters && p.name == THIS)
            && self.c_layout(&p.ty).0 > HIDDEN_ABOVE
    }

    fn c_layout(&self, ty: &Type) -> (usize, usize) {
        Layout {
            shapes: &self.shapes,
            kinds: &self.kinds,
        }
        .of(ty)
    }

    fn fresh_temp(&mut self, prefix: &str) -> String {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format!("vela__{}__{}", prefix, n)
    }

    fn shown_region(&mut self) -> String {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format!("shown__{}", n)
    }

    fn gen_shape(&mut self, s: &ShapeDef) {
        self.w.open(&format!("struct {}", mangle(&s.name)));
        let has_listenable_events = self.events.values().any(|e| {
            (e.owner.as_deref() == Some(&s.name)
                || e.owner.as_deref().is_some_and(|o| unqualified(o) == unqualified(&s.name)))
                && !e.shared
                && !e.auto
        });
        if has_listenable_events {
            self.w.line("uint32_t vela__events__;");
        }
        if s.fields.is_empty() && !has_listenable_events {
            // ISO C has no empty structs.
            self.w.line("char vela__empty__;");
        }
        for field in &s.fields {
            self.w
                .line(&format!("{} {};", c_type(&field.ty), c_ident(&field.name)));
        }
        self.w.close_with(";");
    }

    fn gen_tag_enum(&mut self, k: &KindDef) {
        let tag_type = tag_type(&k.name);
        self.w.open(&format!("typedef enum {}", tag_type));
        for v in &k.variants {
            self.w.line(&format!("{},", tag_value(&k.name, &v.tag)));
        }
        self.w.close_with(&format!(" {};", tag_type));
    }

    fn macro_value(&mut self, value: &Expr) -> Result<String> {
        if *value.ty()? == Type::Int
            && let Some(n) = const_i64(value)
        {
            return Ok(if n == i64::MIN {
                "(-INT64_C(9223372036854775807) - 1)".to_string()
            } else {
                format!("INT64_C({})", n)
            });
        }
        Ok(match (&value.kind, value.ty()?) {
            (ExprKind::IntLit(n), _) => format!("((uint8_t){})", n),
            _ => self.gen_expr(value)?,
        })
    }

    fn gen_kind(&mut self, k: &KindDef) {
        self.w.open(&format!("struct {}", mangle(&k.name)));
        self.w.line(&format!("{} tag;", tag_type(&k.name)));
        // Variants without a payload have no union member, and a kind with no
        // payloads at all has no union (ISO C has no empty unions).
        if k.variants.iter().any(|v| !v.payload.is_empty()) {
            self.w.open("union");
            for v in &k.variants {
                if !v.payload.is_empty() {
                    self.w.open("struct");
                    for field in &v.payload {
                        self.w
                            .line(&format!("{} {};", c_type(&field.ty), c_ident(&field.name)));
                    }
                    self.w.close_with(&format!(" {};", c_ident(&v.tag)));
                }
            }
            self.w.close_with(" data;");
        }
        self.w.close_with(";");
    }

    fn gen_actor(&mut self, a: &ActorDef) -> Result<()> {
        let actor_name = c_name(&a.name);
        let msg_struct = mangle(&format!("{}Msg", a.name));
        let ctx_struct = format!("vela_actor__{}__ctx", actor_name);

        // Context struct
        self.w.open(&format!("typedef struct {}", ctx_struct));
        self.w.line("int64_t mailbox;");
        for field in &a.fields {
            self.w.line(&format!("{} {};", c_type(&field.ty), c_ident(&field.name)));
        }
        self.w.close_with(&format!(" {};", ctx_struct));

        // Worker step function
        self.ret = Type::Nothing;
        self.regions.clear();
        self.block_commitments.clear();
        self.commit_var_scopes.clear();
        self.pending_commit_scope = None;
        self.results.clear();
        self.pointers.clear();
        self.hidden.clear();
        self.safe_vars.clear();
        self.safe_regions.clear();
        self.block_safe_vars.clear();
        self.block_safe_arrays.clear();
        self.safe_cleanups.clear();
        self.escaped_locals.clear();
        self.int_ranges.clear();
        self.fresh_unique_slices.clear();
        self.unchecked_adds.clear();
        self.task = format!("{}__step", actor_name);

        self.w.open(&format!("static void {}__step(void* vela__raw_ctx)", actor_name));
        self.w.line(&format!("{}* vela__ctx = ({}*)vela__raw_ctx;", ctx_struct, ctx_struct));
        self.w.line("int64_t mailbox = vela__ctx->mailbox;");
        for field in &a.fields {
            self.w.line(&format!(
                "{} {} = vela__ctx->{};",
                c_type(&field.ty),
                c_ident(&field.name),
                c_ident(&field.name)
            ));
            self.w.line(&format!("(void){};", c_ident(&field.name)));
        }

        self.w.line(&format!("{} msg;", msg_struct));
        self.w.line("size_t vela__limit = 16;");
        self.w.open("while (vela__limit > 0 && vela__rt__chan_try_recv(mailbox, &msg))");
        self.w.line("vela__limit--;");
        self.w.open("switch (msg.tag)");
        for handler in &a.handlers {
            let tag_val = tag_value(&format!("{}Msg", a.name), &handler.name);
            self.w.line(&format!("case {}:", tag_val));
            self.w.open("");
            for param in &handler.params {
                self.w.line(&format!(
                    "{} {} = msg.data.{}.{};",
                    c_type(&param.ty),
                    c_ident(&param.name),
                    c_ident(&handler.name),
                    c_ident(&param.name)
                ));
                self.w.line(&format!("(void){};", c_ident(&param.name)));
            }
            self.escaped_locals = collect_escaped_locals(&handler.body);
            self.enter_block_for(&handler.body);
            for stmt in &handler.body {
                self.gen_stmt(stmt)?;
            }
            self.leave_block(&handler.body);
            self.escaped_locals.clear();
            self.w.line("break;");
            self.w.close();
        }
        self.w.close(); // switch
        self.w.close(); // while

        // Persist updated fields back to context
        for field in &a.fields {
            self.w.line(&format!(
                "vela__ctx->{} = {};",
                c_ident(&field.name),
                c_ident(&field.name)
            ));
        }

        // Reschedule if more messages remain, or park/free
        self.w.line("vela__rt__chan* chan = vela__rt__chan_of(mailbox);");
        self.w.open("if (chan == NULL)");
        self.w.line("free(vela__ctx);");
        self.w.line("return;");
        self.w.close();
        self.w.open("else");
        self.w.line("int vela__actor_state = vela__rt__chan_actor_park(chan);");
        self.w.open("if (vela__actor_state == 1)");
        self.w.line("vela__rt__chan_unpin(chan);");
        self.w.line(&format!("vela__rt__sched_submit({}__step, vela__ctx);", actor_name));
        self.w.line("return;");
        self.w.close();
        self.w.open("if (vela__actor_state == 2)");
        self.w.line("vela__rt__chan_unpin(chan);");
        self.w.line("free(vela__ctx);");
        self.w.line("vela__rt__chan_destroy(mailbox);");
        self.w.line("return;");
        self.w.close();
        self.w.line("vela__rt__chan_unpin(chan);");
        self.w.close();

        self.w.close(); // step func

        // Spawn function
        let spawn_params: Vec<String> = a
            .fields
            .iter()
            .map(|f| format!("{} {}", c_type(&f.ty), c_ident(&f.name)))
            .collect();
        let spawn_sig = if spawn_params.is_empty() {
            format!("static int64_t {}__spawn(void)", actor_name)
        } else {
            format!("static int64_t {}__spawn({})", actor_name, spawn_params.join(", "))
        };

        self.w.open(&spawn_sig);
        self.w.line(&format!("int64_t mailbox = vela__rt__chan_new(32, sizeof({}));", msg_struct));
        self.w.line(&format!("{}* vela__ctx = ({}*)malloc(sizeof({}));", ctx_struct, ctx_struct, ctx_struct));
        self.w.open("if (vela__ctx == NULL)");
        self.w.line("vela__rt__out_of_memory();");
        self.w.close();
        self.w.line("vela__ctx->mailbox = mailbox;");
        for field in &a.fields {
            self.w.line(&format!("vela__ctx->{0} = {0};", c_ident(&field.name)));
        }
        self.w.line(&format!("vela__rt__chan_attach_actor(mailbox, {}__step, vela__ctx);", actor_name));
        self.w.line("return mailbox;");
        self.w.close();

        Ok(())
    }

    fn gen_event(&mut self, e: &EventDef) -> Result<()> {
        let is_member = e.owner.is_some() && !e.shared;
        self.ret = Type::Nothing;
        self.task = e.name.clone();
        self.current_event = Some(Self::event_key(e));
        self.current_task_name = None;
        self.current_task_owner = None;
        self.current_task_has_this = false;
        self.const_vars.clear();
        self.int_ranges.clear();
        self.fresh_unique_slices.clear();
        self.unchecked_adds.clear();
        self.regions.clear();
        self.block_commitments.clear();
        self.commit_var_scopes.clear();
        self.pending_commit_scope = None;
        self.loops.clear();
        self.results.clear();
        self.block_vars.clear();
        self.block_events.clear();
        self.active_events.clear();
        self.safe_vars.clear();
        self.safe_regions.clear();
        self.block_safe_vars.clear();
        self.block_safe_arrays.clear();
        self.safe_cleanups.clear();
        // An in-task event takes its captured locals by pointer: regions as
        // the pointer itself (they are arrays), everything else by address.
        for (i, (name, ty, read_only)) in e.captures.iter().enumerate() {
            // Regions keep their own C name: the body emits the name where a
            // pointer-decay is expected, and the parameter is that pointer.
            let param = if matches!(ty, Type::Region) {
                c_ident(name)
            } else {
                format!("vela__cap_{}", i)
            };
            self.renames
                .insert(name.clone(), (param, matches!(ty, Type::Region)));
            if *read_only {
                self.const_vars.insert(name.clone());
            }
        }
        if is_member && let Some(shape) = &e.owner {
            self.pointers = [THIS.to_string()].into_iter().collect();
            self.w.open(&format!("VELA__RT__MAYBE_UNUSED static void {}(struct {}* vela__this)", Self::event_fn_name(e), mangle(shape)));
        } else {
            self.pointers.clear();
            let params = Self::capture_params(&e.captures);
            self.w
                .open(&format!("VELA__RT__MAYBE_UNUSED static void {}({})", Self::event_fn_name(e), params));
        }

        if let Some(cond) = &e.cond {
            let mut parts = Vec::new();
            for part in cond.parts() {
                parts.push(self.gen_condition(&part.value)?);
            }
            if !parts.is_empty() {
                self.w.line(&format!("if (!({})) return;", parts.join(" && ")));
            }
        }

        self.escaped_locals = collect_escaped_locals(&e.body);
        self.gen_block(&e.body)?;
        self.escaped_locals.clear();
        self.w.close();
        self.current_event = None;
        self.renames.clear();
        Ok(())
    }

    /// Whether an event belongs to a shape, by its qualified or plain name.
    fn event_belongs_to(&self, owner: Option<&str>, shape: &str) -> bool {
        owner == Some(shape) || owner.is_some_and(|o| unqualified(o) == unqualified(shape))
    }

    /// The listen-gated (non-auto) member events of a shape, in mask order.
    fn listenable_event_names(&self, shape: &str) -> Vec<String> {
        let mut names: Vec<String> = self
            .events
            .values()
            .filter(|e| self.event_belongs_to(e.owner.as_deref(), shape) && !e.shared && !e.auto)
            .map(|e| e.name.clone())
            .collect();
        names.sort();
        names
    }

    /// Emits calls for member events of `shape` matching `filter`. `addr` is a
    /// C pointer to the value ("vela__this" or "&(x)"); `place` reads the
    /// listen mask ("(*vela__this)" or "(x)"). Auto events call directly; the
    /// others go through the instance's `vela__events__` bitmask.
    fn gen_member_hook(
        &mut self,
        shape: &str,
        addr: &str,
        place: &str,
        filter: impl Fn(&EventDef) -> bool,
    ) -> Result<()> {
        if self.events.is_empty() {
            return Ok(());
        }
        let listenable = self.listenable_event_names(shape);
        for ev in self.sorted_events() {
            if !self.event_belongs_to(ev.owner.as_deref(), shape) || ev.shared || !filter(&ev) {
                continue;
            }
            if ev.auto {
                self.w.line(&format!(
                    "{}__{}({});",
                    mangle(shape),
                    mangle(&ev.name),
                    addr
                ));
            } else if let Some(idx) = listenable.iter().position(|n| n == &ev.name) {
                self.w.line(&format!(
                    "if ((({}).vela__events__) & (1u << {})) {{ {}__{}({}); }}",
                    place,
                    idx,
                    mangle(shape),
                    mangle(&ev.name),
                    addr
                ));
            }
        }
        Ok(())
    }

    /// Emits calls for the shared events of `shape` matching `filter`. Shared
    /// events are always active and take no `this`.
    fn gen_shared_hook(&mut self, shape: &str, filter: impl Fn(&EventDef) -> bool) {
        if self.events.is_empty() {
            return;
        }
        for ev in self.sorted_events() {
            if ev.shared && self.event_belongs_to(ev.owner.as_deref(), shape) && filter(&ev) {
                self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
            }
        }
    }

    /// Emits calls for top-level events (outside any shape) matching `filter`.
    fn gen_toplevel_hook(&mut self, filter: impl Fn(&EventDef) -> bool) {
        if self.events.is_empty() {
            return;
        }
        for ev in self.sorted_events() {
            if ev.owner.is_none() && ev.in_task.is_none() && filter(&ev) {
                self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
            }
        }
    }

    /// The shape a freshly-made value belongs to, when the expression is a
    /// shape literal or `new Shape(...)` — the places `on init` fires.
    fn made_shape(&self, e: &Expr) -> Option<String> {
        match &e.kind {
            ExprKind::StructInit { name, .. } => Some(name.clone()),
            ExprKind::New { ty, value, .. } => match ty.as_ref() {
                Type::Named(name, _) => Some(name.clone()),
                _ => match &value.kind {
                    ExprKind::StructInit { name, .. } => Some(name.clone()),
                    _ => None,
                },
            },
            _ => None,
        }
    }

    /// Emits the `on init` hooks for a value of `shape` now held at `addr`.
    fn gen_init_hooks(&mut self, shape: &str, addr: &str, place: &str) -> Result<()> {
        self.gen_member_hook(shape, addr, place, |ev| {
            ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Init)
        })?;
        self.gen_shared_hook(shape, |ev| {
            ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Init)
        });
        Ok(())
    }

    /// Emits the `on drop` hooks for a named variable (its C name) of a shape
    /// with drop events.
    fn gen_drop_hooks(&mut self, name: &str, shape: &str) -> Result<()> {
        self.gen_member_hook(shape, &format!("&({})", c_ident(name)), &format!("({})", c_ident(name)), |ev| {
            ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Drop)
        })?;
        self.gen_shared_hook(shape, |ev| {
            ev.trigger == EventTrigger::Lifecycle(LifecycleKind::Drop)
        });
        Ok(())
    }

    /// Whether a shape has any drop events (member or shared).
    fn has_drop_events(&self, shape: &str) -> bool {
        self.events.values().any(|e| {
            self.event_belongs_to(e.owner.as_deref(), shape)
                && e.trigger == EventTrigger::Lifecycle(LifecycleKind::Drop)
        })
    }

    fn gen_mutation_trigger(&mut self, place: &Expr) -> Result<()> {
        if self.events.is_empty() {
            return Ok(());
        }
        match &place.kind {
            ExprKind::Field(base, field_name) => {
                let is_this = matches!(&base.kind, ExprKind::Var(v) if v == THIS);
                let shape_name = base.ty().ok().and_then(|t| match t {
                    Type::Named(s, _) => Some(s.clone()),
                    _ => None,
                });
                if let Some(shape) = shape_name {
                    let matching_events: Vec<EventDef> = self
                        .sorted_events()
                        .into_iter()
                        .filter(|e| {
                            (e.owner.as_deref() == Some(&shape)
                                || e.owner.as_deref().is_some_and(|o| unqualified(o) == unqualified(&shape)))
                                && !e.shared
                                && trigger_matches_field(field_name, e)
                        })
                        .collect();

                    let mut listenable_events: Vec<String> = self
                        .events
                        .values()
                        .filter(|e| {
                            (e.owner.as_deref() == Some(&shape)
                                || e.owner.as_deref().is_some_and(|o| unqualified(o) == unqualified(&shape)))
                                && !e.shared
                                && !e.auto
                        })
                        .map(|e| e.name.clone())
                        .collect();
                    listenable_events.sort();

                    if is_this {
                        for ev in matching_events {
                            if ev.auto {
                                self.w.line(&format!("{}__{}(vela__this);", mangle(&shape), mangle(&ev.name)));
                            } else if let Some(idx) = listenable_events.iter().position(|n| n == &ev.name) {
                                self.w.line(&format!(
                                    "if (vela__this->vela__events__ & (1u << {})) {{ {}__{}(vela__this); }}",
                                    idx, mangle(&shape), mangle(&ev.name)
                                ));
                            }
                        }
                    } else {
                        let base_place = self.gen_place(base)?;
                        for ev in matching_events {
                            if ev.auto {
                                self.w.line(&format!("{}__{}(&({}));", mangle(&shape), mangle(&ev.name), base_place));
                            } else if let Some(idx) = listenable_events.iter().position(|n| n == &ev.name) {
                                self.w.line(&format!(
                                    "if ((({}).vela__events__) & (1u << {})) {{ {}__{}(&({})); }}",
                                    base_place, idx, mangle(&shape), mangle(&ev.name), base_place
                                ));
                            }
                        }
                    }
                }
                if matches!(&base.kind, ExprKind::Field(..)) {
                    self.gen_mutation_trigger(base)?;
                }
            }
            ExprKind::Shared { shape, field } => {
                // A write to a shape's shared field fires the shape's shared
                // events watching it (bare or qualified name), the shape's
                // shared on-change, and top-level events naming the field.
                self.gen_shared_hook(shape, |ev| match &ev.trigger {
                    EventTrigger::Change(targets) => targets.iter().any(|t| {
                        !t.starts_with('.')
                            && (t == field || t == &format!("{}.{}", unqualified(shape), field))
                    }),
                    EventTrigger::Lifecycle(LifecycleKind::Change) => true,
                    _ => false,
                });
                self.gen_toplevel_hook(|ev| match &ev.trigger {
                    EventTrigger::Change(targets) => targets.iter().any(|t| {
                        !t.starts_with('.')
                            && (t == field || t == &format!("{}.{}", unqualified(shape), field))
                    }),
                    _ => false,
                });
            }
            ExprKind::Var(var_name) => {
                let matching_events: Vec<EventDef> = self
                    .sorted_events()
                    .into_iter()
                    .filter(|e| {
                        e.owner.is_none()
                            && trigger_matches_var(var_name, e)
                            && match e.in_task.as_deref() {
                                None => true,
                                Some(_) => self.active_events.contains(&Self::event_key(e)),
                            }
                    })
                    .collect();
                for ev in matching_events {
                    let args: Vec<String> = ev
                        .captures
                        .iter()
                        .map(|(name, ty, _)| {
                            if let Some((param, _)) = self.renames.get(name) {
                                param.clone()
                            } else if matches!(ty, Type::Region) || self.pointers.contains(name) {
                                c_ident(name)
                            } else {
                                format!("&{}", c_ident(name))
                            }
                        })
                        .collect();
                    self.w.line(&format!("{}({});", Self::event_fn_name(&ev), args.join(", ")));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The struct of a `maybe T` (`has`, `value`), a `T ~ E` (`ok`, `value`,
    /// `error`; no `value` for `nothing ~ E`), several results (`r0`, `r1`, …),
    /// an array (`items`), or a slice (`items`, a pointer, `len`, and `room`,
    /// where `add` puts more items; see `vela__rt__items_insert`). A
    /// `maybe`'s and an `or`'s members are always initialized, so either can be
    /// read.
    fn gen_compound(&mut self, ty: &Type) {
        if let Type::Map(key, value, _) = ty {
            self.w.open(&format!("struct {}", compound_name(ty)));
            self.w.line(&format!("{}* keys;", c_type(key)));
            self.w.line(&format!("{}* values;", c_type(value)));
            if !is_scalar_map_key(key) {
                self.w.line("uint64_t* hashes;");
            }
            self.w.line("uint64_t* alive;");
            self.w.line("uint8_t* ctrl;");
            self.w.line("uint32_t* slots;");
            self.w.line("int64_t used;");
            self.w.line("int64_t live;");
            self.w.line("int64_t cap;");
            self.w.line("uint64_t mask;");
            self.w.line("uint32_t iter_depth;");
            self.w.line("bool heap_backed;");
            self.w.line("vela__rt__region* region;");
            self.w.close_with(";");
            return;
        }
        self.w.open(&format!("struct {}", c_type(ty)));
        match ty {
            Type::Results(types) => {
                for (i, result) in types.iter().enumerate() {
                    self.w
                        .line(&format!("{} {};", c_type(result), result_member(i)));
                }
            }
            Type::Tuple(items) => {
                for (i, item) in items.iter().enumerate() {
                    self.w
                        .line(&format!("{} {};", c_type(item), tuple_member(i)));
                }
            }
            Type::Maybe(inner) => {
                self.w.line("bool has;");
                self.w.line(&format!("{} value;", c_type(inner)));
            }
            Type::Array(items, count) => {
                self.w.line(&format!("{} items[{}];", c_type(items), count))
            }
            Type::Slice(items, _) => {
                self.w.line(&format!("{}* items;", c_type(items)));
                self.w.line("int64_t len;");
                self.w.line("vela__rt__room* room;");
            }
            Type::Safe(inner) => {
                self.w.line("vela__rt__safelock_t lock;");
                self.w.line(&format!("{} value;", c_type(inner)));
            }
            Type::Or(value, error) => {
                self.w.line("bool ok;");
                if **value != Type::Nothing {
                    self.w.line(&format!("{} value;", c_type(value)));
                }
                self.w.line(&format!("{} error;", c_type(error)));
            }
            _ => {}
        }
        self.w.close_with(";");
    }

    /// Marks generated static inline map helpers MAYBE_UNUSED to suppress unused warnings.
    fn gen_map_helpers(&mut self, used: &UsedTypes) {
        for key in &used.map_keys {
            let (ctype, word) = (c_type(key), type_word(key));
            let hash = match key {
                Type::Text(_) => {
                    "vela__rt__hash_bytes(vela__rt__hash_seed(), k.bytes, k.len)".to_string()
                }
                Type::Ptr(..) => {
                    "vela__rt__mix((uint64_t)(uintptr_t)k ^ vela__rt__hash_seed())".to_string()
                }
                Type::Tuple(items) => {
                    let mut h = "vela__rt__hash_seed()".to_string();
                    for (i, item) in items.iter().enumerate() {
                        h = format!(
                            "vela__rt__mix({} ^ vela__hash__{}(k.{}))",
                            h,
                            type_word(item),
                            tuple_member(i)
                        );
                    }
                    h
                }
                _ => "vela__rt__mix((uint64_t)k ^ vela__rt__hash_seed())".to_string(),
            };
            let same = match key {
                Type::Text(_) => "vela__rt__text_eq(a, b)".to_string(),
                Type::Tuple(items) => items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        format!(
                            "vela__keyeq__{}(a.{1}, b.{1})",
                            type_word(item),
                            tuple_member(i)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" && "),
                _ => "a == b".to_string(),
            };
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline uint64_t vela__hash__{}({} k)",
                word, ctype
            ));
            self.w.line(&format!("return {};", hash));
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline bool vela__keyeq__{0}({1} a, {1} b)",
                word, ctype
            ));
            self.w.line(&format!("return {};", same));
            self.w.close();
        }
        for map in used
            .compounds
            .iter()
            .filter(|ty| matches!(ty, Type::Map(..)))
        {
            let Type::Map(key, value, _) = map else {
                continue;
            };
            let (m, keep_hash) = (compound_name(map), !is_scalar_map_key(key));
            let (k, v) = (c_type(key), c_type(value));
            let maybe = c_type(&Type::Maybe(value.clone()));
            // A maybe of a pointer is the pointer, NULL for none.
            let pointer = is_pointer(value);
            let none = if pointer {
                "NULL".to_string()
            } else {
                format!("({}){{ .has = false }}", maybe)
            };
            let some = |x: &str| {
                if pointer {
                    x.to_string()
                } else {
                    format!("({}){{ .has = true, .value = {} }}", maybe, x)
                }
            };
            let hash = format!("vela__rt__kept_hash(vela__hash__{}(key))", type_word(key));
            let hash_at = |i: &str| {
                if keep_hash {
                    format!("m->hashes[{}]", i)
                } else {
                    format!(
                        "vela__rt__kept_hash(vela__hash__{}(m->keys[{}]))",
                        type_word(key),
                        i
                    )
                }
            };
            let same = |a: &str| format!("vela__keyeq__{}({}, key)", type_word(key), a);
            let name = |what: &str| item_helper(what, map);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static void {}(int64_t handle)",
                name("map_free")
            ));
            self.w.line(&format!("{}* m = ({}*)(uintptr_t)handle;", m, m));
            self.w.line("if (m->heap_backed) { free(m->keys); }");
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {}* {}(vela__rt__region* r, int64_t hint)",
                m,
                name("map_new")
            ));
            self.w.line(&format!(
                "{0}* m = vela__rt__region_alloc(r, sizeof({0}), _Alignof({0}));",
                m
            ));
            self.w.open("if (hint <= 0)");
            self.w.line("m->keys = NULL;");
            self.w.line("m->values = NULL;");
            if keep_hash {
                self.w.line("m->hashes = NULL;");
            }
            self.w.line("m->alive = NULL;");
            self.w.line("m->ctrl = (uint8_t*)vela__rt__map_empty_ctrl;");
            self.w.line("m->slots = NULL;");
            self.w.line("m->used = 0;");
            self.w.line("m->live = 0;");
            self.w.line("m->cap = 0;");
            self.w.line("m->mask = 0;");
            self.w.line("m->iter_depth = 0;");
            self.w.line("m->heap_backed = false;");
            self.w.line("m->region = r;");
            self.w.line("if (VELA__RT__UNLIKELY(r->spliceable)) { vela__rt__region_track_ref(r, &m->region); }");
            self.w.line("return m;");
            self.w.close();
            self.w.line("int64_t slot_cap = 8;");
            self.w.open("while (slot_cap - (slot_cap >> 3) < hint)");
            self.w.line("slot_cap *= 2;");
            self.w.close();
            self.w.line("int64_t cap = slot_cap - (slot_cap >> 3);");
            self.w.line("int64_t alive_words = (cap + 63) >> 6;");
            self.emit_map_block_alloc("r", "cap", "alive_words", "slot_cap", &k, &v, keep_hash, "m->", true);
            self.w.line("memset(m->alive, 0, (size_t)alive_words * sizeof(uint64_t));");
            self.w.line("memset(m->ctrl, 0, (size_t)slot_cap * sizeof(uint8_t));");
            self.w.line("m->used = 0;");
            self.w.line("m->live = 0;");
            self.w.line("m->cap = cap;");
            self.w.line("m->mask = (uint64_t)(slot_cap - 1);");
            self.w.line("m->iter_depth = 0;");
            self.w.line("m->heap_backed = (r->fixed_cap == 0);");
            self.w.line("m->region = r;");
            self.w.line("if (VELA__RT__UNLIKELY(r->spliceable)) { vela__rt__region_track_ref(r, &m->region); }");
            self.w.open("if (m->heap_backed)");
            self.w.line(&format!(
                "vela__rt__region_add_closer(r, (int64_t)(uintptr_t)m, {});",
                name("map_free")
            ));
            self.w.close();
            self.w.line("return m;");
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline int64_t {}(const {}* m, {} key, uint64_t h)",
                name("map_slot"),
                m,
                k
            ));
            self.w.line("uint8_t h2 = vela__rt__map_h2(h);");
            self.w.line("uint64_t g = (h & m->mask) & ~UINT64_C(7);");
            self.w.open("for (;;)");
            self.w.line("uint64_t word = vela__rt__map_load_group(m->ctrl, g);");
            self.w.line("uint64_t match = vela__rt__map_group_match(word, h2);");
            self.w.open("while (match != 0)");
            self.w.line("unsigned pos = vela__rt__map_ctz64(match) >> 3;");
            self.w.line("match &= match - 1;");
            self.w.line("uint64_t idx = g + pos;");
            self.w.open(&format!(
                "if (m->ctrl[idx] == h2 && {})",
                same("m->keys[m->slots[idx]]")
            ));
            self.w.line("return (int64_t)idx;");
            self.w.close();
            self.w.close();
            self.w.open("if (vela__rt__map_group_empty(word) != 0)");
            self.w.line("return -1;");
            self.w.close();
            self.w.line("g = (g + 8) & m->mask;");
            self.w.close();
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline void {}({}* m, uint64_t h, int64_t entry)",
                name("map_place"),
                m
            ));
            self.w.line("uint8_t h2 = vela__rt__map_h2(h);");
            self.w.line("uint64_t g = (h & m->mask) & ~UINT64_C(7);");
            self.w.open("for (;;)");
            self.w.line("uint64_t word = vela__rt__map_load_group(m->ctrl, g);");
            self.w.line("uint64_t avail = vela__rt__map_group_avail(word);");
            self.w.open("if (avail != 0)");
            self.w.line("unsigned pos = vela__rt__map_ctz64(avail) >> 3;");
            self.w.line("uint64_t idx = g + pos;");
            self.w.line("m->ctrl[idx] = h2;");
            self.w.line("m->slots[idx] = (uint32_t)entry;");
            self.w.line("return;");
            self.w.close();
            self.w.line("g = (g + 8) & m->mask;");
            self.w.close();
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED VELA__RT__COLD static void {}({}* m)",
                name("map_remake"),
                m
            ));
            self.w.line("bool defer = m->iter_depth > 0;");
            self.w.line("bool grow = m->live * 2 > m->cap || m->live == m->cap;");
            self.w.line("int64_t kept = 0;");
            self.w.open("if (grow || defer)");
            self.w.line("bool old_heap = m->heap_backed;");
            self.w.line("bool new_heap = (m->region->fixed_cap == 0);");
            self.w.line("int64_t old_slot_cap = (int64_t)(m->mask + 1);");
            self.w.line("int64_t slot_cap = grow ? (old_slot_cap < 8 ? 8 : old_slot_cap * 2) : old_slot_cap;");
            self.w.line("int64_t cap = slot_cap - (slot_cap >> 3);");
            self.w.line("int64_t alive_words = (cap + 63) >> 6;");
            self.emit_map_block_alloc("m->region", "cap", "alive_words", "slot_cap", &k, &v, keep_hash, "", false);
            self.w.open("for (int64_t i = 0; i < m->used; i++)");
            self.w.open("if ((m->alive[i >> 6] & (UINT64_C(1) << (i & 63))) != 0)");
            self.w.line("keys[kept] = m->keys[i];");
            self.w.line("values[kept] = m->values[i];");
            if keep_hash {
                self.w.line("hashes[kept] = m->hashes[i];");
            }
            self.w.line("kept++;");
            self.w.close();
            self.w.close();
            self.w.line("vela__rt__map_alive_fill(alive, kept, alive_words);");
            self.w.line("memset(ctrl, 0, (size_t)slot_cap * sizeof(uint8_t));");
            self.w.line("if (old_heap) { vela__rt__map_release_heap(m->region, m->keys, defer); }");
            self.w.line("m->keys = keys;");
            self.w.line("m->values = values;");
            if keep_hash {
                self.w.line("m->hashes = hashes;");
            }
            self.w.line("m->alive = alive;");
            self.w.line("m->ctrl = ctrl;");
            self.w.line("m->slots = slots;");
            self.w.line("m->cap = cap;");
            self.w.line("m->mask = (uint64_t)(slot_cap - 1);");
            self.w.line("m->heap_backed = new_heap;");
            self.w.open("if (!old_heap && new_heap)");
            self.w.line(&format!(
                "vela__rt__region_add_closer(m->region, (int64_t)(uintptr_t)m, {});",
                name("map_free")
            ));
            self.w.close();
            self.w.reopen("else");
            self.w.open("for (int64_t i = 0; i < m->used; i++)");
            self.w.open("if ((m->alive[i >> 6] & (UINT64_C(1) << (i & 63))) != 0)");
            self.w.open("if (kept != i)");
            self.w.line("m->keys[kept] = m->keys[i];");
            self.w.line("m->values[kept] = m->values[i];");
            if keep_hash {
                self.w.line("m->hashes[kept] = m->hashes[i];");
            }
            self.w.close();
            self.w.line("kept++;");
            self.w.close();
            self.w.close();
            self.w.line("vela__rt__map_alive_fill(m->alive, kept, (m->cap + 63) >> 6);");
            self.w.line("memset(m->ctrl, 0, (size_t)(m->mask + 1));");
            self.w.close();
            self.w.line("m->used = kept;");
            self.w.open("for (int64_t i = 0; i < kept; i++)");
            self.w.line(&format!(
                "{}(m, {}, i);",
                name("map_place"),
                hash_at("i")
            ));
            self.w.close();
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline void {}({}* m, {} key, uint64_t h, {} value)",
                name("map_insert_new"),
                m,
                k,
                v
            ));
            self.w.open("if (VELA__RT__UNLIKELY(m->used == m->cap))");
            self.w.line(&format!("{}(m);", name("map_remake")));
            self.w.close();
            self.w.line("int64_t idx = m->used;");
            self.w.line("m->keys[idx] = key;");
            self.w.line("m->values[idx] = value;");
            if keep_hash {
                self.w.line("m->hashes[idx] = h;");
            }
            self.w.line("m->alive[idx >> 6] |= UINT64_C(1) << (idx & 63);");
            self.w.line(&format!("{}(m, h, idx);", name("map_place")));
            self.w.line("m->used = idx + 1;");
            self.w.line("m->live++;");
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline void {}({}* m, {} key, {} value)",
                name("map_set"),
                m,
                k,
                v
            ));
            self.w.line(&format!("uint64_t h = {};", hash));
            self.w
                .line(&format!("int64_t s = {}(m, key, h);", name("map_slot")));
            self.w.open("if (s >= 0)");
            self.w.line("m->values[m->slots[s]] = value;");
            self.w.line("return;");
            self.w.close();
            self.w.line(&format!("{}(m, key, h, value);", name("map_insert_new")));
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {}* {}({}* m, {} key, const char* at)",
                v,
                name("map_at"),
                m,
                k
            ));
            self.w.line(&format!(
                "int64_t s = {}(m, key, {});",
                name("map_slot"),
                hash
            ));
            self.w.open("if (VELA__RT__UNLIKELY(s < 0))");
            self.w.line("vela__rt__no_key(at);");
            self.w.close();
            self.w.line("return &m->values[m->slots[s]];");
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} {}(const {}* m, {} key)",
                maybe,
                name("lookup"),
                m,
                k
            ));
            self.w.line(&format!(
                "int64_t s = {}(m, key, {});",
                name("map_slot"),
                hash
            ));
            self.w.open("if (s < 0)");
            self.w.line(&format!("return {};", none));
            self.w.close();
            self.w.line(&format!("return {};", some("m->values[m->slots[s]]")));
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} {}({}* m, {} key)",
                maybe,
                name("map_del"),
                m,
                k
            ));
            self.w.line(&format!(
                "int64_t s = {}(m, key, {});",
                name("map_slot"),
                hash
            ));
            self.w.open("if (s < 0)");
            self.w.line(&format!("return {};", none));
            self.w.close();
            self.w.line("uint32_t idx = m->slots[s];");
            self.w.line("m->alive[idx >> 6] &= ~(UINT64_C(1) << (idx & 63));");
            self.w.line("m->ctrl[s] = 1;");
            self.w.line("m->live--;");
            self.w.line(&format!("return {};", some("m->values[idx]")));
            self.w.close();
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline bool {}(const {}* m, {} key)",
                name("map_has"),
                m,
                k
            ));
            self.w.line(&format!(
                "return {}(m, key, {}) >= 0;",
                name("map_slot"),
                hash
            ));
            self.w.close();
            self.w.open(&format!("VELA__RT__MAYBE_UNUSED static inline {0}* {1}(vela__rt__region* r, int64_t n, {2} const* keys, {3} const* values)", m, name("map_of"), k, v));
            self.w
                .line(&format!("{}* m = {}(r, n);", m, name("map_new")));
            self.w.open("for (int64_t i = 0; i < n; i++)");
            self.w
                .line(&format!("{}(m, keys[i], values[i]);", name("map_set")));
            self.w.close();
            self.w.line("return m;");
            self.w.close();
            for (what, ty, member) in [
                ("map_keys", &**key, "keys"),
                ("map_values", &**value, "values"),
            ] {
                let slice = c_type(&Type::Slice(Box::new(ty.clone()), None));
                let item = c_type(ty);
                self.w.open(&format!(
                    "VELA__RT__MAYBE_UNUSED static inline {} {}(vela__rt__region* r, const {}* m)",
                    slice,
                    name(what),
                    m
                ));
                self.w.open("if (m->live == 0)");
                self.w.line(&format!(
                    "return ({}){{ .items = vela__rt__no_items(), .len = 0 }};",
                    slice
                ));
                self.w.close();
                self.w.line(&format!("{0}* items = vela__rt__region_items(r, m->live, sizeof({0}), _Alignof({0}), \"a map's {1}\");", item, member));
                self.w.line("int64_t n = 0;");
                self.w.open("for (int64_t i = 0; i < m->used; i++)");
                self.w.open("if ((m->alive[i >> 6] & (UINT64_C(1) << (i & 63))) != 0)");
                self.w
                    .line(&format!("items[n++] = m->{}[i];", member));
                self.w.close();
                self.w.close();
                self.w.line(&format!(
                    "return ({}){{ .items = items, .len = n }};",
                    slice
                ));
                self.w.close();
            }
        }
    }

    fn walks_map(&self, items: &Expr) -> bool {
        match &items.kind {
            ExprKind::MapOp { region: None, .. } => true,
            ExprKind::Ref(place) => matches!(place.ty, Some(Type::Map(..))),
            _ => matches!(items.ty, Some(Type::Map(..))),
        }
    }

    fn gen_each_map(
        &mut self,
        name: &str,
        second: Option<&str>,
        items: &Expr,
        body: &Block,
        finally: Option<&[Stmt]>,
        named: (Option<String>, Option<Giving>),
    ) -> Result<()> {
        let (map, live, only) = match &items.kind {
            ExprKind::MapOp { map, op, .. } => (map.as_ref(), false, Some(*op)),
            ExprKind::Ref(place) => (place.as_ref(), true, None),
            _ => (items, false, None),
        };
        let ty = map.ty()?.clone();
        let Type::Map(key, value, _) = &ty else {
            return Err(Error::internal_at(items.span, "each over no map"));
        };
        let need_keys = !matches!(only, Some(MapOp::Values)) && name != DISCARD;
        let need_values = matches!(only, Some(MapOp::Values)) && name != DISCARD
            || second.is_some_and(|s| s != DISCARD);
        let (walked, keys_var, values_var, alive_var, count, index) = (
            self.fresh_temp("map"),
            self.fresh_temp("keys"),
            self.fresh_temp("values"),
            self.fresh_temp("alive"),
            self.fresh_temp("count"),
            self.fresh_temp("index"),
        );
        let guard_iter = !live && map_iter_may_mutate(body);
        self.w.open("");
        let (keys_now, values_now, alive_now, count_now) = if live {
            let address = self.gen_address(map)?;
            self.w
                .line(&format!("{} const* {} = {};", c_type(&ty), walked, address));
            (
                format!("(*{})->keys", walked),
                format!("(*{})->values", walked),
                format!("(*{})->alive", walked),
                format!("(*{})->used", walked),
            )
        } else {
            let value_c = self.gen_expr(map)?;
            self.w
                .line(&format!("{} {} = {};", c_type(&ty), walked, value_c));
            if guard_iter {
                self.w.line(&format!("{}->iter_depth++;", walked));
                self.enter_block();
                if let Some(cleanups) = self.safe_cleanups.last_mut() {
                    cleanups.push(SafeCleanup::MapIter(walked.clone()));
                }
            }
            if need_keys {
                self.w.line(&format!(
                    "{}* {} = ({})->keys;",
                    c_type(key),
                    keys_var,
                    walked
                ));
            }
            if need_values {
                self.w.line(&format!(
                    "{}* {} = ({})->values;",
                    c_type(value),
                    values_var,
                    walked
                ));
            }
            self.w
                .line(&format!("uint64_t* {} = ({})->alive;", alive_var, walked));
            self.w
                .line(&format!("int64_t {} = ({})->used;", count, walked));
            (
                keys_var.clone(),
                values_var.clone(),
                alive_var.clone(),
                count.clone(),
            )
        };
        self.enter_loop(named, finally.is_some());
        self.w.open(&format!(
            "for (int64_t {0} = 0; {0} < {1}; {0}++)",
            index, count_now
        ));
        self.w.open(&format!(
            "if (({0}[{1} >> 6] & (UINT64_C(1) << ({1} & 63))) != 0)",
            alive_now, index
        ));
        let (first, first_ty, first_arr) = match only {
            Some(MapOp::Values) => (name, &**value, &values_now),
            _ => (name, &**key, &keys_now),
        };
        if first != DISCARD {
            self.w.line(&format!(
                "{} {} = {}[{}];",
                c_type(first_ty),
                c_ident(first),
                first_arr,
                index
            ));
            self.use_if_unread(first, body);
        }
        if let Some(second) = second.filter(|second| *second != DISCARD) {
            self.w.line(&format!(
                "{} {} = {}[{}];",
                c_type(value),
                c_ident(second),
                values_now,
                index
            ));
            self.use_if_unread(second, body);
        }
        self.gen_pass(body)?;
        self.w.close();
        self.end_pass();
        self.w.close();
        self.finish_loop(finally)?;
        self.leave_loop();
        if guard_iter {
            self.leave_block(&[]);
        }
        self.w.close();
        Ok(())
    }

    fn gen_item_helpers(&mut self, used: &UsedTypes) {
        for ty in &used.lookups {
            let maybe = c_type(&Type::Maybe(Box::new(lookup_item(ty))));
            let item = lookup_item(ty);
            let (none, some) = if is_pointer(&item) {
                ("NULL".to_string(), "items[i]".to_string())
            } else {
                (
                    format!("({}){{ .has = false }}", maybe),
                    format!("({}){{ .has = true, .value = items[i] }}", maybe),
                )
            };
            let name = item_helper("lookup", ty);
            match ty {
                Type::Text(_) => {
                    self.w.open(&format!(
                        "static {} {}(vela__rt__text t, int64_t i)",
                        maybe, name
                    ));
                    self.w
                        .line("const uint8_t* items = (const uint8_t*)t.bytes;");
                    self.w.line("int64_t len = t.len;");
                }
                Type::Slice(..) => {
                    self.w.open(&format!(
                        "static {} {}({} s, int64_t i)",
                        maybe,
                        name,
                        c_type(ty)
                    ));
                    self.w
                        .line(&format!("{} const* items = s.items;", c_type(&item)));
                    self.w.line("int64_t len = s.len;");
                }
                _ => self.w.open(&format!(
                    "static {} {}({} const* items, int64_t len, int64_t i)",
                    maybe,
                    name,
                    c_type(&item)
                )),
            }
            self.w.open("if (i < 0 || i >= len)");
            self.w.line(&format!("return {};", none));
            self.w.close();
            self.w.line(&format!("return {};", some));
            self.w.close();
        }
        for slice in &used.slice_at {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "static {}* {}({} s, int64_t i, const char* at)",
                items,
                item_helper("at", slice),
                ctype
            ));
            self.w
                .line("return s.items + vela__rt__index(i, s.len, at);");
            self.w.close();
        }
        for slice in &used.slice_part {
            let ctype = c_type(slice);
            self.w.open(&format!(
                "static {0} {1}({0} s, int64_t from, int64_t to, const char* at)",
                ctype,
                item_helper("part", slice)
            ));
            self.w
                .line("vela__rt__part(from, to, s.len, \"slice\", at);");
            self.w.line(&format!(
                "return ({}){{ .items = s.items + from, .len = to - from, .room = s.room }};",
                ctype
            ));
            self.w.close();
        }
        let mut shallow: Vec<&Type> = used.slice_copy.list.iter().collect();
        for slice in used
            .slice_copied
            .list
            .iter()
            .filter(|slice| !self.copies_deep(slice))
        {
            if !shallow.contains(&slice) {
                shallow.push(slice);
            }
        }
        for slice in shallow {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static {0} {1}(vela__rt__region* r, {0} s)",
                ctype,
                item_helper("copy", slice)
            ));
            self.w.line(&format!("{0}* items = vela__rt__region_alloc(r, (size_t)s.len * sizeof({0}), _Alignof({0}));", items));
            self.w.line(&format!(
                "memcpy(items, s.items, (size_t)s.len * sizeof({}));",
                items
            ));
            self.w.line(&format!(
                "return ({}){{ .items = items, .len = s.len }};",
                ctype
            ));
            self.w.close();
        }
        for slice in &used.slice_fill {
            let ctype = c_type(slice);
            let raw_item = item_type(slice);
            if let Type::Safe(inner) = raw_item {
                let items = c_type(raw_item);
                self.w.open(&format!(
                    "static {0} {1}(vela__rt__region* r, int64_t len, {2} value, const char* at)",
                    ctype,
                    item_helper("fill", slice),
                    c_type(inner)
                ));
                self.w.line(&format!(
                    "{0}* items = vela__rt__region_items(r, len, sizeof({0}), _Alignof({0}), at);",
                    items
                ));
                self.w.open("for (int64_t i = 0; i < len; i++)");
                self.w.line("vela__rt__safelock_init_in(r, &items[i].lock);");
                self.w.line("items[i].value = value;");
                self.w.close();
                self.w.line(&format!(
                    "return ({}){{ .items = items, .len = len }};",
                    ctype
                ));
                self.w.close();
            } else {
                let items = c_type(raw_item);
                self.w.open(&format!(
                    "static {0} {1}(vela__rt__region* r, int64_t len, {2} value, const char* at)",
                    ctype,
                    item_helper("fill", slice),
                    items
                ));
                self.w.line(&format!(
                    "{0}* items = vela__rt__region_items(r, len, sizeof({0}), _Alignof({0}), at);",
                    items
                ));
                self.w.open("for (int64_t i = 0; i < len; i++)");
                self.w.line("items[i] = value;");
                self.w.close();
                self.w.line(&format!(
                    "return ({}){{ .items = items, .len = len }};",
                    ctype
                ));
                self.w.close();
            }
        }
        for slice in &used.slice_add {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "static void {}(vela__rt__region* r, {}* s, {} value)",
                item_helper("add", slice),
                ctype,
                items
            ));
            self.w.line(&format!("{0}* items = vela__rt__items_insert(r, s->items, s->len, &s->room, s->len, sizeof({0}), _Alignof({0}));", items));
            self.w.line("items[s->len] = value;");
            self.w.line("s->items = items;");
            self.w.line("s->len += 1;");
            self.w.close();
        }
        for slice in &used.slice_insert {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "static void {}(vela__rt__region* r, {}* s, int64_t i, {} value, const char* at)",
                item_helper("insert", slice),
                ctype,
                items
            ));
            self.w.line("vela__rt__index(i, s->len + 1, at);");
            self.w.line(&format!("{0}* items = vela__rt__items_insert(r, s->items, s->len, &s->room, i, sizeof({0}), _Alignof({0}));", items));
            self.w.line("items[i] = value;");
            self.w.line("s->items = items;");
            self.w.line("s->len += 1;");
            self.w.close();
        }
        for slice in &used.slice_del {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "static {0} {1}({2}* s, int64_t i, const char* at)",
                items,
                item_helper("del", slice),
                ctype
            ));
            self.w.line(&format!(
                "{} item = s->items[vela__rt__index(i, s->len, at)];",
                items
            ));
            self.w.line(&format!(
                "vela__rt__items_remove(s->items, s->len, s->room, i, sizeof({}));",
                items
            ));
            self.w.line("s->len -= 1;");
            self.w.line("return item;");
            self.w.close();
        }
        for slice in &used.slice_pop {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "static {0} {1}({2}* s, const char* at)",
                items,
                item_helper("pop", slice),
                ctype
            ));
            self.w.line("vela__rt__not_empty(s->len, at);");
            self.w
                .line(&format!("{} item = s->items[s->len - 1];", items));
            self.w.line(&format!(
                "vela__rt__items_remove(s->items, s->len, s->room, s->len - 1, sizeof({}));",
                items
            ));
            self.w.line("s->len -= 1;");
            self.w.line("return item;");
            self.w.close();
        }
        if used.scans {
            let maybe = c_type(&Type::Maybe(Box::new(Type::Text(None))));
            self.w.open(&format!(
                "static {} vela__scan(vela__rt__region* r, vela__rt__text prompt)",
                maybe
            ));
            self.w
                .line(&format!("{} line = {{ .has = false }};", maybe));
            self.w
                .line("line.has = vela__rt__scan(r, prompt, &line.value);");
            self.w.line("return line;");
            self.w.close();
        }
        for array in &used.array_fill {
            let Type::Array(items, count) = array else {
                continue;
            };
            if matches!(items.as_ref(), Type::Safe(_)) {
                continue;
            }
            let ctype = c_type(array);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static {0} {1}({2} value)",
                ctype,
                item_helper("fill", array),
                c_type(items)
            ));
            self.w.line(&format!("{} array;", ctype));
            self.w
                .open(&format!("for (int64_t i = 0; i < INT64_C({}); i++)", count));
            self.w.line("array.items[i] = value;");
            self.w.close();
            self.w.line("return array;");
            self.w.close();
        }
        for (l, r) in &used.array_concat {
            let Type::Array(items, n) = l else { continue };
            let Type::Array(_, m) = r else { continue };
            let res_ty = Type::Array(items.clone(), n + m);
            let c_res = c_type(&res_ty);
            let c_l = c_type(l);
            let c_r = c_type(r);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}({2} a, {3} b)",
                c_res,
                array_concat_helper(l, r),
                c_l,
                c_r
            ));
            self.w.line(&format!("{0} res;", c_res));
            self.w.line("memcpy(res.items, a.items, sizeof(a.items));");
            self.w.line(&format!(
                "memcpy(res.items + INT64_C({}), b.items, sizeof(b.items));",
                n
            ));
            self.w.line("return res;");
            self.w.close();
        }
        for (arr, count) in &used.array_repeat {
            let Type::Array(items, m) = arr else { continue };
            let res_ty = Type::Array(items.clone(), m * count);
            let c_res = c_type(&res_ty);
            let c_arr = c_type(arr);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}({2} a)",
                c_res,
                array_repeat_helper(arr, *count),
                c_arr
            ));
            self.w.line(&format!("{0} res;", c_res));
            self.w
                .open(&format!("for (size_t i = 0; i < INT64_C({}); i++)", count));
            self.w.line(&format!(
                "memcpy(res.items + i * INT64_C({}), a.items, sizeof(a.items));",
                m
            ));
            self.w.close();
            self.w.line("return res;");
            self.w.close();
        }
    }

    fn gen_channel_helpers(&mut self, used: &UsedTypes) {
        for ty in &used.channels {
            let (ctype, word) = (c_type(ty), type_word(ty));
            // dispatch
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline bool vela__chan_dispatch__{}(vela__chan_t handle, {} item)",
                word, ctype
            ));
            self.w.line("return vela__rt__chan_send(handle, &item);");
            self.w.close();
            self.w.line(&format!("#define vela__chan_send__{} vela__chan_dispatch__{}", word, word));
            // wait_and_receive
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} vela__chan_wait_and_receive__{}(vela__chan_t handle)",
                ctype, word
            ));
            self.w.line(&format!("{} item;", ctype));
            self.w.line(&format!("memset(&item, 0, sizeof({}));", ctype));
            self.w.line("if (!vela__rt__chan_recv(handle, &item)) {");
            self.w.line("vela__rt__int_trap(\"wait_and_receive on a closed, drained channel\", \"wait_and_receive\");");
            self.w.line("}");
            self.w.line("return item;");
            self.w.close();
            self.w.line(&format!("#define vela__chan_recv__{} vela__chan_wait_and_receive__{}", word, word));
            // receive
            let maybe_ty = Type::Maybe(Box::new(ty.clone()));
            let maybe_ctype = c_type(&maybe_ty);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} vela__chan_receive__{}(vela__chan_t handle)",
                maybe_ctype, word
            ));
            self.w.line(&format!("{} item;", ctype));
            self.w.line(&format!("memset(&item, 0, sizeof({}));", ctype));
            self.w.line("bool ok = vela__rt__chan_try_recv(handle, &item);");
            if is_pointer(ty) {
                self.w.line("return ok ? item : NULL;");
            } else {
                self.w.line(&format!(
                    "return ({}){{ .has = ok, .value = item }};",
                    maybe_ctype
                ));
            }
            self.w.close();
            self.w.line(&format!("#define vela__chan_try_recv__{} vela__chan_receive__{}", word, word));
        }
        for ty in &used.commitments {
            let (ctype, word) = (c_type(ty), type_word(ty));
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} vela__commit_wait__{}(vela__chan_t handle)",
                ctype, word
            ));
            self.w.line(&format!("{} item;", ctype));
            self.w.line(&format!("memset(&item, 0, sizeof({}));", ctype));
            self.w.line("vela__rt__commit_wait(handle, &item);");
            self.w.line("return item;");
            self.w.close();
            let maybe_ty = Type::Maybe(Box::new(ty.clone()));
            let maybe_ctype = c_type(&maybe_ty);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} vela__commit_poll__{}(vela__chan_t handle)",
                maybe_ctype, word
            ));
            self.w.line(&format!("{} item;", ctype));
            self.w.line(&format!("memset(&item, 0, sizeof({}));", ctype));
            self.w.line("bool ok = vela__rt__commit_poll(handle, &item);");
            if is_pointer(ty) {
                self.w.line("return ok ? item : NULL;");
            } else {
                self.w.line(&format!(
                    "return ({}){{ .has = ok, .value = item }};",
                    maybe_ctype
                ));
            }
            self.w.close();
        }
        for (payload_ty, maybe_commit_ty) in &used.maybe_commitments {
            let (word, slot_ctype, maybe_payload_ctype) = (
                type_word(payload_ty),
                c_type(maybe_commit_ty),
                c_type(&Type::Maybe(Box::new(payload_ty.clone()))),
            );
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {} vela__maybe_commit_poll__{}({}* slot)",
                maybe_payload_ctype, word, slot_ctype
            ));
            self.w.open("if (!slot->has || slot->value <= 0)");
            if is_pointer(payload_ty) {
                self.w.line("return NULL;");
            } else {
                self.w
                    .line(&format!("{} empty = {{ 0 }};", maybe_payload_ctype));
                self.w.line("return empty;");
            }
            self.w.close();
            self.w.line(&format!(
                "{} res = vela__commit_poll__{}(slot->value);",
                maybe_payload_ctype, word
            ));
            if is_pointer(payload_ty) {
                self.w.line("if (res != NULL) { slot->has = false; }");
            } else {
                self.w.line("if (res.has) { slot->has = false; }");
            }
            self.w.line("return res;");
            self.w.close();
        }
    }

    /// Joins of slices: their helpers come after the copy helpers, since a join into a region copies
    /// what its items point to with the fixers those make.
    fn gen_join_helpers(&mut self, used: &UsedTypes) {
        for slice in &used.slice_concat {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}(vela__rt__region* r, {0} a, {0} b)",
                ctype,
                item_helper("concat", slice)
            ));
            self.w.line("int64_t len = a.len + b.len;");
            self.w.open("if (len == 0)");
            self.w.line(&format!(
                "return ({}){{ .items = vela__rt__no_items(), .len = 0, .room = NULL }};",
                ctype
            ));
            self.w.close();
            self.w.line(&format!(
                "{0}* items = ({0}*)vela__rt__region_alloc(r, (size_t)len * sizeof({0}), _Alignof({0}));",
                items
            ));
            self.w.open("if (a.len > 0)");
            self.w.line(&format!(
                "memcpy(items, a.items, (size_t)a.len * sizeof({}));",
                items
            ));
            self.w.close();
            self.w.open("if (b.len > 0)");
            self.w.line(&format!(
                "memcpy(items + a.len, b.items, (size_t)b.len * sizeof({}));",
                items
            ));
            self.w.close();
            if self.copies_deep(slice) {
                let inner = item_type(slice);
                self.w.line("vela__rt__copy c = { .r = r };");
                self.w.open("for (int64_t i = 0; i < len; i++)");
                self.w.line(&format!(
                    "{}(&c, &items[i]);",
                    copy_helper("fix", &fix_type(inner))
                ));
                self.w.close();
                self.w.line("vela__rt__copy_finish(&c);");
            }
            self.w.line(&format!(
                "return ({}){{ .items = items, .len = len, .room = NULL }};",
                ctype
            ));
            self.w.close();
        }
        for slice in &used.slice_append {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}(vela__rt__region* r, {0} a, {2} item)",
                ctype,
                item_helper("append", slice),
                items
            ));
            self.w.line("int64_t len = a.len + 1;");
            self.w.line(&format!(
                "{0}* items = ({0}*)vela__rt__region_alloc(r, (size_t)len * sizeof({0}), _Alignof({0}));",
                items
            ));
            self.w.open("if (a.len > 0)");
            self.w.line(&format!(
                "memcpy(items, a.items, (size_t)a.len * sizeof({}));",
                items
            ));
            self.w.close();
            self.w.line("items[a.len] = item;");
            if self.copies_deep(slice) {
                let inner = item_type(slice);
                self.w.line("vela__rt__copy c = { .r = r };");
                self.w.open("for (int64_t i = 0; i < len; i++)");
                self.w.line(&format!(
                    "{}(&c, &items[i]);",
                    copy_helper("fix", &fix_type(inner))
                ));
                self.w.close();
                self.w.line("vela__rt__copy_finish(&c);");
            }
            self.w.line(&format!(
                "return ({}){{ .items = items, .len = len, .room = NULL }};",
                ctype
            ));
            self.w.close();
        }
        for slice in &used.slice_prepend {
            let (ctype, items) = (c_type(slice), c_type(item_type(slice)));
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}(vela__rt__region* r, {2} item, {0} b)",
                ctype,
                item_helper("prepend", slice),
                items
            ));
            self.w.line("int64_t len = b.len + 1;");
            self.w.line(&format!(
                "{0}* items = ({0}*)vela__rt__region_alloc(r, (size_t)len * sizeof({0}), _Alignof({0}));",
                items
            ));
            self.w.line("items[0] = item;");
            self.w.open("if (b.len > 0)");
            self.w.line(&format!(
                "memcpy(items + 1, b.items, (size_t)b.len * sizeof({}));",
                items
            ));
            self.w.close();
            if self.copies_deep(slice) {
                let inner = item_type(slice);
                self.w.line("vela__rt__copy c = { .r = r };");
                self.w.open("for (int64_t i = 0; i < len; i++)");
                self.w.line(&format!(
                    "{}(&c, &items[i]);",
                    copy_helper("fix", &fix_type(inner))
                ));
                self.w.close();
                self.w.line("vela__rt__copy_finish(&c);");
            }
            self.w.line(&format!(
                "return ({}){{ .items = items, .len = len, .room = NULL }};",
                ctype
            ));
            self.w.close();
        }
    }

    fn gen_compares(&mut self, used: &UsedTypes) -> Result<()> {
        for (what, types) in [("same", &used.same), ("similar", &used.similar)] {
            for ty in types {
                self.w.line(&format!(
                    "static bool {}({1} const* a, {1} const* b);",
                    copy_helper(what, ty),
                    c_type(ty)
                ));
            }
        }
        for ty in &used.same {
            self.w.open(&format!(
                "static bool {}({1} const* a, {1} const* b)",
                copy_helper("same", ty),
                c_type(ty)
            ));
            match ty {
                Type::Slice(..) => self
                    .w
                    .line("return a->items == b->items && a->len == b->len;"),
                Type::Named(name, _) => self.gen_kind_compare(name, "same")?,
                other => {
                    return Err(Error::internal(format!(
                        "'==' by a function of its own on {}",
                        other
                    )));
                }
            }
            self.w.close();
        }
        for ty in &used.similar {
            self.w.open(&format!(
                "static bool {}({1} const* a, {1} const* b)",
                copy_helper("similar", ty),
                c_type(ty)
            ));
            match ty {
                Type::Map(_, value, _) => {
                    let pointer = is_pointer(value);
                    self.w
                        .line(&format!("const {0}* m = *a;", compound_name(ty)));
                    self.w
                        .line(&format!("const {0}* n = *b;", compound_name(ty)));
                    self.w.open("if (m == n)");
                    self.w.line("return true;");
                    self.w.close();
                    self.w.open("if (m->live != n->live)");
                    self.w.line("return false;");
                    self.w.close();
                    self.w.open("for (int64_t i = 0; i < m->used; i++)");
                    self.w.open("if ((m->alive[i >> 6] & (UINT64_C(1) << (i & 63))) == 0)");
                    self.w.line("continue;");
                    self.w.close();
                    self.w.line(&format!(
                        "{} found = {}(n, m->keys[i]);",
                        c_type(&Type::Maybe(value.clone())),
                        item_helper("lookup", ty)
                    ));
                    let (missing, found) = if pointer {
                        ("found == NULL", "found")
                    } else {
                        ("!found.has", "found.value")
                    };
                    let test = self.compare_item("similar", value, "m->values[i]", found);
                    self.w.open(&format!("if ({} || !({}))", missing, test));
                    self.w.line("return false;");
                    self.w.close();
                    self.w.close();
                    self.w.line("return true;");
                }
                Type::Array(items, count) => {
                    self.w
                        .open(&format!("for (int64_t i = 0; i < {}; i++)", count));
                    self.w.open(&format!(
                        "if (!({}))",
                        self.compare_item("similar", items, "a->items[i]", "b->items[i]")
                    ));
                    self.w.line("return false;");
                    self.w.close();
                    self.w.close();
                    self.w.line("return true;");
                }
                Type::Slice(items, _) => {
                    self.w.open("if (a->len != b->len)");
                    self.w.line("return false;");
                    self.w.close();
                    self.w.open("for (int64_t i = 0; i < a->len; i++)");
                    self.w.open(&format!(
                        "if (!({}))",
                        self.compare_item("similar", items, "a->items[i]", "b->items[i]")
                    ));
                    self.w.line("return false;");
                    self.w.close();
                    self.w.close();
                    self.w.line("return true;");
                }
                Type::Tuple(items) => {
                    let tests: Vec<String> = items
                        .iter()
                        .enumerate()
                        .map(|(i, item)| {
                            self.compare_item(
                                "similar",
                                item,
                                &format!("a->{}", tuple_member(i)),
                                &format!("b->{}", tuple_member(i)),
                            )
                        })
                        .collect();
                    self.w.line(&format!("return {};", tests.join(" && ")));
                }
                Type::Maybe(inner) => {
                    self.w.open("if (a->has != b->has)");
                    self.w.line("return false;");
                    self.w.close();
                    self.w.line(&format!(
                        "return !a->has || ({});",
                        self.compare_item("similar", inner, "a->value", "b->value")
                    ));
                }
                Type::Named(name, _) if self.shapes.contains_key(name) => {
                    let fields: Vec<Field> = self
                        .shapes
                        .get(name)
                        .map(|shape| shape.fields.clone())
                        .unwrap_or_default();
                    if fields.is_empty() {
                        self.w.line("(void)a;");
                        self.w.line("(void)b;");
                        self.w.line("return true;");
                    } else {
                        let tests: Vec<String> = fields
                            .iter()
                            .map(|field| {
                                self.compare_item(
                                    "similar",
                                    &field.ty,
                                    &format!("a->{}", c_ident(&field.name)),
                                    &format!("b->{}", c_ident(&field.name)),
                                )
                            })
                            .collect();
                        self.w.line(&format!("return {};", tests.join(" && ")));
                    }
                }
                Type::Named(name, _) => self.gen_kind_compare(name, "similar")?,
                other => return Err(Error::internal(format!("'~=' on {}", other))),
            }
            self.w.close();
        }
        if !used.same.is_empty() || !used.similar.is_empty() {
            self.w.blank();
        }
        Ok(())
    }

    fn compare_item(&self, how: &str, ty: &Type, a: &str, b: &str) -> String {
        match ty {
            _ if ty.is_numeric()
                || matches!(ty, Type::Char | Type::Bool | Type::Ptr(..) | Type::Task(_)) =>
            {
                format!("{} == {}", a, b)
            }
            Type::Map(..) if how == "same" => format!("{} == {}", a, b),
            Type::Text(_) => format!("vela__rt__text_eq({}, {})", a, b),
            // A `maybe` of a pointer is the pointer, `NULL` for none.
            Type::Maybe(inner) if is_pointer(inner) => format!("{} == {}", a, b),
            Type::Maybe(inner) if how == "same" => {
                format!(
                    "({0}.has == {1}.has && (!{0}.has || ({2})))",
                    a,
                    b,
                    self.compare_item(how, inner, &format!("{}.value", a), &format!("{}.value", b))
                )
            }
            _ if how == "same" && !matches!(ty, Type::Slice(..)) && !self.is_kind(ty) => {
                format!("(const void*)&{} == (const void*)&{}", a, b)
            }
            _ => format!("{}(&{}, &{})", copy_helper(how, ty), a, b),
        }
    }

    fn is_kind(&self, ty: &Type) -> bool {
        matches!(ty, Type::Named(name, _) if self.kinds.contains_key(name))
    }

    fn by_place(&self, ty: &Type) -> bool {
        self.by_place_in(ty, &mut Vec::new())
    }

    fn by_place_in(&self, ty: &Type, seen: &mut Vec<String>) -> bool {
        match ty {
            Type::Array(..) | Type::Tuple(_) => true,
            Type::Named(name, _) if self.shapes.contains_key(name) => true,
            Type::Named(name, _) => {
                let Some(kind) = self.kinds.get(name) else {
                    return false;
                };
                if seen.contains(name) {
                    return false;
                }
                seen.push(name.clone());
                let found = kind
                    .variants
                    .iter()
                    .flat_map(|variant| &variant.payload)
                    .any(|field| {
                        let carried = match &field.ty {
                            Type::Maybe(inner) => inner.as_ref(),
                            other => other,
                        };
                        self.by_place_in(carried, seen)
                    });
                seen.pop();
                found
            }
            _ => false,
        }
    }

    fn gen_widens(&mut self, used: &UsedTypes) -> Result<()> {
        for (from, to) in &used.widened {
            let (Type::Named(source, _), Type::Named(target, _)) = (from, to) else {
                return Err(Error::internal(format!(
                    "a value of {} made one of {}",
                    from, to
                )));
            };
            let Some(kind) = self.kinds.get(source).cloned() else {
                return Err(Error::internal(format!("no kind '{}' to widen", source)));
            };
            self.w.open(&format!(
                "static {} {}({} v)",
                c_type(to),
                widen_helper(from, to),
                c_type(from)
            ));
            self.w.open("switch (v.tag)");
            let last = kind.variants.len().saturating_sub(1);
            for (i, variant) in kind.variants.iter().enumerate() {
                let label = if i == last {
                    "default:".to_string()
                } else {
                    format!("case {}:", tag_value(source, &variant.tag))
                };
                let value = if variant.payload.is_empty() {
                    format!(
                        "({}){{ .tag = {} }}",
                        mangle(target),
                        tag_value(target, &variant.tag)
                    )
                } else {
                    let tag = c_ident(&variant.tag);
                    let fields: Vec<String> = variant
                        .payload
                        .iter()
                        .map(|field| format!(".{0} = v.data.{1}.{0}", c_ident(&field.name), tag))
                        .collect();
                    format!(
                        "({}){{ .tag = {}, .data = {{ .{} = {{ {} }} }} }}",
                        mangle(target),
                        tag_value(target, &variant.tag),
                        tag,
                        fields.join(", ")
                    )
                };
                self.w.line(&label);
                self.w.line(&format!("    return {};", value));
            }
            self.w.close();
            self.w.close();
        }
        Ok(())
    }

    fn gen_kind_compare(&mut self, name: &str, how: &str) -> Result<()> {
        let Some(kind) = self.kinds.get(name).cloned() else {
            return Err(Error::internal(format!("no kind '{}' to compare", name)));
        };
        self.w.open("if (a->tag != b->tag)");
        self.w.line("return false;");
        self.w.close();
        if kind
            .variants
            .iter()
            .all(|variant| variant.payload.is_empty())
        {
            self.w.line("return true;");
            return Ok(());
        }
        self.w.open("switch (a->tag)");
        for variant in kind
            .variants
            .iter()
            .filter(|variant| !variant.payload.is_empty())
        {
            let tests: Vec<String> = variant
                .payload
                .iter()
                .map(|field| {
                    let at = |side: &str| {
                        format!(
                            "{}->data.{}.{}",
                            side,
                            c_ident(&variant.tag),
                            c_ident(&field.name)
                        )
                    };
                    self.compare_item(how, &field.ty, &at("a"), &at("b"))
                })
                .collect();
            self.w
                .line(&format!("case {}:", tag_value(&kind.name, &variant.tag)));
            self.w.line(&format!("    return {};", tests.join(" && ")));
        }
        self.w.line("default:");
        self.w.line("    return true;");
        self.w.close();
        Ok(())
    }

    fn gen_copies(&mut self, copied: &[Type]) {
        let mut fixed: Vec<Type> = Vec::new();
        let mut waiting: Vec<Type> = copied.iter().map(fix_type).collect();
        while let Some(ty) = waiting.pop() {
            if fixed.contains(&ty) || !self.needs_fix(&ty) {
                continue;
            }
            waiting.extend(self.fix_parts(&ty).into_iter().map(|part| fix_type(&part)));
            fixed.push(ty);
        }
        for ty in &fixed {
            self.w.line(&format!(
                "static void {}(vela__rt__copy* c, void* at);",
                copy_helper("fix", ty)
            ));
        }
        for ty in &fixed {
            if matches!(ty, Type::Map(..)) {
                self.gen_fix_table(ty);
            }
            self.gen_fix(ty);
        }
        for ty in copied {
            if !self.needs_fix(&fix_type(ty)) {
                continue;
            }
            let ctype = c_type(ty);
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static inline {0} {1}(vela__rt__region* r, {0} value)",
                ctype,
                copy_helper("copied", ty)
            ));
            self.w.line("vela__rt__copy c = { .r = r };");
            self.w.line(&format!(
                "{}(&c, &value);",
                copy_helper("fix", &fix_type(ty))
            ));
            self.w.line("vela__rt__copy_finish(&c);");
            self.w.line("return value;");
            self.w.close();
        }
    }

    fn copies_deep(&self, slice: &Type) -> bool {
        self.needs_fix(&fix_type(item_type(slice)))
    }

    fn needs_fix(&self, ty: &Type) -> bool {
        match ty {
            Type::Text(_) | Type::Ptr(..) | Type::Slice(..) | Type::Map(..) => true,
            Type::Named(name, _) => self.copied_through.contains(name),
            Type::Maybe(inner) | Type::Array(inner, _) | Type::Safe(inner) => self.needs_fix(inner),
            Type::Or(value, error) => self.needs_fix(value) || self.needs_fix(error),
            Type::Tuple(items) => items.iter().any(|item| self.needs_fix(item)),
            _ => false,
        }
    }

    fn fix_parts(&self, ty: &Type) -> Vec<Type> {
        match ty {
            Type::Ptr(inner, _)
            | Type::Slice(inner, _)
            | Type::Maybe(inner)
            | Type::Safe(inner)
            | Type::Array(inner, _) => vec![(**inner).clone()],
            Type::Or(value, error) | Type::Map(value, error, _) => {
                vec![(**value).clone(), (**error).clone()]
            }
            Type::Tuple(items) => items.clone(),
            Type::Named(name, _) => match (self.shapes.get(name), self.kinds.get(name)) {
                (Some(shape), _) => shape
                    .fields
                    .iter()
                    .map(|f| f.ty.without_regions())
                    .collect(),
                (_, Some(kind)) => kind
                    .variants
                    .iter()
                    .flat_map(|v| &v.payload)
                    .map(|f| f.ty.without_regions())
                    .collect(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_map_block_alloc(
        &mut self,
        region_c: &str,
        cap_c: &str,
        alive_words_c: &str,
        slot_cap_c: &str,
        k: &str,
        v: &str,
        keep_hash: bool,
        prefix: &str,
        assign_only: bool,
    ) {
        self.w.line("size_t vela__map_total = 0;");
        self.w.line("size_t vela__map_align = 1;");
        self.w.line(&format!(
            "size_t vela__off_keys = vela__rt__map_part(&vela__map_total, {}, sizeof({}), _Alignof({}), &vela__map_align);",
            cap_c, k, k
        ));
        self.w.line(&format!(
            "size_t vela__off_values = vela__rt__map_part(&vela__map_total, {}, sizeof({}), _Alignof({}), &vela__map_align);",
            cap_c, v, v
        ));
        if keep_hash {
            self.w.line(&format!(
                "size_t vela__off_hashes = vela__rt__map_part(&vela__map_total, {}, sizeof(uint64_t), _Alignof(uint64_t), &vela__map_align);",
                cap_c
            ));
        }
        self.w.line(&format!(
            "size_t vela__off_alive = vela__rt__map_part(&vela__map_total, {}, sizeof(uint64_t), _Alignof(uint64_t), &vela__map_align);",
            alive_words_c
        ));
        self.w.line(&format!(
            "size_t vela__off_ctrl = vela__rt__map_part(&vela__map_total, {}, sizeof(uint8_t), _Alignof(uint8_t), &vela__map_align);",
            slot_cap_c
        ));
        self.w.line(&format!(
            "size_t vela__off_slots = vela__rt__map_part(&vela__map_total, {}, sizeof(uint32_t), _Alignof(uint32_t), &vela__map_align);",
            slot_cap_c
        ));
        self.w.line(&format!(
            "unsigned char* vela__map_block = vela__rt__map_block_alloc({}, vela__map_total, vela__map_align);",
            region_c
        ));
        let decl = |ty: &str, field: &str, off: &str| {
            if assign_only {
                format!("{}{} = ({}*)(void*)(vela__map_block + {});", prefix, field, ty, off)
            } else {
                format!("{}* {} = ({}*)(void*)(vela__map_block + {});", ty, field, ty, off)
            }
        };
        self.w.line(&decl(k, "keys", "vela__off_keys"));
        self.w.line(&decl(v, "values", "vela__off_values"));
        if keep_hash {
            self.w.line(&decl("uint64_t", "hashes", "vela__off_hashes"));
        }
        self.w.line(&decl("uint64_t", "alive", "vela__off_alive"));
        self.w.line(&decl("uint8_t", "ctrl", "vela__off_ctrl"));
        self.w.line(&decl("uint32_t", "slots", "vela__off_slots"));
    }

    fn gen_fix_table(&mut self, ty: &Type) {
        let Type::Map(key, value, _) = ty else { return };
        let (header, keep_hash) = (compound_name(ty), !is_scalar_map_key(key));
        let (k, v) = (c_type(key), c_type(value));
        self.w.open(&format!(
            "static void {}(vela__rt__copy* c, void* at)",
            copy_helper("fixtable", ty)
        ));
        self.w.line(&format!("{}* m = at;", header));
        self.w.open("if (m->cap == 0)");
        self.w.line("m->region = c->r;");
        self.w.line("m->keys = NULL;");
        self.w.line("m->values = NULL;");
        if keep_hash {
            self.w.line("m->hashes = NULL;");
        }
        self.w.line("m->alive = NULL;");
        self.w.line("m->ctrl = (uint8_t*)vela__rt__map_empty_ctrl;");
        self.w.line("m->slots = NULL;");
        self.w.line("m->mask = 0;");
        self.w.line("m->iter_depth = 0;");
        self.w.line("m->heap_backed = false;");
        self.w.line("if (VELA__RT__UNLIKELY(c->r->spliceable)) { vela__rt__region_track_ref(c->r, &m->region); }");
        self.w.line("return;");
        self.w.close();
        self.w.line("int64_t slot_cap = (int64_t)(m->mask + 1);");
        self.w.line("int64_t alive_words = (m->cap + 63) >> 6;");
        self.emit_map_block_alloc("c->r", "m->cap", "alive_words", "slot_cap", &k, &v, keep_hash, "", false);
        self.w.open("if (m->used > 0)");
        self.w.line(&format!(
            "memcpy(keys, m->keys, (size_t)m->used * sizeof({}));",
            k
        ));
        self.w.line(&format!(
            "memcpy(values, m->values, (size_t)m->used * sizeof({}));",
            v
        ));
        if keep_hash {
            self.w.line("memcpy(hashes, m->hashes, (size_t)m->used * sizeof(uint64_t));");
        }
        self.w.close();
        self.w.open("if (alive_words > 0)");
        self.w.line("memcpy(alive, m->alive, (size_t)alive_words * sizeof(uint64_t));");
        self.w.close();
        self.w.line("memcpy(ctrl, m->ctrl, (size_t)slot_cap * sizeof(uint8_t));");
        self.w.line("memcpy(slots, m->slots, (size_t)slot_cap * sizeof(uint32_t));");
        self.w.line("m->region = c->r;");
        self.w.line("m->keys = keys;");
        self.w.line("m->values = values;");
        if keep_hash {
            self.w.line("m->hashes = hashes;");
        }
        self.w.line("m->alive = alive;");
        self.w.line("m->ctrl = ctrl;");
        self.w.line("m->slots = slots;");
        self.w.line("m->iter_depth = 0;");
        self.w.line("m->heap_backed = (c->r->fixed_cap == 0);");
        self.w.line("if (VELA__RT__UNLIKELY(c->r->spliceable)) { vela__rt__region_track_ref(c->r, &m->region); }");
        self.w.open("if (m->heap_backed)");
        self.w.line(&format!(
            "vela__rt__region_add_closer(c->r, (int64_t)(uintptr_t)m, {});",
            item_helper("map_free", ty)
        ));
        self.w.close();
        let fixes: Vec<(&str, String)> = [("keys", &**key), ("values", &**value)]
            .into_iter()
            .filter(|(_, ty)| self.needs_fix(&fix_type(ty)))
            .map(|(member, ty)| (member, copy_helper("fix", &fix_type(ty))))
            .collect();
        if !fixes.is_empty() {
            self.w.open("for (int64_t i = 0; i < m->used; i++)");
            self.w.open("if ((m->alive[i >> 6] & (UINT64_C(1) << (i & 63))) != 0)");
            for (member, fix) in fixes {
                self.w.line(&format!("{}(c, &m->{}[i]);", fix, member));
            }
            self.w.close();
            self.w.close();
        }
        self.w.close();
    }

    fn gen_fix(&mut self, ty: &Type) {
        let ctype = c_type(ty);
        self.w.open(&format!(
            "static void {}(vela__rt__copy* c, void* at)",
            copy_helper("fix", ty)
        ));
        self.w.line(&format!("{0}* v = at;", ctype));
        match ty {
            Type::Text(_) => self.w.line("*v = vela__rt__copy_text(c, *v);"),
            Type::Ptr(inner, _) => {
                let fix = if self.needs_fix(&fix_type(inner)) {
                    copy_helper("fix", &fix_type(inner))
                } else {
                    "NULL".to_string()
                };
                let pointee = c_type(inner);
                self.w.line(&format!(
                    "*v = vela__rt__copy_pointer(c, *v, sizeof({0}), _Alignof({0}), {1});",
                    pointee, fix
                ));
            }
            Type::Slice(inner, _) => {
                let items = c_type(inner);
                self.w.line(&format!("v->items = vela__rt__copy_items(c, v->items, v->len, sizeof({0}), _Alignof({0}));", items));
                self.w.line("v->room = NULL;");
                if self.needs_fix(&fix_type(inner)) {
                    self.w.open("for (int64_t i = 0; i < v->len; i++)");
                    self.w.line(&format!(
                        "{}(c, &v->items[i]);",
                        copy_helper("fix", &fix_type(inner))
                    ));
                    self.w.close();
                }
            }
            Type::Array(inner, count) => {
                self.w
                    .open(&format!("for (int64_t i = 0; i < INT64_C({}); i++)", count));
                self.w.line(&format!(
                    "{}(c, &v->items[i]);",
                    copy_helper("fix", &fix_type(inner))
                ));
                self.w.close();
            }
            Type::Map(..) => {
                let header = compound_name(ty);
                self.w.line(&format!(
                    "*v = vela__rt__copy_pointer(c, *v, sizeof({0}), _Alignof({0}), {1});",
                    header,
                    copy_helper("fixtable", ty)
                ));
            }
            Type::Maybe(inner) => {
                self.w.open("if (v->has)");
                self.w.line(&format!(
                    "{}(c, &v->value);",
                    copy_helper("fix", &fix_type(inner))
                ));
                self.w.close();
            }
            Type::Or(value, error) => {
                let fix_value = **value != Type::Nothing && self.needs_fix(value);
                if fix_value {
                    self.w.open("if (v->ok)");
                    self.w.line(&format!(
                        "{}(c, &v->value);",
                        copy_helper("fix", &fix_type(value))
                    ));
                }
                if self.needs_fix(error) {
                    if fix_value {
                        self.w.reopen("else");
                    } else {
                        self.w.open("if (!v->ok)");
                    }
                    self.w.line(&format!(
                        "{}(c, &v->error);",
                        copy_helper("fix", &fix_type(error))
                    ));
                }
                self.w.close();
            }
            Type::Tuple(items) => {
                let fixed: Vec<(usize, &Type)> = items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| self.needs_fix(item))
                    .collect();
                for (i, item) in fixed {
                    self.w.line(&format!(
                        "{}(c, &v->{});",
                        copy_helper("fix", &fix_type(item)),
                        tuple_member(i)
                    ));
                }
            }
            Type::Named(name, _) => {
                if let Some(shape) = self.shapes.get(name).cloned() {
                    let fields: Vec<&Field> = shape
                        .fields
                        .iter()
                        .filter(|f| self.needs_fix(&fix_type(&f.ty)))
                        .collect();
                    for field in fields {
                        self.w.line(&format!(
                            "{}(c, &v->{});",
                            copy_helper("fix", &fix_type(&field.ty)),
                            c_ident(&field.name)
                        ));
                    }
                } else if let Some(kind) = self.kinds.get(name).cloned() {
                    self.w.open("switch (v->tag)");
                    for variant in &kind.variants {
                        let fields: Vec<&Field> = variant
                            .payload
                            .iter()
                            .filter(|f| self.needs_fix(&fix_type(&f.ty)))
                            .collect();
                        if fields.is_empty() {
                            continue;
                        }
                        self.w
                            .open(&format!("case {}:", tag_value(name, &variant.tag)));
                        for field in fields {
                            self.w.line(&format!(
                                "{}(c, &v->data.{}.{});",
                                copy_helper("fix", &fix_type(&field.ty)),
                                c_ident(&variant.tag),
                                c_ident(&field.name)
                            ));
                        }
                        self.w.line("break;");
                        self.w.close();
                    }
                    self.w.line("default:");
                    self.w.line("    break;");
                    self.w.close();
                }
            }
            _ => {}
        }
        self.w.close();
    }

    fn gen_read_number(&mut self, ty: &Type) {
        let (from, value) = (format!("vela__rt__{}_of_text", type_word(ty)), c_type(ty));
        let or = Type::Or(
            Box::new(ty.clone()),
            Box::new(Type::Named(PARSE_ERROR.to_string(), None)),
        );
        let (or_type, tag) = (c_type(&or), tag_type(PARSE_ERROR));
        self.w.open(&format!(
            "static {} {}(vela__rt__text text)",
            or_type,
            read_helper(ty)
        ));
        self.w.line(&format!("{} value = 0;", value));
        self.w.line(&format!("int read = {}(text, &value);", from));
        self.w.open("if (read == VELA__RT__READ_OK)");
        self.w.line(&format!(
            "return ({}){{ .ok = true, .value = value }};",
            or_type
        ));
        self.w.close();
        self.w.line(&format!(
            "{} why = read == VELA__RT__READ_TOO_LARGE ? {} : {};",
            tag,
            tag_value(PARSE_ERROR, TOO_LARGE),
            tag_value(PARSE_ERROR, NOT_A_NUMBER)
        ));
        self.w.line(&format!(
            "return ({}){{ .ok = false, .error = {{ .tag = why }} }};",
            or_type
        ));
        self.w.close();
    }

    fn gen_scan_number(&mut self, ty: &Type) {
        let (from, value) = (format!("vela__rt__{}_of_input", type_word(ty)), c_type(ty));
        let or = Type::Or(
            Box::new(ty.clone()),
            Box::new(Type::Named(INPUT_ERROR.to_string(), None)),
        );
        let or_type = c_type(&or);
        self.w.open(&format!(
            "static {} {}(vela__rt__text prompt)",
            or_type,
            scan_helper(ty)
        ));
        self.w.line(&format!("{} value = 0;", value));
        self.w
            .line(&format!("int read = {}(prompt, &value);", from));
        self.w.open("if (read == VELA__RT__READ_OK)");
        self.w.line(&format!(
            "return ({}){{ .ok = true, .value = value }};",
            or_type
        ));
        self.w.close();
        self.w.open("if (read == VELA__RT__READ_ENDED)");
        self.w.line(&format!(
            "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
            or_type,
            tag_value(INPUT_ERROR, ENDED)
        ));
        self.w.close();
        self.w.line(&format!(
            "{} why = read == VELA__RT__READ_TOO_LARGE ? {} : {};",
            tag_type(PARSE_ERROR),
            tag_value(PARSE_ERROR, TOO_LARGE),
            tag_value(PARSE_ERROR, NOT_A_NUMBER)
        ));
        self.w.line(&format!(
            "return ({}){{ .ok = false, .error = {{ .tag = {}, .data = {{ .{} = {{ .{} = ({}){{ .tag = why }} }} }} }} }};",
            or_type,
            tag_value(INPUT_ERROR, NO_NUMBER),
            c_ident(NO_NUMBER),
            c_ident(WHY),
            mangle(PARSE_ERROR)
        ));
        self.w.close();
    }

    fn gen_sys_helpers(&mut self, used: &UsedTypes) -> Result<()> {
        for ty in &used.sys_flags {
            self.gen_sys_scalar_helper(ty, true);
        }
        for ty in &used.sys_env_parsed {
            self.gen_sys_scalar_helper(ty, false);
        }
        for ty in &used.sys_envs {
            self.gen_sys_shape_helper(ty, true)?;
        }
        for ty in &used.sys_os_envs {
            self.gen_sys_shape_helper(ty, false)?;
        }
        Ok(())
    }

    fn gen_sys_scalar_helper(&mut self, ty: &Type, is_flag: bool) {
        let word = type_word(ty);
        let (
            fn_name,
            err_kind,
            not_found_variant,
            invalid_variant,
            wrong_variant,
            trim_param,
            trim_expr,
            r_param,
        ) = if is_flag {
            (
                format!("vela__sys_flag__{}", word),
                "std/sys.CliFlagParseError",
                "NotPassed",
                "InvalidFlagValue",
                "WrongFlagType",
                "",
                "false",
                if matches!(ty, Type::Text(_)) {
                    ", vela__rt__region* r"
                } else {
                    ""
                },
            )
        } else {
            (
                format!("vela__sys_env_parsed__{}", word),
                "std/sys.EnvParseError",
                "NotSet",
                "InvalidEnvValue",
                "WrongEnvType",
                ", bool trim_whitespace",
                "trim_whitespace",
                if matches!(ty, Type::Text(_)) {
                    ", vela__rt__region* r"
                } else {
                    ""
                },
            )
        };
        let maybe_ty = c_type(&Type::Maybe(Box::new(ty.without_regions())));
        let or_ty = c_type(&Type::Or(
            Box::new(ty.without_regions()),
            Box::new(Type::Named(err_kind.to_string(), None)),
        ));
        let key_param = if is_flag { "name" } else { "key" };
        self.w.open(&format!(
            "static {} {}(vela__rt__text {}, {} def, bool parse_similars{}{})",
            or_ty, fn_name, key_param, maybe_ty, trim_param, r_param
        ));
        self.w.line("(void)parse_similars;");
        if !trim_param.is_empty() {
            self.w.line("(void)trim_whitespace;");
        }
        if !r_param.is_empty() {
            self.w.line("(void)r;");
        }
        self.w.line("const char* val_ptr = NULL;");
        self.w.line("size_t val_len = 0;");
        if is_flag {
            self.w
                .open("if (!vela__rt__sys_flag_find(name, &val_ptr, &val_len))");
        } else {
            self.w.line("char* env_name = vela__rt__path_of(key);");
            self.w
                .line("const char* found_env = env_name != NULL ? getenv(env_name) : NULL;");
            self.w.line("free(env_name);");
            self.w.open("if (found_env == NULL)");
        }
        self.w.open("if (def.has)");
        self.w.line(&format!(
            "return ({}){{ .ok = true, .value = def.value }};",
            or_ty
        ));
        self.w.close();
        self.w.line(&format!(
            "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
            or_ty,
            tag_value(err_kind, not_found_variant)
        ));
        self.w.close();
        if !is_flag {
            self.w.line("val_ptr = found_env;");
            self.w.line("val_len = strlen(found_env);");
        }
        let val_ty = c_type(ty);
        self.w
            .line(&format!("{} parsed = {};", val_ty, sys_zero_init(ty)));
        self.w.line("int st = VELA__RT__SYS_PARSE_OK;");
        self.emit_sys_parse_value(ty, "parsed", "st", "r", trim_expr, "parse_similars");
        self.w.open("if (st == VELA__RT__SYS_PARSE_OK)");
        self.w.line(&format!(
            "return ({}){{ .ok = true, .value = parsed }};",
            or_ty
        ));
        self.w.close();
        self.w.line(&format!(
            "{} why = st == VELA__RT__SYS_PARSE_WRONG_TYPE ? {} : {};",
            tag_type(err_kind),
            tag_value(err_kind, wrong_variant),
            tag_value(err_kind, invalid_variant)
        ));
        self.w.line(&format!(
            "return ({}){{ .ok = false, .error = {{ .tag = why }} }};",
            or_ty
        ));
        self.w.close();
    }

    fn gen_sys_shape_helper(&mut self, ty: &Type, from_file: bool) -> Result<()> {
        let Type::Named(shape_name, _) = ty else {
            return Ok(());
        };
        let Some(shape) = self.shapes.get(shape_name).cloned() else {
            return Ok(());
        };
        let has_text = sys_shape_has_text(&shape);
        let word = type_word(ty);
        let fn_name = if from_file {
            format!("vela__sys_envs__{}", word)
        } else {
            format!("vela__sys_os_envs__{}", word)
        };
        let err_kind = "std/sys.EnvsFailure";
        let mode_ty = c_type(&Type::Named("std/sys.EnvNameCastModes".to_string(), None));
        let or_ty = c_type(&Type::Or(
            Box::new(ty.without_regions()),
            Box::new(Type::Named(err_kind.to_string(), None)),
        ));
        let r_param = if has_text {
            ", vela__rt__region* r"
        } else {
            ""
        };
        let sig = if from_file {
            format!(
                "static {} {}({} mode, vela__rt__text path, bool use_os_envs, bool parse_similars, bool trim_whitespace{})",
                or_ty, fn_name, mode_ty, r_param
            )
        } else {
            format!(
                "static {} {}({} mode, bool parse_similars, bool trim_whitespace{})",
                or_ty, fn_name, mode_ty, r_param
            )
        };
        self.w.open(&sig);
        self.w.line("(void)parse_similars;");
        self.w.line("(void)trim_whitespace;");
        if has_text {
            self.w.line("(void)r;");
        }
        let mode_expr = format!(
            "(mode.tag == {0}) ? VELA__RT__ENV_CAST_NONE : \
             (mode.tag == {1}) ? VELA__RT__ENV_CAST_UPPERCASE : \
             (mode.tag == {2}) ? VELA__RT__ENV_CAST_LOWERCASE : \
             (mode.tag == {3}) ? VELA__RT__ENV_CAST_CAMELCASE : \
             (mode.tag == {4}) ? VELA__RT__ENV_CAST_CAPITALCASE : \
             (mode.tag == {5}) ? VELA__RT__ENV_CAST_PASCALCASE : \
             VELA__RT__ENV_CAST_SNAKE_CASE",
            tag_value("std/sys.EnvNameCastModes", "NONE"),
            tag_value("std/sys.EnvNameCastModes", "UPPERCASE"),
            tag_value("std/sys.EnvNameCastModes", "LOWERCASE"),
            tag_value("std/sys.EnvNameCastModes", "CAMELCASE"),
            tag_value("std/sys.EnvNameCastModes", "CAPITALCASE"),
            tag_value("std/sys.EnvNameCastModes", "PASCALCASE"),
        );
        self.w.line(&format!("int c_mode = {};", mode_expr));
        if from_file {
            self.w.line("vela__rt__env_list env_list;");
            self.w
                .line("int read_st = vela__rt__sys_read_dotenv(path, &env_list);");
            self.w.open("if (read_st != VELA__RT__SYS_ENVS_OK)");
            self.w.open("if (read_st == VELA__RT__SYS_ENVS_INVALID_LINE)");
            self.w.line(&format!(
                "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
                or_ty,
                tag_value(err_kind, "InvalidLine")
            ));
            self.w.close();
            self.w.open("if (!use_os_envs)");
            self.w.line(&format!(
                "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
                or_ty,
                tag_value(err_kind, "FileNotFound")
            ));
            self.w.close();
            self.w.close();
        }
        self.w
            .line(&format!("{} out = {{ 0 }};", mangle(shape_name)));
        for field in &shape.fields {
            self.w.open("");
            self.w.line("const char* val_ptr = NULL;");
            self.w.line("size_t val_len = 0;");
            let target_key = escape_c_string(&field.name);
            if from_file {
                self.w.line(&format!(
                    "bool found = vela__rt__sys_lookup_kv(&env_list, c_mode, \"{}\", &val_ptr, &val_len);",
                    target_key
                ));
                self.w.open("if (!found && use_os_envs)");
                self.w.line(&format!(
                    "found = vela__rt__sys_lookup_os_env(c_mode, \"{}\", &val_ptr, &val_len);",
                    target_key
                ));
                self.w.close();
            } else {
                self.w.line(&format!(
                    "bool found = vela__rt__sys_lookup_os_env(c_mode, \"{}\", &val_ptr, &val_len);",
                    target_key
                ));
            }
            let c_field = c_ident(&field.name);
            self.w.open("if (!found)");
            if let Some(def_expr) = &field.default {
                let def_c = self.sys_field_default_c(def_expr, &field.ty)?;
                self.w.line(&format!("out.{} = {};", c_field, def_c));
            } else if matches!(field.ty, Type::Maybe(_)) {
                self.w.line(&format!(
                    "out.{} = ({}){{ .has = false }};",
                    c_field,
                    c_type(&field.ty)
                ));
            } else {
                if from_file {
                    self.w.line("vela__rt__env_list_free(&env_list);");
                }
                self.w.line(&format!(
                    "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
                    or_ty,
                    tag_value(err_kind, "MissingField")
                ));
            }
            self.w.close();
            self.w.open("else");
            let inner_ty = match &field.ty {
                Type::Maybe(inner) => inner.as_ref(),
                other => other,
            };
            self.w.line(&format!(
                "{} fval = {};",
                c_type(inner_ty),
                sys_zero_init(inner_ty)
            ));
            self.w.line("int st = VELA__RT__SYS_PARSE_OK;");
            self.emit_sys_parse_value(
                inner_ty,
                "fval",
                "st",
                "r",
                "trim_whitespace",
                "parse_similars",
            );
            self.w.open("if (st != VELA__RT__SYS_PARSE_OK)");
            if from_file {
                self.w.line("vela__rt__env_list_free(&env_list);");
            }
            self.w.line(&format!(
                "return ({}){{ .ok = false, .error = {{ .tag = {} }} }};",
                or_ty,
                tag_value(err_kind, "InvalidFieldValue")
            ));
            self.w.close();
            if matches!(field.ty, Type::Maybe(_)) {
                self.w.line(&format!(
                    "out.{} = ({}){{ .has = true, .value = fval }};",
                    c_field,
                    c_type(&field.ty)
                ));
            } else {
                self.w.line(&format!("out.{} = fval;", c_field));
            }
            self.w.close();
            self.w.close();
        }
        if from_file {
            self.w.line("vela__rt__env_list_free(&env_list);");
        }
        self.w.line(&format!(
            "return ({}){{ .ok = true, .value = out }};",
            or_ty
        ));
        self.w.close();
        Ok(())
    }

    fn emit_sys_parse_value(
        &mut self,
        ty: &Type,
        target: &str,
        status: &str,
        region: &str,
        trim_expr: &str,
        similars_expr: &str,
    ) {
        match ty {
            Type::Text(_) => {
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_text(val_ptr, val_len, {}, {});",
                    target, trim_expr, region
                ));
                self.w
                    .line(&format!("{} = VELA__RT__SYS_PARSE_OK;", status));
            }
            Type::Bool => {
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_bool(val_ptr, val_len, {}, {}, &{});",
                    status, similars_expr, trim_expr, target
                ));
            }
            Type::Char => {
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_char(val_ptr, val_len, {}, {}, &{});",
                    status, similars_expr, trim_expr, target
                ));
            }
            Type::Float => {
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_f64(val_ptr, val_len, {}, {}, false, &{});",
                    status, similars_expr, trim_expr, target
                ));
            }
            Type::Float32 => {
                self.w.line("double tmp_f = 0.0;");
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_f64(val_ptr, val_len, {}, {}, true, &tmp_f);",
                    status, similars_expr, trim_expr
                ));
                self.w
                    .open(&format!("if ({} == VELA__RT__SYS_PARSE_OK)", status));
                self.w.line(&format!("{} = (float)tmp_f;", target));
                self.w.close();
            }
            Type::Int | Type::Int8 | Type::Int16 | Type::Int32 => {
                let (min_s, max_s) = match ty {
                    Type::Int8 => ("INT8_MIN", "INT8_MAX"),
                    Type::Int16 => ("INT16_MIN", "INT16_MAX"),
                    Type::Int32 => ("INT32_MIN", "INT32_MAX"),
                    _ => ("INT64_MIN", "INT64_MAX"),
                };
                self.w.line("int64_t tmp_i = 0;");
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_i64(val_ptr, val_len, {}, {}, {}, {}, &tmp_i);",
                    status, similars_expr, trim_expr, min_s, max_s
                ));
                self.w
                    .open(&format!("if ({} == VELA__RT__SYS_PARSE_OK)", status));
                self.w.line(&format!("{} = ({})tmp_i;", target, c_type(ty)));
                self.w.close();
            }
            Type::Unit | Type::Uint16 | Type::Uint32 | Type::Uint64 => {
                let max_s = match ty {
                    Type::Unit => "255ULL",
                    Type::Uint16 => "UINT16_MAX",
                    Type::Uint32 => "UINT32_MAX",
                    _ => "UINT64_MAX",
                };
                self.w.line("uint64_t tmp_u = 0;");
                self.w.line(&format!(
                    "{} = vela__rt__sys_parse_u64(val_ptr, val_len, {}, {}, {}, &tmp_u);",
                    status, similars_expr, trim_expr, max_s
                ));
                self.w
                    .open(&format!("if ({} == VELA__RT__SYS_PARSE_OK)", status));
                self.w.line(&format!("{} = ({})tmp_u;", target, c_type(ty)));
                self.w.close();
            }
            _ => {
                self.w
                    .line(&format!("{} = VELA__RT__SYS_PARSE_INVALID;", status));
            }
        }
    }

    fn gen_sys_parse_call(
        &mut self,
        e: &Expr,
        name: &str,
        types: &[TypeArg],
        args: &[Expr],
    ) -> Result<String> {
        let Some((target_ty, _)) = types.first() else {
            return Err(Error::internal_at(
                e.span,
                format!(
                    "sys helper '{}' reached codegen without type argument",
                    name
                ),
            ));
        };
        let word = type_word(&target_ty.without_regions());
        let fn_name = match name {
            "std/sys.flag" => format!("vela__sys_flag__{}", word),
            "std/sys.env_parsed" => format!("vela__sys_env_parsed__{}", word),
            "std/sys.envs" => format!("vela__sys_envs__{}", word),
            _ => format!("vela__sys_os_envs__{}", word),
        };
        let refs: Vec<&Expr> = args.iter().collect();
        let mut c_args = self.gen_operands(&refs)?;
        let region = match target_ty {
            Type::Text(r) => r.clone(),
            Type::Named(shape_name, r) => self
                .shapes
                .get(shape_name)
                .filter(|shape| sys_shape_has_text(shape))
                .and(r.clone()),
            _ => None,
        };
        if let Some(reg) = region {
            c_args.push(c_ident(&reg));
        }
        Ok(format!("{}({})", fn_name, c_args.join(", ")))
    }

    fn sys_field_default_c(&mut self, def_expr: &Expr, field_ty: &Type) -> Result<String> {
        if matches!(def_expr.kind, ExprKind::NoneLit) {
            return Ok(format!("(({}){{ .has = false }})", c_type(field_ty)));
        }
        let inner_ty = match field_ty {
            Type::Maybe(inner) => inner.as_ref(),
            other => other,
        };
        let inner_c = match &def_expr.kind {
            ExprKind::IntLit(n) if inner_ty.is_float() => c_float_literal(*n as f64),
            ExprKind::IntLit(n) if *inner_ty == Type::Uint64 => format!("UINT64_C({})", n),
            ExprKind::IntLit(n) => format!("(({})INT64_C({}))", c_type(inner_ty), n),
            ExprKind::FloatLit(x) if *inner_ty == Type::Float32 => {
                format!("((float){})", c_float_literal(*x))
            }
            ExprKind::FloatLit(x) => c_float_literal(*x),
            ExprKind::CharLit(c) => format!("((uint8_t){})", c),
            ExprKind::BoolLit(b) => {
                if *b {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            ExprKind::TextLit(s) => format!("VELA__RT__TEXT(\"{}\")", escape_c_string(s)),
            ExprKind::Macro { name, .. } => macro_name(name),
            _ => self.gen_expr(def_expr)?,
        };
        if matches!(field_ty, Type::Maybe(_)) {
            Ok(format!(
                "(({}){{ .has = true, .value = {} }})",
                c_type(field_ty),
                inner_c
            ))
        } else {
            Ok(inner_c)
        }
    }

    fn gen_writers(&mut self, used: &UsedTypes) -> Result<()> {
        for ty in &used.writes {
            self.w.line(&format!(
                "VELA__RT__MAYBE_UNUSED static void {}(vela__rt__writer* w, {} v);",
                write_helper(ty),
                written_c_type(ty)
            ));
        }
        for ty in &used.texts {
            self.w.line(&format!(
                "VELA__RT__MAYBE_UNUSED static vela__rt__text {}(vela__rt__region* r, {} v);",
                text_helper(ty),
                written_c_type(ty)
            ));
        }
        for ty in &used.writes {
            self.gen_writer(ty)?;
        }
        for ty in &used.texts {
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static vela__rt__text {}(vela__rt__region* r, {} v)",
                text_helper(ty),
                written_c_type(ty)
            ));
            match ty {
                Type::Named(owner, _) if self.has_own_str(owner) => self
                    .w
                    .line(&format!("return {};", self.own_str_call(owner, "r")?)),
                _ => {
                    self.w.line("vela__rt__writer w = VELA__RT__BUILDER_IN(r);");
                    match ty {
                        Type::Ptr(..) => self.w.line("vela__rt__put_address(&w, v);"),
                        Type::Task(_) | Type::Closure(_) => self.w.line(&format!(
                            "(void)v; VELA__RT__PUT(&w, \"{}\");",
                            self.task_text(ty)
                        )),
                        _ => self.w.line(&format!("{}(&w, v);", write_helper(ty))),
                    }
                    self.w.line("return vela__rt__built(&w, r);");
                }
            }
            self.w.close();
        }
        if !used.writes.is_empty() || !used.texts.is_empty() {
            self.w.blank();
        }
        Ok(())
    }

    fn has_own_str(&self, owner: &str) -> bool {
        self.str_task(owner).is_some()
    }

    fn str_task(&self, owner: &str) -> Option<String> {
        let given = match (self.shapes.get(owner), self.kinds.get(owner)) {
            (Some(shape), _) => shape.given.as_slice(),
            (None, Some(kind)) => kind.given.as_slice(),
            (None, None) => &[],
        };
        str_task(owner, given, |task| self.hidden_params.contains_key(task))
    }

    fn written_name(&self, name: &str) -> String {
        let given = match (self.shapes.get(name), self.kinds.get(name)) {
            (Some(shape), _) => shape.given.as_slice(),
            (None, Some(kind)) => kind.given.as_slice(),
            (None, None) => &[],
        };
        match given {
            given if !given.is_empty() => {
                let base = name.split("__of__").next().unwrap_or(name);
                let given: Vec<String> = given
                    .iter()
                    .map(|ty| {
                        ty.without_regions()
                            .map_names(&|inner| self.written_name(inner))
                            .to_string()
                    })
                    .collect();
                format!("{}<{}>", unqualified(base), given.join(", "))
            }
            _ => unqualified(name).to_string(),
        }
    }

    fn own_str_call(&self, owner: &str, region: &str) -> Result<String> {
        let method = self
            .str_task(owner)
            .ok_or_else(|| Error::internal(format!("no method 'str' of '{}' to call", owner)))?;
        let value = if self.hidden_of(&method).first().copied().unwrap_or(false) {
            "&v"
        } else {
            "v"
        };
        Ok(format!("{}({}, {})", mangle(&method), value, region))
    }

    fn gen_writer(&mut self, ty: &Type) -> Result<()> {
        self.w.open(&format!(
            "VELA__RT__MAYBE_UNUSED static void {}(vela__rt__writer* w, {} v)",
            write_helper(ty),
            written_c_type(ty)
        ));
        match ty {
            Type::Array(items, _) | Type::Slice(items, _) => {
                let count = match ty {
                    Type::Array(_, count) => count.to_string(),
                    _ => "v.len".to_string(),
                };
                self.w.line("VELA__RT__PUT(w, \"[\");");
                self.w
                    .open(&format!("for (int64_t i = 0; i < {}; i++)", count));
                self.w.open("if (i > 0)");
                self.w.line("VELA__RT__PUT(w, \", \");");
                self.w.close();
                self.w.line(&self.put_item(items, "v.items[i]"));
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"]\");");
            }
            Type::Map(key, value, _) => {
                self.w.open("if (v->live == 0)");
                self.w.line("VELA__RT__PUT(w, \"[:]\");");
                self.w.line("return;");
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"[\");");
                self.w.line("bool first = true;");
                self.w.open("for (int64_t i = 0; i < v->used; i++)");
                self.w.open("if ((v->alive[i >> 6] & (UINT64_C(1) << (i & 63))) == 0)");
                self.w.line("continue;");
                self.w.close();
                self.w.open("if (!first)");
                self.w.line("VELA__RT__PUT(w, \", \");");
                self.w.close();
                self.w.line("first = false;");
                self.w.line(&self.put_item(key, "v->keys[i]"));
                self.w.line("VELA__RT__PUT(w, \": \");");
                self.w.line(&self.put_item(value, "v->values[i]"));
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"]\");");
            }
            Type::Tuple(items) => {
                self.w.line("VELA__RT__PUT(w, \"(\");");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.w.line("VELA__RT__PUT(w, \", \");");
                    }
                    self.w
                        .line(&self.put_item(item, &format!("v.{}", tuple_member(i))));
                }
                self.w.line("VELA__RT__PUT(w, \")\");");
            }
            Type::Maybe(inner) => {
                // A `maybe` of a pointer is the pointer, and `none` is NULL.
                let (empty, value) = if is_pointer(inner) {
                    ("v == NULL", "v".to_string())
                } else {
                    ("!v.has", "v.value".to_string())
                };
                self.w.open(&format!("if ({})", empty));
                self.w.line("VELA__RT__PUT(w, \"none\");");
                self.w.line("return;");
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"{ \");");
                self.w.line(&self.put_item(inner, &value));
                self.w.line("VELA__RT__PUT(w, \" }\");");
            }
            Type::Named(owner, _) if self.has_own_str(owner) => {
                self.w
                    .line("vela__rt__region r[1] = { VELA__RT__REGION_EMPTY };");
                self.w.line(&format!(
                    "vela__rt__put_text(w, {});",
                    self.own_str_call(owner, "r")?
                ));
                self.w.line("vela__rt__region_free(r);");
            }
            Type::Named(name, _) if self.shapes.contains_key(name) => {
                let fields: Vec<Field> = self
                    .shapes
                    .get(name)
                    .map(|shape| {
                        shape
                            .fields
                            .iter()
                            .filter(|field| !field.private)
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                let written = self.written_name(name);
                if fields.is_empty() {
                    self.w.line("(void)v;");
                    self.w
                        .line(&format!("VELA__RT__PUT(w, \"{} {{}}\");", written));
                } else {
                    for (i, field) in fields.iter().enumerate() {
                        let before = if i == 0 {
                            format!("{} {{ ", written)
                        } else {
                            ", ".to_string()
                        };
                        self.w.line(&format!(
                            "VELA__RT__PUT(w, \"{}{}: \");",
                            before, field.name
                        ));
                        self.w.line(
                            &self.put_item(&field.ty, &format!("v.{}", c_ident(&field.name))),
                        );
                    }
                    self.w.line("VELA__RT__PUT(w, \" }\");");
                }
            }
            Type::Named(name, _) if self.kinds.contains_key(name) => {
                let Some(kind) = self.kinds.get(name).cloned() else {
                    return Err(Error::internal(format!("no kind '{}' to write", name)));
                };
                self.w.open("switch (v.tag)");
                for variant in &kind.variants {
                    self.w
                        .line(&format!("case {}:", tag_value(&kind.name, &variant.tag)));
                    self.w.line(&format!(
                        "    VELA__RT__PUT(w, \"{}{}\");",
                        variant.tag,
                        if variant.payload.is_empty() { "" } else { "(" }
                    ));
                    for (i, field) in variant.payload.iter().enumerate() {
                        if i > 0 {
                            self.w.line("    VELA__RT__PUT(w, \", \");");
                        }
                        self.w.line(&format!(
                            "    {}",
                            self.put_item(
                                &field.ty,
                                &format!(
                                    "v.data.{}.{}",
                                    c_ident(&variant.tag),
                                    c_ident(&field.name)
                                )
                            )
                        ));
                    }
                    if !variant.payload.is_empty() {
                        self.w.line("    VELA__RT__PUT(w, \")\");");
                    }
                    self.w.line("    break;");
                }
                self.w.line("default:");
                self.w.line("    break;");
                self.w.close();
            }
            other => {
                return Err(Error::internal(format!(
                    "writing a value of type {} as text",
                    other
                )));
            }
        }
        self.w.close();
        Ok(())
    }

    fn gen_json_writers(&mut self, used: &UsedTypes) -> Result<()> {
        for ty in &used.json_writes {
            self.w.line(&format!(
                "VELA__RT__MAYBE_UNUSED static void {}(vela__rt__writer* w, {} v);",
                json_write_helper(ty),
                written_c_type(ty)
            ));
        }
        for ty in &used.jsons {
            self.w.line(&format!(
                "VELA__RT__MAYBE_UNUSED static vela__rt__text {}(vela__rt__region* r, {} v);",
                json_helper(ty),
                written_c_type(ty)
            ));
        }
        for ty in &used.json_writes {
            self.gen_json_writer(ty)?;
        }
        for ty in &used.jsons {
            self.w.open(&format!(
                "VELA__RT__MAYBE_UNUSED static vela__rt__text {}(vela__rt__region* r, {} v)",
                json_helper(ty),
                written_c_type(ty)
            ));
            match ty {
                Type::Named(owner, _) if self.has_own_json(owner) => self
                    .w
                    .line(&format!("return {};", self.own_json_call(owner, "r")?)),
                _ => {
                    self.w.line("vela__rt__writer w = VELA__RT__BUILDER_IN(r);");
                    self.w.line(&format!("{}(&w, v);", json_write_helper(ty)));
                    self.w.line("return vela__rt__built(&w, r);");
                }
            }
            self.w.close();
        }
        if !used.json_writes.is_empty() || !used.jsons.is_empty() {
            self.w.blank();
        }
        Ok(())
    }

    fn has_own_json(&self, owner: &str) -> bool {
        self.json_task(owner).is_some()
    }

    fn json_task(&self, owner: &str) -> Option<String> {
        let given = match (self.shapes.get(owner), self.kinds.get(owner)) {
            (Some(shape), _) => shape.given.as_slice(),
            (None, Some(kind)) => kind.given.as_slice(),
            (None, None) => &[],
        };
        json_task(owner, given, |task| self.hidden_params.contains_key(task))
    }

    fn own_json_call(&self, owner: &str, region: &str) -> Result<String> {
        let method = self
            .json_task(owner)
            .ok_or_else(|| Error::internal(format!("no method 'json' of '{}' to call", owner)))?;
        let value = if self.hidden_of(&method).first().copied().unwrap_or(false) {
            "&v"
        } else {
            "v"
        };
        Ok(format!("{}({}, {})", mangle(&method), value, region))
    }

    fn gen_json_writer(&mut self, ty: &Type) -> Result<()> {
        self.w.open(&format!(
            "VELA__RT__MAYBE_UNUSED static void {}(vela__rt__writer* w, {} v)",
            json_write_helper(ty),
            written_c_type(ty)
        ));
        match ty {
            Type::Array(items, _) | Type::Slice(items, _) => {
                let count = match ty {
                    Type::Array(_, count) => count.to_string(),
                    _ => "v.len".to_string(),
                };
                self.w.line("VELA__RT__PUT(w, \"[\");");
                self.w
                    .open(&format!("for (int64_t i = 0; i < {}; i++)", count));
                self.w.open("if (i > 0)");
                self.w.line("VELA__RT__PUT(w, \",\");");
                self.w.close();
                self.w.line(&self.put_json_item(items, "v.items[i]"));
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"]\");");
            }
            Type::Map(key, value, _) => {
                self.w.open("if (v->live == 0)");
                self.w.line("VELA__RT__PUT(w, \"{}\");");
                self.w.line("return;");
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"{\");");
                self.w.line("bool first = true;");
                self.w.open("for (int64_t i = 0; i < v->used; i++)");
                self.w.open("if ((v->alive[i >> 6] & (UINT64_C(1) << (i & 63))) == 0)");
                self.w.line("continue;");
                self.w.close();
                self.w.open("if (!first)");
                self.w.line("VELA__RT__PUT(w, \",\");");
                self.w.close();
                self.w.line("first = false;");
                if matches!(&**key, Type::Text(_)) {
                    self.w.line("vela__rt__put_json_text(w, v->keys[i]);");
                } else if matches!(&**key, Type::Char) {
                    self.w.line("vela__rt__put_json_char(w, v->keys[i]);");
                } else {
                    self.w.line("VELA__RT__PUT(w, \"\\\"\");");
                    self.w.line(&self.put_item(key, "v->keys[i]"));
                    self.w.line("VELA__RT__PUT(w, \"\\\"\");");
                }
                self.w.line("VELA__RT__PUT(w, \":\");");
                self.w.line(&self.put_json_item(value, "v->values[i]"));
                self.w.close();
                self.w.line("VELA__RT__PUT(w, \"}\");");
            }
            Type::Tuple(items) => {
                self.w.line("VELA__RT__PUT(w, \"[\");");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        self.w.line("VELA__RT__PUT(w, \",\");");
                    }
                    self.w
                        .line(&self.put_json_item(item, &format!("v.{}", tuple_member(i))));
                }
                self.w.line("VELA__RT__PUT(w, \"]\");");
            }
            Type::Maybe(inner) => {
                let (empty, value) = if is_pointer(inner) {
                    ("v == NULL", "v".to_string())
                } else {
                    ("!v.has", "v.value".to_string())
                };
                self.w.open(&format!("if ({})", empty));
                self.w.line("VELA__RT__PUT(w, \"null\");");
                self.w.line("return;");
                self.w.close();
                self.w.line(&self.put_json_item(inner, &value));
            }
            Type::Named(owner, _) if self.has_own_json(owner) => {
                self.w
                    .line("vela__rt__region r[1] = { VELA__RT__REGION_EMPTY };");
                self.w.line(&format!(
                    "vela__rt__put_text(w, {});",
                    self.own_json_call(owner, "r")?
                ));
                self.w.line("vela__rt__region_free(r);");
            }
            Type::Named(name, _) if self.shapes.contains_key(name) => {
                let fields: Vec<Field> = self
                    .shapes
                    .get(name)
                    .map(|shape| {
                        shape
                            .fields
                            .iter()
                            .filter(|field| !field.private)
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                if fields.is_empty() {
                    self.w.line("(void)v;");
                    self.w.line("VELA__RT__PUT(w, \"{}\");");
                } else {
                    self.w.line("VELA__RT__PUT(w, \"{\");");
                    for (i, field) in fields.iter().enumerate() {
                        if i > 0 {
                            self.w.line("VELA__RT__PUT(w, \",\");");
                        }
                        self.w.line(&format!(
                            "VELA__RT__PUT(w, \"\\\"{}\\\":\");",
                            field.name
                        ));
                        self.w.line(
                            &self.put_json_item(&field.ty, &format!("v.{}", c_ident(&field.name))),
                        );
                    }
                    self.w.line("VELA__RT__PUT(w, \"}\");");
                }
            }
            Type::Named(name, _) if self.kinds.contains_key(name) => {
                let Some(kind) = self.kinds.get(name).cloned() else {
                    return Err(Error::internal(format!("no kind '{}' to write as json", name)));
                };
                self.w.open("switch (v.tag)");
                for variant in &kind.variants {
                    self.w
                        .line(&format!("case {}:", tag_value(&kind.name, &variant.tag)));
                    if variant.payload.is_empty() {
                        self.w.line(&format!("    VELA__RT__PUT(w, \"\\\"{}\\\"\");", variant.tag));
                    } else {
                        self.w.line(&format!("    VELA__RT__PUT(w, \"{{\\\"tag\\\":\\\"{}\\\"\");", variant.tag));
                        for field in &variant.payload {
                            self.w.line(&format!("    VELA__RT__PUT(w, \",\\\"{}\\\":\");", field.name));
                            self.w.line(&format!(
                                "    {}",
                                self.put_json_item(
                                    &field.ty,
                                    &format!(
                                        "v.data.{}.{}",
                                        c_ident(&variant.tag),
                                        c_ident(&field.name)
                                    )
                                )
                            ));
                        }
                        self.w.line("    VELA__RT__PUT(w, \"}\");");
                    }
                    self.w.line("    break;");
                }
                self.w.line("default:");
                self.w.line("    break;");
                self.w.close();
            }
            other => {
                return Err(Error::internal(format!(
                    "writing a value of type {} as json",
                    other
                )));
            }
        }
        self.w.close();
        Ok(())
    }

    fn gen_task(&mut self, t: &TaskDef) -> Result<()> {
        self.ret = t.ret.clone();
        let alters = self.altering.contains(&t.name);
        let hidden = self.hidden_of(&t.name).to_vec();
        self.hidden = t
            .params
            .iter()
            .zip(&hidden)
            .filter(|(_, hidden)| **hidden)
            .map(|(p, _)| p.name.clone())
            .collect();
        self.pointers = t
            .params
            .iter()
            .filter(|p| is_pointer_param(p, alters))
            .map(|p| p.name.clone())
            .collect();
        self.pointers.extend(self.hidden.iter().cloned());
        self.safe_vars = t
            .params
            .iter()
            .filter(|p| p.passing.is_safe())
            .map(|p| p.name.clone())
            .collect();
        self.safe_regions.clear();
        self.block_safe_vars.clear();
        self.block_safe_arrays.clear();
        self.safe_cleanups.clear();
        self.escaped_locals.clear();
        self.int_ranges.clear();
        self.fresh_unique_slices.clear();
        self.unchecked_adds.clear();
        self.const_vars = t
            .params
            .iter()
            .filter(|p| {
                self.hidden.contains(&p.name)
                    || p.passing == Passing::FixedRef
                    || (p.passing == Passing::BindRef
                        && !has_contents(&p.ty, &|name| self.shapes.contains_key(name)))
            })
            .map(|p| p.name.clone())
            .collect();
        self.regions.clear();
        self.block_commitments.clear();
        self.commit_var_scopes.clear();
        self.pending_commit_scope = None;
        self.loops.clear();
        self.results = t.result_names().map(|(name, _)| name.clone()).collect();
        self.task = shown_name(&t.name);
        self.current_task_name = Some(t.name.clone());
        self.current_task_owner = t.owner.as_ref().map(|o| o.name.clone());
        self.current_task_has_this = t.params.iter().any(|p| p.name == THIS);
        self.w.open(&signature(t, alters, &hidden, &|name| {
            self.shapes.contains_key(name)
        }));
        if t.native {
            self.gen_task_hooks(true);
            let function = crate::library::native(&t.name).ok_or_else(|| {
                Error::internal_at(
                    t.span,
                    format!("the runtime has no body for the native task '{}'", t.name),
                )
            })?;
            let args: Vec<String> = t.params.iter().map(|param| c_ident(&param.name)).collect();
            let call = format!("{}({})", function, args.join(", "));
            self.w.line(&if t.ret == Type::Nothing {
                format!("{};", call)
            } else {
                format!("return {};", call)
            });
            self.w.close();
            return Ok(());
        }
        self.escaped_locals = collect_escaped_locals(&t.body);
        self.fresh_unique_slices = collect_fresh_unique_slices(&t.body);
        if t.kept.is_some() {
            let kept = kept_name(&t.name);
            let fields: Vec<Field> = self
                .shapes
                .get(&kept)
                .map(|shape| shape.fields.clone())
                .unwrap_or_default();
            self.w.line(&format!(
                "{0}* vela__block = {1};",
                mangle(&kept),
                KEPT_PARAM
            ));
            for field in &fields {
                if field.ty == Type::Region {
                    self.w.line(&format!(
                        "vela__rt__region* {0} = vela__block->{0};",
                        c_ident(&field.name)
                    ));
                    self.w.line(&format!("(void){};", c_ident(&field.name)));
                } else if field.passing.is_ref() {
                    self.w.line(&format!(
                        "{0} {1} = vela__block->{1};",
                        c_type(&field.ty),
                        c_ident(&field.name)
                    ));
                    self.w.line(&format!("(void){};", c_ident(&field.name)));
                    self.pointers.insert(field.name.clone());
                    if field.passing.is_safe() {
                        self.safe_vars.insert(field.name.clone());
                    }
                } else {
                    self.w.line(&format!(
                        "{0}* {1} = &vela__block->{1};",
                        c_type(&field.ty),
                        c_ident(&field.name)
                    ));
                    self.w.line(&format!("(void){};", c_ident(&field.name)));
                    self.pointers.insert(field.name.clone());
                }
            }
        }
        for (param, hidden) in t
            .params
            .iter()
            .zip(hidden.iter().copied().chain(std::iter::repeat(false)))
        {
            if param.name == DISCARD || !owns_copy(t, param, alters, hidden) {
                continue;
            }
            self.w.line(&format!(
                "{} {} = {};",
                c_type(&param.ty),
                c_ident(&param.name),
                given_name(&param.name)
            ));
        }
        for (i, param) in t.params.iter().enumerate() {
            if param.name == DISCARD {
                self.w.line(&format!("(void)vela__discard_{};", i));
            } else {
                self.use_if_unread(&param.name, &t.body);
            }
        }
        // Named results are locals of the task. The checker has made sure none
        // is read before it is set; the zero is there so that a checker of
        // mine that ever missed one would still read a defined value.
        for (result, ty) in t.results.iter().zip(t.ret.results()) {
            if let Some((name, _)) = &result.name {
                self.w
                    .line(&format!("{} {} = {{0}};", c_type(ty), c_ident(name)));
            }
        }
        self.gen_task_hooks(true);
        if is_startup(&t.name) {
            self.gen_startup(t)?;
        } else {
            self.gen_block(&t.body)?;
        }
        self.gen_task_hooks(false);
        match &t.ret {
            Type::Nothing => self.w.line("return;"),
            Type::Or(value, _) if **value == Type::Nothing => {
                self.w.line(&format!("return {};", success(&t.ret)));
            }
            _ if !self.results.is_empty() => {
                let results = self.current_results();
                self.w.line(&format!("return {};", results));
            }
            _ => self.w.line(&format!(
                "vela__rt__missing_send(\"{}\");",
                escape_c_string(&self.task)
            )),
        }
        self.w.close();
        self.results.clear();
        self.current_task_name = None;
        self.current_task_owner = None;
        self.current_task_has_this = false;
        self.const_vars.clear();
        self.int_ranges.clear();
        self.fresh_unique_slices.clear();
        self.unchecked_adds.clear();
        Ok(())
    }

    fn matching_task_hooks(&self, before: bool) -> Vec<EventDef> {
        let Some(task_name) = self.current_task_name.as_deref() else {
            return Vec::new();
        };
        if self.events.is_empty() {
            return Vec::new();
        }
        let task_shape = task_name.rsplit_once("__on__").map(|(s, _)| s);
        self.sorted_events()
            .into_iter()
            .filter(|ev| {
                if ev.in_task.is_some() {
                    return false;
                }
                let target = match (&ev.trigger, before) {
                    (EventTrigger::BeforeTask(target), true) => target,
                    (EventTrigger::AfterTask(target), false) => target,
                    _ => return false,
                };
                let matches = target == task_name
                    || task_shape
                        .zip(self.current_task_owner.as_deref())
                        .is_some_and(|(s, m)| {
                            target == &format!("{}.{}", unqualified(s), m)
                                || target == &format!("{}.{}", s, m)
                        })
                    || target.strip_prefix('.').is_some_and(|clean| {
                        self.current_task_owner.as_deref().is_some_and(|method| {
                            ev.owner.as_deref().is_none_or(|eo| {
                                task_shape.is_some_and(|ts| unqualified(eo) == unqualified(ts))
                            }) && (method == clean
                                || task_name.ends_with(&format!(".{}", clean))
                                || task_name.ends_with(&format!("__{}", clean)))
                        })
                    });
                matches && (ev.shared || ev.owner.is_none() || self.current_task_has_this)
            })
            .collect()
    }

    fn gen_task_hooks(&mut self, before: bool) {
        let hooks = self.matching_task_hooks(before);
        if hooks.is_empty() {
            return;
        }
        let mut const_copy: Option<String> = None;
        for ev in hooks {
            if let Some(owner) = &ev.owner && !ev.shared {
                let (addr, place) = if self.const_vars.contains(THIS) {
                    let tmp = const_copy.get_or_insert_with(|| {
                        let tmp = self.fresh_temp("hook");
                        self.w
                            .line(&format!("struct {} {} = *vela__this;", mangle(owner), tmp));
                        tmp
                    });
                    (format!("&{}", tmp), tmp.clone())
                } else if self.pointers.contains(THIS) {
                    ("vela__this".to_string(), "(*vela__this)".to_string())
                } else {
                    ("&vela__this".to_string(), "vela__this".to_string())
                };
                let fn_name = Self::event_fn_name(&ev);
                if ev.auto {
                    self.w.line(&format!("{}({});", fn_name, addr));
                } else if let Some(idx) = self
                    .listenable_event_names(owner)
                    .iter()
                    .position(|n| n == &ev.name)
                {
                    self.w.line(&format!(
                        "if (({}).vela__events__ & (1u << {})) {{ {}({}); }}",
                        place, idx, fn_name, addr
                    ));
                }
            } else {
                self.w.line(&format!("{}();", Self::event_fn_name(&ev)));
            }
        }
    }

    fn gen_startup(&mut self, t: &TaskDef) -> Result<()> {
        self.enter_block();
        for (stmt, passes) in t
            .body
            .iter()
            .zip(t.passes.iter().chain(std::iter::repeat(&false)))
        {
            let StmtKind::Expr(call) = &stmt.kind else {
                return Err(Error::internal_at(
                    stmt.span,
                    "a startup decorator that is no call",
                ));
            };
            if let ExprKind::Call { name, args, .. } = &call.kind {
                let decorated = match args.first().map(|arg| &arg.kind) {
                    Some(ExprKind::Var(task) | ExprKind::TaskValue(task)) => notice_name(task),
                    _ => String::new(),
                };
                self.place = Some(format!(
                    "decorator '{}' on task '{}'",
                    notice_name(name),
                    decorated
                ));
            }
            let (Some(Type::Or(_, error)), ExprKind::Call { name, args, .. }) =
                (&call.ty, &call.kind)
            else {
                self.gen_stmt(stmt)?;
                self.place = None;
                continue;
            };
            let result = self.gen_expr(call)?;
            self.place = None;
            if *passes && self.quiet {
                self.w.line(&format!("(void)({});", result));
                continue;
            }
            let decorated = match args.first().map(|arg| &arg.kind) {
                Some(ExprKind::Var(task) | ExprKind::TaskValue(task)) => notice_name(task),
                _ => String::new(),
            };
            let (failed, notice) = (self.fresh_temp("failed"), self.fresh_temp("notice"));
            self.w.open("");
            self.w
                .line(&format!("{} {} = {};", c_type(call.ty()?), failed, result));
            self.w.open(&format!("if (!{}.ok)", failed));
            self.w.line(&format!(
                "vela__rt__region {}[1] = {{ VELA__RT__REGION_EMPTY }};",
                notice
            ));
            let why = format!("{}({}, {}.error)", text_function(error), notice, failed);
            self.w.line(&format!(
                "vela__rt__decorator_failed(\"{}\", \"{}\", {}, {});",
                escape_c_string(&notice_name(name)),
                escape_c_string(&decorated),
                why,
                if *passes { "false" } else { "true" }
            ));
            self.w.line(&format!("vela__rt__region_free({});", notice));
            self.w.close();
            self.w.close();
        }
        self.leave_block(&t.body);
        self.escaped_locals.clear();
        Ok(())
    }

    fn current_results(&self) -> String {
        let names: Vec<String> = self.results.iter().map(|name| c_ident(name)).collect();
        match names.as_slice() {
            [only] => only.clone(),
            _ => {
                let members: Vec<String> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| format!(".{} = {}", result_member(i), name))
                    .collect();
                format!("(({}){{ {} }})", c_type(&self.ret), members.join(", "))
            }
        }
    }

    fn gen_block(&mut self, block: &[Stmt]) -> Result<()> {
        self.enter_block_for(block);
        self.gen_statements(block, block)?;
        self.leave_block(block);
        Ok(())
    }

    fn gen_value_block(&mut self, body: &[Stmt], into: &str) -> Result<()> {
        let Some((last, rest)) = body.split_last() else {
            return self.gen_block(body);
        };
        if !matches!(last.kind, StmtKind::Expr(_)) && !check::gives_value(last) {
            return self.gen_block(body);
        }
        self.enter_block_for(body);
        self.gen_statements(rest, body)?;
        match &last.kind {
            StmtKind::Expr(value) => {
                let value = self.gen_expr(value)?;
                self.w.line(&format!("{} = {};", into, value));
            }
            _ => self.gen_branching_value(last, Some(into))?,
        }
        self.leave_block(body);
        Ok(())
    }

    fn gen_choice(&mut self, e: &Expr, stmt: &Stmt) -> Result<String> {
        let ty = e.ty()?.clone();
        let result = self.fresh_temp("chosen");
        // Zeroed: a branch that sends assigns nothing, and C compilers warn
        // about a value that may be read before it is written.
        self.w
            .line(&format!("{} {} = {{ 0 }};", c_type(&ty), result));
        self.gen_branching_value(stmt, Some(&result))?;
        Ok(result)
    }

    fn gen_branching_value(&mut self, stmt: &Stmt, into: Option<&str>) -> Result<()> {
        match &stmt.kind {
            StmtKind::When(arms, else_b) => self.gen_when(arms, else_b.as_deref(), into),
            StmtKind::Match(subject, cases) => self.gen_match(subject, cases, into),
            StmtKind::Select(sel) => self.gen_select(sel, into),
            _ => Err(Error::internal_at(
                stmt.span,
                "a statement that is not a 'when', 'match', or 'select' used as a value",
            )),
        }
    }

    fn enter_loop(&mut self, (name, giving): (Option<String>, Option<Giving>), has_finally: bool) {
        let (stop, next) = (self.fresh_temp("stop"), self.fresh_temp("next"));
        let ran = if giving.as_ref().is_some_and(|g| g.map_acc.is_some()) {
            let r = self.fresh_temp("ran");
            self.w.line(&format!("bool {} = false;", r));
            Some(r)
        } else {
            None
        };
        let pass_ok = if has_finally {
            let p = self.fresh_temp("pass_ok");
            self.w.line(&format!("bool {} = false;", p));
            Some(p)
        } else {
            None
        };
        if let Some(giving) = &giving
            && let Some(map) = &giving.map_acc
        {
            match &map.coll_ty {
                Type::Array(..) => {
                    self.w.line(&format!(
                        "{} {} = {{ 0 }};",
                        c_type(&map.coll_ty),
                        map.acc_name
                    ));
                    self.w.line(&format!("int64_t {} = 0;", map.idx_name));
                }
                Type::Slice(..) => {
                    self.w.line(&format!(
                        "{} {} = (({}){{ .items = vela__rt__no_items(), .len = 0 }});",
                        c_type(&map.coll_ty),
                        map.acc_name,
                        c_type(&map.coll_ty)
                    ));
                }
                _ => {}
            }
        }
        self.loops.push(LoopLabels {
            name,
            giving,
            depth: self.regions.len(),
            stop,
            next,
            ran,
            pass_ok,
            stopped: false,
            continued: false,
        });
    }

    fn take_loop(&mut self) -> (Option<String>, Option<Giving>) {
        (self.loop_name.take(), self.loop_giving.take())
    }

    fn gen_pass(&mut self, body: &[Stmt]) -> Result<()> {
        let innermost = self.loops.last().cloned();
        if let Some(ran) = innermost.as_ref().and_then(|l| l.ran.as_ref()) {
            self.w.line(&format!("{} = true;", ran));
        }
        if let Some(pass_ok) = innermost.as_ref().and_then(|l| l.pass_ok.as_ref()) {
            self.w.line(&format!("{} = false;", pass_ok));
        }
        let res = match innermost.as_ref().and_then(|l| l.giving.as_ref()) {
            Some(giving) if giving.gives => match &giving.map_acc {
                Some(map) => {
                    self.gen_map_pass(body, map, giving, innermost.as_ref().map_or(0, |l| l.depth))
                }
                None => self.gen_block(body),
            },
            Some(giving) => {
                self.gen_block(body)?;
                self.w.line(&format!(
                    "{} = (({}){{ .ok = true }});",
                    giving.result,
                    c_type(&giving.ty)
                ));
                Ok(())
            }
            None => self.gen_block(body),
        };
        res?;
        if let Some(pass_ok) = innermost.as_ref().and_then(|l| l.pass_ok.as_ref()) {
            self.w.line(&format!("{} = true;", pass_ok));
        }
        Ok(())
    }

    fn gen_map_pass(
        &mut self,
        body: &[Stmt],
        map: &MapAcc,
        giving: &Giving,
        depth: usize,
    ) -> Result<()> {
        let slot = self.fresh_temp("slot");
        if matches!(map.coll_ty, Type::Array(..)) {
            self.w
                .line(&format!("int64_t {} = {}++;", slot, map.idx_name));
        }
        let given = self.fresh_temp("item");
        self.w
            .line(&format!("{} {} = {{ 0 }};", c_type(&map.pass_ty), given));
        self.gen_value_block(body, &given)?;
        let item = if matches!(map.pass_ty, Type::Or(..)) {
            self.w.open(&format!("if (!{}.ok)", given));
            self.w.line(&format!(
                "{} = (({}){{ .ok = false, .error = {}.error }});",
                giving.result,
                c_type(&giving.ty),
                given
            ));
            self.drop_and_free_from(depth)?;
            let Some(innermost) = self.loops.last_mut() else {
                return Err(Error::internal_at(
                    body.first().map_or(Span::default(), |s| s.span),
                    "a pass with no loop",
                ));
            };
            innermost.stopped = true;
            let stop = innermost.stop.clone();
            self.w.line(&format!("goto {};", stop));
            self.w.close();
            format!("{}.value", given)
        } else {
            given
        };
        match (&map.coll_ty, &map.region) {
            (Type::Array(..), _) => self
                .w
                .line(&format!("{}.items[{}] = {};", map.acc_name, slot, item)),
            (Type::Slice(..), Some(region)) => self.w.line(&format!(
                "{}({}, &{}, {});",
                item_helper("add", &map.coll_ty),
                c_ident(region),
                map.acc_name,
                item
            )),
            _ => {
                return Err(Error::internal_at(
                    body.first().map_or(Span::default(), |s| s.span),
                    "a loop in map form making no array and no slice in a region",
                ));
            }
        }
        Ok(())
    }

    fn finish_loop(&mut self, finally: Option<&[Stmt]>) -> Result<()> {
        if let Some(finally) = finally {
            self.gen_finally(finally)?;
        } else if let Some(innermost) = self.loops.last()
            && let Some(giving) = &innermost.giving
            && let Some(map) = &giving.map_acc
            && let Some(ran) = &innermost.ran
        {
            self.w.open(&format!("if ({})", ran));
            self.w.line(&format!(
                "{} = (({}){{ .ok = true, .value = {} }});",
                giving.result,
                c_type(&giving.ty),
                map.acc_name
            ));
            self.w.close();
        }
        Ok(())
    }

    fn gen_finally(&mut self, finally: &[Stmt]) -> Result<()> {
        let Some(innermost) = self.loops.pop() else {
            return Err(Error::internal_at(
                finally.first().map_or(Span::default(), |s| s.span),
                "a finally block with no loop",
            ));
        };
        let giving = innermost.giving.clone();
        let opened = match &innermost.pass_ok {
            Some(pass_ok) => {
                self.w.open(&format!("if ({})", pass_ok));
                true
            }
            None => false,
        };
        let generated = match giving {
            Some(giving) if giving.gives => self.gen_value_block(finally, &giving.result),
            Some(giving) => self.gen_block(finally).map(|()| {
                self.w.line(&format!(
                    "{} = (({}){{ .ok = true }});",
                    giving.result,
                    c_type(&giving.ty)
                ))
            }),
            None => self.gen_block(finally),
        };
        if opened {
            self.w.close();
        }
        self.loops.push(innermost);
        generated
    }

    fn gen_loop_value(&mut self, e: &Expr, value: &ValueLoop) -> Result<String> {
        let ty = e.ty()?.clone();
        let result = self.fresh_temp("looped");
        let skipped = self.loop_failure(&ty, "Skipped", None, e.span)?;
        self.w
            .line(&format!("{} {} = {};", c_type(&ty), result, skipped));
        self.loop_name = value.name.as_ref().map(|(name, _)| name.clone());
        let map_acc = if value.finally().is_none() && value.gives {
            if let Type::Or(coll_ty, _) = &ty {
                let region = match coll_ty.as_ref() {
                    Type::Slice(_, region) => region.clone(),
                    _ => None,
                };
                Some(MapAcc {
                    acc_name: self.fresh_temp("acc"),
                    coll_ty: (**coll_ty).clone(),
                    pass_ty: check::map_pass(&ty, !value.open.1),
                    region,
                    idx_name: self.fresh_temp("idx"),
                })
            } else {
                None
            }
        } else {
            None
        };
        self.loop_giving = Some(Giving {
            result: result.clone(),
            ty,
            gives: value.gives,
            map_acc,
        });
        self.gen_stmt(&value.stmt)?;
        Ok(result)
    }

    fn loop_failure(
        &mut self,
        ty: &Type,
        tag: &str,
        value: Option<&Expr>,
        span: Span,
    ) -> Result<String> {
        let Type::Or(_, result) = ty else {
            return Err(Error::internal_at(
                span,
                format!("a loop that gives {}", ty),
            ));
        };
        let Type::Named(kind, _) = result.as_ref() else {
            return Err(Error::internal_at(
                span,
                format!("a loop that fails with {}", result),
            ));
        };
        let typed = |kind: ExprKind, ty: Type| {
            let mut e = Expr::new(kind, span);
            e.ty = Some(ty);
            e
        };
        let args = if tag == "Broke" {
            let payload = self
                .kinds
                .get(kind)
                .and_then(|made| made.variants.iter().find(|variant| variant.tag == tag))
                .and_then(|variant| variant.payload.first())
                .map(|field| field.ty.clone())
                .ok_or_else(|| Error::internal_at(span, "a LoopResult with no Broke"))?;
            let given = match value {
                Some(value) if matches!(value.ty, Some(Type::Maybe(_))) => value.clone(),
                Some(value) => typed(ExprKind::Wrap(Box::new(value.clone())), payload),
                None => typed(
                    ExprKind::Wrap(Box::new(typed(ExprKind::NoneLit, Type::None))),
                    payload,
                ),
            };
            vec![given]
        } else {
            Vec::new()
        };
        let construct = typed(
            ExprKind::Construct {
                kind: kind.clone(),
                tag: tag.to_string(),
                args,
                types: Vec::new(),
            },
            (**result).clone(),
        );
        let failure = typed(
            ExprKind::Fail(Box::new(construct)),
            Type::Fail(result.clone()),
        );
        self.gen_expr(&typed(ExprKind::Wrap(Box::new(failure)), ty.clone()))
    }

    fn gen_tested_pass(&mut self, cond: &Condition, body: &Block) -> Result<()> {
        if !cond.single() {
            let matched = self.fresh_temp("matched");
            self.w.line(&format!("bool {} = false;", matched));
            self.gen_parts(cond, body, &mut |g| {
                g.w.line(&format!("{} = true;", matched));
                g.gen_pass(body)
            })?;
            self.w.open(&format!("if (!{})", matched));
            self.w.line("break;");
            self.w.close();
            return Ok(());
        }
        match &cond.pattern {
            None => {
                let c = self.gen_expr(&cond.value)?;
                self.w.open(&format!("if (!{})", parenthesized(&c)));
                self.w.line("break;");
                self.w.close();
                self.gen_pass(body)
            }
            Some(pattern) => {
                let subject = self.gen_subject(&cond.value)?;
                let test = self.pattern_test(cond.value.ty()?, &subject, pattern)?;
                self.w.open(&format!("if (!({}))", test));
                self.w.line("break;");
                self.w.close();
                self.gen_pattern_bindings(cond.value.ty()?, &subject, pattern, body)?;
                self.gen_pass(body)
            }
        }
    }

    fn end_pass(&mut self) {
        let Some(innermost) = self
            .loops
            .last_mut()
            .filter(|innermost| innermost.continued)
        else {
            return;
        };
        innermost.continued = false;
        let label = std::mem::take(&mut innermost.next);
        self.w.line(&format!("{}: ;", label));
        let next = self.fresh_temp("next");
        if let Some(innermost) = self.loops.last_mut() {
            innermost.next = next;
        }
    }

    fn leave_loop(&mut self) {
        if let Some(ended) = self.loops.pop().filter(|ended| ended.stopped) {
            self.w.line(&format!("{}: ;", ended.stop));
        }
    }

    fn gen_jump(
        &mut self,
        stop: bool,
        name: Option<&str>,
        value: Option<&Expr>,
        span: Span,
    ) -> Result<()> {
        let found = match name {
            Some(name) => self
                .loops
                .iter()
                .rposition(|around| around.name.as_deref() == Some(name)),
            None => self.loops.len().checked_sub(1),
        };
        if let Some(giving) = found
            .and_then(|at| self.loops.get(at))
            .and_then(|target| target.giving.clone())
        {
            let failure = self.loop_failure(
                &giving.ty,
                if stop { "Broke" } else { "EndedByContinue" },
                value,
                span,
            )?;
            self.w.line(&format!("{} = {};", giving.result, failure));
        }
        let Some(depth) = found
            .and_then(|at| self.loops.get(at))
            .map(|target| target.depth)
        else {
            return Err(Error::internal_at(
                span,
                "a 'break' or a 'continue' with no loop around it",
            ));
        };
        self.drop_and_free_from(depth)?;
        let Some(target) = found.and_then(|at| self.loops.get_mut(at)) else {
            return Err(Error::internal_at(span, "a loop gone"));
        };
        let label = if stop {
            target.stopped = true;
            target.stop.clone()
        } else {
            target.continued = true;
            target.next.clone()
        };
        self.w.line(&format!("goto {};", label));
        Ok(())
    }

    fn emit_safeblock_leave(&mut self, cleanup: &SafeCleanup) {
        match cleanup {
            SafeCleanup::Reqs(reqs, count) => {
                self.w
                    .line(&format!("vela__rt__safeblock_leave({}, {});", reqs, count));
            }
            SafeCleanup::Single(lk, write) => {
                let w = if *write { "true" } else { "false" };
                self.w
                    .line(&format!("vela__rt__safeblock_leave_1({}, {});", lk, w));
            }
            SafeCleanup::Dual(lk1, lk2) => {
                self.w
                    .line(&format!("vela__rt__safeblock_leave_2({}, {});", lk1, lk2));
            }
            SafeCleanup::MapIter(map) => {
                self.w.line(&format!("{}->iter_depth--;", map));
            }
        }
    }

    fn drop_and_free_from(&mut self, depth: usize) -> Result<()> {
        let safe_blocks: Vec<Vec<SafeCleanup>> =
            self.safe_cleanups.iter().skip(depth).cloned().collect();
        for group in safe_blocks.iter().rev() {
            for cleanup in group.iter().rev() {
                self.emit_safeblock_leave(cleanup);
            }
        }
        let scopes: Vec<String> = self
            .block_commitments
            .iter()
            .skip(depth)
            .flatten()
            .cloned()
            .collect();
        for cs in scopes.iter().rev() {
            self.w
                .line(&format!("vela__rt__commit_scope_cleanup_all(&{});", cs));
        }
        let drop_blocks: Vec<Vec<(String, String)>> =
            self.block_vars.iter().skip(depth).cloned().collect();
        for vars in drop_blocks.iter().rev() {
            for (name, shape) in vars.iter().rev() {
                self.gen_drop_hooks(name, shape)?;
            }
        }
        let safe_vars: Vec<Vec<String>> =
            self.block_safe_vars.iter().skip(depth).cloned().collect();
        for vars in safe_vars.iter().rev() {
            for name in vars.iter().rev() {
                self.w.line(&format!(
                    "vela__rt__safelock_destroy(&{}.lock);",
                    c_ident(name)
                ));
            }
        }
        let safe_arrays: Vec<Vec<(String, u64, bool)>> =
            self.block_safe_arrays.iter().skip(depth).cloned().collect();
        for arrs in safe_arrays.iter().rev() {
            for (name, count, outer_safe) in arrs.iter().rev() {
                let cname = c_ident(name);
                let items = if *outer_safe {
                    format!("{}.value.items", cname)
                } else {
                    format!("{}.items", cname)
                };
                self.w
                    .open(&format!("for (int64_t __si = 0; __si < INT64_C({}); __si++)", count));
                self.w.line(&format!(
                    "vela__rt__safelock_destroy(&{}[__si].lock);",
                    items
                ));
                self.w.close();
            }
        }
        let open: Vec<String> = self.regions.iter().skip(depth).flatten().cloned().collect();
        for region in open.iter().rev() {
            self.w
                .line(&format!("vela__rt__region_free({});", c_ident(region)));
        }
        Ok(())
    }

    fn enter_block(&mut self) {
        self.regions.push(Vec::new());
        self.block_vars.push(Vec::new());
        self.block_safe_vars.push(Vec::new());
        self.block_safe_arrays.push(Vec::new());
        self.safe_cleanups.push(Vec::new());
        self.block_events.push(Vec::new());
        self.block_commitments.push(None);
    }

    fn enter_block_for(&mut self, stmts: &[Stmt]) {
        self.enter_block();
        if block_has_doing(stmts) {
            let cs = self.fresh_temp("cs");
            self.w.line(&format!(
                "vela__rt__commit_scope {} = {{ {{0}}, NULL, 0, 8 }};",
                cs
            ));
            if let Some(slot) = self.block_commitments.last_mut() {
                *slot = Some(cs);
            }
        }
    }

    fn leave_block(&mut self, block: &[Stmt]) {
        for stmt in block {
            if let StmtKind::Binding {
                names,
                reference: true,
                ..
            } = &stmt.kind
            {
                for bound in names {
                    self.pointers.remove(&bound.name);
                    self.const_vars.remove(&bound.name);
                }
            }
        }
        let declared = self.regions.pop().unwrap_or_default();
        let drop_vars = self.block_vars.pop().unwrap_or_default();
        let safe_vars = self.block_safe_vars.pop().unwrap_or_default();
        let safe_arrays = self.block_safe_arrays.pop().unwrap_or_default();
        let safe_blocks = self.safe_cleanups.pop().unwrap_or_default();
        let commit_scope = self.block_commitments.pop().flatten();
        for key in self.block_events.pop().unwrap_or_default() {
            self.active_events.remove(&key);
        }
        for name in &safe_vars {
            let still_outer = self.block_safe_vars.iter().any(|v| v.contains(name));
            if !still_outer {
                self.safe_vars.remove(name);
            }
        }
        for region in &declared {
            let still_outer = self.regions.iter().any(|v| v.contains(region));
            if !still_outer {
                self.safe_regions.remove(region);
            }
        }
        if matches!(
            block.last().map(|stmt| &stmt.kind),
            Some(StmtKind::Send(_) | StmtKind::Break(..) | StmtKind::Continue(_))
        ) {
            return;
        }
        for cleanup in safe_blocks.iter().rev() {
            self.emit_safeblock_leave(cleanup);
        }
        if let Some(cs) = commit_scope {
            self.w
                .line(&format!("vela__rt__commit_scope_cleanup_all(&{});", cs));
        }
        // A variable goes away where its block ends: run `on drop` while its
        // value is still whole, before the block's regions are freed.
        for (name, shape) in drop_vars.iter().rev() {
            let _ = self.gen_drop_hooks(name, shape);
        }
        for name in safe_vars.iter().rev() {
            self.w.line(&format!(
                "vela__rt__safelock_destroy(&{}.lock);",
                c_ident(name)
            ));
        }
        for (name, count, outer_safe) in safe_arrays.iter().rev() {
            let cname = c_ident(name);
            let items = if *outer_safe {
                format!("{}.value.items", cname)
            } else {
                format!("{}.items", cname)
            };
            self.w
                .open(&format!("for (int64_t __si = 0; __si < INT64_C({}); __si++)", count));
            self.w.line(&format!(
                "vela__rt__safelock_destroy(&{}[__si].lock);",
                items
            ));
            self.w.close();
        }
        for region in declared.iter().rev() {
            self.w
                .line(&format!("vela__rt__region_free({});", c_ident(region)));
        }
    }

    fn free_all_regions(&mut self) -> bool {
        // Release active SafeBlocks (innermost first) before cancelling commitments or freeing regions.
        let safe_blocks: Vec<Vec<SafeCleanup>> = self.safe_cleanups.clone();
        for group in safe_blocks.iter().rev() {
            for cleanup in group.iter().rev() {
                self.emit_safeblock_leave(cleanup);
            }
        }
        // Cancel and join any commitments before running `on drop` and freeing regions.
        let scopes: Vec<String> = self.block_commitments.iter().flatten().cloned().collect();
        for cs in scopes.iter().rev() {
            self.w
                .line(&format!("vela__rt__commit_scope_cleanup_all(&{});", cs));
        }
        // `<-` leaves every block: drop the named shape variables, innermost
        // block first, before the regions that hold their data go.
        let block_vars = self.block_vars.clone();
        for vars in block_vars.iter().rev() {
            for (name, shape) in vars.iter().rev() {
                let _ = self.gen_drop_hooks(name, shape);
            }
        }
        let safe_vars: Vec<Vec<String>> = self.block_safe_vars.clone();
        for vars in safe_vars.iter().rev() {
            for name in vars.iter().rev() {
                self.w.line(&format!(
                    "vela__rt__safelock_destroy(&{}.lock);",
                    c_ident(name)
                ));
            }
        }
        let safe_arrays: Vec<Vec<(String, u64, bool)>> = self.block_safe_arrays.clone();
        for arrs in safe_arrays.iter().rev() {
            for (name, count, outer_safe) in arrs.iter().rev() {
                let cname = c_ident(name);
                let items = if *outer_safe {
                    format!("{}.value.items", cname)
                } else {
                    format!("{}.items", cname)
                };
                self.w
                    .open(&format!("for (int64_t __si = 0; __si < INT64_C({}); __si++)", count));
                self.w.line(&format!(
                    "vela__rt__safelock_destroy(&{}[__si].lock);",
                    items
                ));
                self.w.close();
            }
        }
        let all: Vec<String> = self.regions.iter().flatten().cloned().collect();
        for region in all.iter().rev() {
            self.w
                .line(&format!("vela__rt__region_free({});", c_ident(region)));
        }
        !all.is_empty()
            || !scopes.is_empty()
            || safe_blocks.iter().any(|g| !g.is_empty())
            || safe_vars.iter().any(|g| !g.is_empty())
            || safe_arrays.iter().any(|g| !g.is_empty())
    }

    fn gen_statements(&mut self, stmts: &[Stmt], scope: &[Stmt]) -> Result<()> {
        for (i, stmt) in stmts.iter().enumerate() {
            self.gen_stmt(stmt)?;
            if let StmtKind::Binding { names, .. } = &stmt.kind {
                for bound in names
                    .iter()
                    .flat_map(Bound::leaves)
                    .filter(|bound| bound.name != DISCARD)
                {
                    self.use_if_unread(&bound.name, scope.get(i + 1..).unwrap_or_default());
                }
            }
        }
        Ok(())
    }

    /// Vela allows variables that are never read, but C compilers warn about
    /// them (`-Wunused-variable`, `-Wunused-but-set-variable`,
    /// `-Wunused-parameter`). If nothing in `scope` reads `name`, this writes
    /// `(void)name;`, which counts as a use in C.
    fn use_if_unread(&mut self, name: &str, scope: &[Stmt]) {
        if !block_reads(scope, name) {
            self.w.line(&format!("(void){};", c_ident(name)));
        }
    }

    fn gen_stmt(&mut self, stmt: &Stmt) -> Result<()> {
        match &stmt.kind {
            StmtKind::Step { .. } => {
                return Err(Error::internal_at(
                    stmt.span,
                    "a step the checker left as it was",
                ));
            }
            StmtKind::Expr(Expr {
                kind: ExprKind::Edit { items, op, args },
                span,
                ..
            }) => {
                self.gen_edit(*span, items, *op, args, true)?;
            }
            StmtKind::Expr(
                e @ Expr {
                    kind: ExprKind::Scan { args, region, .. },
                    ..
                },
            ) => {
                self.gen_scan(e, args, region.as_deref(), true)?;
            }
            StmtKind::Expr(e) => {
                let expr = self.gen_expr(e)?;
                if (matches!(
                    e.kind,
                    ExprKind::PlanB { .. }
                        | ExprKind::Try(_)
                        | ExprKind::ErrPipe { .. }
                        | ExprKind::SafeBlock(_)
                ) || matches!(e.kind, ExprKind::Binary(BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, ..) if e.ty.as_ref() == Some(&Type::Int))
                    || matches!(e.ty.as_ref(), Some(Type::Commitment(_))))
                    && !expr.is_empty()
                {
                    self.w.line(&format!("(void){};", expr));
                } else if !expr.is_empty() {
                    self.w.line(&format!("{};", expr));
                }
            }
            StmtKind::Binding {
                names,
                mode,
                reference: true,
                init,
                ..
            } => {
                if let (
                    [bound],
                    [
                        Expr {
                            kind: ExprKind::Ref(place),
                            ..
                        },
                    ],
                ) = (names.as_slice(), init.as_slice())
                {
                    let read_only = !mode.can_change_contents(has_contents(place.ty()?, &|name| {
                        self.shapes.contains_key(name)
                    }));
                    let address = match &place.kind {
                        ExprKind::Var(_) => self.gen_receiver(place)?,
                        _ if read_only => format!("&{}", self.gen_place(place)?),
                        _ => self.gen_receiver(place)?,
                    };
                    let constant = if read_only { " const" } else { "" };
                    self.w.line(&format!(
                        "{}{}* {} = {};",
                        c_type(place.ty()?),
                        constant,
                        c_ident(&bound.name),
                        address
                    ));
                    self.pointers.insert(bound.name.clone());
                    if read_only {
                        self.const_vars.insert(bound.name.clone());
                    } else {
                        self.const_vars.remove(&bound.name);
                    }
                } else {
                    return Err(Error::internal_at(
                        stmt.span,
                        "a reference that isn't one name given one place",
                    ));
                }
            }
            StmtKind::Binding { names, safe, init, .. } => {
                // Initialize `[safe T#N]` elements in-place to avoid copying live `pthread_rwlock_t`s by value.
                if let ([bound], [init_expr]) = (names.as_slice(), init.as_slice())
                    && bound.parts.is_empty()
                    && bound.name != DISCARD
                    && let Some(ty @ Type::Array(elem, count)) = bound.ty.as_ref()
                    && matches!(elem.as_ref(), Type::Safe(_))
                    && matches!(&init_expr.kind, ExprKind::Array(_) | ExprKind::Repeat { .. })
                {
                    let cname = c_ident(&bound.name);
                    let items_ref = if *safe {
                        let wrap_ty = Type::Safe(Box::new(ty.clone()));
                        self.w.line(&format!("{} {};", c_type(&wrap_ty), cname));
                        self.w
                            .line(&format!("vela__rt__safelock_init(&{}.lock);", cname));
                        self.safe_vars.insert(bound.name.clone());
                        if let Some(vars) = self.block_safe_vars.last_mut() {
                            vars.push(bound.name.clone());
                        }
                        if let Some(arrs) = self.block_safe_arrays.last_mut() {
                            arrs.push((bound.name.clone(), *count, true));
                        }
                        format!("{}.value.items", cname)
                    } else {
                        self.w.line(&format!("{} {};", c_type(ty), cname));
                        if let Some(arrs) = self.block_safe_arrays.last_mut() {
                            arrs.push((bound.name.clone(), *count, false));
                        }
                        format!("{}.items", cname)
                    };
                    match &init_expr.kind {
                        ExprKind::Array(elems) => {
                            let operands: Vec<&Expr> = elems.iter().collect();
                            let given = self.gen_operands(&operands)?;
                            for (i, val) in given.iter().enumerate() {
                                self.w.line(&format!(
                                    "vela__rt__safelock_init(&{}[{}].lock);",
                                    items_ref, i
                                ));
                                self.w.line(&format!("{}[{}].value = {};", items_ref, i, val));
                            }
                        }
                        ExprKind::Repeat { value: item, .. } => {
                            let val = self.gen_expr(item)?;
                            let val_tmp = self.fresh_temp("sfill");
                            let inner_ty = match elem.as_ref() {
                                Type::Safe(inner) => inner.as_ref(),
                                other => other,
                            };
                            self.w
                                .line(&format!("{} {} = {};", c_type(inner_ty), val_tmp, val));
                            self.w.open(&format!(
                                "for (int64_t vela__si = 0; vela__si < INT64_C({}); vela__si++)",
                                count
                            ));
                            self.w.line(&format!(
                                "vela__rt__safelock_init(&{}[vela__si].lock);",
                                items_ref
                            ));
                            self.w.line(&format!(
                                "{}[vela__si].value = {};",
                                items_ref, val_tmp
                            ));
                            self.w.close();
                        }
                        _ => {}
                    }
                    return Ok(());
                }
                if let ([bound], [init_expr]) = (names.as_slice(), init.as_slice())
                    && bound.parts.is_empty()
                    && bound.name != DISCARD
                    && let Some(ty @ Type::Array(elem, count)) = bound.ty.as_ref()
                    && !matches!(elem.as_ref(), Type::Safe(_))
                    && let ExprKind::Repeat { value: item, .. } = &init_expr.kind
                {
                    let val = self.gen_expr(item)?;
                    let val_tmp = self.fresh_temp("fill");
                    let cname = c_ident(&bound.name);
                    self.w
                        .line(&format!("{} {} = {};", c_type(elem), val_tmp, val));
                    let items_ref = if *safe {
                        self.w
                            .line(&format!("{} {};", c_type(&Type::Safe(Box::new(ty.clone()))), cname));
                        self.w
                            .line(&format!("vela__rt__safelock_init(&{}.lock);", cname));
                        format!("{}.value.items", cname)
                    } else {
                        self.w.line(&format!("{} {};", c_type(ty), cname));
                        format!("{}.items", cname)
                    };
                    self.w.open(&format!(
                        "for (int64_t vela__fi = 0; vela__fi < INT64_C({}); vela__fi++)",
                        count
                    ));
                    self.w
                        .line(&format!("{}[vela__fi] = {};", items_ref, val_tmp));
                    self.w.close();
                    return Ok(());
                }
                let values = self.gen_value_list(names.len(), init, stmt.span)?;
                for (i, (bound, value)) in names.iter().zip(values).enumerate() {
                    let ty = bound.ty.as_ref().ok_or_else(|| {
                        Error::internal_at(
                            bound.span,
                            format!("binding '{}' has no type", bound.name),
                        )
                    })?;
                    if !bound.parts.is_empty()
                        && bound.leaves().iter().all(|leaf| leaf.name == DISCARD)
                    {
                        self.drop_value(&value);
                    } else if !bound.parts.is_empty() {
                        let tuple = self.fresh_temp("tuple");
                        self.w
                            .line(&format!("{} {} = {};", c_type(ty), tuple, value));
                        self.gen_unpacked(bound, &tuple)?;
                    } else if bound.name == DISCARD {
                        self.drop_value(&value);
                    } else if *safe {
                        let cname = c_ident(&bound.name);
                        let wrap_ty = Type::Safe(Box::new(ty.clone()));
                        self.w.line(&format!("{} {};", c_type(&wrap_ty), cname));
                        self.w
                            .line(&format!("vela__rt__safelock_init(&{}.lock);", cname));
                        self.w.line(&format!("{}.value = {};", cname, value));
                        self.safe_vars.insert(bound.name.clone());
                        if let Some(vars) = self.block_safe_vars.last_mut() {
                            vars.push(bound.name.clone());
                        }
                        if let Type::Array(elem, count) = ty
                            && matches!(elem.as_ref(), Type::Safe(_))
                            && let Some(arrs) = self.block_safe_arrays.last_mut()
                        {
                            arrs.push((bound.name.clone(), *count, true));
                        }
                    } else {
                        self.w.line(&format!(
                            "{} {} = {};",
                            c_type(ty),
                            c_ident(&bound.name),
                            value
                        ));
                        if let Type::Array(elem, count) = ty
                            && matches!(elem.as_ref(), Type::Safe(_))
                            && let Some(arrs) = self.block_safe_arrays.last_mut()
                        {
                            arrs.push((bound.name.clone(), *count, false));
                        }
                        // `on init` runs where a made value is given a name; a
                        // value bound to `_` has no name and doesn't run it.
                        if let Some(init_expr) = init.get(i)
                            && let Some(shape) = self.made_shape(init_expr)
                        {
                            let cname = c_ident(&bound.name);
                            self.gen_init_hooks(
                                &shape,
                                &format!("&({})", cname),
                                &format!("({})", cname),
                            )?;
                        }
                        if let Type::Named(shape, _) = ty
                            && self.has_drop_events(shape)
                            && let Some(vars) = self.block_vars.last_mut()
                        {
                            vars.push((bound.name.clone(), shape.clone()));
                        }
                        if matches!(ty, Type::Maybe(m) if matches!(m.as_ref(), Type::Commitment(_)))
                            && let Some(Some(scope_var)) = self.block_commitments.last()
                        {
                            self.commit_var_scopes
                                .insert(bound.name.clone(), scope_var.clone());
                        }
                    }
                }
            }
            StmtKind::Assign(targets, values) => {
                if let ([Target::Place(lhs)], [rhs]) = (targets.as_slice(), values.as_slice())
                    && let ExprKind::Index(_, index) = &lhs.kind
                    && !matches!(index.kind, ExprKind::Range(..))
                    && let ExprKind::Binary(_, read, by) = &rhs.kind
                    && read.span == lhs.span
                    && matches!(read.kind, ExprKind::Index(..))
                    && changes_nothing(by)
                    && !has_prelude(by)
                {
                    // A step, `m[k] += v` or `xs[i]++`, which the checker made
                    // `m[k] = m[k] + v` (the item read has the place's own
                    // position): the item is found once, its key hashed or its
                    // index checked once, and read and set through its address.
                    // What is added changes nothing, so the address stays good.
                    let place = self.gen_place(lhs)?;
                    let pointer = self.fresh_temp("place");
                    self.w
                        .line(&format!("{}* {} = &{};", c_type(lhs.ty()?), pointer, place));
                    self.replaced = Some((&**read as *const Expr, format!("(*{})", pointer)));
                    let value = self.gen_expr(rhs);
                    self.replaced = None;
                    self.w.line(&format!("*{} = {};", pointer, value?));
                    self.gen_mutation_trigger(lhs)?;
                } else if let ([Target::Place(lhs)], [rhs]) =
                    (targets.as_slice(), values.as_slice())
                    && let ExprKind::Index(map, key) = &lhs.kind
                    && let Some(map_ty @ Type::Map(key_ty, val_ty, _)) = &map.ty
                    && is_pure_map_expr(map)
                    && is_pure_map_expr(key)
                    && let Some(plan_b) = find_rmw_plan_b(rhs, map, key)
                    && is_safe_rmw_expr(rhs, plan_b)
                {
                    // Fuse `m[k] = ... m[#k] { default } ...` into a single hash/probe lookup.
                    let map_base = map_ty.without_regions();
                    let map_c = self.gen_expr(map)?;
                    let key_c = self.gen_expr(key)?;
                    let m_tmp = self.fresh_temp("rmw_map");
                    let k_tmp = self.fresh_temp("rmw_key");
                    let h_tmp = self.fresh_temp("rmw_h");
                    let s_tmp = self.fresh_temp("rmw_slot");
                    let idx_tmp = self.fresh_temp("rmw_idx");
                    let def_tmp = self.fresh_temp("rmw_def");
                    let val_tmp = self.fresh_temp("rmw_val");
                    let (body_stmts, body_ty) = {
                        let pb = unsafe { &*plan_b };
                        let ExprKind::PlanB { body, .. } = &pb.kind else {
                            return Err(Error::internal_at(
                                stmt.span,
                                "fused map RMW lost its PlanB node",
                            ));
                        };
                        (body, pb.ty()?.clone())
                    };
                    self.w.open("");
                    self.w
                        .line(&format!("{} {} = {};", c_type(map_ty), m_tmp, map_c));
                    self.w
                        .line(&format!("{} {} = {};", c_type(key_ty), k_tmp, key_c));
                    self.w.line(&format!(
                        "uint64_t {} = vela__rt__kept_hash(vela__hash__{}({}));",
                        h_tmp,
                        type_word(key_ty),
                        k_tmp
                    ));
                    self.w.line(&format!(
                        "int64_t {} = {}({}, {}, {});",
                        s_tmp,
                        item_helper("map_slot", &map_base),
                        m_tmp,
                        k_tmp,
                        h_tmp
                    ));
                    self.w.open(&format!("if ({} >= 0)", s_tmp));
                    self.w
                        .line(&format!("uint32_t {} = {}->slots[{}];", idx_tmp, m_tmp, s_tmp));
                    self.replaced = Some((plan_b, format!("{}->values[{}]", m_tmp, idx_tmp)));
                    let hit_val = self.gen_expr(rhs);
                    self.replaced = None;
                    self.w
                        .line(&format!("{}->values[{}] = {};", m_tmp, idx_tmp, hit_val?));
                    self.w.reopen("else");
                    self.w
                        .line(&format!("{} {} = {{ 0 }};", c_type(&body_ty), def_tmp));
                    self.gen_value_block(body_stmts, &def_tmp)?;
                    self.replaced = Some((plan_b, def_tmp));
                    let miss_val = self.gen_expr(rhs);
                    self.replaced = None;
                    self.w
                        .line(&format!("{} {} = {};", c_type(val_ty), val_tmp, miss_val?));
                    self.w.line(&format!(
                        "{}({}, {}, {}, {});",
                        item_helper("map_insert_new", &map_base),
                        m_tmp,
                        k_tmp,
                        h_tmp,
                        val_tmp
                    ));
                    self.w.close();
                    self.w.close();
                } else if let ([Target::Place(lhs)], [rhs]) =
                    (targets.as_slice(), values.as_slice())
                    && let ExprKind::Index(map, key) = &lhs.kind
                    && let Some(map_ty @ Type::Map(..)) = &map.ty
                {
                    let helper = item_helper("map_set", &map_ty.without_regions());
                    let [map, key, value] =
                        <[String; 3]>::try_from(self.gen_operands(&[map, key, rhs])?).map_err(
                            |_| Error::internal_at(stmt.span, "a map's value set without its map"),
                        )?;
                    self.w
                        .line(&format!("{}({}, {}, {});", helper, map, key, value));
                } else if let ([Target::Place(lhs)], [rhs]) =
                    (targets.as_slice(), values.as_slice())
                {
                    if (has_prelude(rhs) || !changes_nothing(rhs))
                        && let ExprKind::Index(base, index) = &lhs.kind
                        && let Some(slice_ty @ Type::Slice(..)) = &base.ty
                        && !matches!(index.kind, ExprKind::Range(..))
                        && matches!(
                            base.kind,
                            ExprKind::Var(_) | ExprKind::Field(..) | ExprKind::Deref(_)
                        )
                    {
                        // `xs[i] = grow(&xs)`: the value may move the slice's
                        // items (`xs.add(…)`), so the slice's place and the
                        // index are found first, and the item after the value,
                        // in the slice as it is then.
                        let slice = self.gen_place(base)?;
                        let pointer = self.fresh_temp("slice");
                        self.w.line(&format!(
                            "{} const* {} = &{};",
                            c_type(slice_ty),
                            pointer,
                            slice
                        ));
                        let at = self.gen_expr(index)?;
                        let position = self.fresh_temp("index");
                        self.w.line(&format!("int64_t {} = {};", position, at));
                        // C sequences neither side of `=` first, so the value
                        // is kept before the item is found.
                        let value = self.gen_expr(rhs)?;
                        let kept = self.fresh_temp("value");
                        self.w
                            .line(&format!("{} {} = {};", c_type(lhs.ty()?), kept, value));
                        let helper = item_helper("at", slice_ty);
                        let location = self.location(lhs.span);
                        self.w.line(&format!(
                            "*{}(*{}, {}, {}) = {};",
                            helper, pointer, position, location, kept
                        ));
                    } else if (has_prelude(rhs) || !changes_nothing(rhs))
                        && !matches!(lhs.kind, ExprKind::Var(_))
                    {
                        // Find the place before the value's prelude runs, which
                        // might change what the place refers to.
                        let place = self.gen_place(lhs)?;
                        let pointer = self.fresh_temp("place");
                        self.w
                            .line(&format!("{}* {} = &{};", c_type(lhs.ty()?), pointer, place));
                        let value = self.gen_expr(rhs)?;
                        self.w.line(&format!("*{} = {};", pointer, value));
                        self.gen_mutation_trigger(lhs)?;
                    } else {
                        let l = self.gen_place(lhs)?;
                        let saved_scope = if let ExprKind::Var(vname) = &lhs.kind
                            && let Some(scope_var) = self.commit_var_scopes.get(vname).cloned()
                        {
                            self.w.line(&format!(
                                "if ({0}.has && {0}.value > 0) {{ vela__rt__commit_cancel({0}.value); }}",
                                l
                            ));
                            Some(self.pending_commit_scope.replace(scope_var))
                        } else {
                            None
                        };
                        let r = self.gen_expr(rhs);
                        if let Some(prev_scope) = saved_scope {
                            self.pending_commit_scope = prev_scope;
                        }
                        let r = r?;
                        self.w.line(&format!("{} = {};", l, r));
                        self.gen_mutation_trigger(lhs)?;
                        // Giving a made value a name (whole assignment) runs
                        // `on init` like a declaration does.
                        if let ExprKind::Var(name) = &lhs.kind
                            && let Some(shape) = self.made_shape(rhs)
                        {
                            let cname = c_ident(name);
                            let target_place = if self.safe_vars.contains(name) {
                                if self.pointers.contains(name) {
                                    format!("{}->value", cname)
                                } else {
                                    format!("{}.value", cname)
                                }
                            } else {
                                cname
                            };
                            self.gen_init_hooks(
                                &shape,
                                &format!("&({})", target_place),
                                &format!("({})", target_place),
                            )?;
                        }
                    }
                } else {
                    self.gen_multi_assign(targets, values, stmt.span)?;
                }
            }
            StmtKind::When(arms, else_b) => self.gen_when(arms, else_b.as_deref(), None)?,
            StmtKind::Block(body) => {
                self.w.open("");
                self.gen_block(body)?;
                self.w.close();
            }
            StmtKind::Named(name, inner) => {
                self.loop_name = Some(name.clone());
                self.gen_stmt(inner)?;
            }
            StmtKind::Break(name, value) => self.gen_jump(
                true,
                name.as_ref().map(|(name, _)| name.as_str()),
                value.as_deref(),
                stmt.span,
            )?,
            StmtKind::Continue(name) => self.gen_jump(
                false,
                name.as_ref().map(|(name, _)| name.as_str()),
                None,
                stmt.span,
            )?,
            StmtKind::Turns(turns) => {
                let name = self.take_loop();
                self.enter_loop(name, false);
                for turn in turns {
                    self.w.open("");
                    self.gen_block(turn)?;
                    self.end_pass();
                    self.w.close();
                }
                self.leave_loop();
            }
            StmtKind::Parted(parted) => {
                let name = self.take_loop();
                self.w.open("");
                for (i, item) in parted.start.iter().enumerate() {
                    self.gen_stmt(item)?;
                    if let StmtKind::Binding { names, .. } = &item.kind {
                        for bound in names
                            .iter()
                            .flat_map(Bound::leaves)
                            .filter(|bound| bound.name != DISCARD)
                        {
                            let read = block_reads(
                                parted.start.get(i + 1..).unwrap_or_default(),
                                &bound.name,
                            ) || parted
                                .cond
                                .iter()
                                .flat_map(Condition::parts)
                                .any(|part| expr_reads(&part.value, &bound.name))
                                || block_reads(&parted.step, &bound.name)
                                || block_reads(&parted.body, &bound.name);
                            if !read {
                                self.w.line(&format!("(void){};", c_ident(&bound.name)));
                            }
                        }
                    }
                }
                self.enter_loop(name, parted.finally.is_some());
                self.w.open("while (1)");
                match &parted.cond {
                    Some(cond) => self.gen_tested_pass(cond, &parted.body)?,
                    None => self.gen_pass(&parted.body)?,
                }
                self.end_pass();
                for item in &parted.step {
                    self.gen_stmt(item)?;
                }
                self.w.close();
                self.finish_loop(parted.finally.as_deref())?;
                self.leave_loop();
                self.w.close();
            }
            StmtKind::Loop(cond, body, finally) if !cond.single() => {
                let name = self.take_loop();
                self.enter_loop(name, finally.is_some());
                let matched = self.fresh_temp("matched");
                self.w.open("while (1)");
                self.w.line(&format!("bool {} = false;", matched));
                self.gen_parts(cond, body, &mut |g| {
                    g.w.line(&format!("{} = true;", matched));
                    g.gen_pass(body)
                })?;
                self.w.open(&format!("if (!{})", matched));
                self.w.line("break;");
                self.w.close();
                self.end_pass();
                self.w.close();
                self.finish_loop(finally.as_deref())?;
                self.leave_loop();
            }
            StmtKind::Loop(cond, body, finally) => {
                let named = self.take_loop();
                let ind_plan = if cond.pattern.is_none() && !has_prelude(&cond.value) {
                    self.plan_loop_induction(
                        &cond.value,
                        body,
                        named.0.is_none() && named.1.is_none() && finally.is_none(),
                    )
                } else {
                    None
                };
                if let Some(plan) = ind_plan {
                    match plan {
                        LoopIndPlan::UncheckedStep { step_add_ptr } => {
                            let c = self.gen_condition(&cond.value)?;
                            self.enter_loop(named, finally.is_some());
                            self.w.open(&format!("while ({})", c));
                            self.unchecked_adds.insert(step_add_ptr);
                            let res = self.gen_pass(body);
                            self.unchecked_adds.remove(&step_add_ptr);
                            res?;
                            self.end_pass();
                            self.w.close();
                            self.finish_loop(finally.as_deref())?;
                            self.leave_loop();
                        }
                        LoopIndPlan::Versioned {
                            ind_name,
                            inclusive,
                            bound_expr,
                            step_expr,
                            step_add_ptr,
                            guards,
                            indices,
                        } => {
                            let bound_c = self.gen_expr(bound_expr)?;
                            let step_c = self.gen_expr(step_expr)?;
                            let ind_c = c_ident(&ind_name);
                            let bound_var = self.fresh_temp("bound");
                            let step_var = self.fresh_temp("step");
                            let fast = self.fresh_temp("fast");
                            let cmp = if inclusive { "<=" } else { "<" };
                            self.w.open("");
                            self.w.line(&format!(
                                "int64_t {} = {}, {} = {};",
                                bound_var, bound_c, step_var, step_c
                            ));
                            self.w.line(&format!("bool {} = ({} > 0);", fast, step_var));
                            if !inclusive {
                                self.w.line(&format!(
                                    "{0} = {0} && ({1} != (-INT64_C(9223372036854775807) - 1));",
                                    fast, bound_var
                                ));
                            }
                            self.w.open(&format!("if ({})", fast));
                            let last_var = if inclusive {
                                bound_var.clone()
                            } else {
                                let last = self.fresh_temp("last");
                                self.w.line(&format!("int64_t {} = {} - 1;", last, bound_var));
                                last
                            };
                            let tmp_var = self.fresh_temp("tmp");
                            self.w.line(&format!("int64_t {} = 0;", tmp_var));
                            self.w.line(&format!(
                                "{0} = {0} && !vela__rt__add_overflows({1}, {2}, &{3});",
                                fast, last_var, step_var, tmp_var
                            ));
                            for (base, array_len) in &guards {
                                let len_expr = match array_len {
                                    Some(len) => format!("INT64_C({})", len),
                                    None => format!("{}.len", c_ident(base)),
                                };
                                let upper = if inclusive {
                                    format!("({} < {})", bound_var, len_expr)
                                } else {
                                    format!("({} <= {})", bound_var, len_expr)
                                };
                                self.w.line(&format!(
                                    "{0} = {0} && ({1} >= 0) && {2};",
                                    fast, ind_c, upper
                                ));
                            }
                            self.w.close();
                            self.w.open(&format!("if ({})", fast));
                            let saved_fast = self.fast_indices.clone();
                            for (ptr, entry) in indices {
                                self.fast_indices.insert(ptr, entry);
                            }
                            self.unchecked_adds.insert(step_add_ptr);
                            self.enter_loop((None, None), false);
                            self.w.open(&format!("while ({} {} {})", ind_c, cmp, bound_var));
                            let fast_res = self.gen_pass(body);
                            self.end_pass();
                            self.w.close();
                            self.leave_loop();
                            self.unchecked_adds.remove(&step_add_ptr);
                            self.fast_indices = saved_fast;
                            fast_res?;
                            self.w.close();
                            self.w.open("else");
                            let saved_fallback = self.in_fast_fallback;
                            self.in_fast_fallback = true;
                            self.enter_loop((None, None), false);
                            self.w.open(&format!("while ({} {} {})", ind_c, cmp, bound_var));
                            let slow_res = self.gen_pass(body);
                            self.end_pass();
                            self.w.close();
                            self.leave_loop();
                            self.in_fast_fallback = saved_fallback;
                            slow_res?;
                            self.w.close();
                            self.w.close();
                        }
                    }
                } else {
                    self.enter_loop(named, finally.is_some());
                    match &cond.pattern {
                        None if !has_prelude(&cond.value) => {
                            let c = self.gen_condition(&cond.value)?;
                            self.w.open(&format!("while ({})", c));
                            self.gen_pass(body)?;
                        }
                        None => {
                            self.w.open("while (1)");
                            let c = self.gen_expr(&cond.value)?;
                            self.w.open(&format!("if (!{})", parenthesized(&c)));
                            self.w.line("break;");
                            self.w.close();
                            self.gen_pass(body)?;
                        }
                        Some(pattern) => {
                            self.w.open("while (1)");
                            let subject = self.gen_subject(&cond.value)?;
                            let test = self.pattern_test(cond.value.ty()?, &subject, pattern)?;
                            self.w.open(&format!("if (!({}))", test));
                            self.w.line("break;");
                            self.w.close();
                            self.gen_pattern_bindings(cond.value.ty()?, &subject, pattern, body)?;
                            self.gen_pass(body)?;
                        }
                    }
                    self.end_pass();
                    self.w.close();
                    self.finish_loop(finally.as_deref())?;
                    self.leave_loop();
                }
            }
            StmtKind::Each(name, second, items, body, finally) if self.walks_map(items) => {
                let named = self.take_loop();
                self.gen_each_map(
                    name,
                    second.as_ref().map(|(name, _)| name.as_str()),
                    items,
                    body,
                    finally.as_deref(),
                    named,
                )?;
            }
            StmtKind::Each(name, second, items, body, finally)
                if matches!(items.kind, ExprKind::Ref(_)) =>
            {
                let ExprKind::Ref(place) = &items.kind else {
                    return Err(Error::internal_at(items.span, "each over no place"));
                };
                let named = self.take_loop();
                let ty = items.ty()?.clone();
                let walked = self.fresh_temp("items");
                let index = if second.is_some() { c_ident(name) } else { self.fresh_temp("index") };
                let (item, len) = match &ty {
                    Type::Array(item, count) => (item, format!("INT64_C({})", count)),
                    Type::Slice(item, _) => (item, format!("{}->len", walked)),
                    other => {
                        return Err(Error::internal_at(
                            items.span,
                            format!("each over a place of type {}", other),
                        ));
                    }
                };
                let address = self.gen_address(place.as_ref())?;
                self.w.open("");
                self.w
                    .line(&format!("const {} *{} = {};", c_type(&ty), walked, address));
                self.enter_loop(named, finally.is_some());
                self.w.open(&format!(
                    "for (int64_t {0} = 0; {0} < {1}; {0}++)",
                    index, len
                ));
                let val_name = if let Some((sec, _)) = second { c_ident(sec) } else { c_ident(name) };
                self.w.line(&format!(
                    "{} {} = {}->items[{}];",
                    c_type(item.as_ref()),
                    val_name,
                    walked,
                    index
                ));
                if let Some((sec, _)) = second {
                    self.use_if_unread(name, body);
                    self.use_if_unread(sec, body);
                } else {
                    self.use_if_unread(name, body);
                }
                self.gen_pass(body)?;
                self.end_pass();
                self.w.close();
                self.finish_loop(finally.as_deref())?;
                self.leave_loop();
                self.w.close();
            }
            StmtKind::Each(name, second, items, body, finally)
                if !matches!(items.kind, ExprKind::Range(..)) =>
            {
                let named = self.take_loop();
                let ty = items.ty()?.clone();
                let (item, len) = match &ty {
                    Type::Array(item, count) => (item, format!("INT64_C({})", count)),
                    Type::Slice(item, _) => (item, String::new()),
                    other => {
                        return Err(Error::internal_at(
                            items.span,
                            format!("each over a value of type {}", other),
                        ));
                    }
                };
                let value = self.gen_expr(items)?;
                let walked = self.fresh_temp("items");
                let index = if second.is_some() { c_ident(name) } else { self.fresh_temp("index") };
                let len = if len.is_empty() {
                    format!("{}.len", walked)
                } else {
                    len
                };
                self.w.open("");
                self.w
                    .line(&format!("{} {} = {};", c_type(&ty), walked, value));
                self.enter_loop(named, finally.is_some());
                self.w.open(&format!(
                    "for (int64_t {0} = 0; {0} < {1}; {0}++)",
                    index, len
                ));
                let val_name = if let Some((sec, _)) = second { c_ident(sec) } else { c_ident(name) };
                self.w.line(&format!(
                    "{} {} = {}.items[{}];",
                    c_type(item.as_ref()),
                    val_name,
                    walked,
                    index
                ));
                if let Some((sec, _)) = second {
                    self.use_if_unread(name, body);
                    self.use_if_unread(sec, body);
                } else {
                    self.use_if_unread(name, body);
                }
                self.gen_pass(body)?;
                self.end_pass();
                self.w.close();
                self.finish_loop(finally.as_deref())?;
                self.leave_loop();
                self.w.close();
            }
            StmtKind::Each(raw_name, second, range, body, finally) => {
                let named = self.take_loop();
                let (a, b, step, inclusive) = self.gen_range(range)?;
                let name = c_ident(raw_name);
                if let Some(s) = step {
                    let loc = self.location(range.span);
                    let start_var = self.fresh_temp("start");
                    let step_var = self.fresh_temp("step");
                    let end = self.fresh_temp("end");
                    let more = self.fresh_temp("more");
                    self.w.open("");
                    self.w.line(&format!(
                        "int64_t {} = {}, {} = {}, {} = {};",
                        start_var, a, step_var, s, end, b
                    ));
                    self.w.open(&format!("if ({} == 0)", step_var));
                    self.w.line(&format!(
                        "vela__rt__int_trap(\"range step cannot be zero\", {});",
                        loc
                    ));
                    self.w.close();
                    self.w.line(&format!("int64_t {} = {};", name, start_var));
                    self.enter_loop(named, finally.is_some());
                    self.w.open(&format!(
                        "for (bool {0} = vela__rt__range_has({1}, {2}, {3}, {4}); {0}; {0} = vela__rt__range_step(&{1}, {2}, {3}, {4}))",
                        more, name, end, step_var, inclusive
                    ));
                    self.gen_pass(body)?;
                    self.end_pass();
                    self.w.close();
                    self.finish_loop(finally.as_deref())?;
                    self.leave_loop();
                    self.w.close();
                } else {
                    let loop_range = self.each_int_range(raw_name, range, body);
                    let plan = if !self.in_fast_fallback
                        && second.is_none()
                        && named.0.is_none()
                        && named.1.is_none()
                        && finally.is_none()
                        && self.active_events.is_empty()
                        && self.is_fast_range(range)
                    {
                        self.plan_fast_each(raw_name, &name, loop_range, body)
                    } else {
                        None
                    };
                    if let Some(plan) = plan {
                        let start_var = self.fresh_temp("start");
                        let end = self.fresh_temp("end");
                        let fast = self.fresh_temp("fast");
                        let need_bounds = plan
                            .guards
                            .iter()
                            .any(|g| !matches!(g.kind, FastIndexKind::Direct));
                        self.w.open("");
                        self.w.line(&format!(
                            "int64_t {} = {}, {} = {};",
                            start_var, a, end, b
                        ));
                        let entry_cond = if inclusive {
                            format!("({} <= {})", start_var, end)
                        } else {
                            format!("({} < {})", start_var, end)
                        };
                        self.w.line(&format!("bool {} = {};", fast, entry_cond));
                        self.w.open(&format!("if ({})", fast));
                        let (last_var, lo_var, hi_var) = if need_bounds {
                            let lo = self.fresh_temp("lo");
                            let hi = self.fresh_temp("hi");
                            let last = if inclusive {
                                end.clone()
                            } else {
                                let last = self.fresh_temp("last");
                                self.w.line(&format!("int64_t {} = {} - 1;", last, end));
                                last
                            };
                            self.w.line(&format!("int64_t {} = 0, {} = 0;", lo, hi));
                            (last, lo, hi)
                        } else {
                            (String::new(), String::new(), String::new())
                        };
                        for g in &plan.guards {
                            let len_expr = match g.array_len {
                                Some(len) => format!("INT64_C({})", len),
                                None => format!("{}.len", c_ident(&g.base)),
                            };
                            match &g.kind {
                                FastIndexKind::Direct => {
                                    let upper = if inclusive {
                                        format!("({} < {})", end, len_expr)
                                    } else {
                                        format!("({} <= {})", end, len_expr)
                                    };
                                    self.w.line(&format!(
                                        "{0} = {0} && ({1} >= 0) && {2};",
                                        fast, start_var, upper
                                    ));
                                }
                                FastIndexKind::Add(off) => {
                                    let off_c = off.to_c();
                                    self.w.line(&format!(
                                        "{0} = {0} && !vela__rt__add_overflows({1}, {2}, &{3}) && !vela__rt__add_overflows({1}, {4}, &{5}) && {3} >= 0 && {5} < {6};",
                                        fast, off_c, start_var, lo_var, last_var, hi_var, len_expr
                                    ));
                                }
                                FastIndexKind::Sub(off) => {
                                    let off_c = off.to_c();
                                    self.w.line(&format!(
                                        "{0} = {0} && !vela__rt__sub_overflows({1}, {2}, &{3}) && !vela__rt__sub_overflows({4}, {2}, &{5}) && {3} >= 0 && {5} < {6};",
                                        fast, start_var, off_c, lo_var, last_var, hi_var, len_expr
                                    ));
                                }
                                FastIndexKind::SubFrom(off) => {
                                    let off_c = off.to_c();
                                    self.w.line(&format!(
                                        "{0} = {0} && !vela__rt__sub_overflows({1}, {2}, &{3}) && !vela__rt__sub_overflows({1}, {4}, &{5}) && {5} >= 0 && {3} < {6};",
                                        fast, off_c, start_var, hi_var, last_var, lo_var, len_expr
                                    ));
                                }
                            }
                        }
                        self.w.close();
                        let saved_range = self.push_int_range(raw_name, loop_range);
                        self.w.open(&format!("if ({})", fast));
                        let fast_ptr_set: HashSet<*const Expr> =
                            plan.indices.iter().map(|(ptr, _)| *ptr).collect();
                        let mut restrict_aliases: HashMap<String, String> = HashMap::new();
                        let slice_guard_bases: Vec<&str> = {
                            let mut seen = HashSet::new();
                            let mut out = Vec::new();
                            for g in &plan.guards {
                                if g.array_len.is_none() && seen.insert(g.base.as_str()) {
                                    out.push(g.base.as_str());
                                }
                            }
                            out
                        };
                        if slice_guard_bases.len() >= 2 {
                            for base in slice_guard_bases {
                                if self.fresh_unique_slices.contains(base)
                                    && !self.global_vars.contains(base)
                                    && !self.pointers.contains(base)
                                    && !self.renames.contains_key(base)
                                    && !self.safe_vars.contains(base)
                                    && !self.safe_shared.contains(base)
                                    && !stmts_use_slice_non_fast(body, base, &fast_ptr_set)
                                    && let Some(elem_c_ty) = plan
                                        .indices
                                        .iter()
                                        .find(|(_, idx)| idx.base == base && !idx.is_array)
                                        .and_then(|(_, idx)| idx.elem_c_ty.clone())
                                {
                                    let alias = self.fresh_temp("restrict");
                                    self.w.line(&format!(
                                        "{}* restrict {} = {}.items;",
                                        elem_c_ty,
                                        alias,
                                        c_ident(base)
                                    ));
                                    restrict_aliases.insert(base.to_string(), alias);
                                }
                            }
                        }
                        let saved_fast = self.fast_indices.clone();
                        for (ptr, mut entry) in plan.indices {
                            if !entry.is_array
                                && let Some(alias) = restrict_aliases.get(&entry.base)
                            {
                                entry.items_alias = Some(alias.clone());
                            }
                            self.fast_indices.insert(ptr, entry);
                        }
                        self.enter_loop((None, None), false);
                        if inclusive {
                            let more = self.fresh_temp("more");
                            self.w.line(&format!("int64_t {} = {};", name, start_var));
                            self.w.open(&format!(
                                "for (bool {0} = ({1} <= {2}); {0}; {0} = ({1} < {2}), {1} = {0} ? {1} + 1 : {1})",
                                more, name, end
                            ));
                        } else {
                            self.w.open(&format!(
                                "for (int64_t {} = {}; {} < {}; {}++)",
                                name, start_var, name, end, name
                            ));
                        }
                        let fast_res = self.gen_pass(body);
                        self.end_pass();
                        self.w.close();
                        self.leave_loop();
                        self.fast_indices = saved_fast;
                        if let Err(err) = fast_res {
                            self.pop_int_range(raw_name, saved_range);
                            return Err(err);
                        }
                        self.w.close();
                        self.w.open("else");
                        let saved_fallback = self.in_fast_fallback;
                        self.in_fast_fallback = true;
                        self.enter_loop((None, None), false);
                        if inclusive {
                            let more = self.fresh_temp("more");
                            self.w.line(&format!("int64_t {} = {};", name, start_var));
                            self.w.open(&format!(
                                "for (bool {0} = ({1} <= {2}); {0}; {0} = ({1} < {2}), {1} = {0} ? {1} + 1 : {1})",
                                more, name, end
                            ));
                        } else {
                            self.w.open(&format!(
                                "for (int64_t {} = {}; {} < {}; {}++)",
                                name, start_var, name, end, name
                            ));
                        }
                        let slow_res = self.gen_pass(body);
                        self.end_pass();
                        self.w.close();
                        self.leave_loop();
                        self.in_fast_fallback = saved_fallback;
                        self.pop_int_range(raw_name, saved_range);
                        slow_res?;
                        self.w.close();
                        self.w.close();
                    } else if inclusive {
                        let end = self.fresh_temp("end");
                        let more = self.fresh_temp("more");
                        self.w.open("");
                        self.w
                            .line(&format!("int64_t {} = {}, {} = {};", name, a, end, b));
                        self.enter_loop(named, finally.is_some());
                        self.w.open(&format!(
                            "for (bool {0} = ({1} <= {2}); {0}; {0} = ({1} < {2}), {1} = {0} ? {1} + 1 : {1})",
                            more, name, end
                        ));
                        let saved_range = self.push_int_range(raw_name, loop_range);
                        let res = self.gen_pass(body);
                        self.pop_int_range(raw_name, saved_range);
                        res?;
                        self.end_pass();
                        self.w.close();
                        self.finish_loop(finally.as_deref())?;
                        self.leave_loop();
                        self.w.close();
                    } else {
                        let end = self.fresh_temp("end");
                        self.enter_loop(named, finally.is_some());
                        self.w.open(&format!(
                            "for (int64_t {} = {}, {} = {}; {} < {}; {}++)",
                            name, a, end, b, name, end, name
                        ));
                        let saved_range = self.push_int_range(raw_name, loop_range);
                        let res = self.gen_pass(body);
                        self.pop_int_range(raw_name, saved_range);
                        res?;
                        self.end_pass();
                        self.w.close();
                        self.finish_loop(finally.as_deref())?;
                        self.leave_loop();
                    }
                }
            }
            StmtKind::Match(expr, cases) => self.gen_match(expr, cases, None)?,
            StmtKind::Select(sel) => self.gen_select(sel, None)?,
            StmtKind::Send(values) if values.is_empty() => {
                let results = (!self.results.is_empty()).then(|| self.current_results());
                self.free_all_regions();
                match (results, &self.ret) {
                    (Some(results), _) => self.w.line(&format!("return {};", results)),
                    (None, Type::Or(..)) => self.w.line(&format!("return {};", success(&self.ret))),
                    (None, _) => self.w.line("return;"),
                }
            }
            StmtKind::SetResults(names, values) => {
                let given = self.gen_value_list(names.len(), values, stmt.span)?;
                for ((name, _), value) in names.iter().zip(given) {
                    self.w.line(&format!("{} = {};", c_ident(name), value));
                }
            }
            StmtKind::Send(values) => {
                let expr = self.gen_sent_value(values, stmt.span)?;
                if self.ret == Type::Nothing {
                    if !expr.is_empty() {
                        self.w.line(&format!("{};", expr));
                    }
                    for group in self.safe_cleanups.clone().iter().rev() {
                        for cleanup in group.iter().rev() {
                            self.emit_safeblock_leave(cleanup);
                        }
                    }
                    self.gen_task_hooks(false);
                    let saved_cleanups = std::mem::take(&mut self.safe_cleanups);
                    self.free_all_regions();
                    self.safe_cleanups = saved_cleanups;
                    self.w.line("return;");
                    return Ok(());
                }
                if self.regions.iter().all(Vec::is_empty)
                    && self.block_commitments.iter().all(Option::is_none)
                    && self.safe_cleanups.iter().all(Vec::is_empty)
                    && self.block_safe_vars.iter().all(Vec::is_empty)
                    && self.block_safe_arrays.iter().all(Vec::is_empty)
                    && self.matching_task_hooks(false).is_empty()
                {
                    self.w.line(&format!("return {};", expr));
                } else {
                    let result = self.fresh_temp("result");
                    self.w
                        .line(&format!("{} {} = {};", c_type(&self.ret), result, expr));
                    for group in self.safe_cleanups.clone().iter().rev() {
                        for cleanup in group.iter().rev() {
                            self.emit_safeblock_leave(cleanup);
                        }
                    }
                    self.gen_task_hooks(false);
                    let saved_cleanups = std::mem::take(&mut self.safe_cleanups);
                    self.free_all_regions();
                    self.safe_cleanups = saved_cleanups;
                    self.w.line(&format!("return {};", result));
                }
            }
            StmtKind::Region { names } => {
                for decl in names {
                    if decl.safe {
                        let lock_name = self.fresh_temp("rlock");
                        self.w.line(&format!("vela__rt__safelock_t {};", lock_name));
                        self.w.line(&format!(
                            "vela__rt__region {}[1] = {{ VELA__RT__REGION_EMPTY }};",
                            c_ident(&decl.name)
                        ));
                        self.w.line(&format!(
                            "vela__rt__region_enable_sync({}, &{});",
                            c_ident(&decl.name),
                            lock_name
                        ));
                        self.safe_regions.insert(decl.name.clone());
                    } else {
                        self.w.line(&format!(
                            "vela__rt__region {}[1] = {{ VELA__RT__REGION_EMPTY }};",
                            c_ident(&decl.name)
                        ));
                    }
                    if let Some(block) = self.regions.last_mut() {
                        block.push(decl.name.clone());
                    }
                }
            }
            // The event's function is generated with the task's other events;
            // the declaration itself emits nothing where it stands.
            // The event's function is generated with the task's other events;
            // the declaration itself only marks the event active for the rest
            // of the block, so assignments before it don't fire it.
            StmtKind::Event(e) => {
                if let Some(key) = self.event_keys.get(&e.span.place_key()).cloned() {
                    self.active_events.insert(key.clone());
                    if let Some(block) = self.block_events.last_mut() {
                        block.push(key);
                    }
                }
            }
            StmtKind::Assert { condition, message, negated } => {
                let cond_c = self.gen_expr(condition)?;
                let loc = self.location(condition.span);
                let cond_escaped = escape_c_string(&cond_c);
                let msg_c = if let Some(msg) = message {
                    self.gen_expr(msg)?
                } else {
                    "(vela__rt__text){ \"\", 0 }".to_string()
                };
                let check = if *negated {
                    format!("if ({})", cond_c)
                } else {
                    format!("if (!({}))", cond_c)
                };
                self.w.open(&check);
                self.w.line(&format!(
                    "vela__rt__assert_failed({}, \"{}\", {}, {});",
                    loc,
                    cond_escaped,
                    msg_c,
                    if *negated { 1 } else { 0 },
                ));
                self.w.close();
            }
        }
        Ok(())
    }

    fn gen_value_list(
        &mut self,
        wanted: usize,
        values: &[Expr],
        span: Span,
    ) -> Result<Vec<String>> {
        if values.len() == wanted {
            let operands: Vec<&Expr> = values.iter().collect();
            let mut given = self.gen_operands(&operands)?;
            if wanted > 1 {
                for (value, expr) in given.iter_mut().zip(values) {
                    if matches!(expr.ty()?, Type::Nothing) {
                        if !value.is_empty() {
                            self.w.line(&format!("{};", value));
                        }
                        value.clear();
                        continue;
                    }
                    let temp = self.fresh_temp("value");
                    self.w
                        .line(&format!("{} {} = {};", c_type(expr.ty()?), temp, value));
                    *value = temp;
                }
            }
            return Ok(given);
        }
        let [call] = values else {
            return Err(Error::internal_at(
                span,
                format!("{} values received by {} names", values.len(), wanted),
            ));
        };
        let ty = call.ty()?.clone();
        let (count, member): (usize, fn(usize) -> String) = match &ty {
            Type::Results(types) => (types.len(), result_member),
            Type::Tuple(items) => (items.len(), tuple_member),
            other => {
                return Err(Error::internal_at(
                    span,
                    format!("a value of type {} received by {} names", other, wanted),
                ));
            }
        };
        let value = self.gen_expr(call)?;
        let results = self.fresh_temp("results");
        self.w
            .line(&format!("{} {} = {};", c_type(&ty), results, value));
        Ok((0..count)
            .map(|i| format!("{}.{}", results, member(i)))
            .collect())
    }

    fn gen_unpacked(&mut self, group: &Bound, tuple: &str) -> Result<()> {
        for (i, part) in group.parts.iter().enumerate() {
            let item = format!("{}.{}", tuple, tuple_member(i));
            if !part.parts.is_empty() {
                self.gen_unpacked(part, &item)?;
            } else if part.name != DISCARD {
                let ty = part.ty.as_ref().ok_or_else(|| {
                    Error::internal_at(part.span, format!("binding '{}' has no type", part.name))
                })?;
                self.w.line(&format!(
                    "{} {} = {};",
                    c_type(ty),
                    c_ident(&part.name),
                    item
                ));
            }
        }
        Ok(())
    }

    fn gen_target_places(
        &mut self,
        target: &Target,
        path: String,
        places: &mut Vec<(Option<String>, String)>,
    ) -> Result<()> {
        match target {
            Target::Discard(_) => places.push((None, path)),
            Target::Place(place) => {
                let lvalue = self.gen_place(place)?;
                let pointer = self.fresh_temp("place");
                self.w.line(&format!(
                    "{}* {} = &{};",
                    c_type(place.ty()?),
                    pointer,
                    lvalue
                ));
                places.push((Some(pointer), path));
            }
            Target::Tuple(parts, _) => {
                for (i, part) in parts.iter().enumerate() {
                    self.gen_target_places(part, format!("{}.{}", path, tuple_member(i)), places)?;
                }
            }
        }
        Ok(())
    }

    fn drop_value(&mut self, value: &str) {
        if !value.is_empty() {
            self.w.line(&format!("(void){};", parenthesized(value)));
        }
    }

    fn can_cache_swap_place(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(name) => {
                !self.safe_vars.contains(name) && !self.safe_shared.contains(name)
            }
            ExprKind::Field(base, _) => {
                matches!(base.ty, Some(Type::Named(..))) && self.can_cache_swap_place(base)
            }
            ExprKind::Index(base, idx) => {
                matches!(base.ty, Some(Type::Slice(..) | Type::Array(..)))
                    && !matches!(idx.kind, ExprKind::Range(..))
                    && changes_nothing(idx)
                    && !has_prelude(idx)
                    && self.can_cache_swap_place(base)
            }
            _ => false,
        }
    }

    fn gen_multi_assign(&mut self, targets: &[Target], values: &[Expr], span: Span) -> Result<()> {
        if let ([Target::Place(lhs0), Target::Place(lhs1)], [rhs0, rhs1]) = (targets, values)
            && expr_same_place(lhs0, rhs1)
            && expr_same_place(lhs1, rhs0)
            && self.can_cache_swap_place(lhs0)
            && self.can_cache_swap_place(lhs1)
        {
            let p0 = self.gen_place(lhs0)?;
            let ptr0 = self.fresh_temp("place");
            self.w
                .line(&format!("{}* {} = &{};", c_type(lhs0.ty()?), ptr0, p0));
            let p1 = self.gen_place(lhs1)?;
            let ptr1 = self.fresh_temp("place");
            self.w
                .line(&format!("{}* {} = &{};", c_type(lhs1.ty()?), ptr1, p1));
            let tmp = self.fresh_temp("swap");
            self.w
                .line(&format!("{} {} = *{};", c_type(lhs0.ty()?), tmp, ptr0));
            self.w.line(&format!("*{} = *{};", ptr0, ptr1));
            self.w.line(&format!("*{} = {};", ptr1, tmp));
            return Ok(());
        }
        let mut places = Vec::new();
        for target in targets {
            let mut parts = Vec::new();
            self.gen_target_places(target, String::new(), &mut parts)?;
            places.push(parts);
        }
        let types = given_types(targets.len(), values, span)?;
        let given = self.gen_value_list(targets.len(), values, span)?;
        for (((parts, target), value), ty) in places.into_iter().zip(targets).zip(given).zip(types)
        {
            let value = match target {
                Target::Tuple(..) if parts.iter().all(|(place, _)| place.is_none()) => {
                    self.drop_value(&value);
                    continue;
                }
                Target::Tuple(..) => {
                    let tuple = self.fresh_temp("tuple");
                    self.w
                        .line(&format!("{} {} = {};", c_type(&ty), tuple, value));
                    tuple
                }
                _ => value,
            };
            for (place, path) in parts {
                match place {
                    Some(pointer) => self.w.line(&format!("*{} = {}{};", pointer, value, path)),
                    None if path.is_empty() => self.drop_value(&value),
                    None => {}
                }
            }
        }
        Ok(())
    }

    fn gen_sent_value(&mut self, values: &[Expr], span: Span) -> Result<String> {
        if let [only] = values {
            return self.gen_expr(only);
        }
        let Type::Results(types) = self.ret.clone() else {
            return Err(Error::internal_at(
                span,
                format!(
                    "{} values sent by a task of type {}",
                    values.len(),
                    self.ret
                ),
            ));
        };
        let operands: Vec<&Expr> = values.iter().collect();
        let given = self.gen_operands(&operands)?;
        let members: Vec<String> = given
            .iter()
            .enumerate()
            .map(|(i, value)| format!(".{} = {}", result_member(i), value))
            .collect();
        Ok(format!(
            "(({}){{ {} }})",
            c_type(&Type::Results(types)),
            members.join(", ")
        ))
    }

    fn gen_subject(&mut self, expr: &Expr) -> Result<String> {
        let value = self.gen_expr(expr)?;
        if matches!(expr.kind, ExprKind::Var(_)) {
            return Ok(value);
        }
        let subject = self.fresh_temp("subject");
        self.w
            .line(&format!("{} {} = {};", c_type(expr.ty()?), subject, value));
        Ok(subject)
    }

    fn pattern_test(&self, ty: &Type, subject: &str, pattern: &Pattern) -> Result<String> {
        let test = match (&pattern.kind, ty) {
            (PatternKind::Any, _) => "1".to_string(),
            (PatternKind::Value(_), Type::Maybe(inner)) if is_pointer(inner) => {
                format!("{} != NULL", subject)
            }
            (PatternKind::None, Type::Maybe(inner)) if is_pointer(inner) => {
                format!("{} == NULL", subject)
            }
            (PatternKind::Value(_), Type::Maybe(_)) => format!("{}.has", subject),
            (PatternKind::None, Type::Maybe(_)) => format!("!{}.has", subject),
            (PatternKind::Value(_), Type::Or(..)) => format!("{}.ok", subject),
            (PatternKind::Fail(_), Type::Or(..)) => format!("!{}.ok", subject),
            (PatternKind::Variant { tag, .. }, Type::Named(kind, _)) => {
                format!("{}.tag == {}", subject, tag_value(kind, tag))
            }
            (PatternKind::Tuple(_), _) => "1".to_string(),
            _ => {
                return Err(Error::internal_at(
                    pattern.span,
                    format!("pattern '{}' on type {}", pattern.label(), ty),
                ));
            }
        };
        Ok(test)
    }

    fn gen_pattern_bindings(
        &mut self,
        ty: &Type,
        subject: &str,
        pattern: &Pattern,
        body: &[Stmt],
    ) -> Result<()> {
        let mut bindings: Vec<(&str, Type, String)> = Vec::new();
        let mut named = false;
        match (&pattern.kind, ty) {
            (PatternKind::Value(names), Type::Maybe(inner)) if is_pointer(inner) => {
                bound_names(names, inner, subject.to_string(), &mut bindings);
            }
            (PatternKind::Value(names), Type::Maybe(inner) | Type::Or(inner, _)) => {
                bound_names(names, inner, format!("{}.value", subject), &mut bindings);
            }
            (PatternKind::Fail(names), Type::Or(_, error)) => {
                bound_names(names, error, format!("{}.error", subject), &mut bindings);
            }
            (PatternKind::Tuple(names), _) => {
                bound_names(names, ty, subject.to_string(), &mut bindings)
            }
            (PatternKind::Variant { tag, binds, .. }, Type::Named(kind_name, _)) => {
                let variant = self
                    .kinds
                    .get(kind_name)
                    .and_then(|k| k.variants.iter().find(|v| v.tag == *tag))
                    .ok_or_else(|| {
                        Error::internal_at(pattern.span, format!("unknown variant '{}'", tag))
                    })?;
                if binds.len() != variant.payload.len() {
                    return Err(Error::internal_at(
                        pattern.span,
                        format!(
                            "case '{}' has {} bindings (expected {})",
                            tag,
                            binds.len(),
                            variant.payload.len()
                        ),
                    ));
                }
                for (names, field) in binds.iter().zip(&variant.payload) {
                    let value =
                        format!("{}.data.{}.{}", subject, c_ident(tag), c_ident(&field.name));
                    bound_names(names, &field.ty, value, &mut bindings);
                }
            }
            _ => {}
        }
        for (name, ty, value) in bindings {
            if name == DISCARD {
                continue;
            }
            named = true;
            self.w
                .line(&format!("{} {} = {};", c_type(&ty), c_ident(name), value));
            self.use_if_unread(name, body);
        }
        if !named && matches!(pattern.kind, PatternKind::Tuple(_)) {
            self.w.line(&format!("(void){};", subject));
        }
        Ok(())
    }

    fn gen_when(
        &mut self,
        arms: &[WhenArm],
        else_b: Option<&[Stmt]>,
        into: Option<&str>,
    ) -> Result<()> {
        let Some((first, rest)) = arms.split_first() else {
            return Err(Error::internal("a 'when' without a condition"));
        };
        let plain =
            |cond: &Condition| cond.pattern.is_none() && cond.single() && !has_prelude(&cond.value);
        if rest.is_empty() {
            return self.gen_one_when(&first.cond, &first.body, else_b, into);
        }
        if arms.len() <= ELSE_IF_ARMS
            && first.cond.pattern.is_none()
            && first.cond.single()
            && rest.iter().all(|arm| plain(&arm.cond))
        {
            let c = self.gen_condition(&first.cond.value)?;
            self.w.open(&format!("if ({})", c));
            self.gen_branch_block(&first.body, into)?;
            for arm in rest {
                let c = self.gen_condition(&arm.cond.value)?;
                self.w.reopen(&format!("else if ({})", c));
                self.gen_branch_block(&arm.body, into)?;
            }
            if let Some(else_b) = else_b {
                self.w.reopen("else");
                self.gen_branch_block(else_b, into)?;
            }
            self.w.close();
            return Ok(());
        }
        // Flatten long `else when` chains with `goto` to avoid C compiler `else if` nesting limits.
        let end = self.fresh_temp("when_end");
        for arm in arms {
            self.gen_parts(&arm.cond, &arm.body, &mut |g| {
                g.gen_branch_block(&arm.body, into)?;
                g.w.line(&format!("goto {};", end));
                Ok(())
            })?;
        }
        if let Some(else_b) = else_b {
            self.w.open("");
            self.gen_branch_block(else_b, into)?;
            self.w.close();
        }
        self.w.line(&format!("{}: ;", end));
        Ok(())
    }

    fn gen_one_when(
        &mut self,
        cond: &Condition,
        then_b: &[Stmt],
        else_b: Option<&[Stmt]>,
        into: Option<&str>,
    ) -> Result<()> {
        if !cond.single() {
            let matched = self.fresh_temp("matched");
            if else_b.is_some() {
                self.w.line(&format!("bool {} = false;", matched));
            }
            self.gen_parts(cond, then_b, &mut |g| {
                if else_b.is_some() {
                    g.w.line(&format!("{} = true;", matched));
                }
                g.gen_branch_block(then_b, into)
            })?;
            if let Some(else_b) = else_b {
                self.w.open(&format!("if (!{})", matched));
                self.gen_branch_block(else_b, into)?;
                self.w.close();
            }
            return Ok(());
        }
        match &cond.pattern {
            None => {
                let c = self.gen_condition(&cond.value)?;
                self.w.open(&format!("if ({})", c));
                self.gen_branch_block(then_b, into)?;
            }
            Some(pattern) => {
                let subject = self.gen_subject(&cond.value)?;
                let test = self.pattern_test(cond.value.ty()?, &subject, pattern)?;
                self.w.open(&format!("if ({})", test));
                self.gen_pattern_bindings(cond.value.ty()?, &subject, pattern, then_b)?;
                self.gen_branch_block(then_b, into)?;
            }
        }
        if let Some(else_b) = else_b {
            self.w.reopen("else");
            self.gen_branch_block(else_b, into)?;
        }
        self.w.close();
        Ok(())
    }

    fn gen_parts(
        &mut self,
        cond: &Condition,
        body: &[Stmt],
        inner: &mut dyn FnMut(&mut Self) -> Result<()>,
    ) -> Result<()> {
        let mut opened = 0;
        for part in cond.parts() {
            match &part.pattern {
                None => {
                    let c = self.gen_condition(&part.value)?;
                    self.w.open(&format!("if ({})", c));
                }
                Some(pattern) => {
                    let subject = self.gen_subject(&part.value)?;
                    let test = self.pattern_test(part.value.ty()?, &subject, pattern)?;
                    self.w.open(&format!("if ({})", test));
                    self.gen_pattern_bindings(part.value.ty()?, &subject, pattern, body)?;
                }
            }
            opened += 1;
        }
        inner(self)?;
        for _ in 0..opened {
            self.w.close();
        }
        Ok(())
    }

    fn gen_branch_block(&mut self, body: &[Stmt], into: Option<&str>) -> Result<()> {
        match into {
            Some(into) => self.gen_value_block(body, into),
            None => self.gen_block(body),
        }
    }

    fn gen_match(&mut self, expr: &Expr, cases: &[Case], into: Option<&str>) -> Result<()> {
        let ty = expr.ty()?.clone();
        let needs_temp = !matches!(expr.kind, ExprKind::Var(_));
        let subject = if needs_temp {
            let value = self.gen_expr(expr)?;
            let tmp = self.fresh_temp("match");
            self.w.open("");
            self.w
                .line(&format!("{} {} = {};", c_type(&ty), tmp, value));
            tmp
        } else {
            self.gen_expr(expr)?
        };

        if let Type::Named(kind_name, _) = &ty {
            if !self.kinds.contains_key(kind_name) {
                return Err(Error::internal_at(
                    expr.span,
                    format!("match on unknown kind '{}'", kind_name),
                ));
            }
            self.w.line(&format!("switch ({}.tag) {{", subject));
            for case in cases {
                match &case.pattern.kind {
                    PatternKind::Variant { tag, .. } => {
                        self.w.open(&format!("case {}:", tag_value(kind_name, tag)))
                    }
                    PatternKind::Any => self.w.open("default:"),
                    _ => {
                        return Err(Error::internal_at(
                            case.pattern.span,
                            format!("case '{}' on kind '{}'", case.pattern.label(), kind_name),
                        ));
                    }
                }
                self.gen_pattern_bindings(&ty, &subject, &case.pattern, &case.body)?;
                self.gen_branch_block(&case.body, into)?;
                self.w.line("break;");
                self.w.close();
            }
            self.w.line("}");
        } else if matches!(ty, Type::Maybe(_) | Type::Or(..)) {
            for (i, case) in cases.iter().enumerate() {
                let last = i + 1 == cases.len();
                let test = if last {
                    None
                } else {
                    Some(self.pattern_test(&ty, &subject, &case.pattern)?)
                };
                match (i, test) {
                    (0, Some(test)) => self.w.open(&format!("if ({})", test)),
                    (0, None) => {
                        self.w.open("");
                        self.w.line(&format!("(void){};", subject));
                    }
                    (_, Some(test)) => self.w.reopen(&format!("else if ({})", test)),
                    (_, None) => self.w.reopen("else"),
                }
                self.gen_pattern_bindings(&ty, &subject, &case.pattern, &case.body)?;
                self.gen_branch_block(&case.body, into)?;
            }
            if !cases.is_empty() {
                self.w.close();
            }
        } else {
            return Err(Error::internal_at(
                expr.span,
                format!("match on type {}", ty),
            ));
        }

        if needs_temp {
            self.w.close();
        }
        Ok(())
    }

    fn select_chan_elem_type(chan_ty: &Type) -> Result<Type> {
        match chan_ty {
            Type::Chan(inner) => Ok(match inner.as_ref() {
                Type::Own(p) => p.as_ref().clone(),
                other => other.clone(),
            }),
            Type::Commitment(inner) => {
                let payload = match inner.as_ref() {
                    Type::Own(p) => p.as_ref().clone(),
                    other => other.clone(),
                };
                Ok(if payload == Type::Nothing {
                    Type::Int8
                } else {
                    payload
                })
            }
            Type::Actor(actor_ty) => {
                let name = match actor_ty.as_ref() {
                    Type::Named(n, _) => n.clone(),
                    _ => "Unknown".to_string(),
                };
                Ok(Type::Named(format!("{}Msg", name), None))
            }
            other => Err(Error::internal(format!(
                "select expected channel or actor, got {}",
                other
            ))),
        }
    }

    fn gen_select(&mut self, sel: &SelectStmt, into: Option<&str>) -> Result<()> {
        self.w.open("");
        struct RtArm<'a> {
            arm: &'a SelectArm,
            handle: String,
            op: &'static str,
            item_ptr: String,
            recv_slot: Option<(String, String, Type)>,
            is_commitment: bool,
        }
        let mut rt_entries: Vec<RtArm<'_>> = Vec::new();
        let mut has_timeout = false;
        let mut timeout_ms = "0".to_string();
        let mut timeout_arm: Option<&SelectArm> = None;

        for arm in &sel.arms {
            match &arm.kind {
                SelectArmKind::Recv { name, chan, .. } => {
                    let chan_ty = chan.ty()?;
                    let elem_ty = Self::select_chan_elem_type(chan_ty)?;
                    let ctype = c_type(&elem_ty);
                    let buf = self.fresh_temp("sel_recv");
                    self.w.line(&format!("{} {};", ctype, buf));
                    self.w.line(&format!("memset(&{}, 0, sizeof({}));", buf, buf));
                    let handle = self.gen_expr(chan)?;
                    rt_entries.push(RtArm {
                        arm,
                        handle,
                        op: "VELA__RT__SELECT_RECV",
                        item_ptr: format!("&{}", buf),
                        recv_slot: Some((name.clone(), buf, elem_ty)),
                        is_commitment: matches!(chan_ty, Type::Commitment(_)),
                    });
                }
                SelectArmKind::RecvNone { chan } => {
                    let chan_ty = chan.ty()?;
                    let handle = self.gen_expr(chan)?;
                    rt_entries.push(RtArm {
                        arm,
                        handle,
                        op: "VELA__RT__SELECT_RECV_NONE",
                        item_ptr: "NULL".to_string(),
                        recv_slot: None,
                        is_commitment: matches!(chan_ty, Type::Commitment(_)),
                    });
                }
                SelectArmKind::Send { value, chan } => {
                    let elem_ty = Self::select_chan_elem_type(chan.ty()?)?;
                    let ctype = c_type(&elem_ty);
                    let val = self.gen_expr(value)?;
                    let buf = self.fresh_temp("sel_send");
                    self.w.line(&format!("{} {} = {};", ctype, buf, val));
                    let handle = self.gen_expr(chan)?;
                    rt_entries.push(RtArm {
                        arm,
                        handle,
                        op: "VELA__RT__SELECT_SEND",
                        item_ptr: format!("&{}", buf),
                        recv_slot: None,
                        is_commitment: false,
                    });
                }
                SelectArmKind::After { ms } => {
                    let val = self.gen_expr(ms)?;
                    let ms_var = self.fresh_temp("sel_ms");
                    self.w
                        .line(&format!("int64_t {} = (int64_t)({});", ms_var, val));
                    self.w.open(&format!("if ({} < 0)", ms_var));
                    self.w
                        .line("vela__rt__int_trap(\"negative timeout in select\", \"select\");");
                    self.w.close();
                    has_timeout = true;
                    timeout_ms = ms_var;
                    timeout_arm = Some(arm);
                }
            }
        }

        let winner = self.fresh_temp("sel_win");
        let has_ow = if sel.otherwise.is_some() { "true" } else { "false" };
        let has_to = if has_timeout { "true" } else { "false" };
        if rt_entries.is_empty() {
            self.w.line(&format!(
                "int64_t {} = vela__rt__chan_select(NULL, 0, {}, {}, {});",
                winner, has_ow, has_to, timeout_ms
            ));
        } else {
            let arr = self.fresh_temp("sel_arms");
            let inits: Vec<String> = rt_entries
                .iter()
                .map(|entry| format!("{{ {}, {}, {} }}", entry.handle, entry.op, entry.item_ptr))
                .collect();
            self.w.line(&format!(
                "vela__rt__select_arm {}[{}] = {{ {} }};",
                arr,
                rt_entries.len(),
                inits.join(", ")
            ));
            self.w.line(&format!(
                "int64_t {} = vela__rt__chan_select({}, {}, {}, {}, {});",
                winner,
                arr,
                rt_entries.len(),
                has_ow,
                has_to,
                timeout_ms
            ));
            if sel.otherwise.is_none() {
                for (rt_idx, entry) in rt_entries.iter().enumerate() {
                    if entry.is_commitment {
                        self.w.open(&format!("if ({} != {})", winner, rt_idx));
                        self.w.line(&format!(
                            "vela__rt__commit_cancel({}[{}].handle);",
                            arr, rt_idx
                        ));
                        self.w.close();
                    }
                }
            }
        }

        self.w.open(&format!("switch ({})", winner));
        for (rt_idx, entry) in rt_entries.iter().enumerate() {
            self.w.open(&format!("case {}:", rt_idx));
            if let Some((name, buf, ty)) = &entry.recv_slot
                && name != DISCARD
            {
                self.w
                    .line(&format!("{} {} = {};", c_type(ty), c_ident(name), buf));
                self.use_if_unread(name, &entry.arm.body);
            }
            self.gen_branch_block(&entry.arm.body, into)?;
            self.w.line("break;");
            self.w.close();
        }
        if let Some(t_arm) = timeout_arm {
            self.w.open("case VELA__RT__SELECT_TIMEOUT:");
            self.gen_branch_block(&t_arm.body, into)?;
            self.w.line("break;");
            self.w.close();
        }
        if let Some(ow) = &sel.otherwise {
            self.w.open("case VELA__RT__SELECT_OTHERWISE:");
            self.gen_branch_block(ow, into)?;
            self.w.line("break;");
            self.w.close();
        }
        self.w.open("default:");
        self.w
            .line("vela__rt__int_trap(\"all channels in select are closed\", \"select\");");
        self.w.line("break;");
        self.w.close();
        self.w.close();
        self.w.close();
        Ok(())
    }

    /// An `if`/`while` condition. The statement supplies the parentheses, so a
    /// binary operation drops its own (C compilers warn about `if ((a == b))`).
    fn gen_condition(&mut self, e: &Expr) -> Result<String> {
        match &e.kind {
            ExprKind::Binary(op, l, r) => self.gen_binary(e, *op, l, r),
            _ => self.gen_expr(e),
        }
    }

    /// Generates operands that are evaluated in order, as a call's arguments or
    /// an operator's two sides. When one of them has a prelude, or may change
    /// something (a call, which may change a variable given as `&a`), they are
    /// evaluated left to right: every operand before the last such one is
    /// stored in a temporary first, so that it is evaluated before that one
    /// runs, and so is every other operand but the last, since C evaluates the
    /// rest in no fixed order.
    fn gen_operands(&mut self, operands: &[&Expr]) -> Result<Vec<String>> {
        let last_prelude = operands
            .iter()
            .rposition(|e| has_prelude(e) || !changes_nothing(e));
        let mut values = Vec::new();
        for (i, operand) in operands.iter().enumerate() {
            let value = self.gen_expr(operand)?;
            let variable = matches!(operand.kind, ExprKind::Var(_));
            let in_order =
                last_prelude.is_some_and(|last| i < last || (i + 1 < operands.len() && !variable));
            values.push(self.operand_value(operand, value, in_order)?);
        }
        Ok(values)
    }

    fn operand_value(&mut self, operand: &Expr, value: String, in_order: bool) -> Result<String> {
        let constant = matches!(
            operand.kind,
            ExprKind::IntLit(_)
                | ExprKind::FloatLit(_)
                | ExprKind::CharLit(_)
                | ExprKind::BoolLit(_)
                | ExprKind::TextLit(_)
                | ExprKind::NoneLit
                | ExprKind::Macro { .. }
        );
        if in_order && *operand.ty()? == Type::Nothing {
            if !value.is_empty() {
                self.w.line(&format!("{};", value));
            }
            Ok(String::new())
        } else if in_order && !constant {
            let tmp = self.fresh_temp("arg");
            let ty = operand.ty()?;
            match &operand.kind {
                ExprKind::Ref(place)
                    if place
                        .ty
                        .as_ref()
                        .is_some_and(|place| *ty == Type::Ptr(Box::new(place.clone()), None)) =>
                {
                    self.w.line(&format!("const void* {} = {};", tmp, value));
                }
                ExprKind::Ref(_) => {
                    self.w
                        .line(&format!("{}* {} = {};", c_type(operand.ty()?), tmp, value))
                }
                _ => self
                    .w
                    .line(&format!("{} {} = {};", c_type(operand.ty()?), tmp, value)),
            }
            Ok(tmp)
        } else {
            Ok(value)
        }
    }

    /// The arguments of a call some of whose parameters are passed by a hidden
    /// pointer (`hidden`, by position), read left to right as `gen_operands`
    /// reads them. Such a parameter is given the address of where the value is
    /// kept, a local variable or a part of one, when nothing the call does
    /// before it starts can change it: no argument after it may change
    /// anything. A value anywhere else (behind a pointer, in a slice, named by
    /// a reference) might change while the task runs, through memory the task
    /// reaches, so it is copied first, as any other value is; and so is every
    /// one given to a method that changes the value it is called on (not
    /// `addressable`), which may hold it.
    fn gen_call_operands_with_safe(
        &mut self,
        operands: &[&Expr],
        safe_mask: &[bool],
        hidden: &[bool],
        addressable: bool,
    ) -> Result<Vec<String>> {
        let last_effect = operands
            .iter()
            .rposition(|e| has_prelude(e) || !changes_nothing(e));
        let mut values = Vec::with_capacity(operands.len());
        for (i, operand) in operands.iter().enumerate() {
            let effect_after = last_effect.is_some_and(|last| i < last);
            let variable = matches!(operand.kind, ExprKind::Var(_));
            let in_order =
                last_effect.is_some_and(|last| i < last || (i + 1 < operands.len() && !variable));
            if safe_mask.get(i).copied().unwrap_or(false)
                && let ExprKind::Ref(place) = &operand.kind
            {
                let ptr = self.gen_safe_wrapper_ptr(place)?;
                let inner_ty = match place.ty()? {
                    Type::Safe(inner) => (**inner).clone(),
                    other => other.clone(),
                };
                if in_order {
                    let tmp = self.fresh_temp("arg");
                    let wrap_ty = Type::Safe(Box::new(inner_ty));
                    self.w
                        .line(&format!("{}* {} = {};", c_type(&wrap_ty), tmp, ptr));
                    values.push(tmp);
                } else {
                    values.push(ptr);
                }
                continue;
            }
            if hidden.get(i).copied().unwrap_or(false) {
                if addressable && !effect_after && self.kept_place(operand) {
                    values.push(self.address_of(operand)?);
                    continue;
                }
                let value = self.gen_expr(operand)?;
                if in_order {
                    let tmp = self.fresh_temp("arg");
                    self.w
                        .line(&format!("{} {} = {};", c_type(operand.ty()?), tmp, value));
                    values.push(format!("&{}", tmp));
                } else {
                    values.push(format!(
                        "&((struct {{ {} value; }}){{ {} }}).value",
                        c_type(operand.ty()?),
                        value
                    ));
                }
                continue;
            }
            let value = self.gen_expr(operand)?;
            values.push(self.operand_value(operand, value, in_order)?);
        }
        Ok(values)
    }

    fn gen_hidden_operands(
        &mut self,
        operands: &[&Expr],
        hidden: &[bool],
        addressable: bool,
    ) -> Result<Vec<String>> {
        let last_effect = operands.iter().rposition(|e| !changes_nothing(e));
        let mut values = Vec::new();
        for (i, operand) in operands.iter().enumerate() {
            let effect_after = last_effect.is_some_and(|last| i < last);
            let variable = matches!(operand.kind, ExprKind::Var(_));
            let in_order =
                last_effect.is_some_and(|last| i < last || (i + 1 < operands.len() && !variable));
            if hidden.get(i).copied().unwrap_or(false) {
                if addressable && !effect_after && self.kept_place(operand) {
                    values.push(self.address_of(operand)?);
                    continue;
                }
                let value = self.gen_expr(operand)?;
                if in_order {
                    let tmp = self.fresh_temp("arg");
                    self.w
                        .line(&format!("{} {} = {};", c_type(operand.ty()?), tmp, value));
                    values.push(format!("&{}", tmp));
                } else {
                    values.push(format!(
                        "&((struct {{ {} value; }}){{ {} }}).value",
                        c_type(operand.ty()?),
                        value
                    ));
                }
                continue;
            }
            let value = self.gen_expr(operand)?;
            let constant = matches!(
                operand.kind,
                ExprKind::IntLit(_)
                    | ExprKind::FloatLit(_)
                    | ExprKind::CharLit(_)
                    | ExprKind::BoolLit(_)
                    | ExprKind::TextLit(_)
                    | ExprKind::NoneLit
                    | ExprKind::Macro { .. }
            );
            if in_order && !constant {
                let tmp = self.fresh_temp("arg");
                let pointer = if matches!(operand.kind, ExprKind::Ref(_)) {
                    "*"
                } else {
                    ""
                };
                self.w.line(&format!(
                    "{}{} {} = {};",
                    c_type(operand.ty()?),
                    pointer,
                    tmp,
                    value
                ));
                values.push(tmp);
            } else {
                values.push(value);
            }
        }
        Ok(values)
    }

    fn kept_place(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(name) => !self.pointers.contains(name) || self.hidden.contains(name),
            ExprKind::Field(base, _) if matches!(base.ty, Some(Type::Named(..))) => {
                self.kept_place(base)
            }
            ExprKind::Index(base, index)
                if matches!(base.ty, Some(Type::Array(..)))
                    && !matches!(index.kind, ExprKind::Range(..)) =>
            {
                changes_nothing(index) && self.kept_place(base)
            }
            _ => false,
        }
    }

    fn address_of(&mut self, e: &Expr) -> Result<String> {
        match &e.kind {
            ExprKind::Var(name) if self.hidden.contains(name) => Ok(c_ident(name)),
            ExprKind::Var(name) if self.safe_vars.contains(name) => {
                if self.pointers.contains(name) {
                    Ok(format!("&{}->value", c_ident(name)))
                } else {
                    Ok(format!("&{}.value", c_ident(name)))
                }
            }
            ExprKind::Var(name) => match self.renames.get(name) {
                Some((param, _)) => Ok(param.clone()),
                None => Ok(format!("&{}", c_ident(name))),
            },
            _ => Ok(format!("&{}", self.gen_place(e)?)),
        }
    }

    fn gen_expr(&mut self, e: &Expr) -> Result<String> {
        if let Some((replaced, text)) = &self.replaced
            && std::ptr::eq(*replaced, e)
        {
            return Ok(text.clone());
        }
        match &e.kind {
            ExprKind::IntLit(n) => Ok(n.to_string()),
            ExprKind::FloatLit(n) => Ok(c_float_literal(*n)),
            ExprKind::CharLit(c) => Ok(format!("((uint8_t){})", c)),
            ExprKind::BoolLit(b) => Ok(if *b {
                "true".to_string()
            } else {
                "false".to_string()
            }),
            ExprKind::TextLit(s) => Ok(format!("VELA__RT__TEXT(\"{}\")", escape_c_string(s))),
            ExprKind::NoneLit => Ok("NULL".to_string()),
            ExprKind::Macro { name, .. } => Ok(macro_name(name)),
            ExprKind::TaskValue(name) => Ok(self.task_value(name)),
            ExprKind::Closure { lambda, region, .. } => self.gen_closure(e, lambda, region),
            ExprKind::Kept { value, region } => {
                let Some(Type::Closure(closure)) = &e.ty else {
                    return Err(Error::internal_at(e.span, "a task value kept as no lambda"));
                };
                let plain = c_type(&Type::Task(Box::new(closure.task.clone())));
                let kept = match (region, &value.kind) {
                    (None, ExprKind::TaskValue(name)) => {
                        format!("(void*)&{}", kept_task_name(name))
                    }
                    (Some(region), _) => {
                        let value = self.gen_expr(value)?;
                        format!(
                            "vela__rt__new({0}, &({1}){{ {2} }}, sizeof({1}), _Alignof({1}))",
                            c_ident(region),
                            plain,
                            value
                        )
                    }
                    _ => return Err(Error::internal_at(e.span, "a task value kept in no region")),
                };
                Ok(format!(
                    "(({}){{ vela__plain__{}, {} }})",
                    c_type(e.ty()?),
                    type_word(e.ty()?),
                    kept
                ))
            }
            ExprKind::Invoke { callee, args } => self.gen_invoke(e, callee, args),
            ExprKind::Shortcut { .. } => Err(Error::internal_at(
                e.span,
                "a shortcut the checker left as it was",
            )),
            ExprKind::Pairs(_) => Err(Error::internal_at(
                e.span,
                "a map's pairs outside the 'new' they are given to",
            )),
            ExprKind::MapOp {
                map,
                op,
                key,
                region,
                ..
            } => {
                let ty = map.ty()?.without_regions();
                match (op, key) {
                    (MapOp::Has, Some(key)) => {
                        let [map, key] =
                            <[String; 2]>::try_from(self.gen_operands(&[map, key])?)
                                .map_err(|_| Error::internal_at(e.span, "'has' without its map"))?;
                        Ok(format!("{}({}, {})", item_helper("map_has", &ty), map, key))
                    }
                    (MapOp::Keys | MapOp::Values, None) => {
                        let region = region.as_deref().ok_or_else(|| {
                            Error::internal_at(e.span, "a map's keys with no region")
                        })?;
                        let what = if *op == MapOp::Keys {
                            "map_keys"
                        } else {
                            "map_values"
                        };
                        Ok(format!(
                            "{}({}, {})",
                            item_helper(what, &ty),
                            c_ident(region),
                            self.gen_expr(map)?
                        ))
                    }
                    _ => Err(Error::internal_at(
                        e.span,
                        format!("'{}' on a map, as written", op.word()),
                    )),
                }
            }
            ExprKind::RegionAfter(_) => Err(Error::internal_at(
                e.span,
                "a region written after a call that the checker left as it was",
            )),
            ExprKind::TypeOf(_) => Err(Error::internal_at(
                e.span,
                "a '.type' left for types a task was never made for",
            )),
            ExprKind::Var(name) if self.safe_vars.contains(name) => {
                if self.pointers.contains(name) {
                    Ok(format!("({}->value)", c_ident(name)))
                } else {
                    Ok(format!("({}.value)", c_ident(name)))
                }
            }
            ExprKind::Var(name) if self.pointers.contains(name) => {
                Ok(format!("(*{})", c_ident(name)))
            }
            ExprKind::Ref(place) => self.gen_address(place),
            ExprKind::Var(name) if name == SHOWN => self.shown.last().cloned().ok_or_else(|| {
                Error::internal_at(e.span, "the region of a 'show' read outside one")
            }),
            ExprKind::Var(name) => Ok(self.c_var(name)),
            ExprKind::Shared { shape, field } => {
                let sname = shared_name(shape, field);
                if self.safe_shared.contains(&sname) {
                    Ok(format!("({}.value)", sname))
                } else {
                    Ok(sname)
                }
            }
            ExprKind::Field(base, field) => self.gen_field(base, field),
            ExprKind::Index(base, index) => self.gen_index(e, base, index, None),
            ExprKind::Lookup(base, index) => {
                let [value, index] = <[String; 2]>::try_from(self.gen_operands(&[base, index])?)
                    .map_err(|_| Error::internal_at(e.span, "a lookup without its value"))?;
                let key = lookup_key(base.ty()?);
                Ok(match base.ty()? {
                    Type::Map(..) => {
                        format!("{}({}, {})", item_helper("lookup", &key), value, index)
                    }
                    Type::Array(_, count) => format!(
                        "{}(({}).items, INT64_C({}), {})",
                        item_helper("lookup", &key),
                        value,
                        count,
                        index
                    ),
                    _ => format!("{}({}, {})", item_helper("lookup", &key), value, index),
                })
            }
            ExprKind::Array(values) => self.gen_array(e, values),
            ExprKind::Tuple(values) => self.gen_tuple(e, values),
            ExprKind::Repeat { value, .. } => self.gen_repeat(e, value),
            ExprKind::Call { name, types, args } => self.gen_call(e, name, types, args),
            ExprKind::Unary(op, operand) => self.gen_unary(e, *op, operand),
            ExprKind::Binary(op, l, r) => self
                .gen_binary(e, *op, l, r)
                .map(|binary| parenthesized(&binary)),
            ExprKind::Construct {
                kind, tag, args, ..
            } => {
                let kind = match &e.ty {
                    Some(Type::Named(made, _)) => made.clone(),
                    _ => kind.clone(),
                };
                self.gen_construct(e, &kind, tag, args)
            }
            ExprKind::New {
                ty, value, region, ..
            } => {
                let region = region
                    .as_deref()
                    .ok_or_else(|| Error::internal_at(e.span, "a 'new' with no region"))?;
                self.gen_new(e, ty, value, region)
            }
            ExprKind::Deref(inner) => self.gen_expr(inner).map(|expr| format!("(*({}))", expr)),
            ExprKind::Spread(_) => Err(Error::internal_at(
                e.span,
                "a group's values given on whole outside a task that takes a group",
            )),
            ExprKind::StructInit { name, fields, .. } => self.gen_struct_init(name, fields),
            ExprKind::Range(..) => Err(Error::internal_at(
                e.span,
                "range outside 'each' reached code generation",
            )),
            ExprKind::Fail(error) => self.gen_expr(error),
            ExprKind::Own(inner) => self.gen_expr(inner),
            ExprKind::ChanRecv(chan) => {
                let c = self.gen_expr(chan)?;
                self.gen_chan_wait_and_receive(chan.ty()?, &c, e.span)
            }
            ExprKind::Doing(inner) => self.gen_doing(e, inner),
            ExprKind::SafeBlock(sb) => self.gen_safe_block(e, sb),
            ExprKind::ChanSend(value, chan) => {
                let item = self.gen_expr(value)?;
                let target = self.gen_expr(chan)?;
                self.gen_chan_dispatch(chan.ty()?, &target, &item, e.span)
            }
            ExprKind::Wrap(inner) => self.gen_wrap(e, inner),
            ExprKind::Widen(inner) => self.gen_widen(e, inner),
            ExprKind::Pipe(call) => self.gen_pipe(e, call),
            ExprKind::Piped(_) => self
                .piped
                .last()
                .cloned()
                .ok_or_else(|| Error::internal_at(e.span, "a piped value outside its pipe")),
            ExprKind::Try(inner) => self.gen_try(e, inner),
            ExprKind::ErrPipe {
                value,
                step,
                binder,
                propagate,
                ..
            } => self.gen_err_pipe(e, value, step, binder.as_ref(), *propagate),
            ExprKind::PlanB { value, error, body } => {
                self.gen_plan_b(e, value, error.as_ref(), body)
            }
            ExprKind::Choice(stmt) => self.gen_choice(e, stmt),
            ExprKind::LoopValue(value) => self.gen_loop_value(e, value),
            ExprKind::Edit { items, op, args } => self.gen_edit(e.span, items, *op, args, false),
            ExprKind::Scan { args, region, .. } => self.gen_scan(e, args, region.as_deref(), false),
            ExprKind::Join { parts, region, .. } => self.gen_join(e, parts, region),
            ExprKind::ToText { value, region, .. } => self.gen_to_text(e, value, region),
            ExprKind::ToJson { value, region, .. } => self.gen_to_json(e, value, region),
            ExprKind::Copy { value, region, .. } => self.gen_copy(e, value, region.as_deref()),
            ExprKind::Spawn { actor, args, .. } => self.gen_spawn(e, actor, args),
            ExprKind::MethodCall { name, .. } => Err(Error::internal_at(
                e.span,
                format!("the method call '{}' reached code generation", name),
            )),
        }
    }

    #[inline(never)]
    fn gen_spawn(&mut self, e: &Expr, actor: &str, args: &[Expr]) -> Result<String> {
        let actor_name = c_name(actor);
        let actor_def = self.actors.get(actor).cloned().ok_or_else(|| {
            Error::internal_at(e.span, format!("actor '{}' not found in generator", actor))
        })?;
        let mut c_args = Vec::new();
        for (i, field) in actor_def.fields.iter().enumerate() {
            if let Some(arg) = args.get(i) {
                c_args.push(self.gen_expr(arg)?);
            } else if let Some(default) = &field.default {
                c_args.push(self.gen_expr(default)?);
            } else {
                c_args.push("0".to_string());
            }
        }
        Ok(format!("{}__spawn({})", actor_name, c_args.join(", ")))
    }

    fn gen_join(&mut self, e: &Expr, parts: &[Expr], region: &str) -> Result<String> {
        if matches!(e.ty()?, Type::Slice(..)) {
            return self.gen_slice_join(e, parts, region);
        }
        let read: Vec<(&Expr, Option<&str>)> = parts
            .iter()
            .map(|part| match &part.kind {
                ExprKind::ToText { value, .. } => match value.ty {
                    Some(Type::Uint64) => (
                        value.as_ref(),
                        Some("vela__rt__uint_view((char[VELA__RT__NUMBER_ROOM]){ 0 }, "),
                    ),
                    Some(ref ty) if ty.is_integer() => (
                        value.as_ref(),
                        Some("vela__rt__int_view((char[VELA__RT__NUMBER_ROOM]){ 0 }, "),
                    ),
                    Some(ref ty) if ty.is_float() => (
                        value.as_ref(),
                        Some("vela__rt__float_view((char[VELA__RT__NUMBER_ROOM]){ 0 }, "),
                    ),
                    Some(Type::Char) => (
                        value.as_ref(),
                        Some("vela__rt__char_view((char[VELA__RT__NUMBER_ROOM]){ 0 }, "),
                    ),
                    Some(Type::Text(_)) => (value.as_ref(), None),
                    _ => (part, None),
                },
                _ => (part, None),
            })
            .collect();
        let values =
            self.gen_operands(&read.iter().map(|(value, _)| *value).collect::<Vec<_>>())?;
        let values: Vec<String> = values
            .into_iter()
            .zip(&read)
            .map(|(value, (_, view))| {
                view.map_or(value.clone(), |view| format!("{}{})", view, value))
            })
            .collect();
        Ok(format!(
            "vela__rt__join({}, (vela__rt__text[]){{ {} }}, {})",
            c_ident(region),
            values.join(", "),
            values.len()
        ))
    }

    fn gen_slice_join(&mut self, e: &Expr, parts: &[Expr], region: &str) -> Result<String> {
        let slice_ty = e.ty()?;
        let item_ty = item_type(slice_ty);
        let operands: Vec<&Expr> = parts.iter().collect();
        let written = self.gen_operands(&operands)?;
        let first_slice_idx = parts
            .iter()
            .position(|p| matches!(p.ty, Some(Type::Slice(..))))
            .ok_or_else(|| Error::internal_at(e.span, "slice join without a slice part"))?;
        let Some(acc_init) = written.get(first_slice_idx) else {
            return Err(Error::internal_at(e.span, "slice join index out of bounds"));
        };
        let mut acc = acc_init.clone();
        for i in (0..first_slice_idx).rev() {
            let Some(operand_str) = written.get(i) else {
                continue;
            };
            let val = self.copied_into(item_ty, region, operand_str);
            acc = format!(
                "{}({}, {}, {})",
                item_helper("prepend", slice_ty),
                c_ident(region),
                val,
                acc
            );
        }
        for i in (first_slice_idx + 1)..parts.len() {
            let Some(operand_str) = written.get(i) else {
                continue;
            };
            if parts.get(i).is_some_and(|p| matches!(p.ty, Some(Type::Slice(..)))) {
                acc = format!(
                    "{}({}, {}, {})",
                    item_helper("concat", slice_ty),
                    c_ident(region),
                    acc,
                    operand_str
                );
            } else {
                let val = self.copied_into(item_ty, region, operand_str);
                acc = format!(
                    "{}({}, {}, {})",
                    item_helper("append", slice_ty),
                    c_ident(region),
                    acc,
                    val
                );
            }
        }
        Ok(acc)
    }

    fn gen_to_text(&mut self, e: &Expr, value: &Expr, region: &str) -> Result<String> {
        let _ = e;
        let helper = text_function(value.ty()?);
        let value = self.gen_expr(value)?;
        Ok(format!("{}({}, {})", helper, c_ident(region), value))
    }

    fn gen_to_json(&mut self, e: &Expr, value: &Expr, region: &str) -> Result<String> {
        let _ = e;
        let helper = json_function(value.ty()?);
        let value = self.gen_expr(value)?;
        Ok(format!("{}({}, {})", helper, c_ident(region), value))
    }

    fn gen_copy(&mut self, e: &Expr, value: &Expr, region: Option<&str>) -> Result<String> {
        let region = region.ok_or_else(|| {
            Error::internal_at(
                e.span,
                "a copy whose region isn't settled reached code generation",
            )
        })?;
        if let ExprKind::Edit { items, op, args } = &value.kind
            && op.makes_copy()
        {
            return self.gen_changed(e.span, items, *op, args, region);
        }
        let copied = self.gen_expr(value)?;
        // A value that holds nothing in a region is its own copy, as `int` is
        // for a task made from a generic one that copies its values. The region
        // is still read, so C doesn't warn about a parameter this leaves unused.
        if !self.needs_fix(&fix_type(value.ty()?)) {
            return Ok(format!(
                "((void){}, {})",
                c_ident(region),
                parenthesized(&copied)
            ));
        }
        Ok(format!(
            "{}({}, {})",
            copy_helper("copied", value.ty()?),
            c_ident(region),
            copied
        ))
    }

    fn gen_changed(
        &mut self,
        span: Span,
        items: &Expr,
        op: EditOp,
        args: &[Expr],
        region: &str,
    ) -> Result<String> {
        let ty = items.ty()?.clone();
        let operands: Vec<&Expr> = std::iter::once(items).chain(args).collect();
        let values = self.gen_operands(&operands)?;
        let Some((source, rest)) = values.split_first() else {
            return Err(Error::internal_at(
                span,
                format!("'{}' without its value", op.word()),
            ));
        };
        let r = c_ident(region);
        let copy = self.fresh_temp("changed");
        self.w.line(&format!(
            "{} {} = {}({}, {});",
            c_type(&ty),
            copy,
            copy_helper("copied", &ty),
            r,
            source
        ));
        let at = self.location(span);
        let call = match (&ty, op, rest) {
            (Type::Slice(item, _), EditOp::Added, [value]) => {
                let value = self.copied_into(item, &r, value);
                format!("{}({}, &{}, {})", item_helper("add", &ty), r, copy, value)
            }
            (Type::Slice(item, _), EditOp::Added, [index, value]) => {
                let value = self.copied_into(item, &r, value);
                format!(
                    "{}({}, &{}, {}, {}, {})",
                    item_helper("insert", &ty),
                    r,
                    copy,
                    index,
                    value,
                    at
                )
            }
            (Type::Slice(..), EditOp::Without, []) => {
                self.w.line(&format!(
                    "vela__rt__not_empty_for({}.len, \"without()\", {});",
                    copy, at
                ));
                format!("(void){}(&{}, {})", item_helper("pop", &ty), copy, at)
            }
            (Type::Slice(..), EditOp::Without, [index]) => format!(
                "(void){}(&{}, {}, {})",
                item_helper("del", &ty),
                copy,
                index,
                at
            ),
            (Type::Map(key_ty, value_ty, _), EditOp::Added, [key, value]) => {
                let (key, value) = (
                    self.copied_into(key_ty, &r, key),
                    self.copied_into(value_ty, &r, value),
                );
                format!(
                    "{}({}, {}, {})",
                    item_helper("map_set", &ty.without_regions()),
                    copy,
                    key,
                    value
                )
            }
            (Type::Map(..), EditOp::Without, [key]) => format!(
                "(void){}({}, {})",
                item_helper("map_del", &ty.without_regions()),
                copy,
                key
            ),
            _ => {
                return Err(Error::internal_at(
                    span,
                    format!(
                        "'{}' with {} arguments on a value of type {}",
                        op.word(),
                        rest.len(),
                        ty
                    ),
                ));
            }
        };
        self.w.line(&format!("{};", call));
        Ok(copy)
    }

    fn copied_into(&self, ty: &Type, r: &str, value: &str) -> String {
        if self.needs_fix(&fix_type(ty)) {
            format!("{}({}, {})", copy_helper("copied", ty), r, value)
        } else {
            value.to_string()
        }
    }

    fn gen_scan(
        &mut self,
        e: &Expr,
        args: &[Expr],
        region: Option<&str>,
        statement: bool,
    ) -> Result<String> {
        let span = e.span;
        let (prompt, typed) = match (args, region) {
            ([prompt], Some(region)) => (prompt, Err(region)),
            ([prompt, _], None) => match e.ty()? {
                Type::Or(number, _) => (prompt, Ok((**number).clone())),
                other => {
                    return Err(Error::internal_at(
                        span,
                        format!("a typed scan of type {}", other),
                    ));
                }
            },
            _ => {
                return Err(Error::internal_at(
                    span,
                    format!("scan with {} arguments", args.len()),
                ));
            }
        };
        let prompt = self.gen_expr(prompt)?;
        let call = match &typed {
            Ok(number) => format!("{}({})", scan_helper(number), prompt),
            Err(region) => format!("vela__scan({}, {})", c_ident(region), prompt),
        };
        if statement {
            self.w.line(&format!("{};", call));
            return Ok(String::new());
        }
        let (line, ty) = match &typed {
            Ok(_) => (self.fresh_temp("number"), e.ty()?.clone()),
            Err(_) => (
                self.fresh_temp("line"),
                Type::Maybe(Box::new(Type::Text(None))),
            ),
        };
        self.w
            .line(&format!("{} {} = {};", c_type(&ty), line, call));
        Ok(line)
    }

    fn gen_edit(
        &mut self,
        span: Span,
        items: &Expr,
        op: EditOp,
        args: &[Expr],
        statement: bool,
    ) -> Result<String> {
        let slice = items.ty()?.clone();
        if let (Type::Map(_, value, _), [key]) = (&slice, args) {
            let [map, key] = <[String; 2]>::try_from(self.gen_operands(&[items, key])?)
                .map_err(|_| Error::internal_at(span, "'del' without its map"))?;
            let call = format!(
                "{}({}, {})",
                item_helper("map_del", &slice.without_regions()),
                map,
                key
            );
            if statement {
                self.w.line(&format!("{};", call));
                return Ok(String::new());
            }
            let taken = self.fresh_temp("taken");
            self.w.line(&format!(
                "{} {} = {};",
                c_type(&Type::Maybe(value.clone())),
                taken,
                call
            ));
            return Ok(taken);
        }
        let place = match &items.kind {
            ExprKind::Var(name) if self.safe_vars.contains(name) => {
                if self.pointers.contains(name) {
                    format!("&{}->value", c_ident(name))
                } else {
                    format!("&{}.value", c_ident(name))
                }
            }
            ExprKind::Var(name) if self.pointers.contains(name) => c_ident(name),
            ExprKind::Var(name) => match self.renames.get(name) {
                Some((param, false)) => param.clone(),
                Some((param, true)) => format!("&{}", param),
                None => format!("&{}", c_ident(name)),
            },
            _ => {
                let place = self.gen_place(items)?;
                let pointer = self.fresh_temp("place");
                self.w
                    .line(&format!("{}* {} = &{};", c_type(&slice), pointer, place));
                pointer
            }
        };
        let operands: Vec<&Expr> = args.iter().collect();
        let values = self.gen_operands(&operands)?;
        let at = self.location(span);
        let call = match (op, values.as_slice(), &slice) {
            (EditOp::Add, [value], Type::Slice(_, Some(region))) => {
                format!(
                    "{}({}, {}, {})",
                    item_helper("add", &slice),
                    c_ident(region),
                    place,
                    value
                )
            }
            (EditOp::Add, [index, value], Type::Slice(_, Some(region))) => {
                format!(
                    "{}({}, {}, {}, {}, {})",
                    item_helper("insert", &slice),
                    c_ident(region),
                    place,
                    index,
                    value,
                    at
                )
            }
            (EditOp::Del, [], _) => format!("{}({}, {})", item_helper("pop", &slice), place, at),
            (EditOp::Del, [index], _) => format!(
                "{}({}, {}, {})",
                item_helper("del", &slice),
                place,
                index,
                at
            ),
            _ => {
                return Err(Error::internal_at(
                    span,
                    format!(
                        "'{}' with {} arguments on a value of type {}",
                        op.word(),
                        values.len(),
                        slice
                    ),
                ));
            }
        };
        if statement || op == EditOp::Add {
            self.w.line(&format!("{};", call));
            return Ok(String::new());
        }
        let item = self.fresh_temp("item");
        self.w.line(&format!(
            "{} {} = {};",
            c_type(item_type(&slice)),
            item,
            call
        ));
        Ok(item)
    }

    /// Formats the C parameter list for a top-level, shared, or in-task event.
    fn capture_params(captures: &[(String, Type, bool)]) -> String {
        if captures.is_empty() {
            return "void".to_string();
        }
        captures
            .iter()
            .enumerate()
            .map(|(i, (name, ty, read_only))| {
                if matches!(ty, Type::Region) {
                    format!("vela__rt__region* {}", c_ident(name))
                } else if *read_only {
                    format!("{} const* vela__cap_{}", c_type(ty), i)
                } else {
                    format!("{}* vela__cap_{}", c_type(ty), i)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The C function name of an event: `Shape__name` for member events,
    /// `Shape__shared__name` for shared ones (plain `name` was ambiguous with
    /// top-level and other shapes' events), `task__name__line_col` for in-task
    /// events, and `name` for top-level events.
    fn event_fn_name(e: &EventDef) -> String {
        match (e.owner.as_deref(), e.in_task.as_deref()) {
            (Some(owner), _) if e.shared => {
                format!("{}__shared__{}", mangle(owner), mangle(&e.name))
            }
            (Some(owner), _) => format!("{}__{}", mangle(owner), mangle(&e.name)),
            (None, Some(task)) => {
                format!("{}__{}__{}_{}", mangle(task), mangle(&e.name), e.span.line, e.span.col)
            }
            (None, None) => mangle(&e.name),
        }
    }

    /// The key identifying an event in `self.events`, also used to tell an
    /// event's own body apart (so its reads don't retrigger it).
    fn event_key(e: &EventDef) -> String {
        match (&e.owner, &e.in_task) {
            (Some(owner), _) => format!("{}.{}", owner, e.name),
            (None, Some(task)) => format!("{}#{}@{}:{}", task, e.name, e.span.line, e.span.col),
            (None, None) => e.name.clone(),
        }
    }

    /// A local's C form: its capture pointer's pointee when an in-task event
    /// body uses the enclosing task's local, its plain C name otherwise.
    fn c_var(&self, name: &str) -> String {
        match self.renames.get(name) {
            Some((param, true)) => param.clone(),
            Some((param, false)) => format!("(*{})", param),
            None => c_ident(name),
        }
    }

    fn is_c_lvalue_gen(e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(_) | ExprKind::Deref(_) | ExprKind::Shared { .. } => true,
            ExprKind::Field(inner, _) => Self::is_c_lvalue_gen(inner),
            _ => false,
        }
    }

    fn is_const_base(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(name) => self.const_vars.contains(name),
            ExprKind::Field(inner, _) => self.is_const_base(inner),
            _ => false,
        }
    }

    fn gen_field(&mut self, base: &Expr, field: &str) -> Result<String> {
        let b = self.gen_expr(base)?;
        match base.ty()? {
            Type::Chan(_) if field == "len" => Ok(format!("vela__rt__chan_len({})", b)),
            Type::Chan(_) if field == "cap" => Ok(format!("vela__rt__chan_cap({})", b)),
            Type::Array(_, count) => {
                Ok(format!("((void){}, INT64_C({}))", parenthesized(&b), count))
            }
            Type::Slice(..) | Type::Text(_) => Ok(format!("({}).len", b)),
            Type::Map(..) => Ok(format!("({})->live", b)),
            Type::Tuple(_) => {
                let i = field.parse::<usize>().map_err(|_| {
                    Error::internal_at(base.span, format!("a tuple's item '{}'", field))
                })?;
                Ok(format!("({}).{}", b, tuple_member(i)))
            }
            Type::Named(shape, _) => {
                // A read of a watched field fires its `on read` events. A read
                // inside the watching event itself doesn't fire it again.
                if !self.events.is_empty() {
                    let current = self.current_event.clone();
                    let qualified = format!("{}.{}", unqualified(shape), field);
                    let bare = field.to_string();
                    let dotted = format!(".{}", field);
                    let filter = |ev: &EventDef| -> bool {
                        if current.as_deref() == Some(Self::event_key(ev).as_str()) {
                            return false;
                        }
                        match &ev.trigger {
                            EventTrigger::Read(target) => {
                                target == &dotted || target == &bare || target == &qualified
                            }
                            _ => false,
                        }
                    };
                    let any_member = self.events.values().any(|ev| {
                        self.event_belongs_to(ev.owner.as_deref(), shape)
                            && !ev.shared
                            && filter(ev)
                    });
                    let any_shared = self.events.values().any(|ev| {
                        self.event_belongs_to(ev.owner.as_deref(), shape)
                            && ev.shared
                            && filter(ev)
                    });
                    if any_member || any_shared {
                        if !Self::is_c_lvalue_gen(base) || (any_member && self.is_const_base(base)) {
                            let tmp = self.fresh_temp("read");
                            self.w.line(&format!("struct {} {} = {};", mangle(shape), tmp, b));
                            if any_member {
                                self.gen_member_hook(shape, &format!("&{}", tmp), &tmp, filter)?;
                            }
                            if any_shared {
                                self.gen_shared_hook(shape, filter);
                            }
                            return Ok(format!("{}.{}", tmp, c_ident(field)));
                        } else if !matches!(base.kind, ExprKind::Var(_)) {
                            let ptr = self.fresh_temp("read");
                            self.w.line(&format!(
                                "struct {}* {} = &({});",
                                mangle(shape),
                                ptr,
                                b
                            ));
                            if any_member {
                                self.gen_member_hook(
                                    shape,
                                    &ptr,
                                    &format!("(*{})", ptr),
                                    filter,
                                )?;
                            }
                            if any_shared {
                                self.gen_shared_hook(shape, filter);
                            }
                            return Ok(format!("{}->{}", ptr, c_ident(field)));
                        }
                        if any_member {
                            self.gen_member_hook(
                                shape,
                                &format!("&({})", parenthesized(&b)),
                                &format!("({})", parenthesized(&b)),
                                filter,
                            )?;
                        }
                        if any_shared {
                            self.gen_shared_hook(shape, filter);
                        }
                    }
                }
                Ok(format!("({}).{}", parenthesized(&b), c_ident(field)))
            }
            _ => Ok(format!("({}).{}", b, c_ident(field))),
        }
    }

    fn gen_array(&mut self, e: &Expr, values: &[Expr]) -> Result<String> {
        let operands: Vec<&Expr> = values.iter().collect();
        let given = self.gen_operands(&operands)?;
        Ok(format!(
            "(({}){{ .items = {{ {} }} }})",
            c_type(e.ty()?),
            given.join(", ")
        ))
    }

    fn gen_tuple(&mut self, e: &Expr, values: &[Expr]) -> Result<String> {
        let operands: Vec<&Expr> = values.iter().collect();
        let given = self.gen_operands(&operands)?;
        let items: Vec<String> = given
            .iter()
            .enumerate()
            .map(|(i, value)| format!(".{} = {}", tuple_member(i), value))
            .collect();
        Ok(format!("(({}){{ {} }})", c_type(e.ty()?), items.join(", ")))
    }

    fn gen_repeat(&mut self, e: &Expr, value: &Expr) -> Result<String> {
        let value = self.gen_expr(value)?;
        Ok(format!("{}({})", item_helper("fill", e.ty()?), value))
    }

    #[inline(never)]
    fn gen_event_listen(&mut self, name: &str, args: &[Expr]) -> Result<String> {
        let Some((shape_name, _)) = name.split_once("__event_listen") else { unreachable!() };
        let Some(receiver) = args.first() else { unreachable!() };
        let place = self.gen_place(receiver)?;

        let mut listenable_events: Vec<String> = self
            .events
            .values()
            .filter(|e| {
                (e.owner.as_deref() == Some(shape_name)
                    || e.owner.as_deref().is_some_and(|o| unqualified(o) == unqualified(shape_name)))
                    && !e.shared
                    && !e.auto
            })
            .map(|e| e.name.clone())
            .collect();
        listenable_events.sort();

        let mask = if args.len() == 1 {
            if listenable_events.is_empty() {
                0u32
            } else if listenable_events.len() >= 32 {
                u32::MAX
            } else {
                (1u32 << listenable_events.len()) - 1
            }
        } else {
            let mut m = 0u32;
            for arg in args.iter().skip(1) {
                if let ExprKind::TextLit(ev_name) = &arg.kind
                    && let Some(idx) = listenable_events.iter().position(|n| n == ev_name)
                {
                    m |= 1u32 << idx;
                }
            }
            m
        };

        Ok(format!("(({}).vela__events__ |= {}u, (void)0)", place, mask))
    }

    #[inline(never)]
    fn gen_channel_call(&mut self, e: &Expr, name: &str, args: &[Expr]) -> Result<Option<String>> {
        if name == CHAN_NEW {
            let Some(arg0) = args.first() else {
                return Err(Error::internal_at(e.span, "chan_new called without capacity"));
            };
            let cap = self.gen_expr(arg0)?;
            let Type::Chan(inner) = e.ty()? else {
                return Err(Error::internal_at(e.span, "chan_new did not return Chan"));
            };
            let payload = match inner.as_ref() {
                Type::Own(p) => p.as_ref(),
                other => other,
            };
            return Ok(Some(format!("vela__rt__chan_new({}, (int64_t)sizeof({}))", cap, c_type(payload))));
        }
        if (name == DISPATCH || name == "send")
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Chan(_) | Type::Actor(_)))
        {
            let Some((_, rest)) = args.split_first() else {
                return Err(Error::internal_at(e.span, "dispatch called without channel"));
            };
            let Some(arg1) = rest.first() else {
                return Err(Error::internal_at(e.span, "dispatch called without item"));
            };
            let chan = self.gen_expr(arg0)?;
            let item = self.gen_expr(arg1)?;
            return Ok(Some(self.gen_chan_dispatch(arg0.ty()?, &chan, &item, e.span)?));
        }
        if name == "cancelled" && args.is_empty() && matches!(e.ty(), Ok(Type::Bool)) {
            return Ok(Some("vela__rt__commit_is_cancelled()".to_string()));
        }
        if (name == WAIT_AND_RECEIVE
            || name == "wait"
            || name == "recv"
            || name == "wait_and_recieve")
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Chan(_) | Type::Commitment(_)))
        {
            let chan = self.gen_expr(arg0)?;
            return Ok(Some(self.gen_chan_wait_and_receive(arg0.ty()?, &chan, e.span)?));
        }
        if (name == RECEIVE || name == "poll" || name == "try_recv" || name == "recieve")
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Chan(_)))
        {
            let chan = self.gen_expr(arg0)?;
            let Type::Chan(inner) = arg0.ty()? else {
                return Err(Error::internal_at(e.span, "receive on non-Chan"));
            };
            let payload = match inner.as_ref() {
                Type::Own(p) => p.as_ref(),
                other => other,
            };
            return Ok(Some(format!("vela__chan_receive__{}({})", type_word(payload), chan)));
        }
        if (name == RECEIVE || name == "poll" || name == "try_recv" || name == "recieve")
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Commitment(_)))
        {
            let chan = self.gen_expr(arg0)?;
            let Type::Commitment(inner) = arg0.ty()? else {
                return Err(Error::internal_at(e.span, "poll on non-Commitment"));
            };
            let payload = match inner.as_ref() {
                Type::Own(p) => p.as_ref(),
                other => other,
            };
            return Ok(Some(format!("vela__commit_poll__{}({})", type_word(payload), chan)));
        }
        if name == "poll"
            && let Some(arg0) = args.first()
            && let Ok(Type::Maybe(m)) = arg0.ty()
            && let Type::Commitment(inner) = m.as_ref()
        {
            let addr = self.gen_address(arg0)?;
            let payload = match inner.as_ref() {
                Type::Own(p) => p.as_ref(),
                other => other,
            };
            return Ok(Some(format!(
                "vela__maybe_commit_poll__{}({})",
                type_word(payload),
                addr
            )));
        }
        if name == "cancel"
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Commitment(_)))
        {
            let chan = self.gen_expr(arg0)?;
            return Ok(Some(format!("vela__rt__commit_cancel({})", chan)));
        }
        if name == "cancel"
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Maybe(m)) if matches!(m.as_ref(), Type::Commitment(_)))
        {
            let addr = self.gen_address(arg0)?;
            return Ok(Some(format!(
                "(({0})->has && ({0})->value > 0 ? (vela__rt__commit_cancel(({0})->value), (void)0) : (void)0)",
                addr
            )));
        }
        if name == "then" && args.len() == 2 {
            let Some((arg0, rest)) = args.split_first() else { unreachable!() };
            let Some(arg1) = rest.first() else { unreachable!() };
            if matches!(arg0.ty(), Ok(Type::Commitment(_))) {
                return Ok(Some(self.gen_commit_combinator(e, arg0, arg1, false)?));
            }
            return Ok(Some(self.gen_invoke(e, arg1, std::slice::from_ref(arg0))?));
        }
        if name == "recover" && args.len() == 2 {
            let Some((arg0, rest)) = args.split_first() else { unreachable!() };
            let Some(arg1) = rest.first() else { unreachable!() };
            return Ok(Some(self.gen_commit_combinator(e, arg0, arg1, true)?));
        }
        if name == CLOSE
            && let Some(arg0) = args.first()
            && matches!(arg0.ty(), Ok(Type::Chan(_) | Type::Actor(_)))
        {
            let chan = self.gen_expr(arg0)?;
            return Ok(Some(format!("vela__rt__chan_close({})", chan)));
        }
        Ok(None)
    }

    fn gen_chan_dispatch(
        &self,
        target_ty: &Type,
        target: &str,
        item: &str,
        span: Span,
    ) -> Result<String> {
        let payload_type = match target_ty {
            Type::Chan(inner) => match inner.as_ref() {
                Type::Own(p) => p.as_ref().clone(),
                other => other.clone(),
            },
            Type::Actor(actor_ty) => match actor_ty.as_ref() {
                Type::Named(name, _) => Type::Named(format!("{}Msg", name), None),
                _ => Type::Unknown,
            },
            _ => return Err(Error::internal_at(span, "dispatch on non-Chan/Actor")),
        };
        Ok(format!(
            "vela__chan_dispatch__{}({}, {})",
            type_word(&payload_type),
            target,
            item
        ))
    }

    fn gen_chan_wait_and_receive(&self, chan_ty: &Type, chan: &str, span: Span) -> Result<String> {
        match chan_ty {
            Type::Chan(inner) => {
                let payload = match inner.as_ref() {
                    Type::Own(p) => p.as_ref(),
                    other => other,
                };
                Ok(format!(
                    "vela__chan_wait_and_receive__{}({})",
                    type_word(payload),
                    chan
                ))
            }
            Type::Commitment(inner) => {
                let payload = match inner.as_ref() {
                    Type::Own(p) => p.as_ref(),
                    other => other,
                };
                if *payload == Type::Nothing {
                    Ok(format!("vela__rt__commit_wait({}, NULL)", chan))
                } else {
                    Ok(format!(
                        "vela__commit_wait__{}({})",
                        type_word(payload),
                        chan
                    ))
                }
            }
            _ => Err(Error::internal_at(
                span,
                "wait_and_receive on non-Chan/Commitment",
            )),
        }
    }

    fn rewrite_doing_arg(
        &mut self,
        arg: &Expr,
        captured: &mut Vec<(String, Type, String)>,
    ) -> Result<Expr> {
        if let ExprKind::Piped(prev) = &arg.kind {
            let rewritten = if matches!(
                prev.kind,
                ExprKind::Pipe(_) | ExprKind::Call { .. } | ExprKind::MethodCall { .. }
            ) {
                self.rewrite_doing_expr(prev, captured)?
            } else {
                let val = self.gen_expr(prev)?;
                let ty = prev.ty()?.clone();
                let tmp = self.fresh_temp("darg");
                self.w.line(&format!("{} {} = {};", c_type(&ty), tmp, val));
                let vname = format!("darg_{}", captured.len());
                captured.push((vname.clone(), ty, tmp));
                Expr {
                    kind: ExprKind::Var(vname),
                    ty: prev.ty.clone(),
                    span: prev.span,
                }
            };
            return Ok(Expr {
                kind: ExprKind::Piped(Box::new(rewritten)),
                ty: arg.ty.clone(),
                span: arg.span,
            });
        }
        let val = if let ExprKind::Var(name) = &arg.kind
            && *arg.ty()? == Type::Region
            && self.safe_regions.contains(name)
        {
            let val = self.gen_expr(arg)?;
            let ty = arg.ty()?.clone();
            let tmp = self.fresh_temp("darg");
            self.w.line(&format!("{} {} = {};", c_type(&ty), tmp, val));
            let vname = format!("sreg_{}", captured.len());
            captured.push((vname.clone(), ty, tmp));
            return Ok(Expr {
                kind: ExprKind::Var(vname),
                ty: arg.ty.clone(),
                span: arg.span,
            });
        } else {
            self.gen_expr(arg)?
        };
        let ty = arg.ty()?.clone();
        let tmp = self.fresh_temp("darg");
        self.w.line(&format!("{} {} = {};", c_type(&ty), tmp, val));
        let vname = format!("darg_{}", captured.len());
        captured.push((vname.clone(), ty, tmp));
        Ok(Expr {
            kind: ExprKind::Var(vname),
            ty: arg.ty.clone(),
            span: arg.span,
        })
    }

    fn rewrite_doing_expr(
        &mut self,
        expr: &Expr,
        captured: &mut Vec<(String, Type, String)>,
    ) -> Result<Expr> {
        match &expr.kind {
            ExprKind::Pipe(inner) => {
                let rewritten = self.rewrite_doing_expr(inner, captured)?;
                Ok(Expr {
                    kind: ExprKind::Pipe(Box::new(rewritten)),
                    ty: expr.ty.clone(),
                    span: expr.span,
                })
            }
            ExprKind::Call { name, types, args } => {
                let called = if types.is_empty() {
                    name.clone()
                } else {
                    let given: Vec<Type> = types.iter().map(|(ty, _)| ty.clone()).collect();
                    instance_name(name, &given)
                };
                let safe_flags = self.safe_params.get(&called).cloned();
                let mut new_args = Vec::with_capacity(args.len());
                for (i, arg) in args.iter().enumerate() {
                    let is_safe = safe_flags
                        .as_ref()
                        .and_then(|flags| flags.get(i))
                        .copied()
                        .unwrap_or(false);
                    if is_safe && let ExprKind::Ref(place) = &arg.kind {
                        let ptr = self.gen_safe_wrapper_ptr(place)?;
                        let inner_ty = match place.ty()? {
                            Type::Safe(inner) => (**inner).clone(),
                            other => other.clone(),
                        };
                        let wrap_ptr_ty =
                            Type::Ptr(Box::new(Type::Safe(Box::new(inner_ty.clone()))), None);
                        let tmp = self.fresh_temp("darg");
                        self.w
                            .line(&format!("{} {} = {};", c_type(&wrap_ptr_ty), tmp, ptr));
                        let vname = format!("darg_{}", captured.len());
                        captured.push((vname.clone(), wrap_ptr_ty, tmp));
                        let var_expr = Expr {
                            kind: ExprKind::Var(vname),
                            ty: Some(inner_ty),
                            span: place.span,
                        };
                        new_args.push(Expr {
                            kind: ExprKind::Ref(Box::new(var_expr)),
                            ty: arg.ty.clone(),
                            span: arg.span,
                        });
                    } else {
                        new_args.push(self.rewrite_doing_arg(arg, captured)?);
                    }
                }
                Ok(Expr {
                    kind: ExprKind::Call {
                        name: name.clone(),
                        types: types.clone(),
                        args: new_args,
                    },
                    ty: expr.ty.clone(),
                    span: expr.span,
                })
            }
            ExprKind::MethodCall {
                value,
                name,
                dotted,
                args,
            } => {
                let new_val = self.rewrite_doing_arg(value, captured)?;
                let mut new_args = Vec::with_capacity(args.len());
                for arg in args {
                    new_args.push(self.rewrite_doing_arg(arg, captured)?);
                }
                Ok(Expr {
                    kind: ExprKind::MethodCall {
                        value: Box::new(new_val),
                        name: name.clone(),
                        dotted: dotted.clone(),
                        args: new_args,
                    },
                    ty: expr.ty.clone(),
                    span: expr.span,
                })
            }
            _ => Err(Error::internal_at(
                expr.span,
                "unsupported expression inside 'rush'",
            )),
        }
    }

    #[inline(never)]
    fn gen_doing(&mut self, e: &Expr, inner: &Expr) -> Result<String> {
        let res_ty = match e.ty()? {
            Type::Commitment(res) => res.as_ref().clone(),
            other => {
                return Err(Error::internal_at(
                    e.span,
                    format!("'rush' expected Commitment, got {}", other),
                ));
            }
        };
        let payload_ty = match &res_ty {
            Type::Own(p) => p.as_ref().clone(),
            other => other.clone(),
        };

        let ret_dest_region = res_ty
            .regions()
            .into_iter()
            .find(|r| *r != ANY_REGION)
            .map(str::to_string);

        let mut captured = Vec::new();
        let rewritten = self.rewrite_doing_expr(inner, &mut captured)?;

        let needs_worker_region = ret_dest_region.is_some()
            || captured.iter().any(|(vname, ty, _)| {
                (*ty == Type::Region && !vname.starts_with("sreg_"))
                    || (!matches!(ty, Type::Task(_) | Type::Closure(_))
                        && !matches!(ty, Type::Ptr(inner, _) if matches!(inner.as_ref(), Type::Safe(_)))
                        && !matches!(ty, Type::Slice(inner, _) | Type::Map(_, inner, _) if matches!(inner.as_ref(), Type::Safe(_)))
                        && !ty.regions().is_empty()
                        && self.needs_fix(&fix_type(ty)))
            });

        let id = self.temp_counter;
        self.temp_counter += 1;
        let ctx_ty = format!("vela__doing_ctx_{}", id);
        let fn_name = format!("vela__doing_fn_{}", id);

        let payload_c = if payload_ty == Type::Nothing {
            "uint8_t".to_string()
        } else {
            c_type(&payload_ty)
        };
        let handle_var = self.fresh_temp("commit");
        self.w.line(&format!(
            "vela__chan_t {} = vela__rt__commit_create((int64_t)sizeof({}));",
            handle_var, payload_c
        ));
        if let Some(dest_r) = &ret_dest_region {
            self.w.line(&format!(
                "vela__rt__commit_set_target({}, {});",
                handle_var,
                c_ident(dest_r)
            ));
        }
        let scope_var = self
            .pending_commit_scope
            .clone()
            .or_else(|| self.block_commitments.last().and_then(|s| s.as_ref()).cloned());
        if let Some(scope_var) = scope_var {
            self.w.line(&format!(
                "vela__rt__commit_scope_push(&{}, {});",
                scope_var, handle_var
            ));
        }

        let wr_var = if needs_worker_region {
            let wr = self.fresh_temp("wr");
            self.w.line(&format!(
                "vela__rt__region* {} = vela__rt__commit_worker_region_ptr({});",
                wr, handle_var
            ));
            Some(wr)
        } else {
            None
        };

        let ctx_var = self.fresh_temp("dctx");
        self.w.line(&format!(
            "{}* {} = ({}*)malloc(sizeof({}));",
            ctx_ty, ctx_var, ctx_ty, ctx_ty
        ));
        self.w.open(&format!("if ({} == NULL)", ctx_var));
        self.w
            .line("vela__rt__int_trap(\"out of memory starting rush task\", \"rush\");");
        self.w.close();
        self.w
            .line(&format!("{}->handle = {};", ctx_var, handle_var));
        for (idx, (vname, ty, tmp)) in captured.iter().enumerate() {
            if *ty == Type::Region && vname.starts_with("sreg_") {
                self.w
                    .line(&format!("{}->arg_{} = {};", ctx_var, idx, tmp));
            } else if *ty == Type::Region {
                let wr = wr_var.as_deref().unwrap_or("NULL");
                self.w.line(&format!(
                    "{}->arg_{} = ({} != NULL && {}->lock != NULL) ? {} : {};",
                    ctx_var, idx, tmp, tmp, tmp, wr
                ));
            } else if !matches!(ty, Type::Task(_) | Type::Closure(_))
                && !matches!(ty, Type::Ptr(inner, _) if matches!(inner.as_ref(), Type::Safe(_)))
                && !matches!(ty, Type::Slice(inner, _) | Type::Map(_, inner, _) if matches!(inner.as_ref(), Type::Safe(_)))
                && !ty.regions().is_empty()
                && self.needs_fix(&fix_type(ty))
            {
                let wr = wr_var.as_deref().unwrap_or("NULL");
                self.w.line(&format!(
                    "{}->arg_{} = {}({}, {});",
                    ctx_var,
                    idx,
                    copy_helper("copied", ty),
                    wr,
                    tmp
                ));
            } else {
                self.w
                    .line(&format!("{}->arg_{} = {};", ctx_var, idx, tmp));
            }
        }
        self.w
            .line(&format!("vela__rt__commit_start({}, {});", fn_name, ctx_var));

        let saved_w = std::mem::take(&mut self.w);
        let saved_piped = std::mem::take(&mut self.piped);
        let saved_ret = std::mem::replace(&mut self.ret, Type::Nothing);
        let saved_regions = std::mem::take(&mut self.regions);
        let saved_results = std::mem::take(&mut self.results);
        let saved_pointers = std::mem::take(&mut self.pointers);
        let saved_hidden = std::mem::take(&mut self.hidden);
        let saved_loops = std::mem::take(&mut self.loops);
        let saved_block_vars = std::mem::take(&mut self.block_vars);
        let saved_block_events = std::mem::take(&mut self.block_events);
        let saved_block_commitments = std::mem::take(&mut self.block_commitments);
        let saved_commit_vars = std::mem::take(&mut self.commit_var_scopes);
        let saved_pending_scope = self.pending_commit_scope.take();
        let saved_renames = std::mem::take(&mut self.renames);
        let saved_active_events = std::mem::take(&mut self.active_events);
        let saved_const_vars = std::mem::take(&mut self.const_vars);
        let saved_int_ranges = std::mem::take(&mut self.int_ranges);
        let saved_fresh_unique_slices = std::mem::take(&mut self.fresh_unique_slices);
        let saved_unchecked_adds = std::mem::take(&mut self.unchecked_adds);
        let saved_safe_vars = std::mem::take(&mut self.safe_vars);
        let saved_safe_regions = std::mem::take(&mut self.safe_regions);
        let saved_block_safe_vars = std::mem::take(&mut self.block_safe_vars);
        let saved_block_safe_arrays = std::mem::take(&mut self.block_safe_arrays);
        let saved_safe_cleanups = std::mem::take(&mut self.safe_cleanups);
        let saved_task_name = self.current_task_name.take();
        let saved_task_owner = self.current_task_owner.take();
        let saved_task_has_this = std::mem::replace(&mut self.current_task_has_this, false);

        self.w.open("typedef struct");
        self.w.line("vela__chan_t handle;");
        for (idx, (_, ty, _)) in captured.iter().enumerate() {
            self.w.line(&format!("{} arg_{};", c_type(ty), idx));
        }
        self.w.close_with(&format!(" {};", ctx_ty));
        self.w.blank();
        self.w.open(&format!("static void {}(void* __raw)", fn_name));
        self.w
            .line(&format!("{} __ctx = *({}*)__raw;", ctx_ty, ctx_ty));
        self.w.line("free(__raw);");
        self.w
            .line("vela__chan_t __prev_commit = vela__rt__current_commitment;");
        self.w
            .line("vela__rt__current_commitment = __ctx.handle;");
        if payload_ty != Type::Nothing {
            self.w.line(&format!("{} __res;", payload_c));
        }
        self.w.open("");
        self.enter_block();
        for (idx, (vname, ty, _)) in captured.iter().enumerate() {
            let cid = c_ident(vname);
            self.w
                .line(&format!("{} {} = __ctx.arg_{};", c_type(ty), cid, idx));
            self.w.line(&format!("(void){};", cid));
            if matches!(ty, Type::Ptr(inner, _) if matches!(inner.as_ref(), Type::Safe(_))) {
                self.safe_vars.insert(vname.clone());
                self.pointers.insert(vname.clone());
            } else if *ty == Type::Region && vname.starts_with("sreg_") {
                self.safe_regions.insert(vname.clone());
            }
        }
        let body_res = (|| -> Result<()> {
            let val = self.gen_expr(&rewritten)?;
            if payload_ty == Type::Nothing {
                if !val.is_empty() {
                    self.w.line(&format!("{};", val));
                }
            } else {
                self.w.line(&format!("__res = {};", val));
            }
            Ok(())
        })();
        self.leave_block(&[]);
        self.w.close();
        self.w
            .line("vela__rt__current_commitment = __prev_commit;");
        if payload_ty == Type::Nothing {
            self.w.line("uint8_t __res = 1;");
        }
        self.w
            .line("vela__rt__commit_complete(__ctx.handle, &__res);");
        self.w.close();

        let helper_code = std::mem::replace(&mut self.w, saved_w).out;
        self.piped = saved_piped;
        self.ret = saved_ret;
        self.regions = saved_regions;
        self.results = saved_results;
        self.pointers = saved_pointers;
        self.hidden = saved_hidden;
        self.loops = saved_loops;
        self.block_vars = saved_block_vars;
        self.block_events = saved_block_events;
        self.block_commitments = saved_block_commitments;
        self.commit_var_scopes = saved_commit_vars;
        self.pending_commit_scope = saved_pending_scope;
        self.renames = saved_renames;
        self.active_events = saved_active_events;
        self.const_vars = saved_const_vars;
        self.int_ranges = saved_int_ranges;
        self.fresh_unique_slices = saved_fresh_unique_slices;
        self.unchecked_adds = saved_unchecked_adds;
        self.safe_vars = saved_safe_vars;
        self.safe_regions = saved_safe_regions;
        self.block_safe_vars = saved_block_safe_vars;
        self.block_safe_arrays = saved_block_safe_arrays;
        self.safe_cleanups = saved_safe_cleanups;
        self.current_task_name = saved_task_name;
        self.current_task_owner = saved_task_owner;
        self.current_task_has_this = saved_task_has_this;

        body_res?;
        self.doing_helpers.push(helper_code);
        Ok(handle_var)
    }

    #[inline(never)]
    fn gen_commit_combinator(
        &mut self,
        e: &Expr,
        src_expr: &Expr,
        fn_expr: &Expr,
        is_recover: bool,
    ) -> Result<String> {
        let src_inner = match src_expr.ty()? {
            Type::Commitment(inner) => inner.as_ref().clone(),
            other => {
                return Err(Error::internal_at(
                    e.span,
                    format!("expected Commitment in combinator, got {}", other),
                ));
            }
        };
        let src_payload = match &src_inner {
            Type::Own(p) => p.as_ref().clone(),
            other => other.clone(),
        };
        let out_inner = match e.ty()? {
            Type::Commitment(inner) => inner.as_ref().clone(),
            other => {
                return Err(Error::internal_at(
                    e.span,
                    format!("expected Commitment result from combinator, got {}", other),
                ));
            }
        };
        let out_payload = match &out_inner {
            Type::Own(p) => p.as_ref().clone(),
            other => other.clone(),
        };
        let fn_ty = fn_expr.ty()?.clone();
        let fn_task = match &fn_ty {
            Type::Task(t) => t.as_ref().clone(),
            Type::Closure(c) => c.task.clone(),
            other => {
                return Err(Error::internal_at(
                    fn_expr.span,
                    format!("expected task/lambda in combinator, got {}", other),
                ));
            }
        };

        let vals = self.gen_operands(&[src_expr, fn_expr])?;
        let (src_h, fn_val) = match vals.as_slice() {
            [a, b] => (a.clone(), b.clone()),
            _ => unreachable!(),
        };
        let src_tmp = self.fresh_temp("csrc");
        let fn_tmp = self.fresh_temp("cfn");
        self.w.line(&format!("vela__chan_t {} = {};", src_tmp, src_h));
        self.w
            .line(&format!("{} {} = {};", c_type(&fn_ty), fn_tmp, fn_val));

        let out_c = if out_payload == Type::Nothing {
            "uint8_t".to_string()
        } else {
            c_type(&out_payload)
        };
        let handle_var = self.fresh_temp("commit");
        self.w.line(&format!(
            "vela__chan_t {} = vela__rt__commit_create((int64_t)sizeof({}));",
            handle_var, out_c
        ));
        self.w.line(&format!(
            "vela__rt__commit_set_upstream({}, {});",
            handle_var, src_tmp
        ));
        if let Some(dest_r) = out_inner.regions().into_iter().find(|r| *r != ANY_REGION) {
            self.w.line(&format!(
                "vela__rt__commit_set_target({}, {});",
                handle_var,
                c_ident(dest_r)
            ));
        }
        let scope_var = self
            .pending_commit_scope
            .clone()
            .or_else(|| self.block_commitments.last().and_then(|s| s.as_ref()).cloned());
        if let Some(scope_var) = scope_var {
            self.w.line(&format!(
                "vela__rt__commit_scope_push(&{}, {});",
                scope_var, handle_var
            ));
        }

        let id = self.temp_counter;
        self.temp_counter += 1;
        let ctx_ty = format!("vela__then_ctx_{}", id);
        let fn_name = format!("vela__then_fn_{}", id);
        let ctx_var = self.fresh_temp("tctx");
        self.w.line(&format!(
            "{}* {} = ({}*)malloc(sizeof({}));",
            ctx_ty, ctx_var, ctx_ty, ctx_ty
        ));
        self.w.open(&format!("if ({} == NULL)", ctx_var));
        self.w
            .line("vela__rt__int_trap(\"out of memory starting continuation\", \"then\");");
        self.w.close();
        self.w
            .line(&format!("{}->handle = {};", ctx_var, handle_var));
        self.w
            .line(&format!("{}->src = {};", ctx_var, src_tmp));
        self.w.line(&format!("{}->fn = {};", ctx_var, fn_tmp));
        self.w
            .line(&format!("vela__rt__commit_start({}, {});", fn_name, ctx_var));

        let saved_w = std::mem::take(&mut self.w);
        self.w.open("typedef struct");
        self.w.line("vela__chan_t handle;");
        self.w.line("vela__chan_t src;");
        self.w.line(&format!("{} fn;", c_type(&fn_ty)));
        self.w.close_with(&format!(" {};", ctx_ty));
        self.w.blank();

        self.w.open(&format!("static void {}(void* __raw)", fn_name));
        self.w
            .line(&format!("{} __ctx = *({}*)__raw;", ctx_ty, ctx_ty));
        self.w.line("free(__raw);");
        self.w
            .line("vela__chan_t __prev_commit = vela__rt__current_commitment;");
        self.w
            .line("vela__rt__current_commitment = __ctx.handle;");
        self.w
            .line("vela__rt__region* __wr = vela__rt__commit_worker_region_ptr(__ctx.handle);");
        if src_payload == Type::Nothing {
            self.w
                .line("vela__rt__commit_wait_into(__ctx.src, NULL, __wr);");
        } else {
            let src_c = c_type(&src_payload);
            self.w.line(&format!("{} __src_val;", src_c));
            self.w
                .line(&format!("memset(&__src_val, 0, sizeof({}));", src_c));
            self.w
                .line("vela__rt__commit_wait_into(__ctx.src, &__src_val, __wr);");
        }

        fn adapt_commit_value(from: &Type, to: &Type, val: &str) -> String {
            if from.without_regions() == to.without_regions() {
                return val.to_string();
            }
            if let Type::Maybe(inner) = to
                && !matches!(from, Type::Maybe(_))
            {
                let inner_val = adapt_commit_value(from, inner, val);
                if is_pointer(inner) {
                    return inner_val;
                }
                return format!("(({}){{ .has = true, .value = {} }})", c_type(to), inner_val);
            }
            if matches!(from, Type::Named(..)) && matches!(to, Type::Named(..)) {
                return format!("{}({})", widen_helper(from, to), val);
            }
            format!("(({})({}))", c_type(to), val)
        }

        let hidden0 = self.hidden_of_type(&fn_task).first().copied().unwrap_or(false);
        let build_cb_call = |w: &mut CWriter, src_ty: &Type, src_lval: &str| -> String {
            let Some(p0) = (*src_ty != Type::Nothing).then(|| fn_task.params.first()).flatten() else {
                return "(__ctx.fn)()".to_string();
            };
            let adapted = adapt_commit_value(src_ty, p0, src_lval);
            if !hidden0 {
                format!("(__ctx.fn)({})", adapted)
            } else if src_ty.without_regions() == p0.without_regions() {
                format!("(__ctx.fn)(&{})", src_lval)
            } else {
                w.line(&format!("{} __cb_arg = {};", c_type(p0), adapted));
                "(__ctx.fn)(&__cb_arg)".to_string()
            }
        };

        if !is_recover {
            match (&src_payload, &out_payload) {
                (Type::Or(s_val, s_err), Type::Or(o_val, o_err)) => {
                    self.w.line(&format!("{} __res;", out_c));
                    self.w
                        .line(&format!("memset(&__res, 0, sizeof({}));", out_c));
                    self.w.open("if (!__src_val.ok)");
                    self.w.line("__res.ok = false;");
                    self.w.line(&format!(
                        "__res.error = {};",
                        adapt_commit_value(s_err, o_err, "__src_val.error")
                    ));
                    self.w.close();
                    self.w.open("else");
                    let call = build_cb_call(&mut self.w, s_val, "__src_val.value");
                    if let Type::Or(_, f_err) = &fn_task.ret {
                        self.w
                            .line(&format!("{} __step = {};", c_type(&fn_task.ret), call));
                        self.w.open("if (__step.ok)");
                        self.w.line("__res.ok = true;");
                        if **o_val != Type::Nothing {
                            self.w.line("__res.value = __step.value;");
                        }
                        self.w.close();
                        self.w.open("else");
                        self.w.line("__res.ok = false;");
                        self.w.line(&format!(
                            "__res.error = {};",
                            adapt_commit_value(f_err, o_err, "__step.error")
                        ));
                        self.w.close();
                    } else if **o_val == Type::Nothing {
                        self.w.line(&format!("{};", call));
                        self.w.line("__res.ok = true;");
                    } else {
                        self.w.line(&format!("__res.value = {};", call));
                        self.w.line("__res.ok = true;");
                    }
                    self.w.close();
                }
                _ => {
                    let call = build_cb_call(&mut self.w, &src_payload, "__src_val");
                    if out_payload == Type::Nothing {
                        self.w.line(&format!("{};", call));
                        self.w.line("uint8_t __res = 1;");
                    } else {
                        self.w.line(&format!("{} __res = {};", out_c, call));
                    }
                }
            }
        } else {
            let Type::Or(s_val, s_err) = &src_payload else {
                return Err(Error::internal_at(
                    e.span,
                    "recover on non-fallible Commitment",
                ));
            };
            let call = build_cb_call(&mut self.w, s_err, "__src_val.error");
            match &out_payload {
                Type::Or(o_val, _) => {
                    self.w.line(&format!("{} __res;", out_c));
                    self.w
                        .line(&format!("memset(&__res, 0, sizeof({}));", out_c));
                    self.w.open("if (__src_val.ok)");
                    self.w.line("__res.ok = true;");
                    if **o_val != Type::Nothing {
                        self.w.line("__res.value = __src_val.value;");
                    }
                    self.w.close();
                    self.w.open("else");
                    if let Type::Or(r_val, _) = &fn_task.ret {
                        if r_val.without_regions() == o_val.without_regions() {
                            self.w.line(&format!("__res = {};", call));
                        } else {
                            self.w
                                .line(&format!("{} __step = {};", c_type(&fn_task.ret), call));
                            self.w.line("__res.ok = __step.ok;");
                            self.w.open("if (__step.ok)");
                            if **o_val != Type::Nothing {
                                self.w.line(&format!(
                                    "__res.value = {};",
                                    adapt_commit_value(r_val, o_val, "__step.value")
                                ));
                            }
                            self.w.close();
                            self.w.open("else");
                            self.w.line("__res.error = __step.error;");
                            self.w.close();
                        }
                    } else {
                        self.w.line(&format!("__res = {};", call));
                    }
                    self.w.close();
                }
                Type::Nothing => {
                    self.w.open("if (!__src_val.ok)");
                    self.w.line(&format!("{};", call));
                    self.w.close();
                    self.w.line("uint8_t __res = 1;");
                }
                _ => {
                    self.w.line(&format!("{} __res;", out_c));
                    self.w.open("if (__src_val.ok)");
                    self.w.line(&format!(
                        "__res = {};",
                        adapt_commit_value(s_val, &out_payload, "__src_val.value")
                    ));
                    self.w.close();
                    self.w.open("else");
                    self.w.line(&format!(
                        "__res = {};",
                        adapt_commit_value(&fn_task.ret, &out_payload, &call)
                    ));
                    self.w.close();
                }
            }
        }
        self.w
            .line("vela__rt__current_commitment = __prev_commit;");
        self.w
            .line("vela__rt__commit_complete(__ctx.handle, &__res);");
        self.w.close();

        let helper_code = std::mem::replace(&mut self.w, saved_w).out;
        self.doing_helpers.push(helper_code);
        Ok(handle_var)
    }

    #[inline(never)]
    fn gen_call(
        &mut self,
        e: &Expr,
        name: &str,
        types: &[TypeArg],
        args: &[Expr],
    ) -> Result<String> {
        if name == "show" {
            return self.gen_show(e, args);
        }
        if let Some(into) = number_cast(name) {
            return self.gen_number_cast(e, &into, args);
        }
        if name.ends_with("__event_listen") {
            return self.gen_event_listen(name, args);
        }
        if let Some(chan_call) = self.gen_channel_call(e, name, args)? {
            return Ok(chan_call);
        }
        if is_sys_parse_task(name) {
            return self.gen_sys_parse_call(e, name, types, args);
        }
        let called = if types.is_empty() {
            name.to_string()
        } else {
            let given: Vec<Type> = types.iter().map(|(ty, _)| ty.clone()).collect();
            instance_name(name, &given)
        };
        // Resolve `alters` receiver place before evaluating arguments unless all trailing arguments are pure.
        let (first, rest) = if self.altering.contains(&called) {
            match args.split_first() {
                Some((value, rest)) if made_here(value) => {
                    let made = self.gen_expr(value)?;
                    (
                        Some(format!("({}[1]){{ {} }}", c_type(value.ty()?), made)),
                        rest,
                    )
                }
                Some((value, rest)) => {
                    let quiet = rest
                        .iter()
                        .all(|arg| changes_nothing(arg) && !has_prelude(arg));
                    (
                        Some(if quiet {
                            self.gen_address(value)?
                        } else {
                            self.gen_receiver(value)?
                        }),
                        rest,
                    )
                }
                None => (None, args),
            }
        } else {
            (None, args)
        };
        let offset = usize::from(first.is_some());
        let safe_flags = self.safe_params.get(&called).cloned();
        let has_safe = safe_flags
            .as_ref()
            .is_some_and(|flags| (0..rest.len()).any(|i| flags.get(i + offset).copied().unwrap_or(false)));
        let hidden_params = self.hidden_of(&called);
        let has_hidden = !hidden_params.is_empty()
            && (0..rest.len()).any(|i| hidden_params.get(i + offset).copied().unwrap_or(false));
        let rest_refs: Vec<&Expr> = rest.iter().collect();
        let mut values = if has_safe {
            let safe_mask: Vec<bool> = (0..rest.len())
                .map(|i| {
                    safe_flags
                        .as_ref()
                        .and_then(|flags| flags.get(i + offset))
                        .copied()
                        .unwrap_or(false)
                })
                .collect();
            let hidden_mask: Vec<bool> = (0..rest.len())
                .map(|i| hidden_params.get(i + offset).copied().unwrap_or(false))
                .collect();
            self.gen_call_operands_with_safe(&rest_refs, &safe_mask, &hidden_mask, first.is_none())?
        } else if has_hidden {
            let hidden: Vec<bool> = (0..rest.len())
                .map(|i| hidden_params.get(i + offset).copied().unwrap_or(false))
                .collect();
            self.gen_hidden_operands(&rest_refs, &hidden, first.is_none())?
        } else {
            self.gen_operands(&rest_refs)?
        };
        if let Some(first) = first {
            values.insert(0, first);
        }
        Ok(format!("{}({})", mangle(&called), values.join(", ")))
    }

    fn gen_show(&mut self, e: &Expr, args: &[Expr]) -> Result<String> {
        let shown = args
            .iter()
            .any(|arg| expr_reads(arg, SHOWN))
            .then(|| self.shown_region());
        if let Some(region) = &shown {
            self.w.line(&format!(
                "vela__rt__region {}[1] = {{ VELA__RT__REGION_EMPTY }};",
                c_ident(region)
            ));
            self.shown.push(region.clone());
            // A `<-` inside one of the values leaves the task before the line
            // ends, and frees every region open then, this one with them, so it
            // counts as declared by the block until the line is written.
            if let Some(block) = self.regions.last_mut() {
                block.push(region.clone());
            }
        }
        let written = self.gen_shown(e, args);
        if let Some(region) = &shown {
            self.shown.pop();
            if let Some(block) = self.regions.last_mut() {
                block.pop();
            }
            self.w
                .line(&format!("vela__rt__region_free({});", c_ident(region)));
        }
        written?;
        Ok(String::new())
    }

    fn gen_shown(&mut self, e: &Expr, args: &[Expr]) -> Result<()> {
        let Some((last, before)) = args.split_last() else {
            self.w.line("vela__rt__show_line();");
            return Ok(());
        };
        for arg in before {
            let value = self.gen_expr(arg)?;
            self.w.line(&self.shown(e, arg.ty()?, &value, false)?);
        }
        let value = self.gen_expr(last)?;
        self.w.line(&self.shown(e, last.ty()?, &value, true)?);
        Ok(())
    }

    fn gen_number_cast(&mut self, e: &Expr, into: &Type, args: &[Expr]) -> Result<String> {
        let [value] = args else {
            return Err(Error::internal_at(
                e.span,
                format!("'{}' called with {}", into, args.len()),
            ));
        };
        let from = value.ty()?.clone();
        let expr = self.gen_expr(value)?;
        if matches!(from, Type::Text(_)) {
            return Ok(format!("{}({})", read_helper(into), expr));
        }
        if into == &from {
            return Ok(expr);
        }
        let at = self.location(e.span);
        let int_cast_helper = |ty: &Type| match ty {
            Type::Int8 => Some("vela__rt__int8_of"),
            Type::Int16 => Some("vela__rt__int16_of"),
            Type::Int32 => Some("vela__rt__int32_of"),
            Type::Unit => Some("vela__rt__unit_of"),
            Type::Uint16 => Some("vela__rt__uint16_of"),
            Type::Uint32 => Some("vela__rt__uint32_of"),
            Type::Uint64 => Some("vela__rt__uint64_of"),
            Type::Char => Some("vela__rt__char_of"),
            _ => None,
        };

        if from == Type::Uint64 && (into.is_integer() || *into == Type::Char) {
            let whole = format!("vela__rt__int_of_uint({}, {})", expr, at);
            return Ok(match int_cast_helper(into) {
                Some(helper) => format!("{}({}, {})", helper, whole, at),
                None => whole,
            });
        }
        if from.is_float() && into.is_integer() {
            let int64_val = format!("vela__rt__int_of_float({}, {})", expr, at);
            if let Some(helper) = int_cast_helper(into) {
                return Ok(format!("{}({}, {})", helper, int64_val, at));
            }
            return Ok(int64_val);
        }

        if into.is_float() {
            return Ok(format!("(({}){})", c_type(into), parenthesized(&expr)));
        }

        if from == Type::Bool && into.is_integer() {
            return Ok(format!("(({}){})", c_type(into), parenthesized(&expr)));
        }

        if (from.is_integer() || from == Type::Char) && (into.is_integer() || *into == Type::Char) {
            if let Some(helper) = int_cast_helper(into) {
                return Ok(format!(
                    "{}((int64_t){}, {})",
                    helper,
                    parenthesized(&expr),
                    at
                ));
            }
            return Ok(format!("((int64_t){})", parenthesized(&expr)));
        }

        Err(Error::internal_at(
            e.span,
            format!("'{}' of a value of type {}", into, from),
        ))
    }

    fn gen_receiver(&mut self, value: &Expr) -> Result<String> {
        if let ExprKind::Var(name) = &value.kind {
            if self.safe_vars.contains(name) {
                if self.pointers.contains(name) {
                    return Ok(format!("&({}->value)", c_ident(name)));
                }
                return Ok(format!("&({}.value)", c_ident(name)));
            }
            if self.pointers.contains(name) {
                return Ok(c_ident(name));
            }
            return Ok(format!("&{}", c_ident(name)));
        }
        let place = self.gen_place(value)?;
        let pointer = self.fresh_temp("place");
        self.w.line(&format!(
            "{}* {} = &{};",
            c_type(value.ty()?),
            pointer,
            place
        ));
        Ok(pointer)
    }

    fn gen_address(&mut self, place: &Expr) -> Result<String> {
        match &place.kind {
            ExprKind::Var(_) => self.gen_receiver(place),
            _ => Ok(format!("&{}", self.gen_place(place)?)),
        }
    }

    fn gen_safe_wrapper_ptr(&mut self, place: &Expr) -> Result<String> {
        match &place.kind {
            ExprKind::Var(name) => {
                if self.pointers.contains(name) {
                    Ok(c_ident(name))
                } else {
                    Ok(format!("&{}", c_ident(name)))
                }
            }
            ExprKind::Shared { shape, field } => Ok(format!("&{}", shared_name(shape, field))),
            ExprKind::Deref(inner) => self.gen_expr(inner),
            ExprKind::Index(base, index) => match base.ty.as_ref() {
                Some(Type::Array(..)) => {
                    let arr = self.gen_place(base)?;
                    let arr_ptr = self.fresh_temp("sbase");
                    self.w.line(&format!(
                        "{}* {} = &({});",
                        c_type(base.ty()?),
                        arr_ptr,
                        arr
                    ));
                    let idx = self.gen_index(place, base, index, Some(format!("(*{})", arr_ptr)))?;
                    Ok(format!("&({})", idx))
                }
                Some(Type::Slice(..)) | Some(Type::Map(..)) => {
                    let idx = self.gen_index(place, base, index, None)?;
                    Ok(format!("&({})", idx))
                }
                _ => Ok(format!("&({})", self.gen_place(place)?)),
            },
            ExprKind::Field(base, field) => Ok(format!("&(({}).{})", self.gen_place(base)?, c_ident(field))),
            _ => Ok(format!("&({})", self.gen_place(place)?)),
        }
    }

    fn gen_safe_block(&mut self, e: &Expr, sb: &SafeBlockExpr) -> Result<String> {
        let has_timeout = sb.timeout_ms.is_some();
        let fallible = has_timeout || sb.fallible;
        let out_ty = e.ty()?.clone();
        let body_ty = match (&out_ty, fallible) {
            (Type::Or(inner, _), true) => (**inner).clone(),
            _ => out_ty.clone(),
        };

        // Evaluate Tier 2 header target expressions in the outer scope before entering locks.
        let mut explicit_ptrs: Vec<(usize, String, LockMode, Option<String>, Type)> = Vec::new();
        if let SafeTier::Explicit(targets) = &sb.tier {
            for (index, target) in targets.iter().enumerate() {
                let needs_ptr = target.name.is_some()
                    || sb.resolved.iter().any(|lock| {
                        matches!(
                            lock.target,
                            ResolvedLockTarget::ExplicitTarget { index: i, .. } if i == index
                        )
                    });
                if !needs_ptr {
                    continue;
                }
                let ptr = self.gen_safe_wrapper_ptr(&target.place)?;
                let inner_ty = match target.place.ty()? {
                    Type::Safe(inner) => (**inner).clone(),
                    other => other.clone(),
                };
                let wrap_ty = Type::Safe(Box::new(inner_ty.clone()));
                let sw_var = self.fresh_temp("sw");
                self.w
                    .line(&format!("{}* {} = {};", c_type(&wrap_ty), sw_var, ptr));
                let mode = match target.mode {
                    Passing::FlexRef | Passing::BindRef => LockMode::Write,
                    _ => LockMode::Read,
                };
                let alias = target.name.as_ref().map(|(n, _)| n.clone());
                explicit_ptrs.push((index, sw_var, mode, alias, inner_ty));
            }
        }

        let timeout_expr = if let Some(ms) = &sb.timeout_ms {
            let ms_val = self.gen_expr(ms)?;
            let ms_tmp = self.fresh_temp("timeout");
            self.w.line(&format!("int64_t {} = {};", ms_tmp, ms_val));
            ms_tmp
        } else {
            "0".to_string()
        };

        let mut req_specs: Vec<(String, bool, bool)> = Vec::with_capacity(sb.resolved.len());
        for lock in &sb.resolved {
            let write = lock.mode == LockMode::Write;
            let (lock_ptr, is_region) = match &lock.target {
                ResolvedLockTarget::Var { name, .. } => (
                    if self.pointers.contains(name) {
                        format!("&{}->lock", c_ident(name))
                    } else {
                        format!("&{}.lock", c_ident(name))
                    },
                    false,
                ),
                ResolvedLockTarget::Shared { shape, field, .. } => (
                    format!("&{}.lock", shared_name(shape, field)),
                    false,
                ),
                ResolvedLockTarget::Region { name } => {
                    (format!("{}->lock", c_ident(name)), true)
                }
                ResolvedLockTarget::ExplicitTarget { index, .. } => (
                    explicit_ptrs
                        .iter()
                        .find(|(idx, ..)| idx == index)
                        .map(|(_, sw_var, ..)| format!("&{}->lock", sw_var))
                        .ok_or_else(|| {
                            Error::internal_at(e.span, "missing Tier 2 safeblock target pointer")
                        })?,
                    false,
                ),
            };
            req_specs.push((lock_ptr, write, is_region));
        }

        let out_var = if out_ty == Type::Nothing {
            String::new()
        } else {
            let tmp = self.fresh_temp("sb");
            self.w.line(&format!("{} {} = {{ 0 }};", c_type(&out_ty), tmp));
            tmp
        };

        let req_count = req_specs.len();
        let cleanup_entry = if let [(ptr, write, false)] = req_specs.as_slice()
            && !fallible
        {
            let slk = self.fresh_temp("slk");
            self.w
                .line(&format!("vela__rt__safelock_t* {} = {};", slk, ptr));
            let err_var = self.fresh_temp("lerr");
            self.w.line(&format!(
                "vela__rt__lock_err_t {} = vela__rt__safeblock_enter_1({}, {});",
                err_var,
                slk,
                if *write { "true" } else { "false" }
            ));
            let loc = self.location(e.span);
            self.w.open(&format!("if ({} != VELA__RT__LOCK_OK)", err_var));
            self.w
                .line(&format!("vela__rt__safeblock_trap({}, {});", err_var, loc));
            self.w.close();
            self.w.open("");
            Some(SafeCleanup::Single(slk, *write))
        } else if let [(ptr0, write0, false), (ptr1, write1, false)] = req_specs.as_slice()
            && !fallible
        {
            let slk1 = self.fresh_temp("slk1");
            let slk2 = self.fresh_temp("slk2");
            self.w
                .line(&format!("vela__rt__safelock_t* {} = NULL;", slk1));
            self.w
                .line(&format!("vela__rt__safelock_t* {} = NULL;", slk2));
            let err_var = self.fresh_temp("lerr");
            self.w.line(&format!(
                "vela__rt__lock_err_t {} = vela__rt__safeblock_enter_2({}, {}, {}, {}, &{}, &{});",
                err_var,
                ptr0,
                if *write0 { "true" } else { "false" },
                ptr1,
                if *write1 { "true" } else { "false" },
                slk1,
                slk2
            ));
            let loc = self.location(e.span);
            self.w.open(&format!("if ({} != VELA__RT__LOCK_OK)", err_var));
            self.w
                .line(&format!("vela__rt__safeblock_trap({}, {});", err_var, loc));
            self.w.close();
            self.w.open("");
            Some(SafeCleanup::Dual(slk1, slk2))
        } else if req_count > 0 {
            let req_inits: Vec<String> = req_specs
                .iter()
                .map(|(ptr, write, is_region)| {
                    format!(
                        "{{ {}, {}, false, {} }}",
                        ptr,
                        if *write { "true" } else { "false" },
                        if *is_region { "true" } else { "false" }
                    )
                })
                .collect();
            let rv = self.fresh_temp("reqs");
            self.w.line(&format!(
                "vela__rt__safelock_req_t {}[{}] = {{ {} }};",
                rv,
                req_count,
                req_inits.join(", ")
            ));
            let err_var = self.fresh_temp("lerr");
            self.w.line(&format!(
                "vela__rt__lock_err_t {} = vela__rt__safeblock_enter({}, {}, {}, {}, {});",
                err_var,
                rv,
                req_count,
                if has_timeout { "true" } else { "false" },
                timeout_expr,
                if fallible { "true" } else { "false" }
            ));
            if fallible {
                let t_out = tag_value(LOCK_ERROR, TIMED_OUT);
                let t_can = tag_value(LOCK_ERROR, CANCELLED);
                let t_poi = tag_value(LOCK_ERROR, POISONED);
                self.w.open(&format!("if ({} != VELA__RT__LOCK_OK)", err_var));
                self.w.line(&format!("{}.ok = false;", out_var));
                self.w.line(&format!(
                    "{}.error = ({}){{ .tag = ({} == VELA__RT__LOCK_TIMED_OUT ? {} : ({} == VELA__RT__LOCK_CANCELLED ? {} : {})) }};",
                    out_var,
                    mangle(LOCK_ERROR),
                    err_var,
                    t_out,
                    err_var,
                    t_can,
                    t_poi
                ));
                self.w.reopen("else");
            } else {
                let loc = self.location(e.span);
                self.w.open(&format!("if ({} != VELA__RT__LOCK_OK)", err_var));
                self.w
                    .line(&format!("vela__rt__safeblock_trap({}, {});", err_var, loc));
                self.w.close();
                self.w.open("");
            }
            Some(SafeCleanup::Reqs(rv, req_count.to_string()))
        } else {
            if sb.timeout_ms.is_some() {
                self.w.line(&format!("(void){};", timeout_expr));
            }
            self.w.open("");
            None
        };

        self.enter_block_for(&sb.body);
        if let Some(cleanup) = cleanup_entry
            && let Some(group) = self.safe_cleanups.last_mut()
        {
            group.push(cleanup);
        }

        // Bind Tier 2 aliases to unwrapped inner pointers for the body scope.
        let mut saved_aliases: Vec<(String, bool, bool, bool)> = Vec::new();
        for (_, sw_var, mode, alias, inner_ty) in &explicit_ptrs {
            if let Some(name) = alias {
                let was_ptr = self.pointers.contains(name);
                let was_const = self.const_vars.contains(name);
                let was_safe = self.safe_vars.contains(name);
                self.pointers.insert(name.clone());
                let read_only = *mode == LockMode::Read;
                if read_only {
                    self.const_vars.insert(name.clone());
                } else {
                    self.const_vars.remove(name);
                }
                self.safe_vars.remove(name);
                saved_aliases.push((name.clone(), was_ptr, was_const, was_safe));
                let const_kw = if read_only { " const" } else { "" };
                self.w.line(&format!(
                    "{}{}* {} = &{}->value;",
                    c_type(inner_ty),
                    const_kw,
                    c_ident(name),
                    sw_var
                ));
                self.w.line(&format!("(void){};", c_ident(name)));
            }
        }

        let body_res = (|| -> Result<()> {
            if body_ty != Type::Nothing
                && let Some((last, rest)) = sb.body.split_last()
            {
                if let StmtKind::Expr(last_expr) = &last.kind {
                    self.gen_statements(rest, &sb.body)?;
                    let val = self.gen_expr(last_expr)?;
                    if fallible {
                        self.w.line(&format!("{}.ok = true;", out_var));
                        self.w.line(&format!("{}.value = {};", out_var, val));
                    } else {
                        self.w.line(&format!("{} = {};", out_var, val));
                    }
                } else if check::gives_value(last) {
                    self.gen_statements(rest, &sb.body)?;
                    let dest = if fallible {
                        self.w.line(&format!("{}.ok = true;", out_var));
                        format!("{}.value", out_var)
                    } else {
                        out_var.clone()
                    };
                    match &last.kind {
                        StmtKind::When(arms, else_b) => {
                            self.gen_when(arms, else_b.as_deref(), Some(&dest))?;
                        }
                        StmtKind::Match(subject, cases) => {
                            self.gen_match(subject, cases, Some(&dest))?;
                        }
                        _ => {
                            self.gen_stmt(last)?;
                        }
                    }
                } else {
                    self.gen_statements(&sb.body, &sb.body)?;
                    if fallible
                        && !matches!(
                            last.kind,
                            StmtKind::Send(_) | StmtKind::Break(..) | StmtKind::Continue(_)
                        )
                    {
                        self.w.line(&format!("{}.ok = true;", out_var));
                    }
                }
            } else {
                self.gen_statements(&sb.body, &sb.body)?;
                if fallible
                    && !matches!(
                        sb.body.last().map(|s| &s.kind),
                        Some(StmtKind::Send(_) | StmtKind::Break(..) | StmtKind::Continue(_))
                    )
                {
                    self.w.line(&format!("{}.ok = true;", out_var));
                }
            }
            Ok(())
        })();

        self.leave_block(&sb.body);
        self.w.close();
        for (name, was_ptr, was_const, was_safe) in saved_aliases.into_iter().rev() {
            if was_ptr {
                self.pointers.insert(name.clone());
            } else {
                self.pointers.remove(&name);
            }
            if was_const {
                self.const_vars.insert(name.clone());
            } else {
                self.const_vars.remove(&name);
            }
            if was_safe {
                self.safe_vars.insert(name);
            } else {
                self.safe_vars.remove(&name);
            }
        }
        body_res?;
        Ok(out_var)
    }

    fn gen_unary(&mut self, e: &Expr, op: UnaryOp, operand: &Expr) -> Result<String> {
        let expr = self.gen_expr(operand)?;
        // `-x` on an int overflows only for the smallest int; a
        // negated literal can't be it.
        if op == UnaryOp::Neg && *operand.ty()? == Type::Int && int_constant(operand).is_none() {
            return Ok(format!(
                "vela__rt__neg({}, {})",
                expr,
                self.location(e.span)
            ));
        }
        // A smaller signed int is negated as an int, and checked to fit:
        // `-x` of the smallest `int8`, -128, is 128, which doesn't.
        if op == UnaryOp::Neg
            && let Some(narrow) = narrow_of(e.ty()?)
        {
            return Ok(format!(
                "{}(-(int64_t){}, {})",
                narrow,
                parenthesized(&expr),
                self.location(e.span)
            ));
        }
        if op == UnaryOp::BitNot {
            let cty = c_type(e.ty()?);
            return Ok(format!(
                "(({})(~(({}){})))",
                cty,
                cty,
                parenthesized(&expr)
            ));
        }
        let op_s = match op {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
            UnaryOp::BitNot => "~",
        };
        Ok(format!("({}{})", op_s, expr))
    }

    fn gen_construct(&mut self, e: &Expr, kind: &str, tag: &str, args: &[Expr]) -> Result<String> {
        let span = e.span;
        let variant = self
            .kinds
            .get(kind)
            .and_then(|k| k.variants.iter().find(|v| v.tag == *tag))
            .cloned()
            .ok_or_else(|| Error::internal_at(span, format!("unknown variant '{}'", tag)))?;
        if args.len() != variant.payload.len() {
            return Err(Error::internal_at(
                span,
                format!(
                    "variant '{}' called with {} arguments (expected {})",
                    tag,
                    args.len(),
                    variant.payload.len()
                ),
            ));
        }
        let tag_value = tag_value(kind, tag);
        if variant.payload.is_empty() {
            return Ok(format!("(({}){{ .tag = {} }})", mangle(kind), tag_value));
        }
        let operands: Vec<&Expr> = args.iter().collect();
        let values = self.gen_operands(&operands)?;
        let fields: Vec<String> = variant
            .payload
            .iter()
            .zip(values)
            .map(|(field, value)| format!(".{} = {}", c_ident(&field.name), value))
            .collect();
        Ok(format!(
            "(({}){{ .tag = {}, .data = {{ .{} = {{ {} }} }} }})",
            mangle(kind),
            tag_value,
            c_ident(tag),
            fields.join(", ")
        ))
    }

    fn gen_new(&mut self, e: &Expr, ty: &Type, value: &Expr, region: &str) -> Result<String> {
        let span = e.span;
        if let Type::Map(key, item, _) = ty {
            let map = e.ty()?.without_regions();
            let ExprKind::Pairs(pairs) = &value.kind else {
                let source = self.gen_expr(value)?;
                return Ok(format!(
                    "{}({}, {})",
                    copy_helper("copied", value.ty()?),
                    c_ident(region),
                    source
                ));
            };
            if pairs.is_empty() {
                return Ok(format!(
                    "{}({}, 0)",
                    item_helper("map_new", &map),
                    c_ident(region)
                ));
            }
            let all: Vec<&Expr> = pairs.iter().flat_map(|(key, value)| [key, value]).collect();
            let written = self.gen_operands(&all)?;
            let keys: Vec<&str> = written.iter().step_by(2).map(String::as_str).collect();
            let values: Vec<&str> = written
                .iter()
                .skip(1)
                .step_by(2)
                .map(String::as_str)
                .collect();
            return Ok(format!(
                "{}({}, {}, ({}[]){{ {} }}, ({}[]){{ {} }})",
                item_helper("map_of", &map),
                c_ident(region),
                pairs.len(),
                c_type(key),
                keys.join(", "),
                c_type(item),
                values.join(", ")
            ));
        }
        if let Type::Slice(elem, _) = ty {
            let slice = e.ty()?;
            if matches!(&value.kind, ExprKind::Array(values) if values.is_empty()) {
                // No items, and no room until the first `add`. The region is
                // still named, so a region parameter counts as used.
                return Ok(format!(
                    "((void){}, ({}){{ .items = vela__rt__no_items(), .len = 0 }})",
                    c_ident(region),
                    c_type(slice)
                ));
            }
            if matches!(elem.as_ref(), Type::Safe(_))
                && let ExprKind::Array(values) = &value.kind
            {
                let operands: Vec<&Expr> = values.iter().collect();
                let given = self.gen_operands(&operands)?;
                let items_ty = c_type(elem);
                let arr = self.fresh_temp("sitems");
                let loc = self.location(span);
                self.w.line(&format!(
                    "{0}* {1} = vela__rt__region_items({2}, INT64_C({3}), sizeof({0}), _Alignof({0}), {4});",
                    items_ty,
                    arr,
                    c_ident(region),
                    given.len(),
                    loc
                ));
                for (i, val) in given.iter().enumerate() {
                    self.w.line(&format!(
                        "vela__rt__safelock_init_in({}, &{}[{}].lock);",
                        c_ident(region),
                        arr,
                        i
                    ));
                    self.w.line(&format!("{}[{}].value = {};", arr, i, val));
                }
                return Ok(format!(
                    "(({}){{ .items = {}, .len = INT64_C({}) }})",
                    c_type(slice),
                    arr,
                    given.len()
                ));
            }
            if let ExprKind::Repeat { value: item, count } = &value.kind {
                let [item, count] = <[String; 2]>::try_from(self.gen_operands(&[item, count])?)
                    .map_err(|_| Error::internal_at(span, "a repeated value without its count"))?;
                return Ok(format!(
                    "{}({}, {}, {}, {})",
                    item_helper("fill", slice),
                    c_ident(region),
                    count,
                    item,
                    self.location(span)
                ));
            }
            let source = self.gen_expr(value)?;
            let source = match value.ty()? {
                Type::Array(_, count) => format!(
                    "(({}){{ .items = ({}*)({}).items, .len = INT64_C({}) }})",
                    c_type(slice),
                    c_type(item_type(slice)),
                    source,
                    count
                ),
                _ => source,
            };
            if !matches!(value.kind, ExprKind::Array(_)) && self.copies_deep(slice) {
                return Ok(format!(
                    "{}({}, {})",
                    copy_helper("copied", slice),
                    c_ident(region),
                    source
                ));
            }
            return Ok(format!(
                "{}({}, {})",
                item_helper("copy", slice),
                c_ident(region),
                source
            ));
        }
        if matches!(ty, Type::Safe(_)) {
            let val = self.gen_expr(value)?;
            let ctype = c_type(ty);
            let ptr = self.fresh_temp("sptr");
            self.w.line(&format!(
                "{0}* {1} = ({0}*)vela__rt__region_alloc({2}, sizeof({0}), _Alignof({0}));",
                ctype,
                ptr,
                c_ident(region)
            ));
            self.w.line(&format!(
                "vela__rt__safelock_init_in({}, &{}->lock);",
                c_ident(region),
                ptr
            ));
            self.w.line(&format!("{}->value = {};", ptr, val));
            return Ok(ptr);
        }
        // Copies the value out of a one-element array compound literal,
        // which works for every type in standard C.
        let val = self.gen_expr(value)?;
        let ctype = c_type(ty);
        Ok(format!(
            "(({0}*)vela__rt__new({1}, ({0}[1]){{ {2} }}, sizeof({0}), _Alignof({0})))",
            ctype,
            c_ident(region),
            val
        ))
    }

    fn gen_struct_init(&mut self, name: &str, fields: &[FieldInit]) -> Result<String> {
        if fields.is_empty() {
            return Ok(format!("(({}){{ 0 }})", mangle(name)));
        }
        let operands: Vec<&Expr> = fields.iter().map(|field| &field.value).collect();
        let values = self.gen_operands(&operands)?;
        let fields: Vec<String> = fields
            .iter()
            .zip(values)
            .map(|(field, value)| format!(".{} = {}", c_ident(&field.name), value))
            .collect();
        Ok(format!("(({}){{ {} }})", mangle(name), fields.join(", ")))
    }

    fn gen_index(
        &mut self,
        e: &Expr,
        base: &Expr,
        index: &Expr,
        place: Option<String>,
    ) -> Result<String> {
        if let ExprKind::Range(from, to, _, inclusive) = &index.kind {
            return self.gen_slice(e, base, from, to, *inclusive);
        }
        if let Some(fast) = self.fast_indices.get(&(e as *const Expr)).cloned() {
            if fast.is_array {
                let array = match place {
                    Some(array) => array,
                    None if self.pointers.contains(&fast.base)
                        || self.hidden.contains(&fast.base) =>
                    {
                        format!("(*{})", c_ident(&fast.base))
                    }
                    None => c_ident(&fast.base),
                };
                return Ok(format!("({}).items[{}]", array, fast.index_expr));
            }
            let items = match fast.items_alias {
                Some(alias) => alias,
                None => format!("{}.items", c_ident(&fast.base)),
            };
            return Ok(format!("({}[{}])", items, fast.index_expr));
        }
        let at = self.location(e.span);
        match base.ty()? {
            Type::Array(_, count) => {
                let constant = int_constant(index);
                let statically_in_bounds = constant.is_none()
                    && *count <= i64::MAX as u64
                    && self
                        .eval_int_range(index)
                        .is_some_and(|(lo, hi)| lo >= 0 && (hi as u64) < *count);
                let (array, index) = match place {
                    Some(array) => (array, self.gen_expr(index)?),
                    None => {
                        let [array, index] = <[String; 2]>::try_from(
                            self.gen_operands(&[base, index])?,
                        )
                        .map_err(|_| Error::internal_at(e.span, "an index without its array"))?;
                        (array, index)
                    }
                };
                let index = match constant {
                    Some(constant) => constant,
                    None if statically_in_bounds => index,
                    None => format!("vela__rt__index({}, INT64_C({}), {})", index, count, at),
                };
                Ok(format!("({}).items[{}]", array, index))
            }
            Type::Slice(..) => {
                let [slice, index] = <[String; 2]>::try_from(self.gen_operands(&[base, index])?)
                    .map_err(|_| Error::internal_at(e.span, "an index without its slice"))?;
                Ok(format!(
                    "(*{}({}, {}, {}))",
                    item_helper("at", base.ty()?),
                    slice,
                    index,
                    at
                ))
            }
            Type::Text(_) => {
                let [text, index] = <[String; 2]>::try_from(self.gen_operands(&[base, index])?)
                    .map_err(|_| Error::internal_at(e.span, "an index without its text"))?;
                Ok(format!("vela__rt__text_at({}, {}, {})", text, index, at))
            }
            Type::Map(..) => {
                let helper = item_helper("map_at", &base.ty()?.without_regions());
                let [map, key] = <[String; 2]>::try_from(self.gen_operands(&[base, index])?)
                    .map_err(|_| Error::internal_at(e.span, "a key without its map"))?;
                Ok(format!("(*{}({}, {}, {}))", helper, map, key, at))
            }
            other => Err(Error::internal_at(
                e.span,
                format!("an index into a value of type {}", other),
            )),
        }
    }

    fn gen_slice(
        &mut self,
        e: &Expr,
        base: &Expr,
        from: &Expr,
        to: &Expr,
        inclusive: bool,
    ) -> Result<String> {
        let at = self.location(e.span);
        if matches!(base.ty()?, Type::Text(_)) {
            let [text, from, to] =
                <[String; 3]>::try_from(self.gen_operands(&[base, from, to])?)
                    .map_err(|_| Error::internal_at(e.span, "a part of text without two bounds"))?;
            let to = if inclusive {
                format!("vela__rt__add({}, INT64_C(1), {})", to, at)
            } else {
                to
            };
            return Ok(format!(
                "vela__rt__text_part({}, {}, {}, {})",
                text, from, to, at
            ));
        }
        let slice = e.ty()?;
        let source = match base.ty()? {
            Type::Array(_, count) => {
                let array = self.gen_place(base)?;
                let items = if has_prelude(from) || has_prelude(to) {
                    let items = self.fresh_temp("items");
                    self.w.line(&format!(
                        "{}* {} = ({}).items;",
                        c_type(item_type(slice)),
                        items,
                        array
                    ));
                    items
                } else {
                    format!("({}).items", array)
                };
                let [from, to] = <[String; 2]>::try_from(self.gen_operands(&[from, to])?)
                    .map_err(|_| Error::internal_at(e.span, "a slice without two bounds"))?;
                let to = if inclusive {
                    format!("vela__rt__add({}, INT64_C(1), {})", to, at)
                } else {
                    to
                };
                let view = format!(
                    "(({}){{ .items = {}, .len = INT64_C({}) }})",
                    c_type(slice),
                    items,
                    count
                );
                return Ok(format!(
                    "{}({}, {}, {}, {})",
                    item_helper("part", slice),
                    view,
                    from,
                    to,
                    at
                ));
            }
            _ => base,
        };
        let [source, from, to] =
            <[String; 3]>::try_from(self.gen_operands(&[source, from, to])?)
                .map_err(|_| Error::internal_at(e.span, "a slice without two bounds"))?;
        let to = if inclusive {
            format!("vela__rt__add({}, INT64_C(1), {})", to, at)
        } else {
            to
        };
        Ok(format!(
            "{}({}, {}, {}, {})",
            item_helper("part", slice),
            source,
            from,
            to,
            at
        ))
    }

    fn gen_place(&mut self, e: &Expr) -> Result<String> {
        match &e.kind {
            ExprKind::Field(base, field) if matches!(base.ty, Some(Type::Named(..))) => {
                Ok(format!("({}).{}", self.gen_place(base)?, c_ident(field)))
            }
            ExprKind::Index(base, index)
                if matches!(base.ty, Some(Type::Array(..)))
                    && !matches!(index.kind, ExprKind::Range(..)) =>
            {
                let mut array = self.gen_place(base)?;
                if has_prelude(index) {
                    let pointer = self.fresh_temp("place");
                    self.w.line(&format!(
                        "{}* {} = &{};",
                        c_type(base.ty()?),
                        pointer,
                        array
                    ));
                    array = format!("*{}", pointer);
                }
                self.gen_index(e, base, index, Some(array))
            }
            _ => self.gen_expr(e),
        }
    }

    fn gen_widen(&mut self, e: &Expr, inner: &Expr) -> Result<String> {
        let helper = widen_helper(inner.ty()?, e.ty()?);
        Ok(format!("{}({})", helper, self.gen_expr(inner)?))
    }

    fn gen_pipe(&mut self, e: &Expr, call: &Expr) -> Result<String> {
        let value = piped_value(call)
            .ok_or_else(|| Error::internal_at(e.span, "a pipe giving its value to no call"))?;
        let value_ty = value.ty()?.clone();
        let value_c = self.gen_expr(value)?;
        let piped = self.fresh_temp("piped");
        self.w
            .line(&format!("{} {} = {};", c_type(&value_ty), piped, value_c));
        let Type::Or(_, before) = &value_ty else {
            self.piped.push(piped);
            let called = self.gen_expr(call);
            self.piped.pop();
            return called;
        };
        let result_ty = e.ty()?.clone();
        let Type::Or(_, error_ty) = &result_ty else {
            return Err(Error::internal_at(
                e.span,
                format!("a pipe that can fail of type {}", result_ty),
            ));
        };
        let ctype = c_type(&result_ty);
        let result = self.fresh_temp("value");
        self.w.line(&format!("{} {};", ctype, result));
        self.w.open(&format!("if ({}.ok)", piped));
        self.piped.push(format!("{}.value", piped));
        let called = self.gen_expr(call);
        self.piped.pop();
        let called = called?;
        match call.ty()? {
            Type::Or(_, after) if after.without_regions() == error_ty.without_regions() => {
                self.w.line(&format!("{} = {};", result, called))
            }
            Type::Or(sent, after) => {
                let step = self.fresh_temp("step");
                self.w
                    .line(&format!("{} {} = {};", c_type(call.ty()?), step, called));
                self.w.open(&format!("if ({}.ok)", step));
                match **sent {
                    Type::Nothing => self
                        .w
                        .line(&format!("{} = ({}){{ .ok = true }};", result, ctype)),
                    _ => self.w.line(&format!(
                        "{} = ({}){{ .ok = true, .value = {}.value }};",
                        result, ctype, step
                    )),
                }
                self.w.reopen("else");
                self.w.line(&format!(
                    "{} = ({}){{ .ok = false, .error = {}({}.error) }};",
                    result,
                    ctype,
                    widen_helper(after, error_ty),
                    step
                ));
                self.w.close();
            }
            Type::Nothing => {
                self.w.line(&format!("{};", called));
                self.w
                    .line(&format!("{} = ({}){{ .ok = true }};", result, ctype));
            }
            _ => self.w.line(&format!(
                "{} = ({}){{ .ok = true, .value = {} }};",
                result, ctype, called
            )),
        }
        self.w.reopen("else");
        let error = match before.without_regions() == error_ty.without_regions() {
            true => format!("{}.error", piped),
            false => format!("{}({}.error)", widen_helper(before, error_ty), piped),
        };
        self.w.line(&format!(
            "{} = ({}){{ .ok = false, .error = {} }};",
            result, ctype, error
        ));
        self.w.close();
        Ok(result)
    }

    fn emit_early_fail_return(&mut self, err_expr: &str, err_from: &Type, span: Span) -> Result<()> {
        let ret = self.ret.clone();
        let Type::Or(_, err_task) = &ret else {
            return Err(Error::internal_at(
                span,
                format!("early failure propagation in task returning {}", ret),
            ));
        };
        let err_val = if err_from.without_regions() == err_task.without_regions() {
            err_expr.to_string()
        } else {
            format!("{}({})", widen_helper(err_from, err_task), err_expr)
        };
        let err_tmp = self.fresh_temp("err");
        self.w
            .line(&format!("{} {} = {};", c_type(err_task), err_tmp, err_val));
        for group in self.safe_cleanups.clone().iter().rev() {
            for cleanup in group.iter().rev() {
                self.emit_safeblock_leave(cleanup);
            }
        }
        self.gen_task_hooks(false);
        let saved_cleanups = std::mem::take(&mut self.safe_cleanups);
        self.free_all_regions();
        self.safe_cleanups = saved_cleanups;
        self.w.line(&format!(
            "return (({}){{ .ok = false, .error = {} }});",
            c_type(&ret),
            err_tmp
        ));
        Ok(())
    }

    fn gen_try(&mut self, e: &Expr, inner: &Expr) -> Result<String> {
        let inner_ty = inner.ty()?.clone();
        let Type::Or(ok_ty, err_in) = &inner_ty else {
            return Err(Error::internal_at(
                e.span,
                format!("'!' on non-fallible type {}", inner_ty),
            ));
        };
        let val_c = self.gen_expr(inner)?;
        let tmp = self.fresh_temp("try");
        self.w
            .line(&format!("{} {} = {};", c_type(&inner_ty), tmp, val_c));
        self.w.open(&format!("if (!{}.ok)", tmp));
        self.emit_early_fail_return(&format!("{}.error", tmp), err_in, e.span)?;
        self.w.close();
        if **ok_ty == Type::Nothing {
            Ok(String::new())
        } else {
            Ok(format!("{}.value", tmp))
        }
    }

    fn gen_err_pipe(
        &mut self,
        e: &Expr,
        value: &Expr,
        step: &Expr,
        binder: Option<&Binding>,
        propagate: bool,
    ) -> Result<String> {
        let val_ty = value.ty()?.clone();
        let Type::Or(ok_ty, err_in) = &val_ty else {
            return Err(Error::internal_at(
                e.span,
                format!("'!>' on non-fallible type {}", val_ty),
            ));
        };
        let val_c = self.gen_expr(value)?;
        let piped = self.fresh_temp("epipe");
        self.w
            .line(&format!("{} {} = {};", c_type(&val_ty), piped, val_c));
        if propagate {
            self.w.open(&format!("if (!{}.ok)", piped));
            self.w.line(&format!(
                "{} {} = {}.error;",
                c_type(err_in),
                c_ident(FAILURE_VAL),
                piped
            ));
            if let Some((bname, _)) = binder
                && bname != DISCARD
            {
                self.w.line(&format!(
                    "{} {} = {};",
                    c_type(err_in),
                    c_ident(bname),
                    c_ident(FAILURE_VAL)
                ));
                self.w.line(&format!("(void){};", c_ident(bname)));
            }
            self.w.line(&format!("(void){};", c_ident(FAILURE_VAL)));
            let mapped = self.gen_expr(step)?;
            let err_mapped = step.ty()?.clone();
            self.emit_early_fail_return(&mapped, &err_mapped, e.span)?;
            self.w.close();
            if **ok_ty == Type::Nothing {
                return Ok(String::new());
            }
            return Ok(format!("{}.value", piped));
        }
        let result_ty = e.ty()?.clone();
        let ctype = c_type(&result_ty);
        let result = self.fresh_temp("eout");
        self.w.line(&format!("{} {};", ctype, result));
        self.w.open(&format!("if ({}.ok)", piped));
        if **ok_ty == Type::Nothing {
            self.w
                .line(&format!("{} = ({}){{ .ok = true }};", result, ctype));
        } else {
            self.w.line(&format!(
                "{} = ({}){{ .ok = true, .value = {}.value }};",
                result, ctype, piped
            ));
        }
        self.w.reopen("else");
        self.w.line(&format!(
            "{} {} = {}.error;",
            c_type(err_in),
            c_ident(FAILURE_VAL),
            piped
        ));
        if let Some((bname, _)) = binder
            && bname != DISCARD
        {
            self.w.line(&format!(
                "{} {} = {};",
                c_type(err_in),
                c_ident(bname),
                c_ident(FAILURE_VAL)
            ));
            self.w.line(&format!("(void){};", c_ident(bname)));
        }
        self.w.line(&format!("(void){};", c_ident(FAILURE_VAL)));
        let mapped = self.gen_expr(step)?;
        self.w.line(&format!(
            "{} = ({}){{ .ok = false, .error = {} }};",
            result, ctype, mapped
        ));
        self.w.close();
        Ok(result)
    }

    fn gen_wrap(&mut self, e: &Expr, inner: &Expr) -> Result<String> {
        let target = e.ty()?;
        let ctype = c_type(target);
        match target {
            Type::Maybe(pointer) if is_pointer(pointer) => match inner.ty()? {
                Type::None => {
                    self.work_out_none(inner)?;
                    Ok("NULL".to_string())
                }
                _ => self.gen_expr(inner),
            },
            Type::Maybe(_) => match inner.ty()? {
                Type::None => {
                    self.work_out_none(inner)?;
                    Ok(format!("(({}){{ .has = false }})", ctype))
                }
                _ => Ok(format!(
                    "(({}){{ .has = true, .value = {} }})",
                    ctype,
                    self.gen_expr(inner)?
                )),
            },
            Type::Or(value, _) => {
                if let ExprKind::Fail(error) = &inner.kind {
                    return Ok(format!(
                        "(({}){{ .ok = false, .error = {} }})",
                        ctype,
                        self.gen_expr(error)?
                    ));
                }
                if **value == Type::Nothing {
                    return Err(Error::internal_at(
                        e.span,
                        "a value wrapped as the success of 'nothing ~ E'",
                    ));
                }
                Ok(format!(
                    "(({}){{ .ok = true, .value = {} }})",
                    ctype,
                    self.gen_expr(inner)?
                ))
            }
            other => Err(Error::internal_at(
                e.span,
                format!("a value wrapped as {}", other),
            )),
        }
    }

    fn work_out_none(&mut self, none: &Expr) -> Result<()> {
        if let ExprKind::Field(tuple, _) = &none.kind
            && !without_effects(tuple)
        {
            let value = self.gen_expr(tuple)?;
            self.w.line(&format!("(void)({});", value));
        }
        Ok(())
    }

    fn gen_plan_b(
        &mut self,
        e: &Expr,
        value: &Expr,
        error: Option<&Binding>,
        body: &[Stmt],
    ) -> Result<String> {
        let value_ty = value.ty()?.clone();
        let result_ty = e.ty()?.clone();
        let value_c = self.gen_expr(value)?;
        let subject = self.fresh_temp("subject");
        self.w
            .line(&format!("{} {} = {};", c_type(&value_ty), subject, value_c));
        let (present, extracted) = match &value_ty {
            Type::Maybe(inner) if is_pointer(inner) => {
                (format!("{} != NULL", subject), subject.clone())
            }
            Type::Maybe(_) => (format!("{}.has", subject), format!("{}.value", subject)),
            Type::Or(..) => (format!("{}.ok", subject), format!("{}.value", subject)),
            other => {
                return Err(Error::internal_at(
                    e.span,
                    format!("plan B on type {}", other),
                ));
            }
        };
        let held = match &value_ty {
            Type::Maybe(inner) | Type::Or(inner, _) => &**inner,
            _ => &value_ty,
        };
        let extracted = match &result_ty {
            Type::Maybe(inner) if inner.without_regions() == held.without_regions() => {
                match (&value_ty, is_pointer(inner)) {
                    (Type::Maybe(_), _) => subject.clone(),
                    (_, true) => format!("{} ? {} : NULL", present, extracted),
                    (_, false) => {
                        let ctype = c_type(&result_ty);
                        format!(
                            "{} ? ({}){{ .has = true, .value = {} }} : ({}){{ .has = false }}",
                            present, ctype, extracted, ctype
                        )
                    }
                }
            }
            _ => extracted,
        };
        let result = if result_ty == Type::Nothing {
            String::new()
        } else {
            let result = self.fresh_temp("value");
            self.w.line(&format!(
                "{} {} = {};",
                c_type(&result_ty),
                result,
                extracted
            ));
            result
        };
        self.w.open(&format!("if (!({}))", present));
        if let (Some((name, _)), Type::Or(_, error_ty)) = (error, &value_ty)
            && name != DISCARD
        {
            self.w.line(&format!(
                "{} {} = {}.error;",
                c_type(error_ty),
                c_ident(name),
                subject
            ));
            self.use_if_unread(name, body);
        }
        match result.is_empty() {
            false => self.gen_value_block(body, &result)?,
            true => self.gen_block(body)?,
        }
        self.w.close();
        Ok(result)
    }

    fn gen_binary(&mut self, e: &Expr, op: BinaryOp, l: &Expr, r: &Expr) -> Result<String> {
        // The code generator recurses through operands, so what each kind of
        // operation writes is in a function of its own, keeping little on the
        // stack here.
        if matches!(
            op,
            BinaryOp::And | BinaryOp::Or | BinaryOp::Nand | BinaryOp::Nor
        ) && has_prelude(r)
        {
            let base = if matches!(op, BinaryOp::And | BinaryOp::Nand) {
                BinaryOp::And
            } else {
                BinaryOp::Or
            };
            let res = self.gen_short_circuit(base, l, r)?;
            return Ok(if matches!(op, BinaryOp::Nand | BinaryOp::Nor) {
                format!("(!{})", res)
            } else {
                res
            });
        }
        let refs = [l, r]
            .into_iter()
            .any(|side| matches!(side.kind, ExprKind::Ref(_)));
        if matches!(op, BinaryOp::Eq | BinaryOp::Ne) && !refs && self.by_place(l.ty()?) {
            return self.gen_place_equality(op, l, r);
        }
        let [left, right] = <[String; 2]>::try_from(self.gen_operands(&[l, r])?)
            .map_err(|_| Error::internal_at(e.span, "a binary operation without two operands"))?;
        self.binary_of(e, op, l, r, left, right)
    }

    fn gen_short_circuit(&mut self, op: BinaryOp, l: &Expr, r: &Expr) -> Result<String> {
        let left = self.gen_expr(l)?;
        let result = self.fresh_temp("cond");
        self.w.line(&format!("bool {} = {};", result, left));
        let test = if op == BinaryOp::And {
            result.clone()
        } else {
            format!("!{}", result)
        };
        self.w.open(&format!("if ({})", test));
        let right = self.gen_expr(r)?;
        self.w.line(&format!("{} = {};", result, right));
        self.w.close();
        Ok(result)
    }

    fn gen_place_equality(&mut self, op: BinaryOp, l: &Expr, r: &Expr) -> Result<String> {
        let not = if op == BinaryOp::Ne { "!" } else { "" };
        let left = self.gen_address(l)?;
        let right = self.gen_address(r)?;
        if self.is_kind(l.ty()?) {
            return Ok(format!(
                "{}{}({}, {})",
                not,
                copy_helper("same", l.ty()?),
                left,
                right
            ));
        }
        let symbol = if op == BinaryOp::Eq { "==" } else { "!=" };
        let (left, right) = (
            format!("(const void*)({})", left),
            format!("(const void*)({})", right),
        );
        Ok(format!(
            "({} {} {})",
            left,
            symbol,
            other_side(&left, right, "const void*")
        ))
    }

    fn binary_of(
        &mut self,
        e: &Expr,
        op: BinaryOp,
        l: &Expr,
        r: &Expr,
        left: String,
        right: String,
    ) -> Result<String> {
        let not = if matches!(op, BinaryOp::Ne | BinaryOp::NotSimilar) {
            "!"
        } else {
            ""
        };
        if matches!(
            op,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Similar | BinaryOp::NotSimilar
        ) {
            let maybe = match (l.ty()?, r.ty()?) {
                (Type::Maybe(inner), Type::None) => Some((inner, &left)),
                (Type::None, Type::Maybe(inner)) => Some((inner, &right)),
                _ => None,
            };
            if let Some((inner, value)) = maybe {
                let empty = matches!(op, BinaryOp::Eq | BinaryOp::Similar);
                return Ok(match (is_pointer(inner), empty) {
                    (true, true) => format!("{} == NULL", value),
                    (true, false) => format!("{} != NULL", value),
                    (false, true) => format!("!{}.has", value),
                    (false, false) => format!("{}.has", value),
                });
            }
        }
        if matches!(op, BinaryOp::Eq | BinaryOp::Ne)
            && [l, r]
                .into_iter()
                .any(|side| matches!(side.kind, ExprKind::Ref(_)))
        {
            let symbol = if op == BinaryOp::Eq { "==" } else { "!=" };
            let (left, right) = (
                format!("(const void*)({})", left),
                format!("(const void*)({})", right),
            );
            return Ok(format!(
                "({} {} {})",
                left,
                symbol,
                other_side(&left, right, "const void*")
            ));
        }
        let by_address =
            |value: &str, ty: &Type| format!("({} const[1]){{ {} }}", c_type(ty), value);
        if matches!(op, BinaryOp::Eq | BinaryOp::Ne)
            && (self.is_kind(l.ty()?) || matches!(l.ty()?, Type::Slice(..)))
        {
            let ty = l.ty()?;
            return Ok(format!(
                "{}{}({}, {})",
                not,
                copy_helper("same", ty),
                by_address(&left, ty),
                by_address(&right, ty)
            ));
        }
        if matches!(l.ty()?, Type::Text(_))
            && !matches!(
                op,
                BinaryOp::Lt | BinaryOp::Gt | BinaryOp::Le | BinaryOp::Ge
            )
        {
            return Ok(format!("{}vela__rt__text_eq({}, {})", not, left, right));
        }
        if matches!(op, BinaryOp::Similar | BinaryOp::NotSimilar) {
            let ty = l.ty()?;
            let symbol = if not.is_empty() { "==" } else { "!=" };
            return Ok(match ty {
                _ if ty.is_numeric()
                    || matches!(ty, Type::Char | Type::Bool | Type::Ptr(..) | Type::Task(_)) =>
                {
                    format!(
                        "({} {} {})",
                        left,
                        symbol,
                        other_side(&left, right, &c_type(ty))
                    )
                }
                Type::Maybe(inner) if is_pointer(inner) => format!(
                    "({} {} {})",
                    left,
                    symbol,
                    other_side(&left, right, &c_type(ty))
                ),
                _ => format!(
                    "{}{}({}, {})",
                    not,
                    copy_helper("similar", ty),
                    by_address(&left, ty),
                    by_address(&right, ty)
                ),
            });
        }
        if op == BinaryOp::Add && matches!(l.ty()?, Type::Array(..)) {
            return Ok(format!(
                "{}({}, {})",
                array_concat_helper(l.ty()?, r.ty()?),
                left,
                right
            ));
        }
        if op == BinaryOp::Mul && matches!(l.ty()?, Type::Array(..)) {
            let (Type::Array(_, count_res), Type::Array(_, count_arr)) = (e.ty()?, l.ty()?) else {
                return Err(Error::internal_at(e.span, "an array repeat that is no longer one"));
            };
            let mult = count_res / count_arr;
            return Ok(format!("{}({})", array_repeat_helper(l.ty()?, mult), left));
        }
        if op == BinaryOp::Mul && matches!(r.ty()?, Type::Array(..)) {
            let (Type::Array(_, count_res), Type::Array(_, count_arr)) = (e.ty()?, r.ty()?) else {
                return Err(Error::internal_at(e.span, "an array repeat that is no longer one"));
            };
            let mult = count_res / count_arr;
            return Ok(format!("{}({})", array_repeat_helper(r.ty()?, mult), right));
        }
        if matches!(l.ty()?, Type::Text(_)) {
            let symbol = match op {
                BinaryOp::Lt => "<",
                BinaryOp::Gt => ">",
                BinaryOp::Le => "<=",
                BinaryOp::Ge => ">=",
                other => {
                    return Err(Error::internal_at(
                        e.span,
                        format!("text operator {:?}", other),
                    ));
                }
            };
            return Ok(format!(
                "vela__rt__text_order({}, {}) {} 0",
                left, right, symbol
            ));
        }
        if op == BinaryOp::Pow {
            // `math.e ** x` is `exp(x)`, which C computes more closely than `pow`.
            if matches!(&l.kind, ExprKind::Macro { name, .. } if name == crate::library::MATH_E) {
                return Ok(format!("exp((double){})", parenthesized(&right)));
            }
            if is_half_literal(r) {
                return Ok(match e.ty()? {
                    Type::Float32 => {
                        format!("vela__rt__sqrt_half_f32((float){})", parenthesized(&left))
                    }
                    _ => format!("vela__rt__sqrt_half((double){})", parenthesized(&left)),
                });
            }
            if is_two_literal(r) && matches!(e.ty()?, Type::Float | Type::Float32) {
                return Ok(match e.ty()? {
                    Type::Float32 => {
                        format!("vela__rt__sq_f32((float){})", parenthesized(&left))
                    }
                    _ => format!("vela__rt__sq((double){})", parenthesized(&left)),
                });
            }
            let at = self.location(e.span);
            return Ok(match e.ty()? {
                Type::Int => format!(
                    "vela__rt__pow({}, (int64_t){}, {})",
                    left,
                    parenthesized(&right),
                    at
                ),
                Type::Unit => format!("vela__rt__unit_pow({}, {}, {})", left, right, at),
                Type::Uint64 => format!("vela__rt__uint_pow({}, {}, {})", left, right, at),
                Type::Float32 => format!(
                    "(float)pow((double){}, (double){})",
                    parenthesized(&left),
                    parenthesized(&right)
                ),
                ty => match narrow_of(ty) {
                    Some(narrow) => format!(
                        "{}(vela__rt__pow((int64_t){}, (int64_t){}, {}), {})",
                        narrow,
                        parenthesized(&left),
                        parenthesized(&right),
                        at,
                        at
                    ),
                    None => format!(
                        "pow((double){}, (double){})",
                        parenthesized(&left),
                        parenthesized(&right)
                    ),
                },
            });
        }
        if *e.ty()? == Type::Char {
            let at = self.location(e.span);
            let helper = if op == BinaryOp::Add { "add" } else { "sub" };
            return Ok(format!(
                "vela__rt__char_of(vela__rt__{}({}, {}, {}), {})",
                helper, left, right, at, at
            ));
        }
        if let Some(narrow) = narrow_of(e.ty()?)
            && matches!(
                op,
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod
            )
        {
            let at = self.location(e.span);
            let (a, b) = (
                format!("(int64_t){}", parenthesized(&left)),
                format!("(int64_t){}", parenthesized(&right)),
            );
            let whole = match op {
                BinaryOp::Div => format!("vela__rt__div({}, {}, {})", a, b, at),
                BinaryOp::Mod => format!("vela__rt__mod({}, {}, {})", a, b, at),
                BinaryOp::Mul => format!("vela__rt__mul({}, {}, {})", a, b, at),
                BinaryOp::Add => format!("{} + {}", a, b),
                _ => format!("{} - {}", a, b),
            };
            return Ok(format!("{}({}, {})", narrow, whole, at));
        }
        if *e.ty()? == Type::Uint64 {
            let helper = match op {
                BinaryOp::Add => Some("add"),
                BinaryOp::Sub => Some("sub"),
                BinaryOp::Mul => Some("mul"),
                BinaryOp::Div => Some("div"),
                BinaryOp::Mod => Some("mod"),
                _ => None,
            };
            if let Some(helper) = helper {
                return Ok(format!(
                    "vela__rt__uint_{}({}, {}, {})",
                    helper,
                    left,
                    right,
                    self.location(e.span)
                ));
            }
        }
        if op == BinaryOp::Mod && e.ty()?.is_float() {
            return Ok(format!("vela__rt__fmod({}, {})", left, right));
        }
        // Two integer literals would be computed in C's `int`, which is often 32
        // bits: `1000000 * 1000000` must be computed in 64 bits, as Vela's `int`.
        // The checker has made sure the result fits.
        let (left, right) = match (int_constant(l), int_constant(r)) {
            (Some(left), Some(right)) if *e.ty()? == Type::Int => (left, right),
            _ => {
                if *e.ty()? == Type::Int
                    && ((op == BinaryOp::Add && self.unchecked_adds.contains(&(e as *const Expr)))
                        || (matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul)
                            && self.eval_int_range(e).is_some()))
                {
                    (format!("(int64_t)({})", left), format!("(int64_t)({})", right))
                } else if let Some(helper) = checked_int_helper(op, e, r)? {
                    return Ok(format!(
                        "vela__rt__{}({}, {}, {})",
                        helper,
                        left,
                        right,
                        self.location(e.span)
                    ));
                } else {
                    (left, right)
                }
            }
        };
        if matches!(op, BinaryOp::Shl | BinaryOp::Shr) {
            let ty = e.ty()?;
            let cty = c_type(ty);
            let (bits, signed) = match ty {
                Type::Int8 => (8, true),
                Type::Int16 => (16, true),
                Type::Int32 => (32, true),
                Type::Int => (64, true),
                Type::Unit => (8, false),
                Type::Uint16 => (16, false),
                Type::Uint32 => (32, false),
                Type::Uint64 => (64, false),
                _ => (64, true),
            };
            let dir = if op == BinaryOp::Shl { "shl" } else { "shr" };
            let sign = if signed { "signed" } else { "unsigned" };
            let r_u64 = *r.ty()? == Type::Uint64;
            let suffix = if r_u64 { "_u" } else { "" };
            let lcast = if signed { "int64_t" } else { "uint64_t" };
            let rcast = if r_u64 { "uint64_t" } else { "int64_t" };
            return Ok(format!(
                "(({})vela__rt__{}_{}{}(({})({}), ({})({}), {}, {}))",
                cty,
                dir,
                sign,
                suffix,
                lcast,
                left,
                rcast,
                right,
                bits,
                self.location(e.span)
            ));
        }
        if matches!(
            op,
            BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::BitNand
                | BinaryOp::BitNor
                | BinaryOp::BitXnor
        ) {
            let cty = c_type(e.ty()?);
            let lval = format!("(({})({}))", cty, left);
            let rval = format!("(({})({}))", cty, right);
            return Ok(match op {
                BinaryOp::BitAnd => format!("(({})({} & {}))", cty, lval, rval),
                BinaryOp::BitOr => format!("(({})({} | {}))", cty, lval, rval),
                BinaryOp::BitXor => format!("(({})({} ^ {}))", cty, lval, rval),
                BinaryOp::BitNand => format!("(({})(~({} & {})))", cty, lval, rval),
                BinaryOp::BitNor => format!("(({})(~({} | {})))", cty, lval, rval),
                _ => format!("(({})(~({} ^ {})))", cty, lval, rval),
            });
        }
        let op_s = match op {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Mod => "%",
            BinaryOp::Pow => return Err(Error::internal_at(e.span, "a power that is no function")),
            BinaryOp::Eq => "==",
            BinaryOp::Similar | BinaryOp::NotSimilar => {
                return Err(Error::internal_at(
                    e.span,
                    "a similarity that is no function",
                ));
            }
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Gt => ">",
            BinaryOp::Le => "<=",
            BinaryOp::Ge => ">=",
            BinaryOp::And => "&&",
            BinaryOp::Or => "||",
            BinaryOp::Xor => "!=",
            BinaryOp::Nand => return Ok(format!("!({} && {})", left, right)),
            BinaryOp::Nor => return Ok(format!("!({} || {})", left, right)),
            BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::BitNand
            | BinaryOp::BitNor
            | BinaryOp::BitXnor
            | BinaryOp::Shl
            | BinaryOp::Shr => unreachable!(),
        };
        let right = match op {
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Xor
            | BinaryOp::Lt
            | BinaryOp::Gt
            | BinaryOp::Le
            | BinaryOp::Ge => other_side(&left, right, &c_type(r.ty()?)),
            _ => right,
        };
        Ok(format!("{} {} {}", left, op_s, right))
    }

    fn location(&self, span: Span) -> String {
        match &self.place {
            Some(place) => format!(
                "\"{}:{} in {}\"",
                span.line,
                span.col,
                escape_c_string(place)
            ),
            None if is_lambda(&self.task) => format!("\"{}:{} in a lambda\"", span.line, span.col),
            None => format!(
                "\"{}:{} in task '{}'\"",
                span.line,
                span.col,
                escape_c_string(&self.task)
            ),
        }
    }

    fn gen_range(&mut self, e: &Expr) -> Result<(String, String, Option<String>, bool)> {
        match &e.kind {
            ExprKind::Range(a, b, Some(s), inclusive) => {
                let [av, sv, bv] = <[String; 3]>::try_from(self.gen_operands(&[a, s, b])?)
                    .map_err(|_| Error::internal_at(e.span, "a range without three parts"))?;
                Ok((av, bv, Some(sv), *inclusive))
            }
            ExprKind::Range(a, b, None, inclusive) => {
                let [av, bv] = <[String; 2]>::try_from(self.gen_operands(&[a, b])?)
                    .map_err(|_| Error::internal_at(e.span, "a range without two ends"))?;
                Ok((av, bv, None, *inclusive))
            }
            _ => Err(Error::internal_at(
                e.span,
                "each over a non-range expression",
            )),
        }
    }

    fn plan_loop_induction<'a>(
        &self,
        cond_expr: &'a Expr,
        body: &'a [Stmt],
        can_version_meta: bool,
    ) -> Option<LoopIndPlan<'a>> {
        let ExprKind::Binary(op @ (BinaryOp::Lt | BinaryOp::Le), lhs, rhs) = &cond_expr.kind else {
            return None;
        };
        let ExprKind::Var(ind_name) = &lhs.kind else {
            return None;
        };
        if lhs.ty != Some(Type::Int)
            || rhs.ty != Some(Type::Int)
            || !self.is_plain_int_range_var(ind_name)
        {
            return None;
        }
        let inclusive = *op == BinaryOp::Le;
        let bound_const = const_i64(rhs);
        let bound_var = match &rhs.kind {
            ExprKind::Var(name) if name != ind_name => Some(name.as_str()),
            _ => None,
        };
        if bound_const.is_none() && bound_var.is_none() {
            return None;
        }
        let (step_stmt, step_add_ptr, step_expr) = match body.last()? {
            stmt @ Stmt {
                kind: StmtKind::Assign(targets, values),
                ..
            } => {
                let ([Target::Place(target)], [val]) = (targets.as_slice(), values.as_slice()) else {
                    return None;
                };
                let ExprKind::Var(tname) = &target.kind else {
                    return None;
                };
                if tname != ind_name {
                    return None;
                }
                let ExprKind::Binary(BinaryOp::Add, add_l, add_r) = &val.kind else {
                    return None;
                };
                if !matches!(&add_l.kind, ExprKind::Var(v) if v == ind_name) {
                    return None;
                }
                if val.ty != Some(Type::Int) || add_r.ty != Some(Type::Int) {
                    return None;
                }
                (stmt, val as *const Expr, add_r.as_ref())
            }
            _ => return None,
        };
        let step_const = const_i64(step_expr);
        let step_var = match &step_expr.kind {
            ExprKind::Var(name) if name != ind_name => Some(name.as_str()),
            _ => None,
        };
        if step_const.is_none() && step_var.is_none() {
            return None;
        }
        let step_stmt_ptr = step_stmt as *const Stmt;
        if stmts_rebind(body, ind_name)
            || stmts_mutate_var_except(body, ind_name, Some(step_stmt_ptr))
        {
            return None;
        }
        if let Some(bv) = bound_var
            && (stmts_rebind(body, bv) || stmts_mutate_var_except(body, bv, None))
        {
            return None;
        }
        if let Some(sv) = step_var
            && (stmts_rebind(body, sv) || stmts_mutate_var_except(body, sv, None))
        {
            return None;
        }
        if !self.in_fast_fallback && can_version_meta && self.active_events.is_empty() {
            let mut hazards = HashSet::new();
            if collect_loop_hazards(body, &mut hazards) {
                let bound_ok = bound_var.is_none_or(|bv| self.is_plain_local(bv, &hazards));
                let step_ok = step_var.is_none_or(|sv| self.is_plain_local(sv, &hazards));
                let step_const_ok = step_const.is_none_or(|s| s > 0);
                if bound_ok && step_ok && step_const_ok {
                    let ind_c = c_ident(ind_name);
                    let mut guards = Vec::new();
                    let mut seen_guards = HashSet::new();
                    let mut indices = Vec::new();
                    collect_loop_ind_indices(
                        self,
                        ind_name,
                        &ind_c,
                        &hazards,
                        body,
                        &mut guards,
                        &mut seen_guards,
                        &mut indices,
                    );
                    if !indices.is_empty() {
                        return Some(LoopIndPlan::Versioned {
                            ind_name: ind_name.clone(),
                            inclusive,
                            bound_expr: rhs.as_ref(),
                            step_expr,
                            step_add_ptr,
                            guards,
                            indices,
                        });
                    }
                }
            }
        }
        if let (Some(b), Some(s)) = (bound_const, step_const)
            && s > 0
        {
            let max_ind = if inclusive {
                Some(b)
            } else {
                b.checked_sub(1)
            };
            if max_ind.and_then(|m| m.checked_add(s)).is_some() {
                return Some(LoopIndPlan::UncheckedStep { step_add_ptr });
            }
        }
        None
    }

    fn is_fast_range(&self, range: &Expr) -> bool {
        matches!(
            &range.kind,
            ExprKind::Range(a, b, None, _)
                if a.ty == Some(Type::Int) && b.ty == Some(Type::Int)
        )
    }

    fn eval_int_range_with(
        &self,
        e: &Expr,
        extra: Option<(&str, (i64, i64))>,
    ) -> Option<(i64, i64)> {
        match &e.kind {
            ExprKind::IntLit(n) => Some((*n, *n)),
            ExprKind::Macro { value, .. } => self.eval_int_range_with(value, extra),
            ExprKind::Unary(UnaryOp::Neg, inner) => {
                let (lo, hi) = self.eval_int_range_with(inner, extra)?;
                Some((hi.checked_neg()?, lo.checked_neg()?))
            }
            ExprKind::Var(name) if e.ty == Some(Type::Int) => {
                if let Some((extra_name, range)) = extra
                    && name == extra_name
                {
                    return Some(range);
                }
                self.int_ranges.get(name).copied()
            }
            ExprKind::Binary(BinaryOp::Add, l, r) if e.ty == Some(Type::Int) => {
                let (a0, a1) = self.eval_int_range_with(l, extra)?;
                let (b0, b1) = self.eval_int_range_with(r, extra)?;
                Some((a0.checked_add(b0)?, a1.checked_add(b1)?))
            }
            ExprKind::Binary(BinaryOp::Sub, l, r) if e.ty == Some(Type::Int) => {
                let (a0, a1) = self.eval_int_range_with(l, extra)?;
                let (b0, b1) = self.eval_int_range_with(r, extra)?;
                Some((a0.checked_sub(b1)?, a1.checked_sub(b0)?))
            }
            ExprKind::Binary(BinaryOp::Mul, l, r) if e.ty == Some(Type::Int) => {
                let (a0, a1) = self.eval_int_range_with(l, extra)?;
                let (b0, b1) = self.eval_int_range_with(r, extra)?;
                let corners = [
                    a0.checked_mul(b0)?,
                    a0.checked_mul(b1)?,
                    a1.checked_mul(b0)?,
                    a1.checked_mul(b1)?,
                ];
                let lo = *corners.iter().min()?;
                let hi = *corners.iter().max()?;
                Some((lo, hi))
            }
            _ => None,
        }
    }

    fn eval_int_range(&self, e: &Expr) -> Option<(i64, i64)> {
        self.eval_int_range_with(e, None)
    }

    fn is_plain_int_range_var(&self, name: &str) -> bool {
        name != SHOWN
            && !self.global_vars.contains(name)
            && !self.escaped_locals.contains(name)
            && !self.renames.contains_key(name)
            && !self.pointers.contains(name)
            && !self.hidden.contains(name)
            && !self.safe_vars.contains(name)
            && !self.safe_shared.contains(name)
    }

    fn each_int_range(&self, raw_name: &str, range: &Expr, body: &[Stmt]) -> Option<(i64, i64)> {
        if !self.is_plain_int_range_var(raw_name) || stmts_rebind(body, raw_name) {
            return None;
        }
        let ExprKind::Range(from, to, None, inclusive) = &range.kind else {
            return None;
        };
        if from.ty != Some(Type::Int) || to.ty != Some(Type::Int) {
            return None;
        }
        let (a_lo, _) = self.eval_int_range(from)?;
        let (_, b_hi) = self.eval_int_range(to)?;
        let hi = if *inclusive {
            b_hi
        } else {
            b_hi.checked_sub(1)?
        };
        (a_lo <= hi).then_some((a_lo, hi))
    }

    fn push_int_range(&mut self, raw_name: &str, range: Option<(i64, i64)>) -> Option<Option<(i64, i64)>> {
        let range = range?;
        Some(self.int_ranges.insert(raw_name.to_string(), range))
    }

    fn pop_int_range(&mut self, raw_name: &str, saved: Option<Option<(i64, i64)>>) {
        let Some(prev) = saved else {
            return;
        };
        match prev {
            Some(range) => {
                self.int_ranges.insert(raw_name.to_string(), range);
            }
            None => {
                self.int_ranges.remove(raw_name);
            }
        }
    }

    fn is_plain_local(&self, name: &str, hazards: &HashSet<String>) -> bool {
        name != SHOWN
            && !hazards.contains(name)
            && !self.global_vars.contains(name)
            && !self.escaped_locals.contains(name)
            && !self.renames.contains_key(name)
            && !self.pointers.contains(name)
            && !self.hidden.contains(name)
            && !self.safe_vars.contains(name)
            && !self.safe_shared.contains(name)
    }

    fn is_const_array_base(&self, name: &str) -> bool {
        name != SHOWN
            && !self.global_vars.contains(name)
            && !self.renames.contains_key(name)
            && !self.safe_vars.contains(name)
            && !self.safe_shared.contains(name)
    }

    fn plan_fast_each(
        &self,
        raw_loop_var: &str,
        loop_var_c: &str,
        loop_range: Option<(i64, i64)>,
        body: &[Stmt],
    ) -> Option<FastLoopPlan> {
        let mut hazards = HashSet::new();
        if !collect_loop_hazards(body, &mut hazards) {
            return None;
        }
        // `loop_var_c` is already C-mangled; recover the raw variable name check
        // via matching `c_ident(name) == loop_var_c` when collecting index forms.
        let mut guards = Vec::new();
        let mut seen_guards = HashSet::new();
        let mut indices = Vec::new();
        let mut collector = FastIndexCollector {
            cg: self,
            raw_loop_var,
            loop_var_c,
            loop_range,
            hazards: &hazards,
            guards: &mut guards,
            seen_guards: &mut seen_guards,
            indices: &mut indices,
        };
        collector.block(body);
        if indices.is_empty() {
            return None;
        }
        Some(FastLoopPlan { guards, indices })
    }
}

struct FastIndexCollector<'a> {
    cg: &'a Generator,
    raw_loop_var: &'a str,
    loop_var_c: &'a str,
    loop_range: Option<(i64, i64)>,
    hazards: &'a HashSet<String>,
    guards: &'a mut Vec<FastGuardKey>,
    seen_guards: &'a mut HashSet<FastGuardKey>,
    indices: &'a mut Vec<(*const Expr, FastIndex)>,
}

impl FastIndexCollector<'_> {
    fn is_loop_var(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var(name) => {
                c_ident(name) == self.loop_var_c
                    && e.ty == Some(Type::Int)
                    && self.cg.is_plain_local(name, self.hazards)
            }
            _ => false,
        }
    }

    fn offset_of(&self, e: &Expr) -> Option<FastOffset> {
        match &e.kind {
            ExprKind::Macro { value, .. } => self.offset_of(value),
            ExprKind::IntLit(n) => Some(FastOffset::Const(*n)),
            ExprKind::Unary(UnaryOp::Neg, inner) => match &inner.kind {
                ExprKind::IntLit(n) => n.checked_neg().map(FastOffset::Const),
                _ => None,
            },
            ExprKind::Var(name)
                if e.ty == Some(Type::Int)
                    && c_ident(name) != self.loop_var_c
                    && self.cg.is_plain_local(name, self.hazards) =>
            {
                Some(FastOffset::Var(name.clone()))
            }
            _ => None,
        }
    }

    fn index_kind(&self, index: &Expr) -> Option<(FastIndexKind, String)> {
        if self.is_loop_var(index) {
            return Some((FastIndexKind::Direct, self.loop_var_c.to_string()));
        }
        match &index.kind {
            ExprKind::Binary(BinaryOp::Add, l, r) => {
                if self.is_loop_var(r)
                    && let Some(off) = self.offset_of(l)
                {
                    let expr = format!("{} + {}", off.to_c(), self.loop_var_c);
                    return Some((FastIndexKind::Add(off), expr));
                }
                if self.is_loop_var(l)
                    && let Some(off) = self.offset_of(r)
                {
                    let expr = format!("{} + {}", off.to_c(), self.loop_var_c);
                    return Some((FastIndexKind::Add(off), expr));
                }
                None
            }
            ExprKind::Binary(BinaryOp::Sub, l, r) => {
                if self.is_loop_var(r)
                    && let Some(off) = self.offset_of(l)
                {
                    let expr = format!("{} - {}", off.to_c(), self.loop_var_c);
                    return Some((FastIndexKind::SubFrom(off), expr));
                }
                if self.is_loop_var(l)
                    && let Some(off) = self.offset_of(r)
                {
                    let expr = format!("{} - {}", self.loop_var_c, off.to_c());
                    return Some((FastIndexKind::Sub(off), expr));
                }
                None
            }
            _ => None,
        }
    }

    fn try_record(&mut self, e: &Expr) {
        if self.cg.fast_indices.contains_key(&(e as *const Expr)) {
            return;
        }
        let ExprKind::Index(base, index) = &e.kind else {
            return;
        };
        if matches!(index.kind, ExprKind::Range(..)) || index.ty != Some(Type::Int) {
            return;
        }
        let ExprKind::Var(base_name) = &base.kind else {
            return;
        };
        let (is_array, array_len, elem_c_ty) = match &base.ty {
            Some(Type::Slice(elem, _)) => {
                if !self.cg.is_plain_local(base_name, self.hazards) {
                    return;
                }
                (false, None, Some(c_type(elem)))
            }
            Some(Type::Array(_, count)) if *count <= i64::MAX as u64 => {
                if !self.cg.is_const_array_base(base_name) {
                    return;
                }
                let extra = self.loop_range.map(|r| (self.raw_loop_var, r));
                if self
                    .cg
                    .eval_int_range_with(index, extra)
                    .is_some_and(|(lo, hi)| lo >= 0 && (hi as u64) < *count)
                {
                    return;
                }
                (true, Some(*count), None)
            }
            _ => return,
        };
        let Some((kind, index_expr)) = self.index_kind(index) else {
            return;
        };
        let key = FastGuardKey {
            base: base_name.clone(),
            array_len,
            kind,
        };
        if self.seen_guards.insert(key.clone()) {
            self.guards.push(key);
        }
        self.indices.push((
            e as *const Expr,
            FastIndex {
                base: base_name.clone(),
                is_array,
                elem_c_ty,
                items_alias: None,
                index_expr,
            },
        ));
    }

    fn block(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.stmt(stmt);
        }
    }

    fn target(&mut self, target: &Target) {
        match target {
            Target::Discard(_) => {}
            Target::Place(expr) => self.expr(expr),
            Target::Tuple(parts, _) => {
                for part in parts {
                    self.target(part);
                }
            }
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Expr(e) => self.expr(e),
            StmtKind::Binding { init, .. } => {
                for value in init {
                    self.expr(value);
                }
            }
            StmtKind::Assign(targets, values) => {
                // Match `Assign` arm line 5560: skip recording `lhs` when
                // RHS has a prelude or side effects on a slice element store.
                let skip_lhs = matches!((targets.as_slice(), values.as_slice()), ([Target::Place(lhs)], [rhs])
                    if (has_prelude(rhs) || !changes_nothing(rhs))
                        && matches!(&lhs.kind, ExprKind::Index(base, _) if matches!(base.ty, Some(Type::Slice(..))))
                        && !matches!(
                            &rhs.kind,
                            ExprKind::Binary(_, read, by)
                                if read.span == lhs.span
                                    && matches!(read.kind, ExprKind::Index(..))
                                    && changes_nothing(by)
                                    && !has_prelude(by)
                        ));
                if !skip_lhs {
                    for target in targets {
                        self.target(target);
                    }
                }
                for value in values {
                    self.expr(value);
                }
            }
            StmtKind::Step { target, value, .. } => {
                self.expr(target);
                self.expr(value);
            }
            StmtKind::When(arms, else_b) => {
                for arm in arms {
                    for part in arm.cond.parts() {
                        self.expr(&part.value);
                    }
                    self.block(&arm.body);
                }
                if let Some(else_b) = else_b {
                    self.block(else_b);
                }
            }
            StmtKind::Loop(cond, body, finally) => {
                for part in cond.parts() {
                    self.expr(&part.value);
                }
                self.block(body);
                if let Some(finally) = finally {
                    self.block(finally);
                }
            }
            StmtKind::Parted(parted) => {
                self.block(&parted.start);
                if let Some(cond) = &parted.cond {
                    for part in cond.parts() {
                        self.expr(&part.value);
                    }
                }
                self.block(&parted.step);
                self.block(&parted.body);
                if let Some(finally) = &parted.finally {
                    self.block(finally);
                }
            }
            StmtKind::Block(body) => self.block(body),
            StmtKind::Each(_, _, range, body, finally) => {
                self.expr(range);
                self.block(body);
                if let Some(finally) = finally {
                    self.block(finally);
                }
            }
            StmtKind::Match(subject, cases) => {
                self.expr(subject);
                for case in cases {
                    self.block(&case.body);
                }
            }
            StmtKind::Assert {
                condition, message, ..
            } => {
                self.expr(condition);
                if let Some(message) = message {
                    self.expr(message);
                }
            }
            StmtKind::Select(_)
            | StmtKind::Turns(_)
            | StmtKind::Named(..)
            | StmtKind::Break(..)
            | StmtKind::Continue(_)
            | StmtKind::Event(_)
            | StmtKind::Send(_)
            | StmtKind::SetResults(..)
            | StmtKind::Region { .. } => {}
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Index(base, index) => {
                self.try_record(e);
                self.expr(base);
                self.expr(index);
            }
            ExprKind::Ref(_) => {
                // Do not optimize an index directly under `&` (handled by `gen_address`).
            }
            ExprKind::IntLit(_)
            | ExprKind::FloatLit(_)
            | ExprKind::CharLit(_)
            | ExprKind::BoolLit(_)
            | ExprKind::TextLit(_)
            | ExprKind::NoneLit
            | ExprKind::Macro { .. }
            | ExprKind::Var(_)
            | ExprKind::TaskValue(_)
            | ExprKind::RegionAfter(_)
            | ExprKind::TypeOf(_)
            | ExprKind::Shared { .. }
            | ExprKind::Closure { .. } => {}
            ExprKind::Spread(inner)
            | ExprKind::Field(inner, _)
            | ExprKind::Unary(_, inner)
            | ExprKind::Deref(inner)
            | ExprKind::Own(inner)
            | ExprKind::ChanRecv(inner)
            | ExprKind::Doing(inner)
            | ExprKind::Fail(inner)
            | ExprKind::Wrap(inner)
            | ExprKind::Widen(inner)
            | ExprKind::Pipe(inner)
            | ExprKind::Piped(inner)
            | ExprKind::Try(inner) => self.expr(inner),
            ExprKind::Kept { value, .. } => self.expr(value),
            ExprKind::Lookup(a, b)
            | ExprKind::ChanSend(a, b)
            | ExprKind::Binary(_, a, b)
            | ExprKind::ErrPipe {
                value: a, step: b, ..
            }
            | ExprKind::Repeat { value: a, count: b } => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Range(a, b, step, _) => {
                self.expr(a);
                self.expr(b);
                if let Some(step) = step {
                    self.expr(step);
                }
            }
            ExprKind::Array(items) | ExprKind::Tuple(items) => {
                for item in items {
                    self.expr(item);
                }
            }
            ExprKind::Pairs(pairs) => {
                for (k, v) in pairs {
                    self.expr(k);
                    self.expr(v);
                }
            }
            ExprKind::Invoke { callee, args } => {
                self.expr(callee);
                for arg in args {
                    self.expr(arg);
                }
            }
            ExprKind::Call { args, .. }
            | ExprKind::Spawn { args, .. }
            | ExprKind::Construct { args, .. } => {
                for arg in args {
                    self.expr(arg);
                }
            }
            ExprKind::New { value, .. } | ExprKind::Shortcut { value, .. } => self.expr(value),
            ExprKind::MapOp { map, key, .. } => {
                self.expr(map);
                if let Some(key) = key {
                    self.expr(key);
                }
            }
            ExprKind::StructInit { fields, .. } => {
                for field in fields {
                    self.expr(&field.value);
                }
            }
            ExprKind::Scan { args, .. } | ExprKind::Join { parts: args, .. } => {
                for arg in args {
                    self.expr(arg);
                }
            }
            ExprKind::ToText { value, .. }
            | ExprKind::ToJson { value, .. }
            | ExprKind::Copy { value, .. } => self.expr(value),
            ExprKind::MethodCall { value, args, .. } => {
                self.expr(value);
                for arg in args {
                    self.expr(arg);
                }
            }
            ExprKind::SafeBlock(_)
            | ExprKind::PlanB { .. }
            | ExprKind::Choice(_)
            | ExprKind::LoopValue(_)
            | ExprKind::Edit { .. } => {}
        }
    }
}

fn root_var(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Var(name) => Some(name.as_str()),
        ExprKind::Field(base, _)
        | ExprKind::Index(base, _)
        | ExprKind::Ref(base)
        | ExprKind::Deref(base)
        | ExprKind::Own(base)
        | ExprKind::Spread(base) => root_var(base),
        _ => None,
    }
}

fn direct_arg_var(arg: &Expr) -> Option<&str> {
    match &arg.kind {
        ExprKind::Var(name) => Some(name.as_str()),
        ExprKind::Own(inner) | ExprKind::Spread(inner) => direct_arg_var(inner),
        _ => None,
    }
}

fn collect_escaped_locals(stmts: &[Stmt]) -> HashSet<String> {
    let mut escaped = HashSet::new();
    collect_escaped_stmts(stmts, &mut escaped);
    escaped
}

fn collect_escaped_stmts(stmts: &[Stmt], escaped: &mut HashSet<String>) {
    for stmt in stmts {
        collect_escaped_stmt(stmt, escaped);
    }
}

fn collect_escaped_target(target: &Target, escaped: &mut HashSet<String>) {
    match target {
        Target::Discard(_) => {}
        Target::Place(expr) => collect_escaped_expr(expr, escaped),
        Target::Tuple(parts, _) => {
            for part in parts {
                collect_escaped_target(part, escaped);
            }
        }
    }
}

fn collect_escaped_cond(cond: &Condition, escaped: &mut HashSet<String>) {
    for part in cond.parts() {
        collect_escaped_expr(&part.value, escaped);
    }
}

fn collect_escaped_stmt(stmt: &Stmt, escaped: &mut HashSet<String>) {
    match &stmt.kind {
        StmtKind::Expr(e) => collect_escaped_expr(e, escaped),
        StmtKind::Binding {
            reference, init, ..
        } => {
            for value in init {
                if *reference
                    && let Some(name) = root_var(value)
                {
                    escaped.insert(name.to_string());
                }
                collect_escaped_expr(value, escaped);
            }
        }
        StmtKind::Assign(targets, values) => {
            for target in targets {
                collect_escaped_target(target, escaped);
            }
            for value in values {
                collect_escaped_expr(value, escaped);
            }
        }
        StmtKind::Step { target, value, .. } => {
            collect_escaped_expr(target, escaped);
            collect_escaped_expr(value, escaped);
        }
        StmtKind::When(arms, else_b) => {
            for arm in arms {
                collect_escaped_cond(&arm.cond, escaped);
                collect_escaped_stmts(&arm.body, escaped);
            }
            if let Some(else_b) = else_b {
                collect_escaped_stmts(else_b, escaped);
            }
        }
        StmtKind::Loop(cond, body, finally) => {
            collect_escaped_cond(cond, escaped);
            collect_escaped_stmts(body, escaped);
            if let Some(finally) = finally {
                collect_escaped_stmts(finally, escaped);
            }
        }
        StmtKind::Parted(parted) => {
            collect_escaped_stmts(&parted.start, escaped);
            if let Some(cond) = &parted.cond {
                collect_escaped_cond(cond, escaped);
            }
            collect_escaped_stmts(&parted.step, escaped);
            collect_escaped_stmts(&parted.body, escaped);
            if let Some(finally) = &parted.finally {
                collect_escaped_stmts(finally, escaped);
            }
        }
        StmtKind::Block(body) => collect_escaped_stmts(body, escaped),
        StmtKind::Each(_, _, range, body, finally) => {
            if let ExprKind::Ref(inner) = &range.kind {
                collect_escaped_expr(inner, escaped);
            } else {
                collect_escaped_expr(range, escaped);
            }
            collect_escaped_stmts(body, escaped);
            if let Some(finally) = finally {
                collect_escaped_stmts(finally, escaped);
            }
        }
        StmtKind::Named(_, inner) => collect_escaped_stmt(inner, escaped),
        StmtKind::Break(_, value) => {
            if let Some(value) = value {
                collect_escaped_expr(value, escaped);
            }
        }
        StmtKind::Continue(_) | StmtKind::Region { .. } => {}
        StmtKind::Turns(blocks) => {
            for block in blocks {
                collect_escaped_stmts(block, escaped);
            }
        }
        StmtKind::Match(subject, cases) => {
            collect_escaped_expr(subject, escaped);
            for case in cases {
                collect_escaped_stmts(&case.body, escaped);
            }
        }
        StmtKind::Select(sel) => {
            for arm in &sel.arms {
                match &arm.kind {
                    SelectArmKind::Recv { chan, .. }
                    | SelectArmKind::RecvNone { chan } => {
                        collect_escaped_expr(chan, escaped);
                    }
                    SelectArmKind::Send { value, chan } => {
                        collect_escaped_expr(value, escaped);
                        collect_escaped_expr(chan, escaped);
                    }
                    SelectArmKind::After { ms } => {
                        collect_escaped_expr(ms, escaped);
                    }
                }
                collect_escaped_stmts(&arm.body, escaped);
            }
            if let Some(otherwise) = &sel.otherwise {
                collect_escaped_stmts(otherwise, escaped);
            }
        }
        StmtKind::Event(ev) => {
            for (name, _, _) in &ev.captures {
                escaped.insert(name.clone());
            }
            if let Some(cond) = &ev.cond {
                collect_escaped_cond(cond, escaped);
            }
            collect_escaped_stmts(&ev.body, escaped);
        }
        StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
            for value in values {
                collect_escaped_expr(value, escaped);
            }
        }
        StmtKind::Assert {
            condition, message, ..
        } => {
            collect_escaped_expr(condition, escaped);
            if let Some(message) = message {
                collect_escaped_expr(message, escaped);
            }
        }
    }
}

fn collect_escaped_expr(e: &Expr, escaped: &mut HashSet<String>) {
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Var(_)
        | ExprKind::TaskValue(_)
        | ExprKind::Shared { .. }
        | ExprKind::TypeOf(_)
        | ExprKind::RegionAfter(_) => {}
        ExprKind::Closure { places, .. } => {
            for place in places {
                if place.passing.is_ref() {
                    escaped.insert(place.name.clone());
                }
            }
        }
        ExprKind::Macro { value, .. }
        | ExprKind::Kept { value, .. }
        | ExprKind::New { value, .. }
        | ExprKind::Shortcut { value, .. }
        | ExprKind::ToText { value, .. }
        | ExprKind::ToJson { value, .. }
        | ExprKind::Copy { value, .. } => collect_escaped_expr(value, escaped),
        ExprKind::Ref(inner) => {
            if let Some(name) = root_var(inner) {
                escaped.insert(name.to_string());
            }
            collect_escaped_expr(inner, escaped);
        }
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Doing(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner) => collect_escaped_expr(inner, escaped),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            collect_escaped_expr(a, escaped);
            collect_escaped_expr(b, escaped);
        }
        ExprKind::Range(a, b, step, _) => {
            collect_escaped_expr(a, escaped);
            collect_escaped_expr(b, escaped);
            if let Some(step) = step {
                collect_escaped_expr(step, escaped);
            }
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => {
            for item in items {
                collect_escaped_expr(item, escaped);
            }
        }
        ExprKind::Pairs(pairs) => {
            for (k, v) in pairs {
                collect_escaped_expr(k, escaped);
                collect_escaped_expr(v, escaped);
            }
        }
        ExprKind::Invoke { callee, args } => {
            collect_escaped_expr(callee, escaped);
            for arg in args {
                collect_escaped_expr(arg, escaped);
            }
        }
        ExprKind::Call { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. }
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. } => {
            for arg in args {
                collect_escaped_expr(arg, escaped);
            }
        }
        ExprKind::MethodCall { value, args, .. } => {
            collect_escaped_expr(value, escaped);
            for arg in args {
                collect_escaped_expr(arg, escaped);
            }
        }
        ExprKind::Edit { items, args, .. } => {
            collect_escaped_expr(items, escaped);
            for arg in args {
                collect_escaped_expr(arg, escaped);
            }
        }
        ExprKind::MapOp { map, key, .. } => {
            collect_escaped_expr(map, escaped);
            if let Some(key) = key {
                collect_escaped_expr(key, escaped);
            }
        }
        ExprKind::StructInit { fields, .. } => {
            for field in fields {
                collect_escaped_expr(&field.value, escaped);
            }
        }
        ExprKind::SafeBlock(sb) => {
            if let SafeTier::Explicit(targets) = &sb.tier {
                for target in targets {
                    collect_escaped_expr(&target.place, escaped);
                }
            }
            if let Some(timeout) = &sb.timeout_ms {
                collect_escaped_expr(timeout, escaped);
            }
            collect_escaped_stmts(&sb.body, escaped);
        }
        ExprKind::PlanB { value, body, .. } => {
            collect_escaped_expr(value, escaped);
            collect_escaped_stmts(body, escaped);
        }
        ExprKind::Choice(stmt) => collect_escaped_stmt(stmt, escaped),
        ExprKind::LoopValue(vl) => collect_escaped_stmt(&vl.stmt, escaped),
    }
}

fn collect_loop_hazards(stmts: &[Stmt], hazards: &mut HashSet<String>) -> bool {
    for stmt in stmts {
        if !collect_stmt_hazards(stmt, hazards) {
            return false;
        }
    }
    true
}

fn collect_names_bindings(names: &Names, hazards: &mut HashSet<String>) {
    if names.parts.is_empty() {
        hazards.insert(names.name.clone());
    } else {
        for part in &names.parts {
            collect_names_bindings(part, hazards);
        }
    }
}

fn collect_pattern_bindings(pat: &Pattern, hazards: &mut HashSet<String>) {
    match &pat.kind {
        PatternKind::Value(names)
        | PatternKind::Fail(names)
        | PatternKind::Tuple(names) => collect_names_bindings(names, hazards),
        PatternKind::Variant { binds, .. } => {
            for names in binds {
                collect_names_bindings(names, hazards);
            }
        }
        PatternKind::Typed { form, .. } => match form {
            TypedForm::Only => {}
            TypedForm::Named(names) | TypedForm::Value(names) => {
                collect_names_bindings(names, hazards);
            }
        },
        PatternKind::None | PatternKind::Any => {}
    }
}

fn collect_target_hazards(target: &Target, hazards: &mut HashSet<String>) -> bool {
    match target {
        Target::Discard(_) => true,
        Target::Tuple(parts, _) => parts.iter().all(|part| collect_target_hazards(part, hazards)),
        Target::Place(expr) => {
            // Assigning `xs[i] = ...` mutates an element, not the slice header `xs`.
            // Assigning `xs = ...` or `s.items = ...` mutates the binding directly.
            if let ExprKind::Var(name) = &expr.kind {
                hazards.insert(name.clone());
            } else if let ExprKind::Field(base, _) = &expr.kind
                && let Some(name) = root_var(base)
            {
                hazards.insert(name.to_string());
            }
            collect_expr_hazards(expr, hazards)
        }
    }
}

fn collect_stmt_hazards(stmt: &Stmt, hazards: &mut HashSet<String>) -> bool {
    match &stmt.kind {
        StmtKind::Expr(e) => collect_expr_hazards(e, hazards),
        StmtKind::Binding {
            names, safe, init, ..
        } => {
            if *safe {
                return false;
            }
            for bound in names {
                for leaf in bound.leaves() {
                    hazards.insert(leaf.name.clone());
                }
            }
            init.iter().all(|e| collect_expr_hazards(e, hazards))
        }
        StmtKind::Assign(targets, values) => {
            targets.iter().all(|t| collect_target_hazards(t, hazards))
                && values.iter().all(|e| collect_expr_hazards(e, hazards))
        }
        StmtKind::Step { target, value, .. } => {
            if let ExprKind::Var(name) = &target.kind {
                hazards.insert(name.clone());
            } else if let ExprKind::Field(base, _) = &target.kind
                && let Some(name) = root_var(base)
            {
                hazards.insert(name.to_string());
            }
            collect_expr_hazards(target, hazards) && collect_expr_hazards(value, hazards)
        }
        StmtKind::When(arms, else_b) => {
            for arm in arms {
                for part in arm.cond.parts() {
                    if let Some(pat) = &part.pattern {
                        collect_pattern_bindings(pat, hazards);
                    }
                    if !collect_expr_hazards(&part.value, hazards) {
                        return false;
                    }
                }
                if !collect_loop_hazards(&arm.body, hazards) {
                    return false;
                }
            }
            else_b
                .as_deref()
                .is_none_or(|b| collect_loop_hazards(b, hazards))
        }
        StmtKind::Loop(cond, body, finally) => {
            for part in cond.parts() {
                if let Some(pat) = &part.pattern {
                    collect_pattern_bindings(pat, hazards);
                }
                if !collect_expr_hazards(&part.value, hazards) {
                    return false;
                }
            }
            collect_loop_hazards(body, hazards)
                && finally
                    .as_deref()
                    .is_none_or(|b| collect_loop_hazards(b, hazards))
        }
        StmtKind::Parted(parted) => {
            if !collect_loop_hazards(&parted.start, hazards) {
                return false;
            }
            if let Some(cond) = &parted.cond {
                for part in cond.parts() {
                    if let Some(pat) = &part.pattern {
                        collect_pattern_bindings(pat, hazards);
                    }
                    if !collect_expr_hazards(&part.value, hazards) {
                        return false;
                    }
                }
            }
            collect_loop_hazards(&parted.step, hazards)
                && collect_loop_hazards(&parted.body, hazards)
                && parted
                    .finally
                    .as_deref()
                    .is_none_or(|b| collect_loop_hazards(b, hazards))
        }
        StmtKind::Block(body) => collect_loop_hazards(body, hazards),
        StmtKind::Each(name, second, range, body, finally) => {
            hazards.insert(name.clone());
            if let Some((sec, _)) = second {
                hazards.insert(sec.clone());
            }
            collect_expr_hazards(range, hazards)
                && collect_loop_hazards(body, hazards)
                && finally
                    .as_deref()
                    .is_none_or(|b| collect_loop_hazards(b, hazards))
        }
        StmtKind::Match(subject, cases) => {
            if !collect_expr_hazards(subject, hazards) {
                return false;
            }
            for case in cases {
                collect_pattern_bindings(&case.pattern, hazards);
                if !collect_loop_hazards(&case.body, hazards) {
                    return false;
                }
            }
            true
        }
        StmtKind::Assert {
            condition, message, ..
        } => {
            collect_expr_hazards(condition, hazards)
                && message
                    .as_ref()
                    .is_none_or(|m| collect_expr_hazards(m, hazards))
        }
        // Keep dual-loop emission simple and side-effect exact: reject loops
        // with jumps, returns, regions, events, select, or named/turns forms.
        StmtKind::Select(_)
        | StmtKind::Turns(_)
        | StmtKind::Named(..)
        | StmtKind::Break(..)
        | StmtKind::Continue(_)
        | StmtKind::Event(_)
        | StmtKind::Send(_)
        | StmtKind::SetResults(..)
        | StmtKind::Region { .. } => false,
    }
}

fn collect_expr_hazards(e: &Expr, hazards: &mut HashSet<String>) -> bool {
    match &e.kind {
        ExprKind::Ref(inner) => {
            if let Some(name) = root_var(inner) {
                hazards.insert(name.to_string());
            }
            collect_expr_hazards(inner, hazards)
        }
        ExprKind::SafeBlock(_) | ExprKind::Doing(_) | ExprKind::Closure { .. } => false,
        ExprKind::Call { args, .. }
        | ExprKind::Invoke { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. } => {
            // Conservatively treat any variable passed directly to a call as
            // potentially mutated (e.g. implicit slice receivers).
            for arg in args {
                if let Some(name) = direct_arg_var(arg) {
                    hazards.insert(name.to_string());
                }
                if !collect_expr_hazards(arg, hazards) {
                    return false;
                }
            }
            match &e.kind {
                ExprKind::Invoke { callee, .. } => collect_expr_hazards(callee, hazards),
                _ => true,
            }
        }
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Var(_)
        | ExprKind::TaskValue(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::TypeOf(_)
        | ExprKind::Shared { .. } => true,
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner) => collect_expr_hazards(inner, hazards),
        ExprKind::Kept { value, .. } => collect_expr_hazards(value, hazards),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            collect_expr_hazards(a, hazards) && collect_expr_hazards(b, hazards)
        }
        ExprKind::Range(a, b, step, _) => {
            collect_expr_hazards(a, hazards)
                && collect_expr_hazards(b, hazards)
                && step.as_deref().is_none_or(|s| collect_expr_hazards(s, hazards))
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => {
            items.iter().all(|i| collect_expr_hazards(i, hazards))
        }
        ExprKind::Pairs(pairs) => pairs
            .iter()
            .all(|(k, v)| collect_expr_hazards(k, hazards) && collect_expr_hazards(v, hazards)),
        ExprKind::New { value, .. } | ExprKind::Shortcut { value, .. } => {
            collect_expr_hazards(value, hazards)
        }
        ExprKind::MapOp { map, key, .. } => {
            collect_expr_hazards(map, hazards)
                && key.as_deref().is_none_or(|k| collect_expr_hazards(k, hazards))
        }
        ExprKind::StructInit { fields, .. } => fields
            .iter()
            .all(|field| collect_expr_hazards(&field.value, hazards)),
        ExprKind::Scan { args, .. } | ExprKind::Join { parts: args, .. } => {
            args.iter().all(|a| collect_expr_hazards(a, hazards))
        }
        ExprKind::ToText { value, .. }
        | ExprKind::ToJson { value, .. }
        | ExprKind::Copy { value, .. } => collect_expr_hazards(value, hazards),
        ExprKind::MethodCall { value, args, .. } => {
            // Conservatively treat a method receiver and direct var args as
            // potentially mutated (e.g. `xs.add(...)`).
            if let Some(name) = root_var(value) {
                hazards.insert(name.to_string());
            }
            for arg in args {
                if let Some(name) = direct_arg_var(arg) {
                    hazards.insert(name.to_string());
                }
                if !collect_expr_hazards(arg, hazards) {
                    return false;
                }
            }
            collect_expr_hazards(value, hazards)
        }
        ExprKind::PlanB { .. }
        | ExprKind::Choice(_)
        | ExprKind::LoopValue(_)
        | ExprKind::Edit { .. } => false,
    }
}

/// The right side of a comparison, `right`, of C type `c_ty`: as it is, or,
/// when it is written as the left side is (`x == x`), as a compound literal
/// of it. A value compared with itself is a question Vela may ask (a float
/// that isn't a number is unequal to itself), and C's warning about a
/// comparison that is always true doesn't read through a compound literal.
fn other_side(left: &str, right: String, c_ty: &str) -> String {
    if left == right {
        format!("({}){{ {} }}", c_ty, right)
    } else {
        right
    }
}

fn const_i64(e: &Expr) -> Option<i64> {
    match &e.kind {
        ExprKind::IntLit(n) => Some(*n),
        ExprKind::Macro { value, .. } => const_i64(value),
        ExprKind::Unary(UnaryOp::Neg, inner) => const_i64(inner).and_then(i64::checked_neg),
        _ => None,
    }
}

fn stmts_mutate_var_except(
    stmts: &[Stmt],
    target: &str,
    skip: Option<*const Stmt>,
) -> bool {
    stmts.iter().any(|stmt| {
        if skip == Some(stmt as *const Stmt) {
            return false;
        }
        match &stmt.kind {
            StmtKind::Assign(targets, values) => {
                targets.iter().any(|t| target_mutates_var(t, target))
                    || values.iter().any(|e| expr_mutates_or_escapes_var(e, target))
            }
            StmtKind::Step {
                target: place,
                value,
                ..
            } => {
                matches!(&place.kind, ExprKind::Var(n) if n == target)
                    || expr_mutates_or_escapes_var(place, target)
                    || expr_mutates_or_escapes_var(value, target)
            }
            StmtKind::Expr(e) => expr_mutates_or_escapes_var(e, target),
            StmtKind::Binding { init, .. } => {
                init.iter().any(|e| expr_mutates_or_escapes_var(e, target))
            }
            StmtKind::When(arms, else_b) => {
                arms.iter().any(|arm| {
                    arm.cond
                        .parts()
                        .any(|p| expr_mutates_or_escapes_var(&p.value, target))
                        || stmts_mutate_var_except(&arm.body, target, None)
                }) || else_b
                    .as_deref()
                    .is_some_and(|b| stmts_mutate_var_except(b, target, None))
            }
            StmtKind::Loop(cond, body, finally) => {
                cond.parts()
                    .any(|p| expr_mutates_or_escapes_var(&p.value, target))
                    || stmts_mutate_var_except(body, target, None)
                    || finally
                        .as_deref()
                        .is_some_and(|f| stmts_mutate_var_except(f, target, None))
            }
            StmtKind::Parted(parted) => {
                stmts_mutate_var_except(&parted.start, target, None)
                    || parted.cond.as_ref().is_some_and(|c| {
                        c.parts()
                            .any(|p| expr_mutates_or_escapes_var(&p.value, target))
                    })
                    || stmts_mutate_var_except(&parted.step, target, None)
                    || stmts_mutate_var_except(&parted.body, target, None)
                    || parted
                        .finally
                        .as_deref()
                        .is_some_and(|f| stmts_mutate_var_except(f, target, None))
            }
            StmtKind::Each(_, _, range, body, finally) => {
                expr_mutates_or_escapes_var(range, target)
                    || stmts_mutate_var_except(body, target, None)
                    || finally
                        .as_deref()
                        .is_some_and(|f| stmts_mutate_var_except(f, target, None))
            }
            StmtKind::Block(body) => stmts_mutate_var_except(body, target, None),
            StmtKind::Named(_, inner) => {
                stmts_mutate_var_except(std::slice::from_ref(inner), target, None)
            }
            StmtKind::Turns(blocks) => blocks
                .iter()
                .any(|b| stmts_mutate_var_except(b, target, None)),
            StmtKind::Match(subject, cases) => {
                expr_mutates_or_escapes_var(subject, target)
                    || cases
                        .iter()
                        .any(|c| stmts_mutate_var_except(&c.body, target, None))
            }
            StmtKind::Assert {
                condition, message, ..
            } => {
                expr_mutates_or_escapes_var(condition, target)
                    || message
                        .as_ref()
                        .is_some_and(|m| expr_mutates_or_escapes_var(m, target))
            }
            StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
                values.iter().any(|e| expr_mutates_or_escapes_var(e, target))
            }
            StmtKind::Break(_, value) => value
                .as_deref()
                .is_some_and(|e| expr_mutates_or_escapes_var(e, target)),
            StmtKind::Continue(_) | StmtKind::Region { .. } => false,
            StmtKind::Select(_) | StmtKind::Event(_) => true,
        }
    })
}

fn target_mutates_var(t: &Target, target: &str) -> bool {
    match t {
        Target::Discard(_) => false,
        Target::Tuple(parts, _) => parts.iter().any(|p| target_mutates_var(p, target)),
        Target::Place(e) => {
            matches!(&e.kind, ExprKind::Var(n) if n == target)
                || expr_mutates_or_escapes_var(e, target)
        }
    }
}

fn expr_mutates_or_escapes_var(e: &Expr, target: &str) -> bool {
    match &e.kind {
        ExprKind::Ref(inner) => {
            root_var(inner) == Some(target) || expr_mutates_or_escapes_var(inner, target)
        }
        ExprKind::Closure { places, .. } => {
            places.iter().any(|p| p.name == target && p.passing.is_ref())
        }
        ExprKind::SafeBlock(_)
        | ExprKind::Doing(_)
        | ExprKind::PlanB { .. }
        | ExprKind::Choice(_)
        | ExprKind::LoopValue(_)
        | ExprKind::Edit { .. } => true,
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Var(_)
        | ExprKind::TaskValue(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::TypeOf(_)
        | ExprKind::Shared { .. } => false,
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner)
        | ExprKind::Kept { value: inner, .. }
        | ExprKind::New { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. }
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. }
        | ExprKind::Copy { value: inner, .. } => expr_mutates_or_escapes_var(inner, target),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            expr_mutates_or_escapes_var(a, target) || expr_mutates_or_escapes_var(b, target)
        }
        ExprKind::Range(a, b, step, _) => {
            expr_mutates_or_escapes_var(a, target)
                || expr_mutates_or_escapes_var(b, target)
                || step
                    .as_deref()
                    .is_some_and(|s| expr_mutates_or_escapes_var(s, target))
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => items
            .iter()
            .any(|i| expr_mutates_or_escapes_var(i, target)),
        ExprKind::Pairs(pairs) => pairs.iter().any(|(k, v)| {
            expr_mutates_or_escapes_var(k, target) || expr_mutates_or_escapes_var(v, target)
        }),
        ExprKind::Invoke { callee, args } => {
            expr_mutates_or_escapes_var(callee, target)
                || args
                    .iter()
                    .any(|a| expr_mutates_or_escapes_var(a, target))
        }
        ExprKind::Call { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. }
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. } => args
            .iter()
            .any(|a| expr_mutates_or_escapes_var(a, target)),
        ExprKind::MapOp { map, key, .. } => {
            expr_mutates_or_escapes_var(map, target)
                || key
                    .as_deref()
                    .is_some_and(|k| expr_mutates_or_escapes_var(k, target))
        }
        ExprKind::StructInit { fields, .. } => fields
            .iter()
            .any(|f| expr_mutates_or_escapes_var(&f.value, target)),
        ExprKind::MethodCall { value, args, .. } => {
            expr_mutates_or_escapes_var(value, target)
                || args
                    .iter()
                    .any(|a| expr_mutates_or_escapes_var(a, target))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_loop_ind_indices(
    cg: &Generator,
    ind_name: &str,
    ind_c: &str,
    hazards: &HashSet<String>,
    stmts: &[Stmt],
    guards: &mut Vec<(String, Option<u64>)>,
    seen_guards: &mut HashSet<(String, Option<u64>)>,
    indices: &mut Vec<(*const Expr, FastIndex)>,
) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Expr(e) => {
                collect_ind_expr(cg, ind_name, ind_c, hazards, e, guards, seen_guards, indices);
            }
            StmtKind::Binding { init, .. } => {
                for v in init {
                    collect_ind_expr(cg, ind_name, ind_c, hazards, v, guards, seen_guards, indices);
                }
            }
            StmtKind::Assign(targets, values) => {
                let skip_lhs = matches!((targets.as_slice(), values.as_slice()), ([Target::Place(lhs)], [rhs])
                    if (has_prelude(rhs) || !changes_nothing(rhs))
                        && matches!(&lhs.kind, ExprKind::Index(base, _) if matches!(base.ty, Some(Type::Slice(..))))
                        && !matches!(
                            &rhs.kind,
                            ExprKind::Binary(_, read, by)
                                if read.span == lhs.span
                                    && matches!(read.kind, ExprKind::Index(..))
                                    && changes_nothing(by)
                                    && !has_prelude(by)
                        ));
                if !skip_lhs {
                    for t in targets {
                        collect_ind_target(cg, ind_name, ind_c, hazards, t, guards, seen_guards, indices);
                    }
                }
                for v in values {
                    collect_ind_expr(cg, ind_name, ind_c, hazards, v, guards, seen_guards, indices);
                }
            }
            StmtKind::When(arms, else_b) => {
                for arm in arms {
                    for p in arm.cond.parts() {
                        collect_ind_expr(
                            cg,
                            ind_name,
                            ind_c,
                            hazards,
                            &p.value,
                            guards,
                            seen_guards,
                            indices,
                        );
                    }
                    collect_loop_ind_indices(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        &arm.body,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
                if let Some(eb) = else_b {
                    collect_loop_ind_indices(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        eb,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
            }
            StmtKind::Block(body) => {
                collect_loop_ind_indices(
                    cg,
                    ind_name,
                    ind_c,
                    hazards,
                    body,
                    guards,
                    seen_guards,
                    indices,
                );
            }
            StmtKind::Loop(cond, body, finally) => {
                for p in cond.parts() {
                    collect_ind_expr(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        &p.value,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
                collect_loop_ind_indices(
                    cg,
                    ind_name,
                    ind_c,
                    hazards,
                    body,
                    guards,
                    seen_guards,
                    indices,
                );
                if let Some(f) = finally {
                    collect_loop_ind_indices(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        f,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
            }
            StmtKind::Each(_, _, range, body, finally) => {
                collect_ind_expr(cg, ind_name, ind_c, hazards, range, guards, seen_guards, indices);
                collect_loop_ind_indices(
                    cg,
                    ind_name,
                    ind_c,
                    hazards,
                    body,
                    guards,
                    seen_guards,
                    indices,
                );
                if let Some(f) = finally {
                    collect_loop_ind_indices(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        f,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
            }
            StmtKind::Match(subject, cases) => {
                collect_ind_expr(cg, ind_name, ind_c, hazards, subject, guards, seen_guards, indices);
                for case in cases {
                    collect_loop_ind_indices(
                        cg,
                        ind_name,
                        ind_c,
                        hazards,
                        &case.body,
                        guards,
                        seen_guards,
                        indices,
                    );
                }
            }
            StmtKind::Assert {
                condition, message, ..
            } => {
                collect_ind_expr(cg, ind_name, ind_c, hazards, condition, guards, seen_guards, indices);
                if let Some(m) = message {
                    collect_ind_expr(cg, ind_name, ind_c, hazards, m, guards, seen_guards, indices);
                }
            }
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_ind_target(
    cg: &Generator,
    ind_name: &str,
    ind_c: &str,
    hazards: &HashSet<String>,
    t: &Target,
    guards: &mut Vec<(String, Option<u64>)>,
    seen_guards: &mut HashSet<(String, Option<u64>)>,
    indices: &mut Vec<(*const Expr, FastIndex)>,
) {
    match t {
        Target::Discard(_) => {}
        Target::Tuple(parts, _) => {
            for p in parts {
                collect_ind_target(cg, ind_name, ind_c, hazards, p, guards, seen_guards, indices);
            }
        }
        Target::Place(e) => {
            collect_ind_expr(cg, ind_name, ind_c, hazards, e, guards, seen_guards, indices);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_ind_expr(
    cg: &Generator,
    ind_name: &str,
    ind_c: &str,
    hazards: &HashSet<String>,
    e: &Expr,
    guards: &mut Vec<(String, Option<u64>)>,
    seen_guards: &mut HashSet<(String, Option<u64>)>,
    indices: &mut Vec<(*const Expr, FastIndex)>,
) {
    match &e.kind {
        ExprKind::Index(base, idx) => {
            if !cg.fast_indices.contains_key(&(e as *const Expr))
                && !matches!(idx.kind, ExprKind::Range(..))
                && matches!(&idx.kind, ExprKind::Var(name) if name == ind_name)
                && idx.ty == Some(Type::Int)
                && let ExprKind::Var(base_name) = &base.kind
            {
                let info = match &base.ty {
                    Some(Type::Slice(elem, _)) if cg.is_plain_local(base_name, hazards) => {
                        Some((false, None, Some(c_type(elem))))
                    }
                    Some(Type::Array(_, count))
                        if *count <= i64::MAX as u64 && cg.is_const_array_base(base_name) =>
                    {
                        Some((true, Some(*count), None))
                    }
                    _ => None,
                };
                if let Some((is_array, array_len, elem_c_ty)) = info {
                    let key = (base_name.clone(), array_len);
                    if seen_guards.insert(key.clone()) {
                        guards.push(key);
                    }
                    indices.push((
                        e as *const Expr,
                        FastIndex {
                            base: base_name.clone(),
                            is_array,
                            elem_c_ty,
                            items_alias: None,
                            index_expr: ind_c.to_string(),
                        },
                    ));
                }
            }
            collect_ind_expr(cg, ind_name, ind_c, hazards, base, guards, seen_guards, indices);
            collect_ind_expr(cg, ind_name, ind_c, hazards, idx, guards, seen_guards, indices);
        }
        ExprKind::Ref(_) => {}
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Doing(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner)
        | ExprKind::Kept { value: inner, .. }
        | ExprKind::New { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. }
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. }
        | ExprKind::Copy { value: inner, .. } => {
            collect_ind_expr(cg, ind_name, ind_c, hazards, inner, guards, seen_guards, indices);
        }
        ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            collect_ind_expr(cg, ind_name, ind_c, hazards, a, guards, seen_guards, indices);
            collect_ind_expr(cg, ind_name, ind_c, hazards, b, guards, seen_guards, indices);
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => {
            for item in items {
                collect_ind_expr(cg, ind_name, ind_c, hazards, item, guards, seen_guards, indices);
            }
        }
        ExprKind::Invoke { callee, args } => {
            collect_ind_expr(cg, ind_name, ind_c, hazards, callee, guards, seen_guards, indices);
            for arg in args {
                collect_ind_expr(cg, ind_name, ind_c, hazards, arg, guards, seen_guards, indices);
            }
        }
        ExprKind::Call { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. }
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. } => {
            for arg in args {
                collect_ind_expr(cg, ind_name, ind_c, hazards, arg, guards, seen_guards, indices);
            }
        }
        ExprKind::MethodCall { value, args, .. } => {
            collect_ind_expr(cg, ind_name, ind_c, hazards, value, guards, seen_guards, indices);
            for arg in args {
                collect_ind_expr(cg, ind_name, ind_c, hazards, arg, guards, seen_guards, indices);
            }
        }
        ExprKind::StructInit { fields, .. } => {
            for f in fields {
                collect_ind_expr(cg, ind_name, ind_c, hazards, &f.value, guards, seen_guards, indices);
            }
        }
        _ => {}
    }
}

fn expr_same_place(a: &Expr, b: &Expr) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::Var(x), ExprKind::Var(y)) => x == y,
        (ExprKind::IntLit(x), ExprKind::IntLit(y)) => x == y,
        (ExprKind::Macro { name: x, .. }, ExprKind::Macro { name: y, .. }) => x == y,
        (ExprKind::Field(ax, af), ExprKind::Field(bx, bf)) => {
            af == bf && expr_same_place(ax, bx)
        }
        (ExprKind::Index(ax, ai), ExprKind::Index(bx, bi)) => {
            expr_same_place(ax, bx) && expr_same_place(ai, bi)
        }
        (ExprKind::Unary(ao, ax), ExprKind::Unary(bo, bx)) => {
            ao == bo && expr_same_place(ax, bx)
        }
        (ExprKind::Binary(ao, al, ar), ExprKind::Binary(bo, bl, br)) => {
            ao == bo && expr_same_place(al, bl) && expr_same_place(ar, br)
        }
        _ => false,
    }
}

fn is_fresh_slice_init(e: &Expr) -> bool {
    matches!(
        &e.kind,
        ExprKind::New { ty, value, .. }
            if matches!(ty.as_ref(), Type::Slice(elem, _) if !matches!(elem.as_ref(), Type::Safe(_)))
                && matches!(value.kind, ExprKind::Array(_) | ExprKind::Repeat { .. })
    )
}

fn collect_fresh_unique_slices(stmts: &[Stmt]) -> HashSet<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut candidates: HashSet<String> = HashSet::new();
    let mut disqualified: HashSet<String> = HashSet::new();
    scan_fresh_slices_stmts(stmts, &mut counts, &mut candidates, &mut disqualified);
    candidates
        .into_iter()
        .filter(|name| counts.get(name) == Some(&1) && !disqualified.contains(name))
        .collect()
}

fn scan_fresh_slices_stmts(
    stmts: &[Stmt],
    counts: &mut HashMap<String, usize>,
    candidates: &mut HashSet<String>,
    disqualified: &mut HashSet<String>,
) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Binding {
                names,
                reference,
                safe,
                init,
                ..
            } => {
                for bound in names {
                    for leaf in bound.leaves() {
                        *counts.entry(leaf.name.clone()).or_insert(0) += 1;
                    }
                }
                if !*reference
                    && !*safe
                    && let ([bound], [rhs]) = (names.as_slice(), init.as_slice())
                    && bound.parts.is_empty()
                    && bound.name != DISCARD
                    && is_fresh_slice_init(rhs)
                {
                    candidates.insert(bound.name.clone());
                }
                for value in init {
                    if *reference
                        && let Some(name) = root_var(value)
                    {
                        disqualified.insert(name.to_string());
                    }
                    scan_fresh_slices_expr(value, counts, disqualified);
                }
            }
            StmtKind::Assign(targets, values) => {
                for target in targets {
                    scan_fresh_slices_target(target, counts, disqualified);
                }
                for value in values {
                    scan_fresh_slices_expr(value, counts, disqualified);
                }
            }
            StmtKind::Step { target, value, .. } => {
                scan_fresh_slices_place(target, counts, disqualified);
                scan_fresh_slices_expr(value, counts, disqualified);
            }
            StmtKind::Expr(e) => scan_fresh_slices_expr(e, counts, disqualified),
            StmtKind::When(arms, else_b) => {
                for arm in arms {
                    for part in arm.cond.parts() {
                        if let Some(pat) = &part.pattern {
                            let mut binds = HashSet::new();
                            collect_pattern_bindings(pat, &mut binds);
                            for b in binds {
                                *counts.entry(b).or_insert(0) += 1;
                            }
                        }
                        scan_fresh_slices_expr(&part.value, counts, disqualified);
                    }
                    scan_fresh_slices_stmts(&arm.body, counts, candidates, disqualified);
                }
                if let Some(else_b) = else_b {
                    scan_fresh_slices_stmts(else_b, counts, candidates, disqualified);
                }
            }
            StmtKind::Loop(cond, body, finally) => {
                for part in cond.parts() {
                    if let Some(pat) = &part.pattern {
                        let mut binds = HashSet::new();
                        collect_pattern_bindings(pat, &mut binds);
                        for b in binds {
                            *counts.entry(b).or_insert(0) += 1;
                        }
                    }
                    scan_fresh_slices_expr(&part.value, counts, disqualified);
                }
                scan_fresh_slices_stmts(body, counts, candidates, disqualified);
                if let Some(finally) = finally {
                    scan_fresh_slices_stmts(finally, counts, candidates, disqualified);
                }
            }
            StmtKind::Parted(parted) => {
                scan_fresh_slices_stmts(&parted.start, counts, candidates, disqualified);
                if let Some(cond) = &parted.cond {
                    for part in cond.parts() {
                        if let Some(pat) = &part.pattern {
                            let mut binds = HashSet::new();
                            collect_pattern_bindings(pat, &mut binds);
                            for b in binds {
                                *counts.entry(b).or_insert(0) += 1;
                            }
                        }
                        scan_fresh_slices_expr(&part.value, counts, disqualified);
                    }
                }
                scan_fresh_slices_stmts(&parted.step, counts, candidates, disqualified);
                scan_fresh_slices_stmts(&parted.body, counts, candidates, disqualified);
                if let Some(finally) = &parted.finally {
                    scan_fresh_slices_stmts(finally, counts, candidates, disqualified);
                }
            }
            StmtKind::Each(name, second, range, body, finally) => {
                *counts.entry(name.clone()).or_insert(0) += 1;
                if let Some((sec, _)) = second {
                    *counts.entry(sec.clone()).or_insert(0) += 1;
                }
                scan_fresh_slices_expr(range, counts, disqualified);
                scan_fresh_slices_stmts(body, counts, candidates, disqualified);
                if let Some(finally) = finally {
                    scan_fresh_slices_stmts(finally, counts, candidates, disqualified);
                }
            }
            StmtKind::Block(body) => {
                scan_fresh_slices_stmts(body, counts, candidates, disqualified);
            }
            StmtKind::Named(_, inner) => {
                scan_fresh_slices_stmts(std::slice::from_ref(inner), counts, candidates, disqualified);
            }
            StmtKind::Turns(blocks) => {
                for block in blocks {
                    scan_fresh_slices_stmts(block, counts, candidates, disqualified);
                }
            }
            StmtKind::Match(subject, cases) => {
                scan_fresh_slices_expr(subject, counts, disqualified);
                for case in cases {
                    let mut binds = HashSet::new();
                    collect_pattern_bindings(&case.pattern, &mut binds);
                    for b in binds {
                        *counts.entry(b).or_insert(0) += 1;
                    }
                    scan_fresh_slices_stmts(&case.body, counts, candidates, disqualified);
                }
            }
            StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
                for value in values {
                    scan_fresh_slices_expr(value, counts, disqualified);
                }
            }
            StmtKind::Break(_, value) => {
                if let Some(value) = value {
                    scan_fresh_slices_expr(value, counts, disqualified);
                }
            }
            StmtKind::Assert {
                condition, message, ..
            } => {
                scan_fresh_slices_expr(condition, counts, disqualified);
                if let Some(message) = message {
                    scan_fresh_slices_expr(message, counts, disqualified);
                }
            }
            StmtKind::Select(sel) => {
                for arm in &sel.arms {
                    match &arm.kind {
                        SelectArmKind::Recv { name, chan, .. } => {
                            *counts.entry(name.clone()).or_insert(0) += 1;
                            scan_fresh_slices_expr(chan, counts, disqualified);
                        }
                        SelectArmKind::RecvNone { chan } => {
                            scan_fresh_slices_expr(chan, counts, disqualified);
                        }
                        SelectArmKind::Send { value, chan } => {
                            scan_fresh_slices_expr(value, counts, disqualified);
                            scan_fresh_slices_expr(chan, counts, disqualified);
                        }
                        SelectArmKind::After { ms } => {
                            scan_fresh_slices_expr(ms, counts, disqualified);
                        }
                    }
                    scan_fresh_slices_stmts(&arm.body, counts, candidates, disqualified);
                }
                if let Some(otherwise) = &sel.otherwise {
                    scan_fresh_slices_stmts(otherwise, counts, candidates, disqualified);
                }
            }
            StmtKind::Event(ev) => {
                for (name, _, _) in &ev.captures {
                    disqualified.insert(name.clone());
                }
                if let Some(cond) = &ev.cond {
                    for part in cond.parts() {
                        scan_fresh_slices_expr(&part.value, counts, disqualified);
                    }
                }
                scan_fresh_slices_stmts(&ev.body, counts, candidates, disqualified);
            }
            StmtKind::Continue(_) | StmtKind::Region { .. } => {}
        }
    }
}

fn scan_fresh_slices_target(
    target: &Target,
    counts: &mut HashMap<String, usize>,
    disqualified: &mut HashSet<String>,
) {
    match target {
        Target::Discard(_) => {}
        Target::Tuple(parts, _) => {
            for part in parts {
                scan_fresh_slices_target(part, counts, disqualified);
            }
        }
        Target::Place(expr) => scan_fresh_slices_place(expr, counts, disqualified),
    }
}

fn scan_fresh_slices_place(
    expr: &Expr,
    counts: &mut HashMap<String, usize>,
    disqualified: &mut HashSet<String>,
) {
    match &expr.kind {
        ExprKind::Index(base, idx)
            if matches!(&base.kind, ExprKind::Var(_))
                && !matches!(idx.kind, ExprKind::Range(..)) =>
        {
            scan_fresh_slices_expr(idx, counts, disqualified);
        }
        _ => scan_fresh_slices_expr(expr, counts, disqualified),
    }
}

fn scan_fresh_slices_expr(
    e: &Expr,
    counts: &mut HashMap<String, usize>,
    disqualified: &mut HashSet<String>,
) {
    match &e.kind {
        ExprKind::Var(name) => {
            disqualified.insert(name.clone());
        }
        ExprKind::Index(base, idx)
            if matches!(&base.kind, ExprKind::Var(_))
                && !matches!(idx.kind, ExprKind::Range(..)) =>
        {
            scan_fresh_slices_expr(idx, counts, disqualified);
        }
        ExprKind::Field(base, field)
            if matches!(&base.kind, ExprKind::Var(_)) && field == "len" => {}
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::TaskValue(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::TypeOf(_)
        | ExprKind::Shared { .. } => {}
        ExprKind::Closure { places, .. } => {
            for place in places {
                disqualified.insert(place.name.clone());
            }
        }
        ExprKind::Ref(inner) => {
            if let Some(name) = root_var(inner) {
                disqualified.insert(name.to_string());
            }
            scan_fresh_slices_expr(inner, counts, disqualified);
        }
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Doing(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner)
        | ExprKind::Kept { value: inner, .. }
        | ExprKind::New { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. }
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. }
        | ExprKind::Copy { value: inner, .. } => scan_fresh_slices_expr(inner, counts, disqualified),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            scan_fresh_slices_expr(a, counts, disqualified);
            scan_fresh_slices_expr(b, counts, disqualified);
        }
        ExprKind::Range(a, b, step, _) => {
            scan_fresh_slices_expr(a, counts, disqualified);
            scan_fresh_slices_expr(b, counts, disqualified);
            if let Some(step) = step {
                scan_fresh_slices_expr(step, counts, disqualified);
            }
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => {
            for item in items {
                scan_fresh_slices_expr(item, counts, disqualified);
            }
        }
        ExprKind::Pairs(pairs) => {
            for (k, v) in pairs {
                scan_fresh_slices_expr(k, counts, disqualified);
                scan_fresh_slices_expr(v, counts, disqualified);
            }
        }
        ExprKind::Invoke { callee, args } => {
            scan_fresh_slices_expr(callee, counts, disqualified);
            for arg in args {
                scan_fresh_slices_expr(arg, counts, disqualified);
            }
        }
        ExprKind::Call { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. }
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. } => {
            for arg in args {
                scan_fresh_slices_expr(arg, counts, disqualified);
            }
        }
        ExprKind::MapOp { map, key, .. } => {
            scan_fresh_slices_expr(map, counts, disqualified);
            if let Some(key) = key {
                scan_fresh_slices_expr(key, counts, disqualified);
            }
        }
        ExprKind::StructInit { fields, .. } => {
            for field in fields {
                scan_fresh_slices_expr(&field.value, counts, disqualified);
            }
        }
        ExprKind::MethodCall { value, args, .. } => {
            scan_fresh_slices_expr(value, counts, disqualified);
            for arg in args {
                scan_fresh_slices_expr(arg, counts, disqualified);
            }
        }
        ExprKind::SafeBlock(sb) => {
            if let SafeTier::Explicit(targets) = &sb.tier {
                for target in targets {
                    if let Some((name, _)) = &target.name {
                        *counts.entry(name.clone()).or_insert(0) += 1;
                    }
                    if let Some(name) = root_var(&target.place) {
                        disqualified.insert(name.to_string());
                    }
                    scan_fresh_slices_expr(&target.place, counts, disqualified);
                }
            }
            if let Some(timeout) = &sb.timeout_ms {
                scan_fresh_slices_expr(timeout, counts, disqualified);
            }
            let mut dummy_cands = HashSet::new();
            scan_fresh_slices_stmts(&sb.body, counts, &mut dummy_cands, disqualified);
        }
        ExprKind::PlanB { value, body, .. } => {
            scan_fresh_slices_expr(value, counts, disqualified);
            let mut dummy_cands = HashSet::new();
            scan_fresh_slices_stmts(body, counts, &mut dummy_cands, disqualified);
        }
        ExprKind::Choice(choice) => {
            let mut dummy_cands = HashSet::new();
            scan_fresh_slices_stmts(
                std::slice::from_ref(choice),
                counts,
                &mut dummy_cands,
                disqualified,
            );
        }
        ExprKind::LoopValue(vl) => {
            let mut dummy_cands = HashSet::new();
            scan_fresh_slices_stmts(
                std::slice::from_ref(&vl.stmt),
                counts,
                &mut dummy_cands,
                disqualified,
            );
        }
        ExprKind::Edit { items, args, .. } => {
            scan_fresh_slices_expr(items, counts, disqualified);
            for arg in args {
                scan_fresh_slices_expr(arg, counts, disqualified);
            }
        }
    }
}

fn stmts_use_slice_non_fast(stmts: &[Stmt], target: &str, fast: &HashSet<*const Expr>) -> bool {
    stmts.iter().any(|stmt| match &stmt.kind {
        StmtKind::Expr(e) => expr_uses_slice_non_fast(e, target, fast),
        StmtKind::Binding { init, .. } => init
            .iter()
            .any(|e| expr_uses_slice_non_fast(e, target, fast)),
        StmtKind::Assign(targets, values) => {
            targets.iter().any(|t| target_uses_slice_non_fast(t, target, fast))
                || values
                    .iter()
                    .any(|e| expr_uses_slice_non_fast(e, target, fast))
        }
        StmtKind::Step {
            target: place,
            value,
            ..
        } => {
            expr_uses_slice_non_fast(place, target, fast)
                || expr_uses_slice_non_fast(value, target, fast)
        }
        StmtKind::When(arms, else_b) => {
            arms.iter().any(|arm| {
                arm.cond
                    .parts()
                    .any(|p| expr_uses_slice_non_fast(&p.value, target, fast))
                    || stmts_use_slice_non_fast(&arm.body, target, fast)
            }) || else_b
                .as_deref()
                .is_some_and(|b| stmts_use_slice_non_fast(b, target, fast))
        }
        StmtKind::Loop(cond, body, finally) => {
            cond.parts()
                .any(|p| expr_uses_slice_non_fast(&p.value, target, fast))
                || stmts_use_slice_non_fast(body, target, fast)
                || finally
                    .as_deref()
                    .is_some_and(|f| stmts_use_slice_non_fast(f, target, fast))
        }
        StmtKind::Parted(parted) => {
            stmts_use_slice_non_fast(&parted.start, target, fast)
                || parted.cond.as_ref().is_some_and(|c| {
                    c.parts()
                        .any(|p| expr_uses_slice_non_fast(&p.value, target, fast))
                })
                || stmts_use_slice_non_fast(&parted.step, target, fast)
                || stmts_use_slice_non_fast(&parted.body, target, fast)
                || parted
                    .finally
                    .as_deref()
                    .is_some_and(|f| stmts_use_slice_non_fast(f, target, fast))
        }
        StmtKind::Block(body) => stmts_use_slice_non_fast(body, target, fast),
        StmtKind::Each(_, _, range, body, finally) => {
            expr_uses_slice_non_fast(range, target, fast)
                || stmts_use_slice_non_fast(body, target, fast)
                || finally
                    .as_deref()
                    .is_some_and(|f| stmts_use_slice_non_fast(f, target, fast))
        }
        StmtKind::Match(subject, cases) => {
            expr_uses_slice_non_fast(subject, target, fast)
                || cases
                    .iter()
                    .any(|case| stmts_use_slice_non_fast(&case.body, target, fast))
        }
        StmtKind::Assert {
            condition, message, ..
        } => {
            expr_uses_slice_non_fast(condition, target, fast)
                || message
                    .as_ref()
                    .is_some_and(|m| expr_uses_slice_non_fast(m, target, fast))
        }
        _ => true,
    })
}

fn target_uses_slice_non_fast(
    t: &Target,
    target: &str,
    fast: &HashSet<*const Expr>,
) -> bool {
    match t {
        Target::Discard(_) => false,
        Target::Tuple(parts, _) => parts
            .iter()
            .any(|p| target_uses_slice_non_fast(p, target, fast)),
        Target::Place(e) => expr_uses_slice_non_fast(e, target, fast),
    }
}

fn expr_uses_slice_non_fast(e: &Expr, target: &str, fast: &HashSet<*const Expr>) -> bool {
    match &e.kind {
        ExprKind::Index(base, idx) => {
            if fast.contains(&(e as *const Expr)) {
                expr_uses_slice_non_fast(idx, target, fast)
            } else {
                expr_uses_slice_non_fast(base, target, fast)
                    || expr_uses_slice_non_fast(idx, target, fast)
            }
        }
        ExprKind::Var(name) => name == target,
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::TaskValue(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::TypeOf(_)
        | ExprKind::Shared { .. } => false,
        ExprKind::Spread(inner)
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::Deref(inner)
        | ExprKind::Ref(inner)
        | ExprKind::Own(inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Doing(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner)
        | ExprKind::Kept { value: inner, .. }
        | ExprKind::New { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. }
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. }
        | ExprKind::Copy { value: inner, .. } => expr_uses_slice_non_fast(inner, target, fast),
        ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::ErrPipe {
            value: a, step: b, ..
        }
        | ExprKind::Repeat { value: a, count: b } => {
            expr_uses_slice_non_fast(a, target, fast) || expr_uses_slice_non_fast(b, target, fast)
        }
        ExprKind::Range(a, b, step, _) => {
            expr_uses_slice_non_fast(a, target, fast)
                || expr_uses_slice_non_fast(b, target, fast)
                || step
                    .as_deref()
                    .is_some_and(|s| expr_uses_slice_non_fast(s, target, fast))
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => items
            .iter()
            .any(|i| expr_uses_slice_non_fast(i, target, fast)),
        ExprKind::Pairs(pairs) => pairs.iter().any(|(k, v)| {
            expr_uses_slice_non_fast(k, target, fast) || expr_uses_slice_non_fast(v, target, fast)
        }),
        ExprKind::Invoke { callee, args } => {
            expr_uses_slice_non_fast(callee, target, fast)
                || args
                    .iter()
                    .any(|a| expr_uses_slice_non_fast(a, target, fast))
        }
        ExprKind::Call { args, .. }
        | ExprKind::Spawn { args, .. }
        | ExprKind::Construct { args, .. }
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. } => args
            .iter()
            .any(|a| expr_uses_slice_non_fast(a, target, fast)),
        ExprKind::MapOp { map, key, .. } => {
            expr_uses_slice_non_fast(map, target, fast)
                || key
                    .as_deref()
                    .is_some_and(|k| expr_uses_slice_non_fast(k, target, fast))
        }
        ExprKind::StructInit { fields, .. } => fields
            .iter()
            .any(|f| expr_uses_slice_non_fast(&f.value, target, fast)),
        ExprKind::MethodCall { value, args, .. } => {
            expr_uses_slice_non_fast(value, target, fast)
                || args
                    .iter()
                    .any(|a| expr_uses_slice_non_fast(a, target, fast))
        }
        _ => true,
    }
}

fn bound_rebinds(names: &[Bound], target: &str) -> bool {
    names
        .iter()
        .any(|b| b.leaves().iter().any(|leaf| leaf.name == target))
}

fn names_rebind(names: &Names, target: &str) -> bool {
    if names.parts.is_empty() {
        names.name == target
    } else {
        names.parts.iter().any(|part| names_rebind(part, target))
    }
}

fn pattern_rebinds(pat: &Pattern, target: &str) -> bool {
    match &pat.kind {
        PatternKind::Value(names) | PatternKind::Fail(names) | PatternKind::Tuple(names) => {
            names_rebind(names, target)
        }
        PatternKind::Variant { binds, .. } => binds.iter().any(|n| names_rebind(n, target)),
        PatternKind::Typed { form, .. } => match form {
            TypedForm::Only => false,
            TypedForm::Named(names) | TypedForm::Value(names) => names_rebind(names, target),
        },
        PatternKind::None | PatternKind::Any => false,
    }
}

fn stmts_rebind(stmts: &[Stmt], target: &str) -> bool {
    stmts.iter().any(|stmt| match &stmt.kind {
        StmtKind::Binding { names, .. } => bound_rebinds(names, target),
        StmtKind::Each(name, second, _, body, finally) => {
            name == target
                || second.as_ref().is_some_and(|(sec, _)| sec == target)
                || stmts_rebind(body, target)
                || finally.as_deref().is_some_and(|f| stmts_rebind(f, target))
        }
        StmtKind::When(arms, else_b) => {
            arms.iter().any(|arm| {
                arm.cond
                    .parts()
                    .any(|p| p.pattern.as_ref().is_some_and(|pat| pattern_rebinds(pat, target)))
                    || stmts_rebind(&arm.body, target)
            }) || else_b.as_deref().is_some_and(|b| stmts_rebind(b, target))
        }
        StmtKind::Loop(cond, body, finally) => {
            cond.parts()
                .any(|p| p.pattern.as_ref().is_some_and(|pat| pattern_rebinds(pat, target)))
                || stmts_rebind(body, target)
                || finally.as_deref().is_some_and(|f| stmts_rebind(f, target))
        }
        StmtKind::Parted(parted) => {
            stmts_rebind(&parted.start, target)
                || parted.cond.as_ref().is_some_and(|c| {
                    c.parts()
                        .any(|p| p.pattern.as_ref().is_some_and(|pat| pattern_rebinds(pat, target)))
                })
                || stmts_rebind(&parted.step, target)
                || stmts_rebind(&parted.body, target)
                || parted
                    .finally
                    .as_deref()
                    .is_some_and(|f| stmts_rebind(f, target))
        }
        StmtKind::Block(body) => stmts_rebind(body, target),
        StmtKind::Named(_, inner) => stmts_rebind(std::slice::from_ref(inner), target),
        StmtKind::Turns(blocks) => blocks.iter().any(|b| stmts_rebind(b, target)),
        StmtKind::Match(_, cases) => cases
            .iter()
            .any(|case| pattern_rebinds(&case.pattern, target) || stmts_rebind(&case.body, target)),
        StmtKind::Select(sel) => {
            sel.arms.iter().any(|arm| {
                matches!(&arm.kind, SelectArmKind::Recv { name, .. } if name == target)
                    || stmts_rebind(&arm.body, target)
            }) || sel.otherwise.as_deref().is_some_and(|b| stmts_rebind(b, target))
        }
        StmtKind::Region { names, .. } => names.iter().any(|r| r.name == target),
        StmtKind::Event(ev) => stmts_rebind(&ev.body, target),
        StmtKind::Expr(_)
        | StmtKind::Assign(..)
        | StmtKind::Step { .. }
        | StmtKind::Break(..)
        | StmtKind::Continue(_)
        | StmtKind::Send(_)
        | StmtKind::SetResults(..)
        | StmtKind::Assert { .. } => false,
    })
}

fn is_half_literal(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::FloatLit(value) => value.to_bits() == 0.5_f64.to_bits(),
        ExprKind::Macro { value, .. } => is_half_literal(value),
        _ => false,
    }
}

fn is_two_literal(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::FloatLit(value) => value.to_bits() == 2.0_f64.to_bits(),
        ExprKind::IntLit(2) => true,
        ExprKind::Widen(inner) => is_two_literal(inner),
        ExprKind::Macro { value, .. } => is_two_literal(value),
        _ => false,
    }
}

fn parenthesized(text: &str) -> String {
    let simple = text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if simple {
        text.to_string()
    } else {
        format!("({})", text)
    }
}

fn is_pointer(ty: &Type) -> bool {
    matches!(ty, Type::Ptr(..))
}

fn is_sys_parse_task(name: &str) -> bool {
    matches!(
        name,
        "std/sys.flag" | "std/sys.env_parsed" | "std/sys.envs" | "std/sys.os_envs"
    )
}

fn sys_shape_has_text(shape: &ShapeDef) -> bool {
    shape.fields.iter().any(|f| {
        let inner = match &f.ty {
            Type::Maybe(inner) => inner.as_ref(),
            other => other,
        };
        matches!(inner, Type::Text(_))
    })
}

fn sys_zero_init(ty: &Type) -> &'static str {
    match ty {
        Type::Text(_) => "{ \"\", 0 }",
        Type::Bool => "false",
        _ => "0",
    }
}

fn given_types(wanted: usize, values: &[Expr], span: Span) -> Result<Vec<Type>> {
    if values.len() == wanted {
        return values.iter().map(|value| value.ty().cloned()).collect();
    }
    match values {
        [one] => match one.ty()? {
            Type::Results(types) | Type::Tuple(types) => Ok(types.clone()),
            other => Err(Error::internal_at(
                span,
                format!("a value of type {} received by {} names", other, wanted),
            )),
        },
        _ => Err(Error::internal_at(
            span,
            format!("{} values received by {} names", values.len(), wanted),
        )),
    }
}

fn bound_names<'p>(
    names: &'p Names,
    ty: &Type,
    value: String,
    bindings: &mut Vec<(&'p str, Type, String)>,
) {
    let Type::Tuple(items) = ty else {
        bindings.push((&names.name, ty.clone(), value));
        return;
    };
    if names.parts.is_empty() {
        bindings.push((&names.name, ty.clone(), value));
        return;
    }
    for (i, (part, item)) in names.parts.iter().zip(items).enumerate() {
        bound_names(
            part,
            item,
            format!("{}.{}", value, tuple_member(i)),
            bindings,
        );
    }
}

fn tuple_member(i: usize) -> String {
    format!("i{}", i)
}

fn result_member(i: usize) -> String {
    format!("r{}", i)
}

fn success(ret: &Type) -> String {
    format!("(({}){{ .ok = true }})", c_type(ret))
}

fn written_helper(ty: &Type, ends: bool) -> String {
    let name = match ty {
        Type::Uint64 => "uint",
        ty if ty.is_integer() => "int",
        Type::Char => "char",
        ty if ty.is_float() => "float",
        Type::Bool => "bool",
        _ => "text",
    };
    format!("vela__rt__{}_{}", if ends { "show" } else { "write" }, name)
}

impl Generator {
    fn shown(&self, e: &Expr, ty: &Type, value: &str, ends: bool) -> Result<String> {
        let written = match ty {
            ty if ty.is_numeric() || matches!(ty, Type::Char | Type::Bool | Type::Text(_)) => {
                return Ok(format!("{}({});", written_helper(ty, ends), value));
            }
            Type::Ptr(..) => format!(
                "vela__rt__put_address(&VELA__RT__OUTPUT, (const void*){});",
                value
            ),
            Type::Task(_) | Type::Closure(_) => format!(
                "(void)({}); VELA__RT__PUT(&VELA__RT__OUTPUT, \"{}\");",
                value,
                self.task_text(ty)
            ),
            Type::Array(..)
            | Type::Slice(..)
            | Type::Map(..)
            | Type::Tuple(_)
            | Type::Maybe(_)
            | Type::Named(..) => {
                format!(
                    "{}(&VELA__RT__OUTPUT, {});",
                    write_helper(&ty.without_regions()),
                    value
                )
            }
            other => {
                return Err(Error::internal_at(
                    e.span,
                    format!("show called with type {}", other),
                ));
            }
        };
        Ok(if ends {
            format!("{} vela__rt__show_line();", written)
        } else {
            written
        })
    }

    fn task_text(&self, ty: &Type) -> String {
        format!("task {}", ty.map_names(&|name| self.written_name(name)))
    }

    fn put_item(&self, ty: &Type, value: &str) -> String {
        match ty {
            Type::Uint64 => format!("vela__rt__put_uint(w, {});", value),
            ty if ty.is_integer() => format!("vela__rt__put_int(w, (int64_t){});", value),
            Type::Char => format!("vela__rt__put_char(w, {});", value),
            ty if ty.is_float() => format!("vela__rt__put_float(w, (double){});", value),
            Type::Bool => format!("vela__rt__put_bool(w, {});", value),
            Type::Text(_) => format!("vela__rt__put_quoted(w, {});", value),
            Type::Ptr(..) => format!("vela__rt__put_address(w, (const void*){});", value),
            Type::Task(_) | Type::Closure(_) => format!(
                "(void)({}); VELA__RT__PUT(w, \"{}\");",
                value,
                self.task_text(ty)
            ),
            _ => format!("{}(w, {});", write_helper(&ty.without_regions()), value),
        }
    }

    fn put_json_item(&self, ty: &Type, value: &str) -> String {
        match ty {
            Type::Uint64 => format!("vela__rt__put_uint(w, {});", value),
            ty if ty.is_integer() => format!("vela__rt__put_int(w, (int64_t){});", value),
            Type::Char => format!("vela__rt__put_json_char(w, {});", value),
            ty if ty.is_float() => format!("vela__rt__put_json_float(w, (double){}, {});", value, *ty == Type::Float32),
            Type::Bool => format!("vela__rt__put_bool(w, {});", value),
            Type::Text(_) => format!("vela__rt__put_json_text(w, {});", value),
            Type::None => "VELA__RT__PUT(w, \"null\");".to_string(),
            _ => format!("{}(w, {});", json_write_helper(&ty.without_regions()), value),
        }
    }
}

fn str_task(owner: &str, given: &[Type], exists: impl Fn(&str) -> bool) -> Option<String> {
    let own = method_name(owner, STR);
    if exists(&own) {
        return Some(own);
    }
    let source = owner.split("__of__").next().filter(|_| !given.is_empty())?;
    let made = instance_name(&method_name(source, STR), given);
    exists(&made).then_some(made)
}

fn json_task(owner: &str, given: &[Type], exists: impl Fn(&str) -> bool) -> Option<String> {
    let own = method_name(owner, JSON);
    if exists(&own) {
        return Some(own);
    }
    let source = owner.split("__of__").next().filter(|_| !given.is_empty())?;
    let made = instance_name(&method_name(source, JSON), given);
    exists(&made).then_some(made)
}

/// How values are laid out in the C the generator writes, from the shapes and
/// kinds a program declares: shared with the checker, which says in a warning
/// how a parameter is given (see `hidden_by_size`).
pub struct Layout<'a> {
    pub shapes: &'a HashMap<String, ShapeDef>,
    pub kinds: &'a HashMap<String, KindDef>,
}

impl Layout<'_> {
    pub fn of(&self, ty: &Type) -> (usize, usize) {
        match ty {
            Type::Int
            | Type::Uint64
            | Type::Float
            | Type::Ptr(..)
            | Type::None
            | Type::Region
            | Type::Chan(_)
            | Type::Commitment(_)
            | Type::Task(_) => (8, 8),
            Type::Closure(_) => (16, 8),
            Type::Maybe(inner) if is_pointer(inner) => (8, 8),
            Type::Int32 | Type::Uint32 | Type::Float32 => (4, 4),
            Type::Int16 | Type::Uint16 => (2, 2),
            Type::Int8 | Type::Bool | Type::Unit | Type::Char => (1, 1),
            Type::Nothing => (0, 1),
            Type::Text(_) => (16, 8),
            Type::Slice(..) => (24, 8),
            Type::Fail(error) => self.of(error),
            Type::Own(inner) => self.of(inner),
            Type::Safe(inner) => {
                let (s, a) = self.of(inner);
                let align = a.max(8);
                ((64usize.div_ceil(align) * align + s).div_ceil(align) * align, align)
            }
            Type::Array(items, count) => {
                let (size, align) = self.of(items);
                (
                    size.saturating_mul(usize::try_from(*count).unwrap_or(usize::MAX)),
                    align,
                )
            }
            Type::Maybe(inner) => self.struct_layout([&Type::Bool, inner.as_ref()]),
            Type::Or(value, error) if **value == Type::Nothing => {
                self.struct_layout([&Type::Bool, error.as_ref()])
            }
            Type::Or(value, error) => {
                self.struct_layout([&Type::Bool, value.as_ref(), error.as_ref()])
            }
            Type::Results(types) | Type::Tuple(types) => self.struct_layout(types.iter()),
            Type::Named(name, _) => {
                if let Some(shape) = self.shapes.get(name) {
                    if shape.fields.is_empty() {
                        return (1, 1);
                    }
                    return self.struct_layout(shape.fields.iter().map(|field| &field.ty));
                }
                let Some(kind) = self.kinds.get(name) else {
                    return (8, 8);
                };
                let (mut size, mut align) = (0, 1);
                for variant in &kind.variants {
                    if !variant.payload.is_empty() {
                        let (s, a) =
                            self.struct_layout(variant.payload.iter().map(|field| &field.ty));
                        size = size.max(s);
                        align = align.max(a);
                    }
                }
                let tag: usize = 4;
                let align = align.max(4);
                let data = tag.div_ceil(align) * align;
                ((data + size).div_ceil(align) * align, align)
            }
            _ => (8, 8),
        }
    }

    fn struct_layout<'a>(&self, types: impl IntoIterator<Item = &'a Type>) -> (usize, usize) {
        let (mut size, mut align) = (0usize, 1usize);
        for ty in types {
            let (s, a) = self.of(ty);
            size = size.div_ceil(a) * a + s;
            align = align.max(a);
        }
        (size.div_ceil(align) * align, align)
    }
}

pub fn hidden_by_size(size: usize) -> bool {
    size > HIDDEN_ABOVE
}

fn write_helper(ty: &Type) -> String {
    format!("vela__write__{}", type_word(ty))
}

/// Uses `const void*` for pointers so formatting immutable places like `"{&x}"` compiles cleanly.
fn written_c_type(ty: &Type) -> String {
    match ty {
        Type::Ptr(..) => "const void*".to_string(),
        _ => c_type(ty),
    }
}

pub(crate) fn notice_name(name: &str) -> String {
    let name = shown_name(name);
    match name.rsplit_once(MODULE_SEPARATOR) {
        Some((module, alone)) => format!(
            "{}{}{}",
            module.rsplit_once('/').map_or(module, |(_, last)| last),
            MODULE_SEPARATOR,
            alone
        ),
        None => name,
    }
}

fn task_param_c(ty: &Type, how: &Taken, hidden: bool) -> String {
    match how {
        Taken::Place(
            Passing::SafeFlexRef | Passing::SafeFixedRef | Passing::SafeBindRef,
        ) => format!("{}*", c_type(&Type::Safe(Box::new(ty.clone())))),
        Taken::Place(Passing::FlexRef | Passing::BindRef) => format!("{}*", c_type(ty)),
        Taken::Place(_) => format!("{} const*", c_type(ty)),
        _ if hidden => format!("const {}*", c_type(ty)),
        _ => c_type(ty),
    }
}

fn shown_name(name: &str) -> String {
    let name = name.split(LAYER).next().unwrap_or(name);
    let name = name.split("__of__").next().unwrap_or(name);
    match method_parts(name) {
        Some((owner, method)) => format!("{}{}{}", owner, MODULE_SEPARATOR, method),
        None => name.to_string(),
    }
}

fn text_function(ty: &Type) -> String {
    match ty {
        Type::Uint64 => "vela__rt__uint_str".to_string(),
        Type::Char => "vela__rt__char_str".to_string(),
        ty if ty.is_integer() => "vela__rt__int_str".to_string(),
        ty if ty.is_float() => "vela__rt__float_str".to_string(),
        Type::Bool => "vela__rt__bool_str".to_string(),
        Type::Text(_) => "vela__rt__text_str".to_string(),
        other => text_helper(&other.without_regions()),
    }
}

fn text_helper(ty: &Type) -> String {
    format!("vela__text__{}", type_word(ty))
}

fn read_helper(ty: &Type) -> String {
    format!("vela__read__{}", type_word(ty))
}

fn scan_helper(ty: &Type) -> String {
    format!("vela__scan__{}", type_word(ty))
}

fn json_function(ty: &Type) -> String {
    match ty {
        Type::Uint64 => "vela__rt__uint_str".to_string(),
        Type::Char => "vela__rt__json_char".to_string(),
        ty if ty.is_integer() => "vela__rt__int_str".to_string(),
        Type::Float32 => "vela__rt__json_float32".to_string(),
        ty if ty.is_float() => "vela__rt__json_float".to_string(),
        Type::Bool => "vela__rt__bool_str".to_string(),
        Type::Text(_) => "vela__rt__json_text".to_string(),
        other => json_helper(&other.without_regions()),
    }
}

fn json_helper(ty: &Type) -> String {
    format!("vela__json__{}", type_word(ty))
}

fn json_write_helper(ty: &Type) -> String {
    format!("vela__json_write__{}", type_word(ty))
}

fn has_prelude(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Spread(inner) => has_prelude(inner),
        ExprKind::PlanB { .. }
        | ExprKind::Choice(_)
        | ExprKind::LoopValue(_)
        | ExprKind::Edit { .. }
        | ExprKind::Scan { .. }
        | ExprKind::Doing(_)
        | ExprKind::Pipe(_)
        | ExprKind::Try(_)
        | ExprKind::ErrPipe { .. } => true,
        ExprKind::Piped(_) => false,
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Var(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::Shared { .. }
        | ExprKind::TypeOf(_)
        | ExprKind::TaskValue(_)
        | ExprKind::Closure { .. } => false,
        ExprKind::Kept { value, .. } => has_prelude(value),
        ExprKind::Invoke { callee, args } => {
            let all: Vec<&Expr> = std::iter::once(callee.as_ref()).chain(args).collect();
            all.iter().any(|e| has_prelude(e)) || ordered(&all)
        }
        ExprKind::Field(inner, item)
            if item.starts_with(check::SAFE_ITEM)
                && e.ty == Some(Type::None)
                && !without_effects(inner) =>
        {
            true
        }
        ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Deref(inner)
        | ExprKind::Ref(inner)
        | ExprKind::New { value: inner, .. }
        | ExprKind::Fail(inner)
        | ExprKind::Own(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Copy { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. }
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. } => has_prelude(inner),
        ExprKind::MapOp { map, key: None, .. } => has_prelude(map),
        ExprKind::MapOp {
            map,
            key: Some(key),
            ..
        } => has_prelude(map) || has_prelude(key) || ordered(&[map, key]),
        ExprKind::Pairs(pairs) => {
            let all: Vec<&Expr> = pairs.iter().flat_map(|(key, value)| [key, value]).collect();
            all.iter().any(|e| has_prelude(e)) || ordered(&all)
        }
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::Repeat { value: a, count: b } => {
            has_prelude(a) || has_prelude(b) || ordered(&[a, b])
        }
        ExprKind::Range(a, b, step, _) => {
            has_prelude(a) || has_prelude(b) || step.as_deref().is_some_and(has_prelude)
        }
        ExprKind::Call { name, args, .. } => {
            matches!(
                (name.as_str(), args.first().and_then(|a| a.ty.as_ref())),
                ("then" | "recover", Some(Type::Commitment(_)))
            ) || args.iter().any(has_prelude)
                || ordered(&args.iter().collect::<Vec<_>>())
        }
        ExprKind::Construct { args, .. }
        | ExprKind::Array(args)
        | ExprKind::Tuple(args)
        | ExprKind::Join { parts: args, .. } => {
            args.iter().any(has_prelude) || ordered(&args.iter().collect::<Vec<_>>())
        }
        ExprKind::StructInit { fields, .. } => {
            fields.iter().any(|field| has_prelude(&field.value))
                || ordered(&fields.iter().map(|field| &field.value).collect::<Vec<_>>())
        }
        ExprKind::Spawn { args, .. } => {
            args.iter().any(has_prelude) || ordered(&args.iter().collect::<Vec<_>>())
        }
        ExprKind::MethodCall { value, args, .. } => {
            has_prelude(value)
                || args.iter().any(has_prelude)
                || ordered(
                    &std::iter::once(value.as_ref())
                        .chain(args)
                        .collect::<Vec<_>>(),
                )
        }
        ExprKind::SafeBlock(_) => true,
    }
}

fn made_here(e: &Expr) -> bool {
    matches!(
        e.kind,
        ExprKind::Call { .. }
            | ExprKind::MethodCall { .. }
            | ExprKind::Invoke { .. }
            | ExprKind::StructInit { .. }
            | ExprKind::Spawn { .. }
            | ExprKind::ChanRecv(_)
            | ExprKind::Doing(_)
            | ExprKind::SafeBlock(_)
    )
}

fn ordered(operands: &[&Expr]) -> bool {
    operands.len() > 1 && operands.iter().any(|e| !changes_nothing(e))
}

struct UsedTypes {
    compounds: TypeList,
    writes: TypeList,
    texts: TypeList,
    jsons: TypeList,
    json_writes: TypeList,
    json_parts: HashMap<String, Vec<Type>>,
    parts: HashMap<String, Vec<Type>>,
    read: TypeList,
    scanned: TypeList,
    slice_at: TypeList,
    map_keys: TypeList,
    lookups: TypeList,
    slice_part: TypeList,
    slice_copy: TypeList,
    slice_copied: TypeList,
    slice_fill: TypeList,
    slice_add: TypeList,
    slice_insert: TypeList,
    slice_del: TypeList,
    slice_pop: TypeList,
    array_fill: TypeList,
    copied: TypeList,
    same: TypeList,
    similar: TypeList,
    fields: HashMap<String, Vec<Type>>,
    kinds: HashSet<String>,
    scans: bool,
    tasks: Vec<Type>,
    task_words: HashSet<String>,
    task_values: Vec<String>,
    kept_tasks: Vec<(String, String)>,
    widened: Vec<(Type, Type)>,
    array_concat: Vec<(Type, Type)>,
    array_repeat: Vec<(Type, u64)>,
    slice_concat: TypeList,
    slice_append: TypeList,
    slice_prepend: TypeList,
    channels: TypeList,
    commitments: TypeList,
    maybe_commitments: Vec<(Type, Type)>,
    current_err: Option<Type>,
    uses_sys: bool,
    uses_safeblocks: bool,
    uses_sched: bool,
    sys_flags: TypeList,
    sys_env_parsed: TypeList,
    sys_envs: TypeList,
    sys_os_envs: TypeList,
}

#[derive(Default)]
struct TypeList {
    list: Vec<Type>,
    set: HashSet<Type>,
}

impl TypeList {
    fn contains(&self, ty: &Type) -> bool {
        self.set.contains(ty)
    }

    fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn insert(&mut self, ty: Type) {
        if !self.set.contains(&ty) {
            self.set.insert(ty.clone());
            self.list.push(ty);
        }
    }

    fn iter(&self) -> std::slice::Iter<'_, Type> {
        self.list.iter()
    }
}

impl<'a> IntoIterator for &'a TypeList {
    type Item = &'a Type;
    type IntoIter = std::slice::Iter<'a, Type>;

    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

fn note(list: &mut TypeList, ty: &Type) {
    list.insert(ty.without_regions());
}

impl UsedTypes {
    fn note_text(&mut self, ty: &Type) {
        if ty.is_numeric() || matches!(ty, Type::Char | Type::Bool | Type::Text(_)) {
            return;
        }
        if !matches!(ty, Type::Named(name, _) if !self.parts.contains_key(name)) {
            self.note_write(ty);
        }
        note(&mut self.texts, ty);
    }

    fn note_json(&mut self, ty: &Type) {
        if ty.is_numeric() || matches!(ty, Type::Char | Type::Bool | Type::Text(_)) {
            return;
        }
        if !matches!(ty, Type::Named(name, _) if !self.json_parts.contains_key(name)) {
            self.note_json_write(ty);
        }
        note(&mut self.jsons, ty);
    }

    fn note_json_write(&mut self, ty: &Type) {
        let ty = ty.without_regions();
        match &ty {
            _ if ty.is_numeric() => return,
            Type::Char | Type::Bool | Type::Text(_) | Type::Ptr(..) | Type::Task(_) => return,
            Type::Maybe(inner) | Type::Array(inner, _) | Type::Slice(inner, _) => {
                self.note_json_write(inner)
            }
            Type::Map(key, value, _) => {
                self.note_json_write(key);
                self.note_json_write(value);
            }
            Type::Tuple(items) => items.iter().for_each(|item| self.note_json_write(item)),
            Type::Named(name, _) => {
                if self.json_writes.contains(&ty) {
                    return;
                }
                note(&mut self.json_writes, &ty);
                for part in self.json_parts.get(name).cloned().unwrap_or_default() {
                    self.note_json_write(&part);
                }
                return;
            }
            _ => return,
        }
        note(&mut self.json_writes, &ty);
    }

    fn collect(items: &[Item]) -> UsedTypes {
        let mut used = UsedTypes {
            compounds: TypeList::default(),
            writes: TypeList::default(),
            texts: TypeList::default(),
            jsons: TypeList::default(),
            json_writes: TypeList::default(),
            json_parts: HashMap::new(),
            parts: HashMap::new(),
            read: TypeList::default(),
            scanned: TypeList::default(),
            slice_at: TypeList::default(),
            map_keys: TypeList::default(),
            lookups: TypeList::default(),
            slice_part: TypeList::default(),
            slice_copy: TypeList::default(),
            slice_copied: TypeList::default(),
            slice_fill: TypeList::default(),
            slice_add: TypeList::default(),
            slice_insert: TypeList::default(),
            slice_del: TypeList::default(),
            slice_pop: TypeList::default(),
            array_fill: TypeList::default(),
            copied: TypeList::default(),
            same: TypeList::default(),
            similar: TypeList::default(),
            fields: HashMap::new(),
            kinds: HashSet::new(),
            scans: false,
            tasks: Vec::new(),
            task_words: HashSet::new(),
            task_values: Vec::new(),
            kept_tasks: Vec::new(),
            widened: Vec::new(),
            array_concat: Vec::new(),
            array_repeat: Vec::new(),
            slice_concat: TypeList::default(),
            slice_append: TypeList::default(),
            slice_prepend: TypeList::default(),
            channels: TypeList::default(),
            commitments: TypeList::default(),
            maybe_commitments: Vec::new(),
            current_err: None,
            uses_sys: false,
            uses_safeblocks: false,
            uses_sched: false,
            sys_flags: TypeList::default(),
            sys_env_parsed: TypeList::default(),
            sys_envs: TypeList::default(),
            sys_os_envs: TypeList::default(),
        };
        let tasks: HashSet<&str> = items
            .iter()
            .filter_map(|item| match item {
                Item::Task(t) => Some(t.name.as_str()),
                _ => None,
            })
            .collect();
        let exists = |task: &str| tasks.contains(task);
        for item in items {
            match item {
                Item::Shape(s) if s.types.is_empty() => {
                    used.fields.insert(
                        s.name.clone(),
                        s.fields.iter().map(|f| f.ty.clone()).collect(),
                    );
                }
                Item::Kind(k) if k.types.is_empty() => {
                    used.kinds.insert(k.name.clone());
                    used.fields.insert(
                        k.name.clone(),
                        k.variants
                            .iter()
                            .flat_map(|v| v.payload.iter().map(|f| f.ty.clone()))
                            .collect(),
                    );
                }
                _ => {}
            }
        }
        for item in items {
            match item {
                Item::Shape(s)
                    if s.types.is_empty() && str_task(&s.name, &s.given, exists).is_none() =>
                {
                    used.parts.insert(
                        s.name.clone(),
                        s.fields
                            .iter()
                            .filter(|f| !f.private)
                            .map(|f| f.ty.clone())
                            .collect(),
                    );
                }
                Item::Kind(k)
                    if k.types.is_empty() && str_task(&k.name, &k.given, exists).is_none() =>
                {
                    used.parts.insert(
                        k.name.clone(),
                        k.variants
                            .iter()
                            .flat_map(|v| v.payload.iter().map(|f| f.ty.clone()))
                            .collect(),
                    );
                }
                _ => {}
            }
        }
        for item in items {
            match item {
                Item::Shape(s)
                    if s.types.is_empty() && json_task(&s.name, &s.given, exists).is_none() =>
                {
                    used.json_parts.insert(
                        s.name.clone(),
                        s.fields
                            .iter()
                            .filter(|f| !f.private)
                            .map(|f| f.ty.clone())
                            .collect(),
                    );
                }
                Item::Kind(k)
                    if k.types.is_empty() && json_task(&k.name, &k.given, exists).is_none() =>
                {
                    used.json_parts.insert(
                        k.name.clone(),
                        k.variants
                            .iter()
                            .flat_map(|v| v.payload.iter().map(|f| f.ty.clone()))
                            .collect(),
                    );
                }
                _ => {}
            }
        }
        for item in items {
            match item {
                Item::Shape(s) if s.types.is_empty() => {
                    s.fields.iter().for_each(|f| used.add(&f.ty));
                    for member in &s.shared {
                        used.add(&member.field.ty);
                        if member.safe {
                            used.add(&Type::Safe(Box::new(member.field.ty.clone())));
                        }
                        if let Some(value) = &member.field.default {
                            used.expr(value);
                        }
                    }
                }
                Item::Shape(_) => {}
                Item::Kind(k) if k.types.is_empty() => k
                    .variants
                    .iter()
                    .flat_map(|v| &v.payload)
                    .for_each(|f| used.add(&f.ty)),
                Item::Kind(_) => {}
                Item::Task(t) if t.types.is_empty() => {
                    t.params.iter().for_each(|p| {
                        used.add(&p.ty);
                        if p.passing.is_safe() {
                            used.add(&Type::Safe(Box::new(p.ty.clone())));
                        }
                    });
                    used.add(&t.ret);
                    used.current_err = match &t.ret {
                        Type::Or(_, err) => Some((**err).clone()),
                        _ => None,
                    };
                    used.block(&t.body);
                    used.current_err = None;
                    if t.is_test
                        && !t.name.contains(MODULE_SEPARATOR)
                        && let Type::Or(_, error) = &t.ret
                    {
                        used.note_text(error);
                    }
                    if is_startup(&t.name) {
                        for stmt in &t.body {
                            if let StmtKind::Expr(Expr {
                                ty: Some(Type::Or(_, error)),
                                ..
                            }) = &stmt.kind
                            {
                                used.note_text(error);
                            }
                        }
                    }
                }
                Item::Actor(a) => {
                    used.uses_sched = true;
                    let msg_ty = Type::Named(format!("{}Msg", a.name), None);
                    used.channels.insert(msg_ty.clone());
                    used.add(&msg_ty);
                    used.add(&Type::Maybe(Box::new(msg_ty.clone())));
                    for field in &a.fields {
                        used.add(&field.ty);
                        if let Some(d) = &field.default {
                            used.expr(d);
                        }
                    }
                    for handler in &a.handlers {
                        for param in &handler.params {
                            used.add(&param.ty);
                        }
                        used.block(&handler.body);
                    }
                }
                Item::Event(e) => {
                    if let Some(cond) = &e.cond {
                        for part in cond.parts() {
                            used.expr(&part.value);
                        }
                    }
                    used.block(&e.body);
                }
                Item::Task(_) | Item::Macro(_) => {}
                Item::GlobalRegion(g) => {
                    used.block(&g.stmts);
                }
            }
        }
        used
    }

    fn add(&mut self, ty: &Type) {
        let ty = &ty.without_regions();
        if self.compounds.contains(ty) {
            return;
        }
        match ty {
            Type::Ptr(inner, _) | Type::Range(inner) | Type::Fail(inner) => self.add(inner),
            Type::Task(task) => {
                if self.task_words.contains(&type_word(ty)) {
                    return;
                }
                for (i, param) in task.params.iter().enumerate() {
                    self.add(param);
                    if let Some(Taken::Place(p)) = task.taken.get(i)
                        && p.is_safe()
                    {
                        self.add(&Type::Safe(Box::new(param.clone())));
                    }
                }
                self.add(&task.ret);
                if self.task_words.insert(type_word(ty)) {
                    self.tasks.push(ty.clone());
                }
            }
            Type::Closure(closure) => {
                if self.task_words.contains(&type_word(ty)) {
                    return;
                }
                self.add(&Type::Task(Box::new(closure.task.clone())));
                if self.task_words.insert(type_word(ty)) {
                    self.tasks.push(ty.clone());
                }
            }
            Type::Maybe(inner) => {
                self.add(inner);
                if let Type::Commitment(c_inner) = inner.as_ref() {
                    let payload = match c_inner.as_ref() {
                        Type::Own(p) => p.as_ref().clone(),
                        other => other.clone(),
                    };
                    if payload != Type::Nothing
                        && !self
                            .maybe_commitments
                            .iter()
                            .any(|(p, _)| type_word(p) == type_word(&payload))
                    {
                        self.maybe_commitments.push((payload, ty.clone()));
                    }
                }
                if !is_pointer(inner) && !self.compounds.contains(ty) {
                    self.compounds.insert(ty.clone());
                }
            }
            Type::Or(value, error) => {
                self.add(value);
                self.add(error);
                if !self.compounds.contains(ty) {
                    self.compounds.insert(ty.clone());
                }
            }
            Type::Results(types) | Type::Tuple(types) => {
                types.iter().for_each(|item| self.add(item));
                if !self.compounds.contains(ty) {
                    self.compounds.insert(ty.clone());
                }
            }
            Type::Array(inner, _) | Type::Slice(inner, _) => {
                self.add(inner);
                if !self.compounds.contains(ty) {
                    self.compounds.insert(ty.clone());
                }
            }
            Type::Safe(inner) => {
                self.uses_safeblocks = true;
                self.add(inner);
                if !self.compounds.contains(ty) {
                    self.compounds.insert(ty.clone());
                }
            }
            Type::Map(key, value, _) => {
                if self.compounds.contains(ty) {
                    return;
                }
                self.add(key);
                self.add(value);
                self.add(&Type::Maybe(value.clone()));
                self.add(&Type::Slice(key.clone(), None));
                self.add(&Type::Slice(value.clone(), None));
                self.note_key(key);
                self.compounds.insert(ty.clone());
            }
            Type::Chan(inner) => {
                self.uses_sched = true;
                let payload = match inner.as_ref() {
                    Type::Own(p) => p.as_ref(),
                    other => other,
                };
                self.add(payload);
                self.add(&Type::Maybe(Box::new(payload.clone())));
                note(&mut self.channels, payload);
            }
            Type::Commitment(inner) => {
                self.uses_sched = true;
                let payload = match inner.as_ref() {
                    Type::Own(p) => p.as_ref(),
                    other => other,
                };
                if *payload != Type::Nothing {
                    self.add(payload);
                    self.add(&Type::Maybe(Box::new(payload.clone())));
                    note(&mut self.commitments, payload);
                }
            }
            Type::Actor(actor_ty) => {
                let msg_type = match actor_ty.as_ref() {
                    Type::Named(name, _) => Type::Named(format!("{}Msg", name), None),
                    _ => Type::Unknown,
                };
                self.add(&msg_type);
                note(&mut self.channels, &msg_type);
            }
            Type::Own(inner) => {
                self.add(inner);
            }
            _ => {}
        }
    }

    fn note_key(&mut self, key: &Type) {
        let key = key.without_regions();
        if self.map_keys.contains(&key) {
            return;
        }
        if let Type::Tuple(items) = &key {
            items.iter().for_each(|item| self.note_key(item));
        }
        self.map_keys.insert(key);
    }

    fn note_write(&mut self, ty: &Type) {
        let ty = ty.without_regions();
        match &ty {
            _ if ty.is_numeric() => return,
            Type::Char | Type::Bool | Type::Text(_) | Type::Ptr(..) | Type::Task(_) => return,
            Type::Maybe(inner) | Type::Safe(inner) | Type::Array(inner, _) | Type::Slice(inner, _) => {
                self.note_write(inner)
            }
            Type::Map(key, value, _) => {
                self.note_write(key);
                self.note_write(value);
            }
            Type::Tuple(items) => items.iter().for_each(|item| self.note_write(item)),
            Type::Named(name, _) => {
                if self.writes.contains(&ty) {
                    return;
                }
                note(&mut self.writes, &ty);
                for part in self.parts.get(name).cloned().unwrap_or_default() {
                    self.note_write(&part);
                }
                return;
            }
            _ => return,
        }
        note(&mut self.writes, &ty);
    }

    fn note_same(&mut self, ty: &Type) {
        let ty = ty.without_regions();
        match &ty {
            Type::Slice(..) => note(&mut self.same, &ty),
            Type::Maybe(inner) | Type::Safe(inner) => self.note_same(inner),
            Type::Named(name, _) if self.kinds.contains(name) => {
                if self.same.contains(&ty) {
                    return;
                }
                note(&mut self.same, &ty);
                for part in self.fields.get(name).cloned().unwrap_or_default() {
                    self.note_same(&part);
                }
            }
            _ => {}
        }
    }

    fn note_similar(&mut self, ty: &Type) {
        let ty = ty.without_regions();
        match &ty {
            _ if ty.is_numeric() => {}
            Type::Char | Type::Bool | Type::Text(_) | Type::Ptr(..) | Type::Task(_) => {}
            Type::Maybe(inner) if matches!(inner.as_ref(), Type::Ptr(..)) => {}
            _ if self.similar.contains(&ty) => {}
            Type::Maybe(inner) | Type::Safe(inner) | Type::Array(inner, _) | Type::Slice(inner, _) => {
                note(&mut self.similar, &ty);
                self.note_similar(inner);
            }
            Type::Tuple(items) => {
                note(&mut self.similar, &ty);
                items.iter().for_each(|item| self.note_similar(item));
            }
            Type::Map(_, value, _) => {
                note(&mut self.similar, &ty);
                self.note_similar(value);
            }
            Type::Named(name, _) => {
                note(&mut self.similar, &ty);
                for part in self.fields.get(name).cloned().unwrap_or_default() {
                    self.note_similar(&part);
                }
            }
            _ => {}
        }
    }

    fn bound(&mut self, bound: &Bound) {
        if let Some(ty) = &bound.ty {
            self.add(ty);
        }
        bound.parts.iter().for_each(|part| self.bound(part));
    }

    fn target(&mut self, target: &Target) {
        match target {
            Target::Discard(_) => {}
            Target::Place(place) => self.expr(place),
            Target::Tuple(parts, _) => parts.iter().for_each(|part| self.target(part)),
        }
    }

    fn block(&mut self, block: &[Stmt]) {
        for stmt in block {
            match &stmt.kind {
                StmtKind::Expr(e) => self.expr(e),
                StmtKind::Event(e) => {
                    if let Some(cond) = &e.cond {
                        for part in cond.parts() {
                            self.expr(&part.value);
                        }
                    }
                    self.block(&e.body);
                }
                StmtKind::Step { target, value, .. } => {
                    self.expr(target);
                    self.expr(value);
                }
                StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
                    values.iter().for_each(|value| self.expr(value))
                }
                StmtKind::Region { names } => {
                    if names.iter().any(|decl| decl.safe) {
                        self.uses_safeblocks = true;
                    }
                }
                StmtKind::Binding { names, safe, init, .. } => {
                    if *safe {
                        self.uses_safeblocks = true;
                    }
                    names.iter().for_each(|bound| {
                        self.bound(bound);
                        if *safe
                            && let Some(ty) = &bound.ty
                        {
                            self.add(&Type::Safe(Box::new(ty.clone())));
                        }
                    });
                    init.iter().for_each(|value| self.expr(value));
                }
                StmtKind::Assign(targets, values) => {
                    targets.iter().for_each(|target| self.target(target));
                    values.iter().for_each(|value| self.expr(value));
                }
                StmtKind::Block(body) => self.block(body),
                StmtKind::Turns(turns) => turns.iter().for_each(|turn| self.block(turn)),
                StmtKind::Named(_, inner) => self.block(std::slice::from_ref(&**inner)),
                StmtKind::Break(_, value) => value.iter().for_each(|value| self.expr(value)),
                StmtKind::Continue(_) => {}
                StmtKind::When(arms, else_b) => {
                    for arm in arms {
                        arm.cond.parts().for_each(|part| self.expr(&part.value));
                        self.block(&arm.body);
                    }
                    if let Some(else_b) = else_b {
                        self.block(else_b);
                    }
                }
                StmtKind::Loop(cond, body, finally) => {
                    cond.parts().for_each(|part| self.expr(&part.value));
                    self.block(body);
                    if let Some(finally) = finally {
                        self.block(finally);
                    }
                }
                StmtKind::Parted(parted) => {
                    self.block(&parted.start);
                    parted
                        .cond
                        .iter()
                        .flat_map(Condition::parts)
                        .for_each(|part| self.expr(&part.value));
                    self.block(&parted.step);
                    self.block(&parted.body);
                    if let Some(finally) = &parted.finally {
                        self.block(finally);
                    }
                }
                StmtKind::Each(_, _, range, body, finally) => {
                    self.expr(range);
                    self.block(body);
                    if let Some(finally) = finally {
                        self.block(finally);
                    }
                }
                StmtKind::Match(subject, cases) => {
                    self.expr(subject);
                    cases.iter().for_each(|case| self.block(&case.body));
                }
                StmtKind::Select(sel) => {
                    self.uses_sched = true;
                    for arm in &sel.arms {
                        match &arm.kind {
                            SelectArmKind::Recv { chan, .. } | SelectArmKind::RecvNone { chan } => {
                                self.expr(chan)
                            }
                            SelectArmKind::Send { value, chan } => {
                                self.expr(value);
                                self.expr(chan);
                            }
                            SelectArmKind::After { ms } => self.expr(ms),
                        }
                        self.block(&arm.body);
                    }
                    if let Some(ow) = &sel.otherwise {
                        self.block(ow);
                    }
                }
                StmtKind::Assert { condition, message, .. } => {
                    self.expr(condition);
                    if let Some(msg) = message {
                        self.expr(msg);
                    }
                }
            }
        }
    }

    fn widen(&mut self, from: &Type, to: &Type) {
        let pair = (from.without_regions(), to.without_regions());
        if !self.widened.contains(&pair) {
            self.widened.push(pair);
        }
    }

    fn note_array_concat(&mut self, l: &Type, r: &Type) {
        let (Type::Array(items, n), Type::Array(_, m)) = (l, r) else {
            return;
        };
        let res_ty = Type::Array(items.clone(), n + m);
        self.add(&res_ty);
        let pair = (l.without_regions(), r.without_regions());
        if !self.array_concat.contains(&pair) {
            self.array_concat.push(pair);
        }
    }

    fn note_array_repeat(&mut self, arr: &Type, count: u64) {
        let Type::Array(items, m) = arr else {
            return;
        };
        let res_ty = Type::Array(items.clone(), m * count);
        self.add(&res_ty);
        let pair = (arr.without_regions(), count);
        if !self.array_repeat.contains(&pair) {
            self.array_repeat.push(pair);
        }
    }

    fn expr(&mut self, e: &Expr) {
        if let Some(ty) = &e.ty {
            self.add(ty);
        }
        match &e.kind {
            ExprKind::IntLit(_)
            | ExprKind::FloatLit(_)
            | ExprKind::CharLit(_)
            | ExprKind::BoolLit(_)
            | ExprKind::TextLit(_)
            | ExprKind::NoneLit
            | ExprKind::Macro { .. }
            | ExprKind::Var(_)
            | ExprKind::RegionAfter(_)
            | ExprKind::Shared { .. }
            | ExprKind::TypeOf(_) => {}
            ExprKind::Spread(inner) => self.expr(inner),
            ExprKind::ChanRecv(inner) => {
                self.uses_sched = true;
                self.expr(inner);
            }
            ExprKind::Doing(inner) => {
                self.uses_sched = true;
                fn note_regional(used: &mut UsedTypes, ty: Option<&Type>) {
                    if let Some(ty) = ty
                        && !matches!(ty, Type::Task(_) | Type::Closure(_) | Type::Region)
                        && !ty.regions().is_empty()
                    {
                        note(&mut used.copied, ty);
                    }
                }
                fn collect_doing_copies(used: &mut UsedTypes, e: &Expr) {
                    match &e.kind {
                        ExprKind::Pipe(call) => collect_doing_copies(used, call),
                        ExprKind::Call { args, .. } | ExprKind::MethodCall { args, .. } => {
                            if let ExprKind::MethodCall { value, .. } = &e.kind
                                && !matches!(value.kind, ExprKind::Piped(_))
                            {
                                note_regional(used, value.ty.as_ref());
                            }
                            for arg in args {
                                if let ExprKind::Piped(prev) = &arg.kind {
                                    collect_doing_copies(used, prev);
                                } else {
                                    note_regional(used, arg.ty.as_ref());
                                }
                            }
                        }
                        _ => note_regional(used, e.ty.as_ref()),
                    }
                }
                collect_doing_copies(self, inner);
                self.expr(inner)
            }
            ExprKind::TaskValue(name) | ExprKind::Closure { lambda: name, .. } => {
                if !self.task_values.contains(name) {
                    self.task_values.push(name.clone());
                }
            }
            ExprKind::Kept { value, region } => {
                if let (None, ExprKind::TaskValue(name), Some(ty)) =
                    (region, &value.kind, &value.ty)
                    && !self.kept_tasks.iter().any(|(kept, _)| kept == name)
                {
                    self.kept_tasks.push((name.clone(), c_type(ty)));
                }
                self.expr(value)
            }
            ExprKind::Invoke { callee, args } => {
                self.expr(callee);
                args.iter().for_each(|arg| self.expr(arg));
            }
            ExprKind::Shortcut { value, .. } => self.expr(value),
            ExprKind::Pairs(pairs) => pairs.iter().for_each(|(key, value)| {
                self.expr(key);
                self.expr(value);
            }),
            ExprKind::MapOp { map, key, .. } => {
                self.expr(map);
                if let Some(key) = key {
                    self.expr(key);
                }
            }
            ExprKind::New { ty, value, .. } if matches!(**ty, Type::Map(..)) => {
                if !matches!(value.kind, ExprKind::Pairs(_))
                    && let Some(ty) = &value.ty
                {
                    note(&mut self.copied, ty);
                }
                self.expr(value);
            }
            ExprKind::New { ty, value, .. } if matches!(**ty, Type::Slice(..)) => {
                let Some(slice) = &e.ty else { return };
                match &value.kind {
                    ExprKind::Repeat { value: item, count } => {
                        note(&mut self.slice_fill, slice);
                        self.expr(item);
                        self.expr(count);
                    }
                    ExprKind::Array(values) if values.is_empty() => {}
                    ExprKind::Array(_) => {
                        if !matches!(slice, Type::Slice(elem, _) if matches!(elem.as_ref(), Type::Safe(_)))
                        {
                            note(&mut self.slice_copy, slice);
                        }
                        self.expr(value);
                    }
                    _ => {
                        note(&mut self.slice_copied, slice);
                        self.expr(value);
                    }
                }
            }
            ExprKind::Field(inner, _)
            | ExprKind::Unary(_, inner)
            | ExprKind::Deref(inner)
            | ExprKind::Ref(inner)
            | ExprKind::New { value: inner, .. }
            | ExprKind::Fail(inner)
            | ExprKind::Own(inner)
            | ExprKind::Wrap(inner) => self.expr(inner),
            ExprKind::Widen(inner) => {
                if let (Some(from), Some(to)) = (&inner.ty, &e.ty) {
                    self.widen(from, to);
                }
                self.expr(inner)
            }
            ExprKind::Pipe(call) => {
                if let Some(Type::Or(_, error)) = &e.ty {
                    let before = piped_value(call).and_then(|value| value.ty.as_ref());
                    for step in [before, call.ty.as_ref()] {
                        if let Some(Type::Or(_, from)) = step
                            && from.without_regions() != error.without_regions()
                        {
                            self.widen(from, error);
                        }
                    }
                }
                self.expr(call)
            }
            ExprKind::Piped(inner) => self.expr(inner),
            ExprKind::Try(inner) => {
                if let (Some(Type::Or(_, from)), Some(to)) = (&inner.ty, self.current_err.clone())
                    && from.without_regions() != to.without_regions()
                {
                    self.widen(from, &to);
                }
                self.expr(inner);
            }
            ExprKind::ErrPipe {
                value,
                step,
                propagate,
                ..
            } => {
                if *propagate
                    && let (Some(from), Some(to)) = (&step.ty, self.current_err.clone())
                    && from.without_regions() != to.without_regions()
                {
                    self.widen(from, &to);
                }
                self.expr(value);
                self.expr(step);
            }
            ExprKind::Choice(stmt) => self.block(std::slice::from_ref(stmt)),
            ExprKind::LoopValue(value) => {
                self.block(std::slice::from_ref(&value.stmt));
                if let Some(Type::Or(coll, _)) = &e.ty
                    && let Type::Slice(..) = coll.as_ref()
                {
                    note(&mut self.slice_add, coll);
                }
            }
            ExprKind::Lookup(base, index) => {
                if let Some(ty) = base.ty.as_ref().filter(|ty| !matches!(ty, Type::Map(..))) {
                    note(&mut self.lookups, &lookup_key(ty));
                }
                self.expr(base);
                self.expr(index);
            }
            ExprKind::Index(base, index) => {
                match (&index.kind, &base.ty, &e.ty) {
                    (ExprKind::Range(..), _, Some(slice @ Type::Slice(..))) => {
                        note(&mut self.slice_part, slice)
                    }
                    (_, Some(slice @ Type::Slice(..)), _) => note(&mut self.slice_at, slice),
                    _ => {}
                }
                self.expr(base);
                self.expr(index);
            }
            ExprKind::Repeat { value, count } => {
                if let Some(array) = &e.ty
                    && !matches!(array, Type::Array(elem, _) if matches!(elem.as_ref(), Type::Safe(_)))
                {
                    note(&mut self.array_fill, array);
                }
                self.expr(value);
                self.expr(count);
            }
            ExprKind::Array(values) | ExprKind::Tuple(values) => {
                values.iter().for_each(|value| self.expr(value))
            }
            ExprKind::Binary(op, a, b) => {
                let refs = [a, b]
                    .into_iter()
                    .any(|side| matches!(side.kind, ExprKind::Ref(_)));
                match (op, &a.ty) {
                    (BinaryOp::Eq | BinaryOp::Ne, Some(ty))
                        if !refs && ![&a.ty, &b.ty].contains(&&Some(Type::None)) =>
                    {
                        self.note_same(ty)
                    }
                    (BinaryOp::Similar | BinaryOp::NotSimilar, Some(Type::None)) => {}
                    (BinaryOp::Similar | BinaryOp::NotSimilar, Some(ty))
                        if !matches!(b.ty, Some(Type::None)) =>
                    {
                        self.note_similar(ty)
                    }
                    (BinaryOp::Add, Some(ty)) if matches!(ty, Type::Array(..)) => {
                        if let Some(r_ty) = &b.ty
                            && matches!(r_ty, Type::Array(..))
                        {
                            self.note_array_concat(ty, r_ty);
                        }
                    }
                    (BinaryOp::Mul, Some(ty)) if matches!(ty, Type::Array(..)) => {
                        if let (Some(Type::Array(_, count_res)), Some(Type::Array(_, count_arr))) =
                            (&e.ty, &a.ty)
                        {
                            let mult = count_res / count_arr;
                            if mult > 0 {
                                self.note_array_repeat(ty, mult);
                            }
                        }
                    }
                    (BinaryOp::Mul, _) if matches!(b.ty, Some(Type::Array(..))) => {
                        if let (Some(Type::Array(_, count_res)), Some(Type::Array(_, count_arr))) =
                            (&e.ty, &b.ty)
                        {
                            let mult = count_res / count_arr;
                            if mult > 0
                                && let Some(b_ty) = &b.ty
                            {
                                self.note_array_repeat(b_ty, mult);
                            }
                        }
                    }
                    _ => {}
                }
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Range(a, b, step, _) => {
                self.expr(a);
                self.expr(b);
                if let Some(s) = step {
                    self.expr(s);
                }
            }
            ExprKind::ChanSend(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprKind::Call {
                name, types, args, ..
            } => {
                if name == "std/sys.flag" {
                    self.uses_sys = true;
                    if let Some((ty, _)) = types.first() {
                        note(&mut self.sys_flags, ty);
                        self.add(&Type::Maybe(Box::new(ty.without_regions())));
                    }
                } else if name == "std/sys.env_parsed" {
                    if let Some((ty, _)) = types.first() {
                        note(&mut self.sys_env_parsed, ty);
                        self.add(&Type::Maybe(Box::new(ty.without_regions())));
                    }
                } else if name == "std/sys.envs"
                    && let Some((ty, _)) = types.first()
                {
                    note(&mut self.sys_envs, ty);
                } else if name == "std/sys.os_envs"
                    && let Some((ty, _)) = types.first()
                {
                    note(&mut self.sys_os_envs, ty);
                }
                if let Some(into) = number_cast(name)
                    && args
                        .first()
                        .and_then(|arg| arg.ty.as_ref())
                        .is_some_and(|ty| matches!(ty, Type::Text(_)))
                {
                    note(&mut self.read, &into);
                }
                if name == "show" {
                    for ty in args.iter().filter_map(|arg| arg.ty.as_ref()) {
                        self.note_write(ty);
                    }
                }
                if (name == "then" || name == "recover")
                    && let [arg0, arg1] = args.as_slice()
                    && let (Some(Type::Commitment(out_inner)), Some(Type::Commitment(src_inner))) =
                        (&e.ty, &arg0.ty)
                {
                    fn unwrap_target(ty: &Type) -> &Type {
                        match ty {
                            Type::Maybe(inner) => inner.as_ref(),
                            other => other,
                        }
                    }
                    let mut note_kind_widen = |from: &Type, to: &Type| {
                        let to_leaf = if !matches!(from, Type::Maybe(_)) {
                            unwrap_target(to)
                        } else {
                            to
                        };
                        if matches!(from, Type::Named(..))
                            && matches!(to_leaf, Type::Named(..))
                            && from.without_regions() != to_leaf.without_regions()
                        {
                            self.widen(from, to_leaf);
                        }
                    };
                    let src_payload = match src_inner.as_ref() {
                        Type::Own(p) => p.as_ref(),
                        other => other,
                    };
                    let out_payload = match out_inner.as_ref() {
                        Type::Own(p) => p.as_ref(),
                        other => other,
                    };
                    if let Type::Or(_, o_err) = out_payload {
                        if let Type::Or(_, s_err) = src_payload {
                            note_kind_widen(s_err, o_err);
                        }
                        if let Some(fn_ty) = &arg1.ty {
                            let fn_ret = match fn_ty {
                                Type::Task(t) => Some(&t.ret),
                                Type::Closure(c) => Some(&c.task.ret),
                                _ => None,
                            };
                            if let Some(Type::Or(_, f_err)) = fn_ret {
                                note_kind_widen(f_err, o_err);
                            }
                        }
                    }
                    if let Some(fn_ty) = &arg1.ty {
                        let fn_task = match fn_ty {
                            Type::Task(t) => Some(t.as_ref()),
                            Type::Closure(c) => Some(&c.task),
                            _ => None,
                        };
                        if let Some(task) = fn_task {
                            if let Some(p0) = task.params.first() {
                                let cb_in = match (name.as_str(), src_payload) {
                                    ("recover", Type::Or(_, e)) => e.as_ref(),
                                    ("then", Type::Or(v, _)) => v.as_ref(),
                                    _ => src_payload,
                                };
                                note_kind_widen(cb_in, p0);
                            }
                            if name == "recover" {
                                let o_val = match out_payload {
                                    Type::Or(v, _) => v.as_ref(),
                                    other => other,
                                };
                                let r_val = match &task.ret {
                                    Type::Or(v, _) => v.as_ref(),
                                    other => other,
                                };
                                note_kind_widen(r_val, o_val);
                            }
                        }
                    }
                }
                args.iter().for_each(|arg| self.expr(arg));
            }
            ExprKind::MethodCall { value, args, .. } => {
                self.expr(value);
                args.iter().for_each(|arg| self.expr(arg));
            }
            ExprKind::Construct { args, .. } => args.iter().for_each(|arg| self.expr(arg)),
            ExprKind::StructInit { fields, .. } => {
                fields.iter().for_each(|field| self.expr(&field.value))
            }
            ExprKind::PlanB { value, body, .. } => {
                self.expr(value);
                self.block(body);
            }
            ExprKind::Copy { value, .. } => {
                if let Some(ty) = &value.ty {
                    note(&mut self.copied, ty);
                }
                self.expr(value);
            }
            ExprKind::Join { parts, .. } => {
                if let Some(ty @ Type::Slice(inner, _)) = &e.ty {
                    note(&mut self.slice_concat, ty);
                    note(&mut self.copied, inner);
                    for part in parts {
                        if !matches!(part.ty, Some(Type::Slice(..))) {
                            note(&mut self.slice_append, ty);
                            note(&mut self.slice_prepend, ty);
                        }
                    }
                }
                parts.iter().for_each(|part| self.expr(part));
            }
            ExprKind::ToText { value, .. } => {
                if let Some(ty) = &value.ty {
                    self.note_text(ty);
                }
                self.expr(value)
            }
            ExprKind::ToJson { value, .. } => {
                if let Some(ty) = &value.ty {
                    self.note_json(ty);
                }
                self.expr(value)
            }
            ExprKind::Scan { args, .. } => {
                match (&e.ty, args.len()) {
                    (Some(ty @ Type::Or(number, _)), 2) => {
                        note(&mut self.scanned, number);
                        self.add(ty);
                    }
                    _ => {
                        self.scans = true;
                        self.add(&Type::Maybe(Box::new(Type::Text(None))));
                    }
                }
                args.iter().take(1).for_each(|arg| self.expr(arg));
            }
            ExprKind::Edit { items, op, args } => {
                if let Some(slice @ Type::Slice(..)) = &items.ty {
                    let list = match (op, args.len()) {
                        (EditOp::Add | EditOp::Added, 1) => &mut self.slice_add,
                        (EditOp::Add | EditOp::Added, _) => &mut self.slice_insert,
                        (EditOp::Del | EditOp::Without, 0) => &mut self.slice_pop,
                        (EditOp::Del | EditOp::Without, _) => &mut self.slice_del,
                    };
                    note(list, slice);
                }
                if *op == EditOp::Added {
                    match &items.ty {
                        Some(Type::Slice(item, _)) => note(&mut self.copied, item),
                        Some(Type::Map(key, value, _)) => {
                            note(&mut self.copied, key);
                            note(&mut self.copied, value);
                        }
                        _ => {}
                    }
                }
                self.expr(items);
                args.iter().for_each(|arg| self.expr(arg));
            }
            ExprKind::Spawn { actor, args, .. } => {
                self.uses_sched = true;
                let msg_ty = Type::Named(format!("{}Msg", actor), None);
                self.channels.insert(msg_ty.clone());
                self.add(&msg_ty);
                for arg in args {
                    self.expr(arg);
                }
            }
            ExprKind::SafeBlock(sb) => {
                self.uses_safeblocks = true;
                if let Some(ty) = &e.ty {
                    self.add(ty);
                }
                if let SafeTier::Explicit(targets) = &sb.tier {
                    for target in targets {
                        self.expr(&target.place);
                    }
                }
                if let Some(ms) = &sb.timeout_ms {
                    self.expr(ms);
                }
                self.block(&sb.body);
            }
        }
    }
}

fn block_reads(block: &[Stmt], name: &str) -> bool {
    block.iter().any(|stmt| stmt_reads(stmt, name))
}

fn stmt_reads(stmt: &Stmt, name: &str) -> bool {
    let expr = |e: &Expr| expr_reads(e, name);
    let body = |b: &Block| block_reads(b, name);
    match &stmt.kind {
        StmtKind::Expr(e) => expr(e),
        StmtKind::Step { target, value, .. } => expr(target) || expr(value),
        StmtKind::Send(values) | StmtKind::SetResults(_, values) => values.iter().any(expr),
        StmtKind::Break(_, value) => value.as_deref().is_some_and(expr),
        StmtKind::Assert { condition, message, .. } => {
            expr(condition) || message.as_ref().is_some_and(expr)
        }
        StmtKind::Region { .. } | StmtKind::Continue(_) => false,
        StmtKind::Named(_, inner) => stmt_reads(inner, name),
        StmtKind::Event(e) => {
            e.cond
                .as_ref()
                .is_some_and(|cond| cond.parts().any(|part| expr(&part.value)))
                || body(&e.body)
        }
        StmtKind::Turns(turns) => turns.iter().any(body),
        StmtKind::Binding { init, .. } => init.iter().any(expr),
        StmtKind::Assign(targets, values) => {
            targets.iter().any(|target| target_reads(target, name)) || values.iter().any(expr)
        }
        StmtKind::When(arms, else_b) => {
            arms.iter()
                .any(|arm| arm.cond.parts().any(|part| expr(&part.value)) || body(&arm.body))
                || else_b.as_ref().is_some_and(body)
        }
        StmtKind::Loop(cond, b, finally) => {
            cond.parts().any(|part| expr(&part.value))
                || body(b)
                || finally.as_ref().is_some_and(body)
        }
        StmtKind::Parted(parted) => {
            body(&parted.start)
                || parted
                    .cond
                    .iter()
                    .flat_map(Condition::parts)
                    .any(|part| expr(&part.value))
                || body(&parted.step)
                || body(&parted.body)
                || parted.finally.as_ref().is_some_and(body)
        }
        StmtKind::Block(b) => body(b),
        StmtKind::Each(_, _, range, b, finally) => {
            expr(range) || body(b) || finally.as_ref().is_some_and(body)
        }
        StmtKind::Match(subject, cases) => {
            expr(subject) || cases.iter().any(|case| body(&case.body))
        }
        StmtKind::Select(sel) => {
            sel.arms.iter().any(|arm| {
                let head = match &arm.kind {
                    SelectArmKind::Recv { chan, .. } | SelectArmKind::RecvNone { chan } => {
                        expr(chan)
                    }
                    SelectArmKind::Send { value, chan } => expr(value) || expr(chan),
                    SelectArmKind::After { ms } => expr(ms),
                };
                head || body(&arm.body)
            }) || sel.otherwise.as_ref().is_some_and(body)
        }
    }
}

fn target_reads(target: &Target, name: &str) -> bool {
    match target {
        Target::Discard(_) => false,
        Target::Place(place) => place_reads(place, name),
        Target::Tuple(parts, _) => parts.iter().any(|part| target_reads(part, name)),
    }
}

fn place_reads(target: &Expr, name: &str) -> bool {
    match &target.kind {
        ExprKind::Var(_) => false,
        ExprKind::Field(base, _) => place_reads(base, name),
        ExprKind::Index(base, index) if matches!(base.ty, Some(Type::Array(..))) => {
            place_reads(base, name) || expr_reads(index, name)
        }
        _ => expr_reads(target, name),
    }
}

fn expr_reads(e: &Expr, name: &str) -> bool {
    match &e.kind {
        ExprKind::Spread(inner) => expr_reads(inner, name),
        ExprKind::Var(var) | ExprKind::RegionAfter(var) => var == name,
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Shared { .. }
        | ExprKind::TypeOf(_)
        | ExprKind::TaskValue(_) => false,
        ExprKind::Closure { region, .. } if region == name => true,
        ExprKind::Kept {
            region: Some(region),
            ..
        } if region == name => true,
        ExprKind::Closure { .. } => false,
        ExprKind::Kept { value, .. } => expr_reads(value, name),
        ExprKind::Invoke { callee, args } => {
            expr_reads(callee, name) || args.iter().any(|arg| expr_reads(arg, name))
        }
        ExprKind::New { value, region, .. } => {
            region.as_deref() == Some(name) || expr_reads(value, name)
        }
        ExprKind::Field(inner, item)
            if item.starts_with(check::SAFE_ITEM)
                && e.ty == Some(Type::None)
                && without_effects(inner) =>
        {
            false
        }
        ExprKind::Doing(inner) => {
            e.ty.as_ref().is_some_and(|ty| {
                matches!(ty, Type::Commitment(c) if c.regions().contains(&name))
            }) || expr_reads(inner, name)
        }
        ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Deref(inner)
        | ExprKind::Ref(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Own(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner) => expr_reads(inner, name),
        ExprKind::ErrPipe { value, step, .. } => expr_reads(value, name) || expr_reads(step, name),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::Repeat { value: a, count: b } => expr_reads(a, name) || expr_reads(b, name),
        ExprKind::Range(a, b, step, _) => {
            expr_reads(a, name) || expr_reads(b, name) || step.as_deref().is_some_and(|s| expr_reads(s, name))
        }
        ExprKind::Call {
            name: callee, args, ..
        } => {
            ((callee == "then" || callee == "recover")
                && e.ty.as_ref().is_some_and(|ty| {
                    matches!(ty, Type::Commitment(c) if c.regions().contains(&name))
                }))
                || args.iter().any(|arg| expr_reads(arg, name))
        }
        ExprKind::Construct { args, .. }
        | ExprKind::Array(args)
        | ExprKind::Tuple(args) => args.iter().any(|arg| expr_reads(arg, name)),
        ExprKind::MethodCall { value, args, .. } => {
            expr_reads(value, name) || args.iter().any(|arg| expr_reads(arg, name))
        }
        ExprKind::StructInit { fields, .. } => {
            fields.iter().any(|field| expr_reads(&field.value, name))
        }
        ExprKind::Pairs(pairs) => pairs
            .iter()
            .any(|(key, value)| expr_reads(key, name) || expr_reads(value, name)),
        ExprKind::MapOp {
            map, key, region, ..
        } => {
            region.as_deref() == Some(name)
                || expr_reads(map, name)
                || key.as_deref().is_some_and(|key| expr_reads(key, name))
        }
        ExprKind::PlanB { value, body, .. } => expr_reads(value, name) || block_reads(body, name),
        ExprKind::Choice(stmt) => block_reads(std::slice::from_ref(stmt), name),
        ExprKind::LoopValue(value) => block_reads(std::slice::from_ref(&value.stmt), name),
        ExprKind::Scan { args, region, .. } => {
            region.as_deref() == Some(name) || args.iter().take(1).any(|arg| expr_reads(arg, name))
        }
        ExprKind::Join { parts, region, .. } => {
            region == name || parts.iter().any(|part| expr_reads(part, name))
        }
        ExprKind::ToText { value, region, .. }
        | ExprKind::ToJson { value, region, .. } => region == name || expr_reads(value, name),
        ExprKind::Copy { value, region, .. } | ExprKind::Shortcut { value, region, .. } => {
            region.as_deref() == Some(name) || expr_reads(value, name)
        }
        ExprKind::Edit { items, op, args } => {
            let region = match &items.ty {
                Some(Type::Slice(_, Some(region))) if *op == EditOp::Add => region == name,
                _ => false,
            };
            region || expr_reads(items, name) || args.iter().any(|arg| expr_reads(arg, name))
        }
        ExprKind::Spawn { args, .. } => args.iter().any(|arg| expr_reads(arg, name)),
        ExprKind::SafeBlock(sb) => {
            let in_targets = match &sb.tier {
                SafeTier::Implicit => false,
                SafeTier::Explicit(targets) => targets.iter().any(|t| expr_reads(&t.place, name)),
            };
            let in_timeout = sb.timeout_ms.as_ref().is_some_and(|ms| expr_reads(ms, name));
            in_targets || in_timeout || block_reads(&sb.body, name)
        }
    }
}

fn block_has_doing(block: &[Stmt]) -> bool {
    block.iter().any(stmt_has_doing)
}

fn stmt_has_doing(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Expr(e) => expr_has_doing(e),
        StmtKind::Step { target, value, .. } => expr_has_doing(target) || expr_has_doing(value),
        StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
            values.iter().any(expr_has_doing)
        }
        StmtKind::Break(_, value) => value.as_deref().is_some_and(expr_has_doing),
        StmtKind::Assert { condition, message, .. } => {
            expr_has_doing(condition) || message.as_ref().is_some_and(expr_has_doing)
        }
        StmtKind::Region { .. } | StmtKind::Continue(_) => false,
        StmtKind::Named(_, inner) => stmt_has_doing(inner),
        StmtKind::Event(e) => {
            e.cond
                .as_ref()
                .is_some_and(|cond| cond.parts().any(|part| expr_has_doing(&part.value)))
                || block_has_doing(&e.body)
        }
        StmtKind::Turns(turns) => turns.iter().any(|b| block_has_doing(b)),
        StmtKind::Binding { names, init, .. } => {
            names.iter().any(|b| {
                b.ty.as_ref().is_some_and(|t| {
                    matches!(t, Type::Maybe(m) if matches!(m.as_ref(), Type::Commitment(_)))
                })
            }) || init.iter().any(expr_has_doing)
        }
        StmtKind::Assign(targets, values) => {
            targets.iter().any(target_has_doing) || values.iter().any(expr_has_doing)
        }
        StmtKind::When(arms, else_b) => {
            arms.iter()
                .any(|arm| arm.cond.parts().any(|p| expr_has_doing(&p.value)) || block_has_doing(&arm.body))
                || else_b.as_deref().is_some_and(block_has_doing)
        }
        StmtKind::Loop(cond, body, finally) => {
            cond.parts().any(|p| expr_has_doing(&p.value))
                || block_has_doing(body)
                || finally.as_deref().is_some_and(block_has_doing)
        }
        StmtKind::Parted(parted) => {
            block_has_doing(&parted.start)
                || parted
                    .cond
                    .iter()
                    .flat_map(Condition::parts)
                    .any(|p| expr_has_doing(&p.value))
                || block_has_doing(&parted.step)
                || block_has_doing(&parted.body)
                || parted.finally.as_deref().is_some_and(block_has_doing)
        }
        StmtKind::Block(b) => block_has_doing(b),
        StmtKind::Each(_, _, range, b, finally) => {
            expr_has_doing(range)
                || block_has_doing(b)
                || finally.as_deref().is_some_and(block_has_doing)
        }
        StmtKind::Match(subject, cases) => {
            expr_has_doing(subject) || cases.iter().any(|c| block_has_doing(&c.body))
        }
        StmtKind::Select(sel) => {
            sel.arms.iter().any(|arm| {
                let head = match &arm.kind {
                    SelectArmKind::Recv { chan, .. } | SelectArmKind::RecvNone { chan } => {
                        expr_has_doing(chan)
                    }
                    SelectArmKind::Send { value, chan } => {
                        expr_has_doing(value) || expr_has_doing(chan)
                    }
                    SelectArmKind::After { ms } => expr_has_doing(ms),
                };
                head || block_has_doing(&arm.body)
            }) || sel.otherwise.as_deref().is_some_and(block_has_doing)
        }
    }
}

fn target_has_doing(target: &Target) -> bool {
    match target {
        Target::Discard(_) => false,
        Target::Place(place) => expr_has_doing(place),
        Target::Tuple(parts, _) => parts.iter().any(target_has_doing),
    }
}

fn expr_has_doing(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Doing(_) => true,
        ExprKind::Spread(inner)
        | ExprKind::Kept { value: inner, .. }
        | ExprKind::Field(inner, _)
        | ExprKind::Unary(_, inner)
        | ExprKind::ChanRecv(inner)
        | ExprKind::Deref(inner)
        | ExprKind::Ref(inner)
        | ExprKind::Fail(inner)
        | ExprKind::Own(inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner)
        | ExprKind::Pipe(inner)
        | ExprKind::Piped(inner)
        | ExprKind::Try(inner)
        | ExprKind::ToText { value: inner, .. }
        | ExprKind::ToJson { value: inner, .. }
        | ExprKind::Copy { value: inner, .. }
        | ExprKind::Shortcut { value: inner, .. } => expr_has_doing(inner),
        ExprKind::ErrPipe { value, step, .. } => expr_has_doing(value) || expr_has_doing(step),
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Var(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::Shared { .. }
        | ExprKind::TypeOf(_)
        | ExprKind::TaskValue(_)
        | ExprKind::Closure { .. } => false,
        ExprKind::Invoke { callee, args } => {
            expr_has_doing(callee) || args.iter().any(expr_has_doing)
        }
        ExprKind::New { value, .. } => expr_has_doing(value),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::ChanSend(a, b)
        | ExprKind::Binary(_, a, b)
        | ExprKind::Repeat { value: a, count: b } => expr_has_doing(a) || expr_has_doing(b),
        ExprKind::Range(a, b, step, _) => {
            expr_has_doing(a) || expr_has_doing(b) || step.as_deref().is_some_and(expr_has_doing)
        }
        ExprKind::Call { name, args, .. } => {
            matches!(
                (name.as_str(), args.first().and_then(|a| a.ty.as_ref())),
                ("then" | "recover", Some(Type::Commitment(_)))
            ) || args.iter().any(expr_has_doing)
        }
        ExprKind::Construct { args, .. }
        | ExprKind::Array(args)
        | ExprKind::Tuple(args)
        | ExprKind::Scan { args, .. }
        | ExprKind::Join { parts: args, .. }
        | ExprKind::Spawn { args, .. } => args.iter().any(expr_has_doing),
        ExprKind::MethodCall { value, args, .. } => {
            expr_has_doing(value) || args.iter().any(expr_has_doing)
        }
        ExprKind::StructInit { fields, .. } => fields.iter().any(|f| expr_has_doing(&f.value)),
        ExprKind::Pairs(pairs) => pairs
            .iter()
            .any(|(k, v)| expr_has_doing(k) || expr_has_doing(v)),
        ExprKind::MapOp { map, key, .. } => {
            expr_has_doing(map) || key.as_deref().is_some_and(expr_has_doing)
        }
        ExprKind::PlanB { value, body, .. } => expr_has_doing(value) || block_has_doing(body),
        ExprKind::Choice(stmt) => stmt_has_doing(stmt),
        ExprKind::LoopValue(lv) => stmt_has_doing(&lv.stmt),
        ExprKind::Edit { items, args, .. } => {
            expr_has_doing(items) || args.iter().any(expr_has_doing)
        }
        ExprKind::SafeBlock(sb) => {
            let in_targets = match &sb.tier {
                SafeTier::Implicit => false,
                SafeTier::Explicit(targets) => targets.iter().any(|t| expr_has_doing(&t.place)),
            };
            let in_timeout = sb.timeout_ms.as_ref().is_some_and(expr_has_doing);
            in_targets || in_timeout || block_has_doing(&sb.body)
        }
    }
}

fn type_name(item: &Item) -> Option<&str> {
    match item {
        Item::Shape(s) if !s.types.is_empty() => None,
        Item::Shape(s) if s.name == START_VALUES => None,
        Item::Shape(s) => Some(&s.name),
        Item::Kind(k) if !k.types.is_empty() => None,
        Item::Kind(k) => Some(&k.name),
        Item::Task(_) | Item::Macro(_) | Item::GlobalRegion(_) | Item::Actor(_) | Item::Event(_) => None,
    }
}

enum TypeDef<'a> {
    Item(&'a Item),
    ActorMsg(&'a KindDef),
    Compound(&'a Type),
}

fn value_dependencies(ty: &Type) -> Vec<String> {
    match ty {
        Type::Named(name, _) => vec![mangle(name)],
        Type::Maybe(inner) if is_pointer(inner) => Vec::new(),
        Type::Maybe(_)
        | Type::Or(..)
        | Type::Results(_)
        | Type::Tuple(_)
        | Type::Array(..)
        | Type::Slice(..)
        | Type::Safe(_) => vec![c_type(ty)],
        _ => Vec::new(),
    }
}

fn type_order<'a>(items: &'a [Item], actor_msgs: &'a [KindDef], compounds: &'a [Type]) -> Result<Vec<TypeDef<'a>>> {
    let mut by_name: HashMap<String, TypeDef<'a>> = HashMap::new();
    let mut names = Vec::new();
    for item in items {
        if let Some(name) = type_name(item) {
            names.push(mangle(name));
            by_name.insert(mangle(name), TypeDef::Item(item));
        }
    }
    for k in actor_msgs {
        let name = mangle(&k.name);
        names.push(name.clone());
        by_name.insert(name, TypeDef::ActorMsg(k));
    }
    for ty in compounds {
        names.push(compound_name(ty));
        by_name.insert(compound_name(ty), TypeDef::Compound(ty));
    }
    let mut finished = HashMap::new();
    let mut order = Vec::new();
    for name in &names {
        visit_type(name, &mut by_name, &mut finished, &mut order)?;
    }
    Ok(order)
}

/// Depth-first step of `type_order`, from `root`. `finished` maps a type to
/// `false` while its dependencies are being emitted and `true` once it is in
/// `order`. The search keeps its own stack, so a long chain of types can't
/// overflow the compiler's.
fn visit_type<'a>(
    root: &str,
    by_name: &mut HashMap<String, TypeDef<'a>>,
    finished: &mut HashMap<String, bool>,
    order: &mut Vec<TypeDef<'a>>,
) -> Result<()> {
    let mut stack: Vec<(String, TypeDef<'a>, Vec<String>)> = Vec::new();
    let mut next = Some(root.to_string());
    loop {
        if let Some(name) = next.take() {
            match finished.get(&name) {
                Some(true) => {}
                Some(false) => {
                    return Err(Error::internal(format!(
                        "type '{}' contains itself by value",
                        name
                    )));
                }
                None => {
                    if let Some(def) = by_name.remove(&name) {
                        finished.insert(name.clone(), false);
                        let mut dependencies = dependencies_of(&def);
                        dependencies.reverse();
                        stack.push((name, def, dependencies));
                    }
                }
            }
        }
        let Some((_, _, dependencies)) = stack.last_mut() else {
            return Ok(());
        };
        match dependencies.pop() {
            Some(dependency) => next = Some(dependency),
            None => {
                if let Some((name, def, _)) = stack.pop() {
                    finished.insert(name, true);
                    order.push(def);
                }
            }
        }
    }
}

fn kind_value_dependencies(k: &KindDef) -> Vec<String> {
    k.variants
        .iter()
        .flat_map(|v| &v.payload)
        .flat_map(|f| value_dependencies(&f.ty))
        .collect()
}

fn dependencies_of(def: &TypeDef) -> Vec<String> {
    match def {
        TypeDef::Item(Item::Shape(s)) => s
            .fields
            .iter()
            .flat_map(|f| value_dependencies(&f.ty))
            .collect(),
        TypeDef::Item(Item::Kind(k)) => kind_value_dependencies(k),
        TypeDef::ActorMsg(k) => kind_value_dependencies(k),
        TypeDef::Item(Item::Task(_) | Item::Macro(_) | Item::GlobalRegion(_) | Item::Actor(_) | Item::Event(_)) => Vec::new(),
        TypeDef::Compound(Type::Maybe(inner)) => value_dependencies(inner),
        TypeDef::Compound(Type::Or(value, error)) => value_dependencies(value)
            .into_iter()
            .chain(value_dependencies(error))
            .collect(),
        TypeDef::Compound(Type::Results(types) | Type::Tuple(types)) => {
            types.iter().flat_map(value_dependencies).collect()
        }
        TypeDef::Compound(Type::Array(items, _)) => value_dependencies(items),
        TypeDef::Compound(Type::Safe(inner)) => value_dependencies(inner),
        TypeDef::Compound(Type::Map(key, value, _)) => value_dependencies(key)
            .into_iter()
            .chain(value_dependencies(value))
            .collect(),
        TypeDef::Compound(_) => Vec::new(),
    }
}

fn changes_nothing(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Macro { .. }
        | ExprKind::Var(_)
        | ExprKind::Shared { .. }
        | ExprKind::TaskValue(_) => true,
        ExprKind::Piped(_) => true,
        ExprKind::Field(inner, _)
        | ExprKind::Deref(inner)
        | ExprKind::Ref(inner)
        | ExprKind::Unary(_, inner)
        | ExprKind::Wrap(inner)
        | ExprKind::Widen(inner) => changes_nothing(inner),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::Binary(_, a, b) => changes_nothing(a) && changes_nothing(b),
        ExprKind::Range(a, b, step, _) => {
            changes_nothing(a) && changes_nothing(b) && step.as_deref().is_none_or(changes_nothing)
        }
        ExprKind::Array(items) | ExprKind::Tuple(items) => items.iter().all(changes_nothing),
        _ => false,
    }
}

/// A parameter that never changes, of a type larger than this many bytes, is
/// passed by a hidden pointer, `const T*`, to where the caller keeps the value
/// (or to a copy the call makes), rather than copied into the task: the task
/// can't change it, and the call makes sure nothing else does while the task
/// runs (see `Generator::gen_call`). The user chose 64 bytes: eight words.
pub const HIDDEN_ABOVE: usize = 64;

fn is_pointer_param(p: &Field, alters: bool) -> bool {
    p.passing.is_ref() || (alters && p.name == THIS)
}

/// Whether parameter `p` of `t` is a copy of the task's own, which the task
/// makes from the value it is given, under the name `given_name`: one given as
/// a value (`x: T`, `fixed x`, `flex x`, and `.this` of a method that changes
/// nothing), not one the task reads where the caller keeps it (`hidden`) or
/// through a pointer. A parameter given as a value is a place of the task's own
/// in C too, but an optimizing C compiler may read it where the caller keeps
/// the value when the task never changes it, so its address, which a strict
/// copy's `&x` and `==` read, could be the caller's. A local's never is. A
/// native task's C is the runtime's, which takes its values as they are.
fn owns_copy(t: &TaskDef, p: &Field, alters: bool, hidden: bool) -> bool {
    !t.native && !hidden && !is_pointer_param(p, alters) && p.ty != Type::Region
}

fn given_name(name: &str) -> String {
    format!("vela__given__{}", name.trim_start_matches('.'))
}

fn kept_task_name(name: &str) -> String {
    format!("vela__kept_task__{}", mangle(name))
}

const KEPT_PARAM: &str = "vela__kept";

fn signature(
    t: &TaskDef,
    alters: bool,
    hidden: &[bool],
    is_shape: &dyn Fn(&str) -> bool,
) -> String {
    let params: Vec<String> = t
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let param_name = if p.name == DISCARD {
                format!("vela__discard_{}", i)
            } else {
                c_ident(&p.name)
            };
            if hidden.get(i).copied().unwrap_or(false) {
                return format!("const {}* {}", c_type(&p.ty), param_name);
            }
            // A method that changes the value it is called on is given the
            // place it is in, so what it writes is what the caller holds, and
            // so is a `flex&` parameter.
            // A `fixed&` one is only read there, so it is given a place that
            // never changes as well: `T const*`, which for a pointer is a
            // pointer that stays, not what it points to (`T* const*`). So is a
            // `bind&` one of a type with no contents, which acts as `fixed&`.
            if p.passing.is_safe() {
                return format!(
                    "{}* {}",
                    c_type(&Type::Safe(Box::new(p.ty.clone()))),
                    param_name
                );
            }
            if p.passing == Passing::FixedRef
                || (p.passing == Passing::BindRef && !has_contents(&p.ty, is_shape))
            {
                return format!("{} const* {}", c_type(&p.ty), param_name);
            }
            if is_pointer_param(p, alters) {
                return format!("{}* {}", c_type(&p.ty), param_name);
            }
            if p.name != DISCARD && owns_copy(t, p, alters, false) {
                return format!("{} {}", c_type(&p.ty), given_name(&p.name));
            }
            format!("{} {}", c_type(&p.ty), param_name)
        })
        .collect();
    let params: Vec<String> = t
        .kept
        .as_ref()
        .map(|_| format!("void* {}", KEPT_PARAM))
        .into_iter()
        .chain(params)
        .collect();
    // `()` in C declares a function with unspecified parameters; `(void)` means none.
    let params = if params.is_empty() {
        "void".to_string()
    } else {
        params.join(", ")
    };
    let prefix = if t.name == "main" {
        ""
    } else {
        "VELA__RT__MAYBE_UNUSED static "
    };
    format!("{}{} {}({})", prefix, c_type(&t.ret), mangle(&t.name), params)
}

// C name mangling conventions (user identifiers start ASCII and reject `__`):
//   vela_<name> / vela_<mod>__0__<name>   tasks, shapes, kinds (`/` -> __1__, `..` -> __2__)
//   vela__<name>                         keyword-escaped locals, compound types, helpers
// Regions are erased from C types (`^int@a` and `^int@b` both lower to `int64_t*`).

fn adapter_name(name: &str) -> String {
    format!("{}__as_value", mangle(name))
}

fn mangle(name: &str) -> String {
    format!("vela_{}", c_name(name))
}

fn tag_type(kind: &str) -> String {
    format!("vela_{}__Tag", c_name(kind))
}

/// The C name of shared field `field` of shape `shape`: a variable of its own,
/// one for the whole program. No Vela name contains `__`, so it is no other
/// name. (Kept apart from `gen_expr`, whose frame is on the stack once per
/// nesting level.)
#[inline(never)]
fn shared_name(shape: &str, field: &str) -> String {
    format!("vela_{}__shared_{}", c_name(shape), field)
}

fn macro_name(name: &str) -> String {
    format!("VELA_MACRO_{}", c_name(name))
}

fn tag_value(kind: &str, tag: &str) -> String {
    format!("vela_{}__tag_{}", c_name(kind), tag)
}

fn c_name(name: &str) -> String {
    flat_name(name)
}

fn c_ident(name: &str) -> String {
    if name == "global" {
        return "vela__global_region".to_string();
    }
    if name == THIS {
        return "vela__this".to_string();
    }
    if name == FAILURE_VAL {
        return "vela__failure".to_string();
    }
    if collides_with_c(name) {
        format!("vela__{}", name)
    } else {
        name.to_string()
    }
}

fn collides_with_c(name: &str) -> bool {
    C_RESERVED.contains(&name)
        || name.starts_with("vela_")
        || name.ends_with("_t")
        || name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

const C_RESERVED: &[&str] = &[
    "alignas",
    "alignof",
    "auto",
    "bool",
    "break",
    "case",
    "char",
    "const",
    "constexpr",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "false",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "nullptr",
    "register",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "struct",
    "switch",
    "thread_local",
    "true",
    "typedef",
    "typeof",
    "typeof_unqual",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
    "asm",
    "complex",
    "errno",
    "imaginary",
    "linux",
    "math_errhandling",
    "noreturn",
    "stderr",
    "stdin",
    "stdout",
    "unix",
    "L_tmpnam",
];

fn c_type(ty: &Type) -> String {
    match ty {
        Type::Param(name) => format!("/*type {}*/", name),
        Type::Group(name) => format!("/*group {}*/", name),
        Type::Applied(applied) => format!("/*shape {}*/", applied.name),
        Type::Unknown => "/*unknown type*/".to_string(),
        Type::Int => "int64_t".to_string(),
        Type::Int8 => "int8_t".to_string(),
        Type::Int16 => "int16_t".to_string(),
        Type::Int32 => "int32_t".to_string(),
        Type::Unit | Type::Char => "uint8_t".to_string(),
        Type::Uint16 => "uint16_t".to_string(),
        Type::Uint32 => "uint32_t".to_string(),
        Type::Uint64 => "uint64_t".to_string(),
        Type::Float => "double".to_string(),
        Type::Float32 => "float".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Text(_) => "vela__rt__text".to_string(),
        Type::Nothing => "void".to_string(),
        Type::None => "void*".to_string(),
        Type::Ptr(t, _) => format!("{}*", c_type(t)),
        Type::Named(n, _) => mangle(n),
        Type::Region => "vela__rt__region*".to_string(),
        Type::Range(t) => format!("/*range<{}>*/", c_type(t)),
        // A `maybe` pointer is the pointer itself, with `NULL` for none.
        Type::Maybe(inner) if is_pointer(inner) => c_type(inner),
        Type::Maybe(inner) => format!("vela__maybe__{}", type_word(inner)),
        Type::Or(value, error) => format!("vela__or__{}__{}", type_word(value), type_word(error)),
        Type::Fail(error) => c_type(error),
        Type::Chan(_) | Type::Commitment(_) | Type::Actor(_) => "vela__chan_t".to_string(),
        Type::Own(inner) => c_type(inner),
        Type::Safe(inner) => format!("vela__safe__{}", type_word(inner)),
        Type::Results(_) | Type::Tuple(_) | Type::Array(..) | Type::Slice(..) => {
            format!("vela__{}", type_word(ty))
        }
        Type::Map(..) => format!("vela__{}*", type_word(ty)),
        Type::Task(_) | Type::Closure(_) => format!("vela__{}", type_word(ty)),
    }
}

fn compound_name(ty: &Type) -> String {
    match ty {
        Type::Map(..) => format!("vela__{}", type_word(ty)),
        Type::Own(inner) => compound_name(inner),
        other => c_type(other),
    }
}

fn is_scalar_map_key(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Int
            | Type::Int8
            | Type::Int16
            | Type::Int32
            | Type::Unit
            | Type::Uint16
            | Type::Uint32
            | Type::Uint64
            | Type::Char
            | Type::Bool
            | Type::Ptr(..)
    )
}

fn is_pure_map_expr(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Var(_)
        | ExprKind::Shared { .. } => true,
        ExprKind::Field(base, _) | ExprKind::Deref(base) | ExprKind::Unary(_, base)
        | ExprKind::Widen(base) => is_pure_map_expr(base),
        ExprKind::Binary(_, a, b) => is_pure_map_expr(a) && is_pure_map_expr(b),
        _ => false,
    }
}

fn same_pure_expr(a: &Expr, b: &Expr) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::IntLit(x), ExprKind::IntLit(y)) => x == y,
        (ExprKind::CharLit(x), ExprKind::CharLit(y)) => x == y,
        (ExprKind::BoolLit(x), ExprKind::BoolLit(y)) => x == y,
        (ExprKind::TextLit(x), ExprKind::TextLit(y)) => x == y,
        (ExprKind::Var(x), ExprKind::Var(y)) => x == y,
        (
            ExprKind::Shared { shape: s1, field: f1 },
            ExprKind::Shared { shape: s2, field: f2 },
        ) => s1 == s2 && f1 == f2,
        (ExprKind::Field(b1, f1), ExprKind::Field(b2, f2)) => f1 == f2 && same_pure_expr(b1, b2),
        (ExprKind::Deref(x), ExprKind::Deref(y)) | (ExprKind::Widen(x), ExprKind::Widen(y)) => {
            same_pure_expr(x, y)
        }
        (ExprKind::Unary(op1, x), ExprKind::Unary(op2, y)) => op1 == op2 && same_pure_expr(x, y),
        (ExprKind::Binary(op1, l1, r1), ExprKind::Binary(op2, l2, r2)) => {
            op1 == op2 && same_pure_expr(l1, l2) && same_pure_expr(r1, r2)
        }
        _ => false,
    }
}

fn is_pure_plan_b_body(body: &[Stmt]) -> bool {
    match body {
        [stmt] => match &stmt.kind {
            StmtKind::Expr(e) => is_pure_map_expr(e),
            StmtKind::Send(values) => matches!(values.as_slice(), [e] if is_pure_map_expr(e)),
            _ => false,
        },
        _ => false,
    }
}

fn find_rmw_plan_b(rhs: &Expr, map: &Expr, key: &Expr) -> Option<*const Expr> {
    match &rhs.kind {
        ExprKind::PlanB {
            value,
            error: None,
            body,
        } => {
            if let ExprKind::Lookup(lmap, lkey) = &value.kind
                && same_pure_expr(lmap, map)
                && same_pure_expr(lkey, key)
                && is_pure_plan_b_body(body)
            {
                Some(rhs as *const Expr)
            } else {
                None
            }
        }
        ExprKind::Unary(_, inner) | ExprKind::Widen(inner) => find_rmw_plan_b(inner, map, key),
        ExprKind::Binary(op, l, r) => {
            if matches!(op, BinaryOp::And | BinaryOp::Or) {
                return find_rmw_plan_b(l, map, key);
            }
            match (find_rmw_plan_b(l, map, key), find_rmw_plan_b(r, map, key)) {
                (Some(found), None) | (None, Some(found)) => Some(found),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_safe_rmw_expr(e: &Expr, plan_b: *const Expr) -> bool {
    if std::ptr::eq(e, plan_b) {
        return true;
    }
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Var(_)
        | ExprKind::Shared { .. } => true,
        ExprKind::Unary(_, inner) | ExprKind::Widen(inner) => is_safe_rmw_expr(inner, plan_b),
        ExprKind::Binary(_, l, r) => is_safe_rmw_expr(l, plan_b) && is_safe_rmw_expr(r, plan_b),
        _ => false,
    }
}

fn map_iter_may_mutate(body: &[Stmt]) -> bool {
    body.iter().any(stmt_may_mutate_map)
}

fn target_may_mutate_map(target: &Target) -> bool {
    match target {
        Target::Discard(_) => false,
        Target::Place(p) => matches!(p.kind, ExprKind::Index(..)) || expr_may_mutate_map(p),
        Target::Tuple(items, _) => items.iter().any(target_may_mutate_map),
    }
}

fn stmt_may_mutate_map(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Assign(targets, values) => {
            targets.iter().any(target_may_mutate_map)
                || values.iter().any(expr_may_mutate_map)
        }
        StmtKind::Step { target, value, .. } => {
            matches!(target.kind, ExprKind::Index(..))
                || expr_may_mutate_map(target)
                || expr_may_mutate_map(value)
        }
        StmtKind::Expr(e) => expr_may_mutate_map(e),
        StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
            values.iter().any(expr_may_mutate_map)
        }
        StmtKind::Binding { init, .. } => init.iter().any(expr_may_mutate_map),
        StmtKind::Block(body) => map_iter_may_mutate(body),
        StmtKind::When(arms, else_b) => {
            arms.iter().any(|arm| {
                arm.cond.parts().any(|p| expr_may_mutate_map(&p.value))
                    || map_iter_may_mutate(&arm.body)
            }) || else_b.as_deref().is_some_and(map_iter_may_mutate)
        }
        StmtKind::Match(subj, cases) => {
            expr_may_mutate_map(subj)
                || cases.iter().any(|c| map_iter_may_mutate(&c.body))
        }
        StmtKind::Select(_) => true,
        StmtKind::Loop(cond, body, finally) => {
            cond.parts().any(|c| expr_may_mutate_map(&c.value))
                || map_iter_may_mutate(body)
                || finally.as_deref().is_some_and(map_iter_may_mutate)
        }
        StmtKind::Parted(parted) => {
            map_iter_may_mutate(&parted.start)
                || parted
                    .cond
                    .as_ref()
                    .is_some_and(|c| c.parts().any(|p| expr_may_mutate_map(&p.value)))
                || map_iter_may_mutate(&parted.step)
                || map_iter_may_mutate(&parted.body)
                || parted.finally.as_deref().is_some_and(map_iter_may_mutate)
        }
        StmtKind::Each(_, _, src, body, finally) => {
            expr_may_mutate_map(src)
                || map_iter_may_mutate(body)
                || finally.as_deref().is_some_and(map_iter_may_mutate)
        }
        StmtKind::Turns(blocks) => blocks.iter().any(|b| map_iter_may_mutate(b)),
        StmtKind::Named(_, inner) => stmt_may_mutate_map(inner),
        StmtKind::Break(_, val) => val.as_deref().is_some_and(expr_may_mutate_map),
        StmtKind::Continue(_) | StmtKind::Region { .. } => false,
        StmtKind::Event(_) => true,
        StmtKind::Assert { condition, message, .. } => {
            expr_may_mutate_map(condition) || message.as_ref().is_some_and(expr_may_mutate_map)
        }
    }
}

fn expr_may_mutate_map(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit
        | ExprKind::Var(_)
        | ExprKind::TaskValue(_)
        | ExprKind::Shared { .. }
        | ExprKind::TypeOf(_)
        | ExprKind::RegionAfter(_)
        | ExprKind::Closure { .. } => false,
        ExprKind::Macro { value, .. }
        | ExprKind::Kept { value, .. }
        | ExprKind::Spread(value)
        | ExprKind::Field(value, _)
        | ExprKind::Deref(value)
        | ExprKind::Ref(value)
        | ExprKind::Own(value)
        | ExprKind::Unary(_, value)
        | ExprKind::New { value, .. }
        | ExprKind::Shortcut { value, .. }
        | ExprKind::Widen(value)
        | ExprKind::Try(value)
        | ExprKind::Wrap(value)
        | ExprKind::Copy { value, .. } => expr_may_mutate_map(value),
        ExprKind::Index(a, b)
        | ExprKind::Lookup(a, b)
        | ExprKind::Binary(_, a, b) => expr_may_mutate_map(a) || expr_may_mutate_map(b),
        ExprKind::Repeat { value, count } => {
            expr_may_mutate_map(value) || expr_may_mutate_map(count)
        }
        ExprKind::Range(a, b, step, _) => {
            expr_may_mutate_map(a)
                || expr_may_mutate_map(b)
                || step.as_deref().is_some_and(expr_may_mutate_map)
        }
        ExprKind::Array(xs) | ExprKind::Tuple(xs) | ExprKind::Join { parts: xs, .. } => {
            xs.iter().any(expr_may_mutate_map)
        }
        ExprKind::Pairs(pairs) => {
            pairs.iter().any(|(k, v)| expr_may_mutate_map(k) || expr_may_mutate_map(v))
        }
        ExprKind::StructInit { fields, .. } => {
            fields.iter().any(|f| expr_may_mutate_map(&f.value))
        }
        ExprKind::Construct { args, .. } => args.iter().any(expr_may_mutate_map),
        ExprKind::PlanB { value, body, .. } => {
            expr_may_mutate_map(value) || map_iter_may_mutate(body)
        }
        ExprKind::Call { .. }
        | ExprKind::Invoke { .. }
        | ExprKind::MethodCall { .. }
        | ExprKind::Edit { .. }
        | ExprKind::Choice(_)
        | ExprKind::LoopValue(_)
        | ExprKind::SafeBlock(_)
        | ExprKind::Spawn { .. }
        | ExprKind::ChanRecv(_)
        | ExprKind::ChanSend(_, _)
        | ExprKind::Doing(_)
        | ExprKind::MapOp { .. }
        | ExprKind::Pipe(_)
        | ExprKind::Piped(_)
        | ExprKind::ErrPipe { .. }
        | ExprKind::Fail(_)
        | ExprKind::Scan { .. }
        | ExprKind::ToText { .. }
        | ExprKind::ToJson { .. } => true,
    }
}

fn item_type(ty: &Type) -> &Type {
    match ty {
        Type::Array(items, _) | Type::Slice(items, _) => items,
        Type::Own(inner) => item_type(inner),
        other => other,
    }
}

fn item_helper(what: &str, ty: &Type) -> String {
    format!("vela__{}__{}", what, type_word(ty))
}

fn array_concat_helper(l: &Type, r: &Type) -> String {
    format!("vela__concat__array__{}__{}", type_word(l), type_word(r))
}

fn array_repeat_helper(arr: &Type, count: u64) -> String {
    format!("vela__repeat__array__{}__{}", type_word(arr), count)
}

fn lookup_item(ty: &Type) -> Type {
    match ty {
        Type::Text(_) => Type::Char,
        Type::Array(items, _) | Type::Slice(items, _) => items.without_regions(),
        other => other.clone(),
    }
}

fn lookup_key(ty: &Type) -> Type {
    match ty.without_regions() {
        Type::Array(items, _) => Type::Array(items, 0),
        other => other,
    }
}

/// Unwraps `Wrap`/`Widen`/`Kept` wrappers to locate the underlying piped expression.
fn piped_value(call: &Expr) -> Option<&Expr> {
    let (ExprKind::Call { args, .. }
    | ExprKind::Invoke { args, .. }
    | ExprKind::Construct { args, .. }) = &call.kind
    else {
        return None;
    };
    args.iter().find_map(|arg| {
        let mut arg = arg;
        loop {
            match &arg.kind {
                ExprKind::Piped(value) => return Some(value.as_ref()),
                ExprKind::Wrap(inner)
                | ExprKind::Widen(inner)
                | ExprKind::Kept { value: inner, .. } => arg = inner,
                _ => return None,
            }
        }
    })
}

fn widen_helper(from: &Type, to: &Type) -> String {
    format!(
        "vela__widen__{}__into__{}",
        type_word(&from.without_regions()),
        type_word(&to.without_regions())
    )
}

fn copy_helper(what: &str, ty: &Type) -> String {
    format!("vela__{}__{}", what, type_word(&ty.without_regions()))
}

/// The type whose fix a value of type `ty` takes: a `maybe` pointer is the
/// pointer itself in C, `NULL` for none.
fn fix_type(ty: &Type) -> Type {
    match ty.without_regions() {
        Type::Maybe(inner) if is_pointer(&inner) => *inner,
        other => other,
    }
}

/// Formats a float so C always reads it as a `double` literal: `3.0` rather
/// than `3` (which C would treat as an integer), and exponent form such as
/// `1e300` for very large or small magnitudes. The lexer rejects non-finite
/// literals, so `inf`/`NaN` never reach here.
fn c_float_literal(n: f64) -> String {
    format!("{:?}", n)
}

/// Escapes text for a C string literal. Everything outside printable ASCII
/// (control characters, NUL, and each byte of a non-ASCII character) becomes a
/// three-digit octal escape, which, unlike `\x`, can't absorb the characters
/// after it; `?` is escaped so C never sees a trigraph such as `??!`.
fn escape_c_string(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            b'?' => out.push_str("\\?"),
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            b' '..=b'~' => out.push(char::from(byte)),
            _ => out.push_str(&format!("\\{:03o}", byte)),
        }
    }
    out
}

fn narrow_of(ty: &Type) -> Option<&'static str> {
    match ty {
        Type::Int8 => Some("vela__rt__int8_of"),
        Type::Int16 => Some("vela__rt__int16_of"),
        Type::Int32 => Some("vela__rt__int32_of"),
        Type::Unit => Some("vela__rt__unit_of"),
        Type::Uint16 => Some("vela__rt__uint16_of"),
        Type::Uint32 => Some("vela__rt__uint32_of"),
        _ => None,
    }
}

fn checked_int_helper(op: BinaryOp, e: &Expr, r: &Expr) -> Result<Option<&'static str>> {
    if *e.ty()? != Type::Int {
        return Ok(None);
    }
    let safe_divisor = int_value(r).is_some_and(|divisor| divisor != 0 && divisor != -1);
    Ok(match op {
        BinaryOp::Add => Some("add"),
        BinaryOp::Sub => Some("sub"),
        BinaryOp::Mul => Some("mul"),
        BinaryOp::Div if !safe_divisor => Some("div"),
        BinaryOp::Mod if !safe_divisor => Some("mod"),
        _ => None,
    })
}

fn int_value(e: &Expr) -> Option<i64> {
    match &e.kind {
        ExprKind::IntLit(n) => Some(*n),
        ExprKind::Unary(UnaryOp::Neg, operand) => int_value(operand).and_then(i64::checked_neg),
        _ => None,
    }
}

fn int_constant(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::IntLit(n) => Some(format!("INT64_C({})", n)),
        ExprKind::Unary(UnaryOp::Neg, operand) => {
            int_constant(operand).map(|inner| format!("(-{})", inner))
        }
        _ => None,
    }
}

/// The events declared anywhere inside a task's body, which belong to that
/// task however deeply they are nested.
fn events_in_task(block: &[Stmt]) -> Vec<&EventDef> {
    let mut out: Vec<&EventDef> = Vec::new();
    for stmt in block {
        match &stmt.kind {
            StmtKind::Event(e) => out.push(e),
            StmtKind::Block(body) => out.extend(events_in_task(body)),
            StmtKind::When(arms, else_block) => {
                for arm in arms {
                    out.extend(events_in_task(&arm.body));
                }
                if let Some(body) = else_block {
                    out.extend(events_in_task(body));
                }
            }
            StmtKind::Loop(_, body, finally)
            | StmtKind::Each(_, _, _, body, finally) => {
                out.extend(events_in_task(body));
                if let Some(finally) = finally {
                    out.extend(events_in_task(finally));
                }
            }
            StmtKind::Parted(parted) => {
                out.extend(events_in_task(&parted.body));
                if let Some(finally) = &parted.finally {
                    out.extend(events_in_task(finally));
                }
            }
            StmtKind::Match(_, cases) => {
                for case in cases {
                    out.extend(events_in_task(&case.body));
                }
            }
            StmtKind::Select(sel) => {
                for arm in &sel.arms {
                    out.extend(events_in_task(&arm.body));
                }
                if let Some(ow) = &sel.otherwise {
                    out.extend(events_in_task(ow));
                }
            }
            StmtKind::Named(_, inner) => out.extend(events_in_task(std::slice::from_ref(&**inner))),
            StmtKind::Turns(turns) => {
                for turn in turns {
                    out.extend(events_in_task(turn));
                }
            }
            _ => {}
        }
    }
    out
}

fn trigger_matches_field(field_name: &str, e: &EventDef) -> bool {
    match &e.trigger {
        EventTrigger::Change(targets) => {
            targets.iter().any(|t| {
                let clean = t.strip_prefix('.').unwrap_or(t);
                let clean = clean.split_once('.').map_or(clean, |(_, f)| f);
                clean == field_name
            })
        }
        EventTrigger::Lifecycle(LifecycleKind::Change) => true,
        _ => false,
    }
}

fn trigger_matches_var(var_name: &str, e: &EventDef) -> bool {
    match &e.trigger {
        EventTrigger::Change(targets) => {
            targets.iter().any(|t| {
                let clean = t.strip_prefix('.').unwrap_or(t);
                clean == var_name
            })
        }
        _ => false,
    }
}

fn is_pure_shared_init(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::IntLit(_)
        | ExprKind::FloatLit(_)
        | ExprKind::CharLit(_)
        | ExprKind::BoolLit(_)
        | ExprKind::TextLit(_)
        | ExprKind::NoneLit => true,
        ExprKind::Macro { value, .. } => is_pure_shared_init(value),
        ExprKind::Array(items) | ExprKind::Tuple(items) => items.iter().all(is_pure_shared_init),
        ExprKind::Repeat { value, count } => {
            is_pure_shared_init(value) && is_pure_shared_init(count)
        }
        ExprKind::StructInit { fields, .. } => {
            fields.iter().all(|f| is_pure_shared_init(&f.value))
        }
        ExprKind::Construct { args, .. } => args.iter().all(is_pure_shared_init),
        ExprKind::Unary(op, inner) => {
            !matches!(op, UnaryOp::Neg) && is_pure_shared_init(inner)
        }
        ExprKind::Wrap(inner) | ExprKind::Widen(inner) => is_pure_shared_init(inner),
        ExprKind::Binary(op, a, b) => {
            !matches!(
                op,
                BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Mod
                    | BinaryOp::Pow
            ) && is_pure_shared_init(a)
                && is_pure_shared_init(b)
        }
        _ => false,
    }
}

fn event_matches_task(ev: &EventDef, t: &TaskDef) -> bool {
    let target = match &ev.trigger {
        EventTrigger::BeforeTask(target) | EventTrigger::AfterTask(target) => target,
        _ => return false,
    };
    let task_shape = t.name.rsplit_once("__on__").map(|(s, _)| s);
    let owner_method = t.owner.as_ref().map(|o| o.name.as_str());
    let has_this = t.params.iter().any(|p| p.name == THIS);
    let matches = target == &t.name
        || task_shape.zip(owner_method).is_some_and(|(s, m)| {
            target == &format!("{}.{}", unqualified(s), m)
                || target == &format!("{}.{}", s, m)
        })
        || target.strip_prefix('.').is_some_and(|clean| {
            owner_method.is_some_and(|method| {
                ev.owner.as_deref().is_none_or(|eo| {
                    task_shape.is_some_and(|ts| unqualified(eo) == unqualified(ts))
                }) && (method == clean
                    || t.name.ends_with(&format!(".{}", clean))
                    || t.name.ends_with(&format!("__{}", clean)))
            })
        });
    matches && (ev.shared || ev.owner.is_none() || has_this)
}

/// Drops unreachable tasks, actors, events, shapes, kinds, and pure unused
/// shared fields before C generation. Returns `None` when there is no entry
/// point (e.g. a library fragment emitted with `--emit-c`).
fn filter_live_items(items: &[Item], test_harness: bool) -> Option<Vec<Item>> {
    let has_root = if test_harness {
        items.iter().any(|i| {
            matches!(i, Item::Task(t) if t.is_test && !t.name.contains(MODULE_SEPARATOR))
        })
    } else {
        items.iter().any(|i| matches!(i, Item::Task(t) if t.name == "main" && t.types.is_empty()))
    };
    if !has_root {
        return None;
    }

    let mut reach = Reachability::new(items);
    if test_harness {
        for item in items {
            if let Item::Task(t) = item
                && t.is_test
                && !t.name.contains(MODULE_SEPARATOR)
            {
                reach.mark_task(&t.name);
            }
        }
    } else {
        reach.mark_task("main");
    }
    for item in items {
        match item {
            Item::Task(t) if t.types.is_empty() && is_startup(&t.name) => {
                reach.mark_task(&t.name);
            }
            Item::GlobalRegion(g) => {
                reach.visit_block(&g.stmts);
            }
            Item::Shape(s) if s.types.is_empty() => {
                for member in &s.shared {
                    if member.field.default.as_ref().is_some_and(|d| !is_pure_shared_init(d)) {
                        reach.mark_shared(&s.name, &member.field.name);
                    }
                }
            }
            _ => {}
        }
    }
    let root_events: Vec<usize> = reach
        .events
        .iter()
        .enumerate()
        .filter_map(|(idx, ev)| {
            let is_root = match &ev.trigger {
                EventTrigger::Lifecycle(LifecycleKind::Start | LifecycleKind::End) => true,
                EventTrigger::BeforeTask(_) | EventTrigger::AfterTask(_) => false,
                _ => ev.owner.is_none(),
            };
            is_root.then_some(idx)
        })
        .collect();
    for idx in root_events {
        reach.mark_event(idx);
    }
    reach.drain();

    let mut live_event_ptrs: HashSet<*const EventDef> = HashSet::new();
    for idx in &reach.live_events {
        if let Some(ev) = reach.events.get(*idx) {
            live_event_ptrs.insert(*ev as *const EventDef);
        }
    }

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Item::Macro(_) | Item::GlobalRegion(_) => out.push(item.clone()),
            Item::Task(t) if !t.types.is_empty() => {}
            Item::Task(t) => {
                if reach.live_tasks.contains(t.name.as_str()) {
                    out.push(item.clone());
                }
            }
            Item::Actor(a) => {
                if reach.live_actors.contains(a.name.as_str()) {
                    out.push(item.clone());
                }
            }
            Item::Event(e) => {
                if live_event_ptrs.contains(&(e as *const EventDef)) {
                    out.push(item.clone());
                }
            }
            Item::Kind(k) if k.types.is_empty() => {
                if reach.live_kinds.contains(k.name.as_str()) {
                    out.push(item.clone());
                }
            }
            Item::Kind(_) => {}
            Item::Shape(s) if s.types.is_empty() => {
                if reach.live_shapes.contains(s.name.as_str()) {
                    let mut shape = s.clone();
                    shape
                        .shared
                        .retain(|m| reach.live_shared.contains(&(s.name.as_str(), m.field.name.as_str())));
                    out.push(Item::Shape(shape));
                }
            }
            Item::Shape(_) => {}
        }
    }
    Some(out)
}

struct Reachability<'a> {
    tasks: HashMap<&'a str, &'a TaskDef>,
    shapes: HashMap<&'a str, &'a ShapeDef>,
    kinds: HashMap<&'a str, &'a KindDef>,
    actors: HashMap<&'a str, &'a ActorDef>,
    shared: HashMap<(&'a str, &'a str), (&'a str, &'a str, &'a SharedField)>,
    events: Vec<&'a EventDef>,
    shape_events: HashMap<&'a str, Vec<usize>>,
    task_events: Vec<usize>,
    live_tasks: HashSet<&'a str>,
    live_shapes: HashSet<&'a str>,
    live_kinds: HashSet<&'a str>,
    live_actors: HashSet<&'a str>,
    live_shared: HashSet<(&'a str, &'a str)>,
    live_events: HashSet<usize>,
    task_q: Vec<&'a TaskDef>,
    shape_q: Vec<&'a ShapeDef>,
    kind_q: Vec<&'a KindDef>,
    actor_q: Vec<&'a ActorDef>,
    shared_q: Vec<&'a SharedField>,
    event_q: Vec<&'a EventDef>,
}

impl<'a> Reachability<'a> {
    fn new(items: &'a [Item]) -> Self {
        let mut tasks = HashMap::new();
        let mut shapes = HashMap::new();
        let mut kinds = HashMap::new();
        let mut actors = HashMap::new();
        let mut shared = HashMap::new();
        let mut events = Vec::new();
        let mut shape_events: HashMap<&'a str, Vec<usize>> = HashMap::new();
        let mut task_events = Vec::new();

        for item in items {
            match item {
                Item::Task(t) if t.types.is_empty() => {
                    tasks.insert(t.name.as_str(), t);
                }
                Item::Shape(s) if s.types.is_empty() => {
                    shapes.insert(s.name.as_str(), s);
                    for m in &s.shared {
                        shared.insert(
                            (s.name.as_str(), m.field.name.as_str()),
                            (s.name.as_str(), m.field.name.as_str(), m),
                        );
                    }
                }
                Item::Kind(k) if k.types.is_empty() => {
                    kinds.insert(k.name.as_str(), k);
                }
                Item::Actor(a) => {
                    actors.insert(a.name.as_str(), a);
                }
                Item::Event(e) => {
                    let idx = events.len();
                    events.push(e);
                    match &e.trigger {
                        EventTrigger::BeforeTask(_) | EventTrigger::AfterTask(_) => {
                            task_events.push(idx);
                        }
                        EventTrigger::Lifecycle(LifecycleKind::Start | LifecycleKind::End) => {}
                        _ => {
                            if let Some(owner) = e.owner.as_deref() {
                                shape_events
                                    .entry(unqualified(owner))
                                    .or_default()
                                    .push(idx);
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        Reachability {
            tasks,
            shapes,
            kinds,
            actors,
            shared,
            events,
            shape_events,
            task_events,
            live_tasks: HashSet::new(),
            live_shapes: HashSet::new(),
            live_kinds: HashSet::new(),
            live_actors: HashSet::new(),
            live_shared: HashSet::new(),
            live_events: HashSet::new(),
            task_q: Vec::new(),
            shape_q: Vec::new(),
            kind_q: Vec::new(),
            actor_q: Vec::new(),
            shared_q: Vec::new(),
            event_q: Vec::new(),
        }
    }

    fn mark_task(&mut self, name: &str) {
        if let Some((key, t)) = self.tasks.get_key_value(name)
            && self.live_tasks.insert(*key)
        {
            self.task_q.push(*t);
        }
    }

    fn mark_shape(&mut self, name: &str) {
        if let Some((key, s)) = self.shapes.get_key_value(name)
            && self.live_shapes.insert(*key)
        {
            self.shape_q.push(*s);
        }
    }

    fn mark_kind(&mut self, name: &str) {
        if let Some((key, k)) = self.kinds.get_key_value(name)
            && self.live_kinds.insert(*key)
        {
            self.kind_q.push(*k);
        }
    }

    fn mark_actor(&mut self, name: &str) {
        if let Some((key, a)) = self.actors.get_key_value(name)
            && self.live_actors.insert(*key)
        {
            self.actor_q.push(*a);
        }
    }

    fn mark_shared(&mut self, shape: &str, field: &str) {
        self.mark_shape(shape);
        if let Some(&(sk, fk, m)) = self.shared.get(&(shape, field))
            && self.live_shared.insert((sk, fk))
        {
            self.shared_q.push(m);
        }
    }

    fn mark_event(&mut self, idx: usize) {
        if self.live_events.insert(idx)
            && let Some(ev) = self.events.get(idx)
        {
            self.event_q.push(*ev);
        }
    }

    fn mark_named(&mut self, name: &str) {
        self.mark_shape(name);
        self.mark_kind(name);
        self.mark_actor(name);
    }

    fn drain(&mut self) {
        loop {
            if let Some(t) = self.task_q.pop() {
                for ty in &t.given {
                    self.visit_type(ty);
                }
                for p in &t.params {
                    self.visit_type(&p.ty);
                }
                self.visit_type(&t.ret);
                if t.kept.is_some() {
                    self.mark_shape(&kept_name(&t.name));
                }
                if let Some(owner) = &t.owner {
                    self.mark_named(&owner.name);
                }
                for i in 0..self.task_events.len() {
                    if let Some(&idx) = self.task_events.get(i)
                        && !self.live_events.contains(&idx)
                        && let Some(ev) = self.events.get(idx)
                        && event_matches_task(ev, t)
                    {
                        self.mark_event(idx);
                    }
                }
                if !t.native {
                    self.visit_block(&t.body);
                }
            } else if let Some(s) = self.shape_q.pop() {
                for ty in &s.given {
                    self.visit_type(ty);
                }
                for f in &s.fields {
                    self.visit_type(&f.ty);
                    if let Some(d) = &f.default {
                        self.visit_expr(d);
                    }
                }
                for (ty, _) in &s.follows {
                    self.visit_type(ty);
                }
                if let Some(name) = str_task(&s.name, &s.given, |n| self.tasks.contains_key(n)) {
                    self.mark_task(&name);
                }
                if let Some(name) = json_task(&s.name, &s.given, |n| self.tasks.contains_key(n)) {
                    self.mark_task(&name);
                }
                let evs = self
                    .shape_events
                    .get(unqualified(&s.name))
                    .cloned()
                    .unwrap_or_default();
                for idx in evs {
                    self.mark_event(idx);
                }
            } else if let Some(k) = self.kind_q.pop() {
                for ty in &k.given {
                    self.visit_type(ty);
                }
                for v in &k.variants {
                    for f in &v.payload {
                        self.visit_type(&f.ty);
                        if let Some(d) = &f.default {
                            self.visit_expr(d);
                        }
                    }
                }
                for (ty, _) in &k.imitates {
                    self.visit_type(ty);
                }
                for (ty, _) in &k.follows {
                    self.visit_type(ty);
                }
                if let Some(name) = str_task(&k.name, &k.given, |n| self.tasks.contains_key(n)) {
                    self.mark_task(&name);
                }
                if let Some(name) = json_task(&k.name, &k.given, |n| self.tasks.contains_key(n)) {
                    self.mark_task(&name);
                }
            } else if let Some(a) = self.actor_q.pop() {
                for f in &a.fields {
                    self.visit_type(&f.ty);
                    if let Some(d) = &f.default {
                        self.visit_expr(d);
                    }
                }
                for h in &a.handlers {
                    for p in &h.params {
                        self.visit_type(&p.ty);
                    }
                    self.visit_block(&h.body);
                }
            } else if let Some(m) = self.shared_q.pop() {
                self.visit_type(&m.field.ty);
                if let Some(d) = &m.field.default {
                    self.visit_expr(d);
                }
            } else if let Some(ev) = self.event_q.pop() {
                self.visit_event(ev);
            } else {
                break;
            }
        }
    }

    fn visit_event(&mut self, ev: &EventDef) {
        if let Some(owner) = &ev.owner {
            self.mark_named(owner);
        }
        if let Some(cond) = &ev.cond {
            self.visit_cond(cond);
        }
        for (_, ty, _) in &ev.captures {
            self.visit_type(ty);
        }
        self.visit_block(&ev.body);
    }

    fn visit_type(&mut self, ty: &Type) {
        match ty {
            Type::Named(name, _) => {
                self.mark_named(name);
            }
            Type::Ptr(inner, _)
            | Type::Range(inner)
            | Type::Fail(inner)
            | Type::Maybe(inner)
            | Type::Array(inner, _)
            | Type::Slice(inner, _)
            | Type::Safe(inner)
            | Type::Own(inner)
            | Type::Chan(inner)
            | Type::Commitment(inner) => self.visit_type(inner),
            Type::Actor(inner) => {
                if let Type::Named(name, _) = inner.as_ref() {
                    self.mark_actor(name);
                }
                self.visit_type(inner);
            }
            Type::Or(a, b) | Type::Map(a, b, _) => {
                self.visit_type(a);
                self.visit_type(b);
            }
            Type::Tuple(items) | Type::Results(items) => {
                for item in items {
                    self.visit_type(item);
                }
            }
            Type::Task(task) => {
                for p in &task.params {
                    self.visit_type(p);
                }
                self.visit_type(&task.ret);
            }
            Type::Closure(closure) => {
                for p in &closure.task.params {
                    self.visit_type(p);
                }
                self.visit_type(&closure.task.ret);
            }
            _ => {}
        }
    }

    fn visit_pattern(&mut self, pat: &Pattern) {
        match &pat.kind {
            PatternKind::Variant { kind: Some(k), .. } => {
                self.mark_kind(&k.0);
            }
            PatternKind::Typed { ty, .. } => self.visit_type(ty),
            _ => {}
        }
    }

    fn visit_cond(&mut self, cond: &Condition) {
        for part in cond.parts() {
            self.visit_expr(&part.value);
            if let Some(pat) = &part.pattern {
                self.visit_pattern(pat);
            }
        }
    }

    fn visit_target(&mut self, target: &Target) {
        match target {
            Target::Discard(_) => {}
            Target::Place(e) => self.visit_expr(e),
            Target::Tuple(parts, _) => {
                for part in parts {
                    self.visit_target(part);
                }
            }
        }
    }

    fn visit_block(&mut self, block: &[Stmt]) {
        for stmt in block {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Expr(e) => self.visit_expr(e),
            StmtKind::Binding { names, init, .. } => {
                for bound in names {
                    for leaf in bound.leaves() {
                        if let Some(ty) = &leaf.ty {
                            self.visit_type(ty);
                        }
                    }
                }
                for e in init {
                    self.visit_expr(e);
                }
            }
            StmtKind::Assign(targets, values) => {
                for t in targets {
                    self.visit_target(t);
                }
                for v in values {
                    self.visit_expr(v);
                }
            }
            StmtKind::Step { target, value, .. } => {
                self.visit_expr(target);
                self.visit_expr(value);
            }
            StmtKind::When(arms, else_block) => {
                for arm in arms {
                    self.visit_cond(&arm.cond);
                    self.visit_block(&arm.body);
                }
                if let Some(b) = else_block {
                    self.visit_block(b);
                }
            }
            StmtKind::Loop(cond, body, finally) => {
                self.visit_cond(cond);
                self.visit_block(body);
                if let Some(b) = finally {
                    self.visit_block(b);
                }
            }
            StmtKind::Parted(parted) => {
                self.visit_block(&parted.start);
                if let Some(cond) = &parted.cond {
                    self.visit_cond(cond);
                }
                self.visit_block(&parted.step);
                self.visit_block(&parted.body);
                if let Some(b) = &parted.finally {
                    self.visit_block(b);
                }
            }
            StmtKind::Block(body) => self.visit_block(body),
            StmtKind::Each(_, _, over, body, finally) => {
                self.visit_expr(over);
                self.visit_block(body);
                if let Some(b) = finally {
                    self.visit_block(b);
                }
            }
            StmtKind::Named(_, inner) => self.visit_stmt(inner),
            StmtKind::Break(_, value) => {
                if let Some(v) = value {
                    self.visit_expr(v);
                }
            }
            StmtKind::Continue(_) | StmtKind::Region { .. } => {}
            StmtKind::Turns(turns) => {
                for turn in turns {
                    self.visit_block(turn);
                }
            }
            StmtKind::Match(value, cases) => {
                self.visit_expr(value);
                for case in cases {
                    self.visit_pattern(&case.pattern);
                    self.visit_block(&case.body);
                }
            }
            StmtKind::Select(sel) => {
                for arm in &sel.arms {
                    match &arm.kind {
                        SelectArmKind::Recv { chan, .. }
                        | SelectArmKind::RecvNone { chan } => self.visit_expr(chan),
                        SelectArmKind::Send { value, chan } => {
                            self.visit_expr(value);
                            self.visit_expr(chan);
                        }
                        SelectArmKind::After { ms } => self.visit_expr(ms),
                    }
                    self.visit_block(&arm.body);
                }
                if let Some(ow) = &sel.otherwise {
                    self.visit_block(ow);
                }
            }
            StmtKind::Event(ev) => self.visit_event(ev),
            StmtKind::Send(values) | StmtKind::SetResults(_, values) => {
                for v in values {
                    self.visit_expr(v);
                }
            }
            StmtKind::Assert {
                condition, message, ..
            } => {
                self.visit_expr(condition);
                if let Some(m) = message {
                    self.visit_expr(m);
                }
            }
        }
    }

    fn visit_expr(&mut self, e: &Expr) {
        if let Some(ty) = &e.ty {
            self.visit_type(ty);
        }
        match &e.kind {
            ExprKind::IntLit(_)
            | ExprKind::FloatLit(_)
            | ExprKind::CharLit(_)
            | ExprKind::BoolLit(_)
            | ExprKind::TextLit(_)
            | ExprKind::NoneLit
            | ExprKind::Var(_)
            | ExprKind::RegionAfter(_) => {}
            ExprKind::Macro { value, .. } => self.visit_expr(value),
            ExprKind::TaskValue(name) => self.mark_task(name),
            ExprKind::Closure { lambda, .. } => self.mark_task(lambda),
            ExprKind::Invoke { callee, args } => {
                self.visit_expr(callee);
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::Kept { value, .. }
            | ExprKind::Spread(value)
            | ExprKind::Field(value, _)
            | ExprKind::Unary(_, value)
            | ExprKind::Deref(value)
            | ExprKind::Ref(value)
            | ExprKind::Own(value)
            | ExprKind::ChanRecv(value)
            | ExprKind::Doing(value)
            | ExprKind::Widen(value)
            | ExprKind::Pipe(value)
            | ExprKind::Piped(value)
            | ExprKind::Try(value)
            | ExprKind::Fail(value)
            | ExprKind::Wrap(value) => self.visit_expr(value),
            ExprKind::Index(a, b)
            | ExprKind::Lookup(a, b)
            | ExprKind::Repeat { value: a, count: b }
            | ExprKind::Binary(_, a, b)
            | ExprKind::ChanSend(a, b) => {
                self.visit_expr(a);
                self.visit_expr(b);
            }
            ExprKind::Array(items) | ExprKind::Tuple(items) => {
                for item in items {
                    self.visit_expr(item);
                }
            }
            ExprKind::Pairs(pairs) => {
                for (k, v) in pairs {
                    self.visit_expr(k);
                    self.visit_expr(v);
                }
            }
            ExprKind::Call { name, types, args } => {
                if types.is_empty() {
                    self.mark_task(name);
                } else {
                    let given: Vec<Type> = types.iter().map(|(ty, _)| ty.clone()).collect();
                    let called = instance_name(name, &given);
                    self.mark_task(&called);
                    self.mark_task(name);
                }
                for (ty, _) in types {
                    self.visit_type(ty);
                }
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::Spawn { actor, args, .. } => {
                self.mark_actor(actor);
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::New { ty, value, .. } => {
                self.visit_type(ty);
                self.visit_expr(value);
            }
            ExprKind::Shortcut { value, .. } => self.visit_expr(value),
            ExprKind::MapOp { map, key, .. } => {
                self.visit_expr(map);
                if let Some(k) = key {
                    self.visit_expr(k);
                }
            }
            ExprKind::SafeBlock(sb) => {
                if let SafeTier::Explicit(targets) = &sb.tier {
                    for t in targets {
                        self.visit_expr(&t.place);
                    }
                }
                if let Some(ms) = &sb.timeout_ms {
                    self.visit_expr(ms);
                }
                for lock in &sb.resolved {
                    match &lock.target {
                        ResolvedLockTarget::Var { ty, .. }
                        | ResolvedLockTarget::ExplicitTarget { ty, .. } => self.visit_type(ty),
                        ResolvedLockTarget::Shared { shape, field, ty } => {
                            self.mark_shared(shape, field);
                            self.visit_type(ty);
                        }
                        ResolvedLockTarget::Region { .. } => {}
                    }
                }
                self.visit_block(&sb.body);
            }
            ExprKind::Shared { shape, field } => self.mark_shared(shape, field),
            ExprKind::TypeOf(ty) => self.visit_type(ty),
            ExprKind::StructInit {
                name,
                types,
                fields,
            } => {
                self.mark_shape(name);
                for (ty, _) in types {
                    self.visit_type(ty);
                }
                for f in fields {
                    self.visit_expr(&f.value);
                }
            }
            ExprKind::Construct {
                kind, args, types, ..
            } => {
                self.mark_kind(kind);
                for (ty, _) in types {
                    self.visit_type(ty);
                }
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::Range(a, b, step, _) => {
                self.visit_expr(a);
                self.visit_expr(b);
                if let Some(s) = step {
                    self.visit_expr(s);
                }
            }
            ExprKind::ErrPipe { value, step, .. } => {
                self.visit_expr(value);
                self.visit_expr(step);
            }
            ExprKind::PlanB { value, body, .. } => {
                self.visit_expr(value);
                self.visit_block(body);
            }
            ExprKind::Choice(stmt) => self.visit_stmt(stmt),
            ExprKind::LoopValue(vl) => self.visit_stmt(&vl.stmt),
            ExprKind::Scan { args, .. } | ExprKind::Join { parts: args, .. } => {
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::ToText { value, .. }
            | ExprKind::ToJson { value, .. }
            | ExprKind::Copy { value, .. } => self.visit_expr(value),
            ExprKind::MethodCall { value, args, .. } => {
                self.visit_expr(value);
                for a in args {
                    self.visit_expr(a);
                }
            }
            ExprKind::Edit { items, args, .. } => {
                self.visit_expr(items);
                for a in args {
                    self.visit_expr(a);
                }
            }
        }
    }
}
