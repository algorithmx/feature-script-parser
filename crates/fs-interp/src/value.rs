//! The FeatureScript value model.
//!
//! FeatureScript has *value semantics* for arrays and maps (assignment
//! copies) and a single reference type, `box`. Arrays and maps are held in
//! `Rc` and cloned copy-on-write (`Rc::make_mut`), so passing them around is
//! cheap and mutation only copies when the value is shared.
//!
//! Custom types (`export type Foo typecheck canBeFoo;`) are *tags* layered on
//! top of an ordinary value: `{..} as Foo` yields [`Value::Tagged`], `x is Foo`
//! checks for the tag, `x as map` strips it. Enum members are values of their
//! enum type. Anything the geometry kernel owns (a `Context`, a `Query`
//! evaluated to real topology, a sketch) is a [`Value::Native`] handle.

use fs_syntax::ast::FunctionSig;
use indexmap::IndexMap;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use crate::env::{Env, ModuleEnv};

/// A whole number as an array index: `None` when it is not one, or too large
/// for an index. The number is read from its bits, so that nothing is
/// truncated silently.
pub fn whole_index(n: f64) -> Option<usize> {
    if !n.is_finite() || n.fract() != 0.0 || n < 0.0 {
        return None;
    }
    if n == 0.0 {
        return Some(0);
    }
    // Below 2^53 a whole number is exact, and its bits are the number.
    if n >= 9_007_199_254_740_992.0 {
        return None;
    }
    let bits = n.to_bits();
    let exponent = i32::try_from((bits >> 52) & 0x7FF).unwrap_or(0).saturating_sub(1023);
    let mantissa = bits & ((1u64 << 52) - 1);
    let scaled = mantissa | (1u64 << 52);
    let shift = u32::try_from(52i32.saturating_sub(exponent)).unwrap_or(0);
    let value = scaled.checked_shr(shift)?;
    usize::try_from(value).ok()
}

/// A count as a number.
pub fn count_of(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// A number as a size: its whole part, or 0 when it is not a number, and the
/// largest size when it is too large. A float that is converted to an integer
/// is truncated the same way.
pub fn as_size(n: f64) -> usize {
    if !n.is_finite() || n <= 0.0 {
        return 0;
    }
    if n >= 9_007_199_254_740_992.0 {
        return usize::MAX;
    }
    whole_index(n.trunc()).unwrap_or(0)
}

pub type Map = IndexMap<Value, Value>;
pub type Array = Vec<Value>;

#[derive(Clone)]
pub enum Value {
    Undefined,
    Bool(bool),
    Number(f64),
    Str(Rc<str>),
    Array(Rc<Array>),
    Map(Rc<Map>),
    Box(Rc<RefCell<Value>>),
    Function(Rc<Function>),
    /// A member of an enum, e.g. `EntityType.FACE`.
    Enum(EnumValue),
    /// An enum type used as a value (`EntityType`), so that `.FACE` works and
    /// `x is EntityType` can be checked.
    EnumType(Rc<EnumDef>),
    /// A custom type used as a value (only meaningful for `is` / `as`).
    Type(Rc<TypeDef>),
    /// A value carrying a custom type tag.
    Tagged(Rc<TypeDef>, Rc<Value>),
    /// A kernel-owned handle.
    Native(Rc<dyn NativeValue>),
}

/// A value owned by the kernel (a `Context`, a `Query` result set, ...).
pub trait NativeValue: Any + fmt::Debug {
    /// Name reported by `@internalType` and in error messages.
    fn type_name(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
    /// Identity-based equality by default; override for value-like handles.
    fn eq_native(&self, other: &dyn NativeValue) -> bool {
        std::ptr::eq(self.as_any(), other.as_any())
    }
}

#[derive(Debug)]
pub struct EnumDef {
    pub name: String,
    pub members: Vec<String>,
    /// Which module declared it (for identity and error messages).
    pub module: String,
}

#[derive(Clone)]
pub struct EnumValue {
    pub def: Rc<EnumDef>,
    pub index: usize,
}

impl EnumValue {
    pub fn name(&self) -> &str {
        self.def.members.get(self.index).map_or("", String::as_str)
    }
}

#[derive(Debug)]
pub struct TypeDef {
    pub name: String,
    /// Name of the `typecheck` predicate, resolved lazily in the declaring module.
    pub typecheck: Option<String>,
    pub module: String,
}

/// A callable. Named module-level functions and predicates may have several
/// overloads; lambdas and `function(...)` expressions have exactly one.
pub struct Function {
    pub name: String,
    pub overloads: Vec<Rc<Overload>>,
}

pub struct Overload {
    pub sig: Rc<FunctionSig>,
    /// Captured environment for closures; module scope for declarations.
    pub env: Rc<Env>,
    pub module: Rc<ModuleEnv>,
    pub kind: FnKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnKind {
    Function,
    /// `predicate`: body statements are checks; the call returns bool.
    Predicate,
    /// `x => expr` / `(a, b) => { ... }`.
    Lambda,
}

// ---------------------------------------------------------------------------
// Constructors & accessors
// ---------------------------------------------------------------------------

impl Value {
    pub fn str(s: impl Into<Rc<str>>) -> Value {
        Value::Str(s.into())
    }
    pub fn array(items: Vec<Value>) -> Value {
        Value::Array(Rc::new(items))
    }
    pub fn map(m: Map) -> Value {
        Value::Map(Rc::new(m))
    }
    pub fn empty_map() -> Value {
        Value::Map(Rc::new(Map::new()))
    }
    pub fn native<T: NativeValue>(v: T) -> Value {
        Value::Native(Rc::new(v))
    }

    /// The value with all custom type tags removed.
    pub fn untagged(&self) -> &Value {
        let mut v = self;
        while let Value::Tagged(_, inner) = v {
            v = inner;
        }
        v
    }

    /// Tags applied to this value, outermost first.
    pub fn tags(&self) -> Vec<Rc<TypeDef>> {
        let mut out = Vec::new();
        let mut v = self;
        while let Value::Tagged(t, inner) = v {
            out.push(t.clone());
            v = inner;
        }
        out
    }

    pub fn has_tag(&self, ty: &TypeDef) -> bool {
        self.tags().iter().any(|t| t.name == ty.name && t.module == ty.module)
    }

    /// Re-apply `self`'s tags (outermost first) onto `inner`.
    pub fn retag(&self, inner: Value) -> Value {
        let tags = self.tags();
        tags.into_iter().rev().fold(inner, |acc, t| Value::Tagged(t, Rc::new(acc)))
    }

    pub fn is_undefined(&self) -> bool {
        matches!(self.untagged(), Value::Undefined)
    }

    pub fn as_number(&self) -> Option<f64> {
        match self.untagged() {
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self.untagged() {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self.untagged() {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_array(&self) -> Option<&Rc<Array>> {
        match self.untagged() {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }
    pub fn as_map(&self) -> Option<&Rc<Map>> {
        match self.untagged() {
            Value::Map(m) => Some(m),
            _ => None,
        }
    }
    pub fn as_function(&self) -> Option<&Rc<Function>> {
        match self.untagged() {
            Value::Function(f) => Some(f),
            _ => None,
        }
    }
    pub fn as_native<T: NativeValue>(&self) -> Option<&T> {
        match self.untagged() {
            Value::Native(n) => n.as_any().downcast_ref::<T>(),
            _ => None,
        }
    }

    /// Builtin type name as FeatureScript reports it (`number`, `map`, ...).
    pub fn type_name(&self) -> String {
        match self.untagged() {
            Value::Undefined => "undefined".into(),
            Value::Bool(_) => "boolean".into(),
            Value::Number(_) => "number".into(),
            Value::Str(_) => "string".into(),
            Value::Array(_) => "array".into(),
            Value::Map(_) => "map".into(),
            Value::Box(_) => "box".into(),
            Value::Function(_) => "function".into(),
            Value::Enum(e) => e.def.name.clone(),
            Value::EnumType(e) => format!("enum {}", e.name),
            Value::Type(t) => format!("type {}", t.name),
            Value::Native(n) => n.type_name().to_string(),
            // `untagged` never returns a tag; the arm keeps the match
            // exhaustive and names the value the tag carries.
            Value::Tagged(_, inner) => inner.type_name(),
        }
    }

    /// Map/array member lookup by key; `None` when absent.
    pub fn get(&self, key: &Value) -> Option<Value> {
        match self.untagged() {
            Value::Map(m) => m.get(key).cloned(),
            Value::Array(a) => {
                let i = key.as_number()?;
                if i.fract() != 0.0 || i < 0.0 {
                    return None;
                }
                let index = whole_index(i)?;
                a.get(index).cloned()
            }
            _ => None,
        }
    }

    /// FeatureScript's `"" ~ value` conversion.
    pub fn to_fs_string(&self) -> String {
        format!("{self}")
    }
}

// ---------------------------------------------------------------------------
// Equality / hashing (needed for map keys)
// ---------------------------------------------------------------------------

fn canonical_bits(n: f64) -> u64 {
    if n == 0.0 {
        0
    } else if n.is_nan() {
        u64::MAX
    } else {
        n.to_bits()
    }
}

impl PartialEq for Value {
    /// Structural equality. Type tags are ignored, matching FeatureScript,
    /// where `[1, 2] == vector(1, 2)` is true.
    ///
    /// The two values are compared with an explicit stack of pairs, so a value
    /// that is deep by nesting does not recurse once per level
    /// (docs/MEMORY_AUDIT.md, R3).
    fn eq(&self, other: &Value) -> bool {
        use Value::*;
        let mut pending: Vec<(&Value, &Value)> = Vec::new();
        pending.push((self, other));
        while let Some((x, y)) = pending.pop() {
            match (x.untagged(), y.untagged()) {
                (Undefined, Undefined) => {}
                (Bool(a), Bool(b)) => {
                    if a != b {
                        return false;
                    }
                }
                (Number(a), Number(b)) => {
                    if a != b {
                        return false;
                    }
                }
                (Str(a), Str(b)) => {
                    if a != b {
                        return false;
                    }
                }
                (Array(a), Array(b)) => {
                    if a.len() != b.len() {
                        return false;
                    }
                    for (x, y) in a.iter().zip(b.iter()) {
                        pending.push((x, y));
                    }
                }
                (Map(a), Map(b)) => {
                    if a.len() != b.len() {
                        return false;
                    }
                    for (k, v) in a.iter() {
                        match b.get(k) {
                            Some(other) => pending.push((v, other)),
                            None => return false,
                        }
                    }
                }
                (Box(a), Box(b)) => {
                    if !Rc::ptr_eq(a, b) {
                        return false;
                    }
                }
                (Function(a), Function(b)) => {
                    if !Rc::ptr_eq(a, b) {
                        return false;
                    }
                }
                (Enum(a), Enum(b)) => {
                    if !Rc::ptr_eq(&a.def, &b.def) || a.index != b.index {
                        return false;
                    }
                }
                (EnumType(a), EnumType(b)) => {
                    if !Rc::ptr_eq(a, b) {
                        return false;
                    }
                }
                (Type(a), Type(b)) => {
                    if !Rc::ptr_eq(a, b) {
                        return false;
                    }
                }
                (Native(a), Native(b)) => {
                    if !a.eq_native(&**b) {
                        return false;
                    }
                }
                _ => return false,
            }
        }
        true
    }
}

impl Eq for Value {}

impl Hash for Value {
    /// The hash of a value. A container is written from an explicit stack, so a
    /// value that is deep by nesting does not recurse once per level
    /// (docs/MEMORY_AUDIT.md, R3). The bytes are the same as the ones a
    /// recursive walk would write: a map's contribution is the sum of the
    /// hashes of its entries, which does not depend on their order.
    fn hash<H: Hasher>(&self, state: &mut H) {
        use Value::*;
        match self.untagged() {
            Undefined => 0u8.hash(state),
            Bool(b) => {
                1u8.hash(state);
                b.hash(state)
            }
            Number(n) => {
                2u8.hash(state);
                canonical_bits(*n).hash(state)
            }
            Str(s) => {
                3u8.hash(state);
                s.hash(state)
            }
            Box(b) => Rc::as_ptr(b).addr().hash(state),
            Function(f) => Rc::as_ptr(f).addr().hash(state),
            Enum(e) => {
                6u8.hash(state);
                Rc::as_ptr(&e.def).addr().hash(state);
                e.index.hash(state)
            }
            EnumType(e) => Rc::as_ptr(e).addr().hash(state),
            Type(t) => Rc::as_ptr(t).addr().hash(state),
            Native(n) => Rc::as_ptr(n).addr().hash(state),
            Array(_) | Map(_) => {
                let accs = map_accs(self);
                write_hash(self, state, &accs);
            }
            // `untagged` never returns a tag; the arm keeps the match
            // exhaustive and writes the value the tag carries.
            Value::Tagged(_, inner) => write_hash(inner, state, &HashMap::new()),
        }
    }
}

/// The accumulated hash of every map in the value, by the map's address. A
/// map's own hash is the sum of the hashes of its entries, each of which is
/// computed over the bytes of its key and its value; a map nested in an entry
/// therefore needs its sum before the enclosing map's, so the maps are
/// collected first and their sums computed from the deepest one up.
fn map_accs(v: &Value) -> HashMap<usize, u64> {
    let mut maps: Vec<(&Rc<Map>, u32)> = Vec::new();
    collect_maps(v, 0, &mut maps);
    let mut accs = HashMap::new();
    if maps.is_empty() {
        return accs;
    }
    maps.sort_by_key(|(_, depth)| std::cmp::Reverse(*depth));
    for (m, _) in maps {
        let acc = map_acc(m, &accs);
        accs.insert(Rc::as_ptr(m).addr(), acc);
    }
    accs
}

/// Every map in the value, with the depth it was found at.
fn collect_maps<'a>(v: &'a Value, depth: u32, out: &mut Vec<(&'a Rc<Map>, u32)>) {
    let mut stack: Vec<(&'a Value, u32)> = Vec::new();
    stack.push((v, depth));
    while let Some((x, d)) = stack.pop() {
        match x.untagged() {
            Value::Array(a) => {
                for item in a.iter() {
                    stack.push((item, d.saturating_add(1)));
                }
            }
            Value::Map(m) => {
                out.push((m, d));
                for (k, item) in m.iter() {
                    stack.push((k, d.saturating_add(1)));
                    stack.push((item, d.saturating_add(1)));
                }
            }
            _ => {}
        }
    }
}

/// The sum of the hashes of the entries of a map.
fn map_acc(m: &Rc<Map>, accs: &HashMap<usize, u64>) -> u64 {
    let mut acc: u64 = 0;
    for (k, v) in m.iter() {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        write_hash(k, &mut h, accs);
        write_hash(v, &mut h, accs);
        acc = acc.wrapping_add(h.finish());
    }
    acc
}

/// The bytes of a value, written from an explicit stack: the same bytes a
/// recursive walk would write, in the same order.
fn write_hash<H: Hasher>(v: &Value, state: &mut H, accs: &HashMap<usize, u64>) {
    use Value::*;
    let mut stack: Vec<&Value> = Vec::new();
    stack.push(v);
    while let Some(x) = stack.pop() {
        match x.untagged() {
            Undefined => 0u8.hash(state),
            Bool(b) => {
                1u8.hash(state);
                b.hash(state)
            }
            Number(n) => {
                2u8.hash(state);
                canonical_bits(*n).hash(state)
            }
            Str(s) => {
                3u8.hash(state);
                s.hash(state)
            }
            Array(a) => {
                4u8.hash(state);
                // Reversed, so that the elements are written in order.
                for item in a.iter().rev() {
                    stack.push(item);
                }
            }
            Map(m) => {
                5u8.hash(state);
                let acc = accs.get(&Rc::as_ptr(m).addr()).copied().unwrap_or(0);
                acc.hash(state);
            }
            Box(b) => Rc::as_ptr(b).addr().hash(state),
            Function(f) => Rc::as_ptr(f).addr().hash(state),
            Enum(e) => {
                6u8.hash(state);
                Rc::as_ptr(&e.def).addr().hash(state);
                e.index.hash(state)
            }
            EnumType(e) => Rc::as_ptr(e).addr().hash(state),
            Type(t) => Rc::as_ptr(t).addr().hash(state),
            Native(n) => Rc::as_ptr(n).addr().hash(state),
            // `untagged` never returns a tag; the arm keeps the match
            // exhaustive and writes the value the tag carries.
            Value::Tagged(_, inner) => write_hash(inner, state, &HashMap::new()),
        }
    }
}

// ---------------------------------------------------------------------------
// Drop
//
// A value can be deep by nesting: a loop that builds `a = [a]` leaves a chain
// of arrays thousands of levels deep, and the derived drop glue would recurse
// once per level and overflow the stack (docs/MEMORY_AUDIT.md, R3). The
// children of a container are therefore taken out and dropped from a
// worklist.
// ---------------------------------------------------------------------------

impl Drop for Value {
    fn drop(&mut self) {
        let mut pending: Vec<Value> = Vec::new();
        take_children(self, &mut pending);
        while let Some(mut v) = pending.pop() {
            take_children(&mut v, &mut pending);
            // `v` is dropped here: its children were taken out, so this drop
            // cannot recurse into a container.
        }
    }
}

/// Move the children of `v` into `out`. Only the sole owner of a container
/// drops its contents, so the children are there only then; a shared container
/// keeps them and its last owner takes them.
fn take_children(v: &mut Value, out: &mut Vec<Value>) {
    match v {
        Value::Array(a) => {
            if let Some(items) = Rc::get_mut(a) {
                // Reversed, so that the children are dropped in order.
                for item in items.drain(..).rev() {
                    out.push(item);
                }
            }
        }
        Value::Map(m) => {
            if let Some(entries) = Rc::get_mut(m) {
                let taken = std::mem::take(entries);
                for (k, item) in taken.into_iter().rev() {
                    out.push(item);
                    out.push(k);
                }
            }
        }
        Value::Box(cell) => {
            if let Some(content) = Rc::get_mut(cell) {
                // The content of a box is a reference: it is taken out only
                // when this value is the last owner of the box.
                if let Ok(mut inner) = content.try_borrow_mut() {
                    let taken = std::mem::replace(&mut *inner, Value::Undefined);
                    out.push(taken);
                }
            }
        }
        Value::Tagged(_, inner) => {
            if let Some(value) = Rc::get_mut(inner) {
                let taken = std::mem::replace(value, Value::Undefined);
                out.push(taken);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Display (FeatureScript's toString conventions)
//
// Writing a value recurses into arrays, maps and boxes. Values built by a
// loop can be deeper than the native stack allows, and a box can contain
// itself; the latter is handled here (a box on the path being written is a
// cycle), the former is written from an explicit stack of the containers
// being written (docs/MEMORY_AUDIT.md, R3).
// ---------------------------------------------------------------------------

pub fn format_number(n: f64) -> String {
    if n.is_nan() {
        "NaN".into()
    } else if n.is_infinite() {
        if n > 0.0 {
            "inf".into()
        } else {
            "-inf".into()
        }
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        // An integer, printed without a fraction (`-0` is `0`).
        if n == 0.0 {
            "0".to_string()
        } else {
            format!("{n}")
        }
    } else {
        format!("{n}")
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_value(f, self, false, &Path::default())
    }
}

/// The boxes on the path being written, outermost first; shared by every
/// level of the writing.
#[derive(Default)]
struct Path {
    boxes: RefCell<Vec<*const RefCell<Value>>>,
}

impl Path {
    fn contains(&self, cell: &Rc<RefCell<Value>>) -> bool {
        self.boxes.borrow().contains(&Rc::as_ptr(cell))
    }
}

/// A container being written, with the position in it. The containers are
/// held behind `Rc`, so that the value being written can be an owned copy
/// without borrowing from the stack.
enum Frame {
    /// The next element of an array.
    Array { items: Rc<Array>, next: usize },
    /// The next key or value of a map.
    Map { entries: Rc<Map>, next: usize, value: bool },
    /// The content of a box.
    Box,
}

/// Writes `v` as FeatureScript's `toString` does. A box is followed only when
/// it is not already on `path`: a box that contains itself, directly or
/// through other boxes, is written as `box(…)` where it is reached the second
/// time, so a cyclic value has a finite representation. A box that is merely
/// shared, not cyclic, is written in full each time it appears
/// (docs/MEMORY_AUDIT.md, R1).
///
/// The containers are written from an explicit stack, so a value that is deep
/// by nesting does not recurse once per level (docs/MEMORY_AUDIT.md, R3).
fn write_value(f: &mut fmt::Formatter<'_>, v: &Value, nested: bool, path: &Path) -> fmt::Result {
    use Value::*;
    let mut stack: Vec<Frame> = Vec::new();
    let mut current = (v.clone(), nested);
    loop {
        let (val, nested) = current;
        match &val {
            Undefined => write!(f, "undefined")?,
            Bool(b) => write!(f, "{b}")?,
            Number(n) => write!(f, "{}", format_number(*n))?,
            Str(s) => {
                if nested {
                    write!(f, "\"{s}\"")?;
                } else {
                    write!(f, "{s}")?;
                }
            }
            Array(a) => {
                write!(f, "[")?;
                if let Some(first) = a.first() {
                    stack.push(Frame::Array { items: a.clone(), next: 0 });
                    write!(f, " ")?;
                    current = (first.clone(), true);
                    continue;
                }
                write!(f, "]")?;
            }
            Map(m) => {
                write!(f, "{{")?;
                if let Some((key, _)) = m.get_index(0) {
                    stack.push(Frame::Map { entries: m.clone(), next: 0, value: false });
                    write!(f, " ")?;
                    current = (key.clone(), true);
                    continue;
                }
                write!(f, "}}")?;
            }
            Box(cell) => {
                if path.contains(cell) {
                    write!(f, "box(…)")?;
                } else {
                    path.boxes.borrow_mut().push(Rc::as_ptr(cell));
                    stack.push(Frame::Box);
                    write!(f, "box(")?;
                    current = (cell.borrow().clone(), true);
                    continue;
                }
            }
            Function(func) => write!(f, "function {}", func.name)?,
            Enum(e) => write!(f, "{}", e.name())?,
            EnumType(e) => write!(f, "{}", e.name)?,
            Type(t) => write!(f, "{}", t.name)?,
            Tagged(t, inner) => match &**inner {
                // Tagged containers print with their type name, like Onshape.
                Map(_) | Array(_) => {
                    write!(f, "{} ", t.name)?;
                    current = ((**inner).clone(), false);
                    continue;
                }
                other => {
                    current = (other.clone(), nested);
                    continue;
                }
            },
            Native(n) => write!(f, "<{}>", n.type_name())?,
        }
        // The value is written: the enclosing containers continue.
        loop {
            let Some(frame) = stack.last_mut() else { return Ok(()) };
            match frame {
                Frame::Array { items, next } => {
                    *next = next.saturating_add(1);
                    // The space that follows the item that was written.
                    write!(f, " ")?;
                    match items.get(*next) {
                        Some(item) => {
                            write!(f, ",")?;
                            write!(f, " ")?;
                            current = (item.clone(), true);
                            break;
                        }
                        None => {
                            write!(f, "]")?;
                            stack.pop();
                        }
                    }
                }
                Frame::Map { entries, next, value } => {
                    if !*value {
                        // The key is written: its value follows.
                        *value = true;
                        let item = entries.get_index(*next).map(|(_, v)| v.clone());
                        match item {
                            Some(item) => {
                                write!(f, " ")?;
                                write!(f, ":")?;
                                write!(f, " ")?;
                                current = (item, true);
                                break;
                            }
                            None => {
                                write!(f, " ")?;
                                write!(f, "}}")?;
                                stack.pop();
                            }
                        }
                    } else {
                        // The value is written: the next entry follows, or the
                        // map ends.
                        *value = false;
                        *next = next.saturating_add(1);
                        // The space that follows the value that was written.
                        write!(f, " ")?;
                        let key = entries.get_index(*next).map(|(k, _)| k.clone());
                        match key {
                            Some(key) => {
                                write!(f, ",")?;
                                write!(f, " ")?;
                                current = (key, true);
                                break;
                            }
                            None => {
                                write!(f, "}}")?;
                                stack.pop();
                            }
                        }
                    }
                }
                Frame::Box => {
                    write!(f, ")")?;
                    path.boxes.borrow_mut().pop();
                    stack.pop();
                }
            }
        }
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Str(s) => write!(f, "{s:?}"),
            Value::Tagged(t, inner) => write!(f, "({:?} as {})", inner, t.name),
            _ => write!(f, "{self}"),
        }
    }
}

impl fmt::Debug for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "function {} ({} overloads)", self.name, self.overloads.len())
    }
}

impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Value::Number(n)
    }
}
impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}
impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::Str(s.into())
    }
}
impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::Str(s.into())
    }
}
