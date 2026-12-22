//! The one constant folder of the analysis (layer 1): the value of an
//! expression built from literals (`undefined` and a member of an enum among
//! them), unit constants, arithmetic, comparisons, boolean logic, a ternary
//! over a known condition, the element of a known array, and constants.
//! It evaluates nothing that can fail or loop: a call has a value only through
//! `vector`, an order of values that an overload would define has none, and a
//! reference cycle is cut.
//!
//! The 2D pass reads points and stations from it; another pass that needs a
//! constant reads it here instead of folding on its own.

use crate::ast_util::strip_paren;
use crate::model::{GKind, Global, ModuleModel, NsKind};
use crate::units::{canonical_unit, DimVec};
use fs_syntax::ast::{BinaryOp, Expr, ExprKind, UnaryOp};

/// The deepest nesting read: a parenthesized, negated or folded constant.
const MAX_DEPTH: u32 = 32;
/// A divisor no larger than this makes no value (the 2D checks' own tolerance).
const MIN_DIVISOR: f64 = 1e-9;

/// A value the folder can compute.
#[derive(Clone, Debug, PartialEq)]
pub enum ConstValue {
    /// A bare `number`.
    Number(f64),
    /// A `ValueWithUnits`: its dimension, and its size in the canonical unit
    /// of that dimension (`millimeter` for a length, the SI unit otherwise).
    Quantity(DimVec, f64),
    Str(String),
    Bool(bool),
    /// `vector(...)` or `[...] as Vector`: its elements.
    Vector(Vec<ConstValue>),
    /// An array literal: not a `Vector` until it is made one.
    Array(Vec<ConstValue>),
    /// A member of an enum the module sees (`BooleanOperationType.UNION`): the
    /// enum's name and the member's. Not a number: arithmetic on it has no value.
    Enum {
        ty: String,
        member: String,
    },
    /// `undefined`.
    Undefined,
}

/// What a name is in the scope an expression is read in.
#[derive(Clone, Debug, PartialEq)]
pub enum LocalValue {
    /// A variable or parameter of that scope: never a constant, and it hides
    /// the constants of the module.
    Shadowed,
    /// A constant of that scope, and its value.
    Const(ConstValue),
    /// No such name in that scope.
    None,
}

/// Reads constant values from a module.
pub struct ConstEval<'m, 'a> {
    model: &'m ModuleModel<'a>,
    /// The constants of the module being read: a reference cycle gives no value.
    reading: Vec<&'m Global<'a>>,
}

impl<'m, 'a> ConstEval<'m, 'a> {
    pub fn new(model: &'m ModuleModel<'a>) -> Self {
        Self { model, reading: Vec::new() }
    }

    /// The value of `e` at the module's top level.
    pub fn value(&mut self, e: &Expr) -> Option<ConstValue> {
        self.value_in(e, &|_| LocalValue::None)
    }

    /// The value of `e`, where a name it mentions is first looked up in `scope`.
    pub fn value_in(&mut self, e: &Expr, scope: &dyn Fn(&str) -> LocalValue) -> Option<ConstValue> {
        self.read(e, scope, 0)
    }

    /// The bare number `e` is.
    pub fn number_in(&mut self, e: &Expr, scope: &dyn Fn(&str) -> LocalValue) -> Option<f64> {
        match self.value_in(e, scope)? {
            ConstValue::Number(n) => Some(n),
            _ => None,
        }
    }

    /// `e` may be any expression of the module: one a caller hands in, or the
    /// initializer of a constant.
    fn read(&mut self, e: &Expr, scope: &dyn Fn(&str) -> LocalValue, depth: u32) -> Option<ConstValue> {
        if depth > MAX_DEPTH {
            return None;
        }
        let inner = depth.saturating_add(1);
        match &strip_paren(e).kind {
            ExprKind::Number(n) => finite(*n).map(ConstValue::Number),
            ExprKind::Str(s) => Some(ConstValue::Str(s.clone())),
            ExprKind::Bool(b) => Some(ConstValue::Bool(*b)),
            ExprKind::Unary { op: UnaryOp::Neg, expr } => self.read(expr, scope, inner)?.negated(),
            ExprKind::Unary { op: UnaryOp::Not, expr } => match self.read(expr, scope, inner)? {
                ConstValue::Bool(b) => Some(ConstValue::Bool(!b)),
                _ => None,
            },
            ExprKind::Binary { op, lhs, rhs } => match op {
                // The left side decides whether the right one is read, as it decides whether it runs.
                BinaryOp::And | BinaryOp::Or | BinaryOp::Coalesce => self.short_circuit(*op, lhs, rhs, scope, inner),
                BinaryOp::Eq | BinaryOp::Ne => {
                    let same = self.read(lhs, scope, inner)?.same(&self.read(rhs, scope, inner)?);
                    Some(ConstValue::Bool(same == (*op == BinaryOp::Eq)))
                }
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    let l = self.read(lhs, scope, inner)?;
                    let r = self.read(rhs, scope, inner)?;
                    l.compared(&r, *op)
                }
                _ => {
                    let l = self.read(lhs, scope, inner)?;
                    let r = self.read(rhs, scope, inner)?;
                    match op {
                        BinaryOp::Add => l.plus(&r),
                        BinaryOp::Sub => l.minus(&r),
                        BinaryOp::Mul => l.times(&r),
                        BinaryOp::Div => l.over(&r),
                        BinaryOp::Mod => l.remainder(&r),
                        BinaryOp::Pow => l.powered(&r),
                        BinaryOp::Concat => match (l, r) {
                            (ConstValue::Str(a), ConstValue::Str(b)) => Some(ConstValue::Str(a + &b)),
                            _ => None,
                        },
                        _ => None,
                    }
                }
            },
            // `a[i]`: the element at a whole index within an array the folder knows, as the interpreter reads one (`whole_index`).
            ExprKind::Index { object, index, .. } => {
                let items = match self.read(object, scope, inner)? {
                    ConstValue::Array(items) | ConstValue::Vector(items) => items,
                    _ => return None,
                };
                match self.read(index, scope, inner)? {
                    ConstValue::Number(i) => fs_interp::value::whole_index(i).and_then(|i| items.get(i).cloned()),
                    _ => None,
                }
            }
            // The branch the condition selects is the value; the other is not read.
            ExprKind::Ternary { cond, then, else_ } => match self.read(cond, scope, inner)? {
                ConstValue::Bool(true) => self.read(then, scope, inner),
                ConstValue::Bool(false) => self.read(else_, scope, inner),
                _ => None,
            },
            ExprKind::Ident(name) => match scope(name.as_str()) {
                LocalValue::Shadowed => None,
                LocalValue::Const(v) => Some(v),
                LocalValue::None => self.constant(name, inner),
            },
            ExprKind::Array(items) => {
                let values: Option<Vec<ConstValue>> = items.iter().map(|item| self.read(item, scope, inner)).collect();
                values.map(ConstValue::Array)
            }
            // `[x, y] as Vector`.
            ExprKind::As { expr, ty } if ty.name == "Vector" => match self.read(expr, scope, inner)? {
                ConstValue::Array(items) | ConstValue::Vector(items) => Some(ConstValue::Vector(items)),
                _ => None,
            },
            ExprKind::Call { callee, args } => self.vector(callee, args, scope, inner),
            ExprKind::Member { object, name, safe: false } => self.member(object, &name.name, scope),
            ExprKind::Undefined => Some(ConstValue::Undefined),
            _ => None,
        }
    }

    /// `&&`, `||` and `??`: the left side is read first, and decides whether
    /// the right one is read, as it decides whether it runs.
    fn short_circuit(
        &mut self,
        op: BinaryOp,
        lhs: &Expr,
        rhs: &Expr,
        scope: &dyn Fn(&str) -> LocalValue,
        depth: u32,
    ) -> Option<ConstValue> {
        let l = self.read(lhs, scope, depth)?;
        match op {
            BinaryOp::And => match l {
                ConstValue::Bool(false) => Some(ConstValue::Bool(false)),
                ConstValue::Bool(true) => self.read(rhs, scope, depth)?.boolean(),
                _ => None,
            },
            BinaryOp::Or => match l {
                ConstValue::Bool(true) => Some(ConstValue::Bool(true)),
                ConstValue::Bool(false) => self.read(rhs, scope, depth)?.boolean(),
                _ => None,
            },
            _ => match l {
                ConstValue::Undefined => self.read(rhs, scope, depth),
                other => Some(other),
            },
        }
    }

    /// A member of an enum the module sees: `E.A` of the module, and the
    /// Standard Library's, plain or through a namespace of it (`Std::E.A`).
    /// A local of the scope hides the module's enum. An enum of another tab
    /// of the document (`Tab::E.A`) is not read.
    fn member(&self, object: &Expr, member: &str, scope: &dyn Fn(&str) -> LocalValue) -> Option<ConstValue> {
        let enum_name = match &strip_paren(object).kind {
            ExprKind::Ident(n) if scope(n.as_str()) == LocalValue::None => Some(n.as_str()),
            ExprKind::Qualified { namespace, name }
                if self.model.namespaces.get(&namespace.name) == Some(&NsKind::Std) && self.model.ns_has(&namespace.name, &name.name) =>
            {
                Some(name.name.as_str())
            }
            _ => None,
        }?;
        self.model.enum_members(enum_name).filter(|members| members.iter().any(|m| m.as_str() == member))?;
        Some(ConstValue::Enum { ty: enum_name.to_string(), member: member.to_string() })
    }

    /// `vector(x, y)`, `vector(x, y, z)` or `vector(array)`: the Standard
    /// Library's, unless the scope or the module has the name.
    fn vector(&mut self, callee: &Expr, args: &[Expr], scope: &dyn Fn(&str) -> LocalValue, depth: u32) -> Option<ConstValue> {
        let ExprKind::Ident(name) = &strip_paren(callee).kind else { return None };
        if name != "vector" || scope("vector") != LocalValue::None || self.model.effective_global("vector").is_some() {
            return None;
        }
        let items: Vec<ConstValue> = args.iter().map(|arg| self.read(arg, scope, depth)).collect::<Option<Vec<_>>>()?;
        match items.as_slice() {
            // `vector(value is array)`.
            [ConstValue::Array(elements)] | [ConstValue::Vector(elements)] => Some(ConstValue::Vector(elements.clone())),
            _ => Some(ConstValue::Vector(items)),
        }
    }

    /// A unit constant (`millimeter`), `PI`, or a constant of the module.
    fn constant(&mut self, name: &str, depth: u32) -> Option<ConstValue> {
        // A declaration of the module hides a Standard Library constant of that name.
        if self.model.effective_global(name).is_none() {
            if let Some((dim, size)) = canonical_unit(name) {
                return Some(if dim.is_unitless() { ConstValue::Number(size) } else { ConstValue::Quantity(dim, size) });
            }
            if name == "PI" {
                return Some(ConstValue::Number(std::f64::consts::PI));
            }
        }
        let global = self.model.effective_global(name)?;
        if global.kind != GKind::Const || self.reading.iter().any(|reading| std::ptr::eq(*reading, global)) {
            return None;
        }
        self.reading.push(global);
        // The initializer is read where it was written, not where it is named.
        let value = global.init.and_then(|init| self.read(init, &|_| LocalValue::None, depth));
        self.reading.pop();
        value
    }
}

impl ConstValue {
    /// The same value where it is a boolean; the right side of `&&` or `||`
    /// must be one.
    fn boolean(self) -> Option<ConstValue> {
        matches!(self, ConstValue::Bool(_)).then_some(self)
    }

    /// The size in millimeters of a length, or a bare number as it is (the
    /// callers' convention: a coordinate written without a unit).
    pub fn mm(&self) -> Option<f64> {
        match self {
            ConstValue::Number(n) => finite(*n),
            ConstValue::Quantity(dim, size) if *dim == DimVec::LENGTH => finite(*size),
            _ => None,
        }
    }

    fn negated(self) -> Option<ConstValue> {
        match self {
            ConstValue::Number(n) => finite(-n).map(ConstValue::Number),
            ConstValue::Quantity(dim, size) => finite(-size).map(|size| ConstValue::Quantity(dim, size)),
            ConstValue::Vector(items) => items.into_iter().map(ConstValue::negated).collect::<Option<Vec<_>>>().map(ConstValue::Vector),
            _ => None,
        }
    }

    fn plus(self, other: &ConstValue) -> Option<ConstValue> {
        self.with(other, |a, b| a + b)
    }

    fn minus(self, other: &ConstValue) -> Option<ConstValue> {
        self.with(other, |a, b| a - b)
    }

    /// Sums and differences: two numbers, two values of one dimension, or two
    /// vectors of one length, element by element (`vector.fs`, `operator+`).
    fn with(self, other: &ConstValue, op: fn(f64, f64) -> f64) -> Option<ConstValue> {
        match (&self, other) {
            (ConstValue::Number(a), ConstValue::Number(b)) => finite(op(*a, *b)).map(ConstValue::Number),
            (ConstValue::Quantity(d, a), ConstValue::Quantity(e, b)) if d == e => finite(op(*a, *b)).map(|v| ConstValue::Quantity(*d, v)),
            (ConstValue::Vector(a), ConstValue::Vector(b)) if a.len() == b.len() => {
                a.iter().zip(b).map(|(x, y)| x.clone().with(y, op)).collect::<Option<Vec<_>>>().map(ConstValue::Vector)
            }
            _ => None,
        }
    }

    /// `operator*`: the units multiply, and a product that is unitless is a
    /// plain `number` (`units.fs`); a vector is scaled element by element.
    fn times(self, other: &ConstValue) -> Option<ConstValue> {
        match (&self, other) {
            (ConstValue::Vector(_), ConstValue::Vector(_)) => None,
            (ConstValue::Vector(items), scalar) | (scalar, ConstValue::Vector(items)) => {
                items.iter().map(|item| item.clone().times(scalar)).collect::<Option<Vec<_>>>().map(ConstValue::Vector)
            }
            (ConstValue::Number(a), ConstValue::Number(b)) => finite(a * b).map(ConstValue::Number),
            (ConstValue::Quantity(d, a), ConstValue::Number(b)) | (ConstValue::Number(b), ConstValue::Quantity(d, a)) => {
                finite(a * b).map(|v| ConstValue::Quantity(*d, v))
            }
            (ConstValue::Quantity(d, a), ConstValue::Quantity(e, b)) => d.product(*e).zip(finite(a * b)).map(|(dim, v)| sized(dim, v)),
            _ => None,
        }
    }

    /// `operator%` of two numbers: the sign of the result is the sign of the
    /// second operand (syntax.html, Operators). A divisor of zero gives no value.
    fn remainder(self, other: &ConstValue) -> Option<ConstValue> {
        match (&self, other) {
            (ConstValue::Number(a), ConstValue::Number(b)) => finite(a - b * (a / b).floor()).map(ConstValue::Number),
            _ => None,
        }
    }

    /// `operator^` of two numbers. A result that is not a number (`(-4) ^ 0.5`)
    /// is an error at run time, and no value here.
    fn powered(self, other: &ConstValue) -> Option<ConstValue> {
        match (&self, other) {
            (ConstValue::Number(a), ConstValue::Number(b)) => finite(a.powf(*b)).map(ConstValue::Number),
            _ => None,
        }
    }

    /// `<`, `<=`, `>` and `>=`: two numbers or two strings, as the interpreter
    /// compares them (`interp/expr.rs`). Any other pair is ordered by an
    /// overload, which the folder does not call.
    fn compared(&self, other: &ConstValue, op: BinaryOp) -> Option<ConstValue> {
        let (less, equal) = match (self, other) {
            (ConstValue::Number(a), ConstValue::Number(b)) => (a < b, a == b),
            (ConstValue::Str(a), ConstValue::Str(b)) => (a.as_str() < b.as_str(), a == b),
            _ => return None,
        };
        let holds = match op {
            BinaryOp::Lt => less,
            BinaryOp::Le => less || equal,
            BinaryOp::Gt => !(less || equal),
            _ => !less,
        };
        Some(ConstValue::Bool(holds))
    }

    /// Structural equality, as the interpreter's (`value.rs`): an array and a
    /// vector of the same elements are equal (`[1, 2] == vector(1, 2)`), and so
    /// are two values of one dimension by their size in the canonical unit.
    fn same(&self, other: &ConstValue) -> bool {
        match (self, other) {
            (ConstValue::Undefined, ConstValue::Undefined) => true,
            (ConstValue::Bool(a), ConstValue::Bool(b)) => a == b,
            (ConstValue::Number(a), ConstValue::Number(b)) => a == b,
            (ConstValue::Quantity(d, a), ConstValue::Quantity(e, b)) => d == e && a == b,
            (ConstValue::Str(a), ConstValue::Str(b)) => a == b,
            (ConstValue::Enum { ty, member }, ConstValue::Enum { ty: t, member: m }) => ty == t && member == m,
            (ConstValue::Array(a) | ConstValue::Vector(a), ConstValue::Array(b) | ConstValue::Vector(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same(y))
            }
            _ => false,
        }
    }

    /// `operator/`: `lhs * reciprocal(rhs)`, the units divide.
    fn over(self, other: &ConstValue) -> Option<ConstValue> {
        match (&self, other) {
            (ConstValue::Vector(_), ConstValue::Vector(_)) => None,
            (ConstValue::Vector(items), divisor) => {
                items.iter().map(|item| item.clone().over(divisor)).collect::<Option<Vec<_>>>().map(ConstValue::Vector)
            }
            (ConstValue::Number(a), ConstValue::Number(b)) => quotient(*a, *b).map(ConstValue::Number),
            (ConstValue::Quantity(d, a), ConstValue::Number(b)) => quotient(*a, *b).map(|v| ConstValue::Quantity(*d, v)),
            (ConstValue::Number(a), ConstValue::Quantity(e, b)) => e.inverse().zip(quotient(*a, *b)).map(|(dim, v)| sized(dim, v)),
            (ConstValue::Quantity(d, a), ConstValue::Quantity(e, b)) => d.quotient(*e).zip(quotient(*a, *b)).map(|(dim, v)| sized(dim, v)),
            _ => None,
        }
    }
}

fn quotient(a: f64, b: f64) -> Option<f64> {
    (b.abs() > MIN_DIVISOR).then(|| a / b).and_then(finite)
}

fn sized(dim: DimVec, size: f64) -> ConstValue {
    if dim.is_unitless() {
        ConstValue::Number(size)
    } else {
        ConstValue::Quantity(dim, size)
    }
}

fn finite(n: f64) -> Option<f64> {
    n.is_finite().then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ModuleModel;

    fn value(src: &str, e: &str) -> Option<ConstValue> {
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let expr = fs_syntax::parse_expr(e).unwrap();
        ConstEval::new(&model).value(&expr)
    }

    fn number(src: &'static str, e: &str) -> Option<f64> {
        match value(src, e) {
            Some(ConstValue::Number(n)) => Some(n),
            _ => None,
        }
    }

    #[test]
    fn numbers_lengths_and_vectors_of_literals() {
        assert_eq!(number("", "1 + 2 * 3"), Some(7.0));
        assert_eq!(number("", "-(1 - 4) / 2"), Some(1.5));
        assert_eq!(number("", "1 / 0"), None);
        assert_eq!(number("", "1e400"), None);
        // A length is kept in the canonical unit of its dimension, the millimeter.
        let inch = value("", "2 * inch").unwrap().mm().unwrap();
        assert_eq!(inch, 2.0 * (0.0254 * 1000.0));
        assert_eq!(value("", "(1 * meter + 500 * millimeter) / 2").unwrap().mm(), Some(750.0));
        // A product or quotient that is unitless is a plain number; a quotient of two lengths too.
        assert_eq!(number("", "(2 * meter) / (1 * millimeter)"), Some(2000.0));
        assert_eq!(number("", "(2 * meter) / (1 * millimeter) * 1 * second / (1 * second)"), Some(2000.0));
        assert_eq!(value("", "(2 * meter) / (1 * second) * 1 * second").unwrap().mm(), Some(2000.0));
        assert_eq!(value("", "1 * kilogram + 1 * second"), None);
        assert_eq!(value("", "1 * degree + 1 * radian"), Some(ConstValue::Quantity(DimVec::ANGLE, 1.0 + std::f64::consts::PI / 180.0)));
        assert_eq!(value("", "1 * degree + 1 * second"), None);
        let vector = value("", "vector(1, 2) * inch + vector(0, 1) * inch").unwrap();
        let inch = 0.0254 * 1000.0;
        assert_eq!(
            vector,
            ConstValue::Vector(vec![
                ConstValue::Quantity(DimVec::LENGTH, inch * 1.0 + inch * 0.0),
                ConstValue::Quantity(DimVec::LENGTH, inch * 2.0 + inch * 1.0)
            ])
        );
        // An array is a vector only once it is made one.
        assert_eq!(value("", "[1, 2]"), Some(ConstValue::Array(vec![ConstValue::Number(1.0), ConstValue::Number(2.0)])));
        assert_eq!(value("", "[1, 2] as Vector"), Some(ConstValue::Vector(vec![ConstValue::Number(1.0), ConstValue::Number(2.0)])));
        assert_eq!(value("", "vector([3, 4])"), Some(ConstValue::Vector(vec![ConstValue::Number(3.0), ConstValue::Number(4.0)])));
        // Dividing by a quantity inverts its dimension.
        assert_eq!(value("", "1 / (2 * second)"), Some(ConstValue::Quantity(DimVec::FREQUENCY, 0.5)));
    }

    #[test]
    fn constants_of_the_module_are_read_where_they_were_written() {
        let src = "FeatureScript 3132;\nconst W = 8.31;\nconst HALF = W / 2 * millimeter;\nconst A = B;\nconst B = A;\nvar later = 1;\n";
        assert_eq!(number(src, "W"), Some(8.31));
        assert_eq!(value(src, "HALF").unwrap().mm(), Some(8.31 / 2.0));
        assert_eq!(value(src, "A"), None);
        assert_eq!(value(src, "later"), None);
        // A local of the scope hides the module's constant.
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let expr = fs_syntax::parse_expr("W").unwrap();
        assert_eq!(ConstEval::new(&model).value_in(&expr, &|_| LocalValue::Shadowed), None);
        assert_eq!(ConstEval::new(&model).value_in(&expr, &|_| LocalValue::Const(ConstValue::Number(1.0))), Some(ConstValue::Number(1.0)));
    }

    #[test]
    fn a_declaration_of_the_module_hides_a_standard_library_constant() {
        // The module's `meter` is a plain number here, and its `vector` holds another function.
        let src = "FeatureScript 3132;\nconst meter = 3;\nconst vector = function(x) { return x; };\n";
        assert_eq!(number(src, "5 * meter"), Some(15.0));
        assert_eq!(value(src, "vector(1, 2)"), None);
        // Where the module declares neither, they are the Standard Library's.
        assert_eq!(value("", "5 * meter").unwrap().mm(), Some(5000.0));
        assert_eq!(value("", "vector(1, 2)"), Some(ConstValue::Vector(vec![ConstValue::Number(1.0), ConstValue::Number(2.0)])));
    }

    fn en(ty: &str, member: &str) -> Option<ConstValue> {
        Some(ConstValue::Enum { ty: ty.to_string(), member: member.to_string() })
    }

    #[test]
    fn enum_members_are_values() {
        let src = "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\nenum E { A, B }\nconst ONE = E.B;\nconst OTHER = 1;\n";
        assert_eq!(value(src, "E.A"), en("E", "A"));
        assert_eq!(value(src, "E.B"), en("E", "B"));
        // A member the enum lacks, an enum the module lacks, and a name that is no enum.
        assert_eq!(value(src, "E.C"), None);
        assert_eq!(value(src, "F.A"), None);
        assert_eq!(value(src, "OTHER.A"), None);
        // A constant of the module holds the member it was given.
        assert_eq!(value(src, "ONE"), en("E", "B"));
        // The Standard Library's enums, plain and through a namespace of it.
        assert_eq!(value(src, "BooleanOperationType.SUBTRACTION"), en("BooleanOperationType", "SUBTRACTION"));
        assert_eq!(value(src, "BooleanOperationType.NOPE"), None);
        assert_eq!(value(src, "EntityType.BODY"), en("EntityType", "BODY"));
        let ns = "FeatureScript 3132;\nStd::import(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\n";
        let both = "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\nStd::import(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\n";
        assert_eq!(value(both, "Std::BooleanOperationType.SUBTRACTION"), en("BooleanOperationType", "SUBTRACTION"));
        assert_eq!(value(both, "Std::BooleanOperationType.NOPE"), None);
        assert_eq!(value(both, "Nope::BooleanOperationType.SUBTRACTION"), None);
        // An enum the module's imports do not bring in is not read. `enum_members`
        // answers for the plain scope, so a namespace of the Standard Library
        // alone leaves the member unread (as the operation pass reads it today).
        assert_eq!(value("FeatureScript 3132;\n", "BooleanOperationType.SUBTRACTION"), None);
        assert_eq!(value(ns, "Std::BooleanOperationType.SUBTRACTION"), None);
        // A local of the scope hides the module's enum.
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let expr = fs_syntax::parse_expr("E.A").unwrap();
        let local = |n: &str| if n == "E" { LocalValue::Shadowed } else { LocalValue::None };
        assert_eq!(ConstEval::new(&model).value_in(&expr, &local), None);
        // `?.` is not read.
        assert_eq!(value(src, "E?.A"), None);
    }

    #[test]
    fn an_enum_of_another_tab_is_not_read_as_the_module_s() {
        // A tab of the document exports an `E`, and the module declares an `E` of its own with
        // the same member: `Tab::E.A` names the tab's member, which is not the module's.
        let dir = std::env::temp_dir().join(format!("fs-const-eval-tab-{}", line!()));
        std::fs::create_dir_all(&dir).unwrap();
        let tab = dir.join("tab.fs");
        std::fs::write(&tab, "FeatureScript 3132;\nexport enum E { A }\n").unwrap();
        let entries = std::collections::HashMap::from([("1234567890abcdef12345678".to_string(), tab.clone())]);
        let map = crate::imports::ImportMap::from_entries(entries);
        let cache = std::cell::RefCell::new(std::collections::HashMap::new());
        let resolver = crate::imports::Resolver { map: Some(&map), dir: Some(&dir), graph: None, cache: &cache };
        let module = fs_syntax::parse_module(
            "FeatureScript 3132;\nTab::import(path : \"1234567890abcdef12345678\", version : \"abc123\");\nenum E { A, B }\n",
        )
        .unwrap();
        let model = ModuleModel::build_full(&module, None, Some(resolver));
        let expr = fs_syntax::parse_expr("Tab::E.A").unwrap();
        assert_eq!(ConstEval::new(&model).value_in(&expr, &|_| LocalValue::None), None);
        // The module's own `E` is still read.
        let expr = fs_syntax::parse_expr("E.A").unwrap();
        assert_eq!(ConstEval::new(&model).value_in(&expr, &|_| LocalValue::None), en("E", "A"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn undefined_is_a_value_that_arithmetic_refuses() {
        assert_eq!(value("", "undefined"), Some(ConstValue::Undefined));
        assert_eq!(value("", "[undefined, 1]"), Some(ConstValue::Array(vec![ConstValue::Undefined, ConstValue::Number(1.0)])));
        // Neither an enum member nor `undefined` is a number, a length or a point.
        assert_eq!(en("E", "A").unwrap().mm(), None);
        assert_eq!(ConstValue::Undefined.mm(), None);
        let src = "FeatureScript 3132;\nimport(path : \"onshape/std/geometry.fs\", version : \"3132.0\");\nenum E { A }\n";
        for e in [
            "-undefined",
            "undefined + 1",
            "!undefined",
            "-E.A",
            "E.A + 1",
            "E.A ~ \"x\"",
            "1 * undefined",
            "[1, 2] as Vector + E.A",
            "E.A == E.B",
        ] {
            assert_eq!(value(src, e), None, "{e}");
        }
    }

    /// The value of `e` where every name of `shadowed` is a variable of the scope.
    fn shadowed(src: &str, e: &str, shadowed: &[&str]) -> Option<ConstValue> {
        let module = fs_syntax::parse_module(src).unwrap();
        let model = ModuleModel::build(&module);
        let expr = fs_syntax::parse_expr(e).unwrap();
        ConstEval::new(&model).value_in(&expr, &|name| if shadowed.contains(&name) { LocalValue::Shadowed } else { LocalValue::None })
    }

    /// What the interpreter makes of `e` in the module `src`: its value in the
    /// folder's kinds (`None`: a kind the folder has no value for), or its error.
    fn interpreted(src: &str, e: &str) -> Result<Option<ConstValue>, String> {
        fn kind(v: &fs_interp::Value) -> Option<ConstValue> {
            match v {
                fs_interp::Value::Undefined => Some(ConstValue::Undefined),
                fs_interp::Value::Bool(b) => Some(ConstValue::Bool(*b)),
                fs_interp::Value::Number(n) => Some(ConstValue::Number(*n)),
                fs_interp::Value::Str(s) => Some(ConstValue::Str(s.to_string())),
                fs_interp::Value::Array(items) => items.iter().map(kind).collect::<Option<Vec<_>>>().map(ConstValue::Array),
                _ => None,
            }
        }
        let module = fs_syntax::parse_module(src).unwrap();
        let mut evaluator = crate::eval::Evaluator::local(&module).unwrap();
        evaluator.eval_src(e).map(|v| kind(&v))
    }

    #[test]
    fn the_folder_and_the_interpreter_agree_on_a_table_of_expressions() {
        let src = "FeatureScript 3132;\nconst WIDE = true;\nconst SIZE = 3;\nconst NAME = \"part\";\nconst LIMITS = [0, 10];\n";
        let agrees = [
            "1 < 2",
            "2 < 1",
            "2 <= 2",
            "3 > 2",
            "2 >= 3",
            "1 == 1",
            "1 != 1",
            "\"a\" == \"a\"",
            "\"a\" != \"b\"",
            "\"a\" < \"b\"",
            "\"b\" <= \"a\"",
            "true == true",
            "true != false",
            "undefined == undefined",
            "undefined != undefined",
            "[1, 2] == [1, 2]",
            "[1, 2] != [1, 3]",
            "[1, [2, 3]] == [1, [2, 3]]",
            "SIZE > 2",
            "SIZE % 2",
            "-3 % 2",
            "3 % -2",
            "SIZE ^ 2",
            "2 ^ 0.5",
            "WIDE && SIZE > 2",
            "WIDE || SIZE > 2",
            "!WIDE",
            "!(SIZE > 2)",
            "WIDE ? 1 : 2",
            "SIZE > 2 ? SIZE + 1 : 0",
            "false ? 1 / 0 : 7",
            "false && 1 / 0 > 0",
            "true || 1 / 0 > 0",
            "undefined ?? SIZE",
            "NAME ?? \"x\"",
            "SIZE ?? 0",
            "1 == 1 ? \"y\" : \"n\"",
            "(1 < 2) == (2 < 3)",
            "SIZE + 1 > 3 && !(NAME == \"other\")",
            "2 <= 1 || 2 >= 2 && 3 > 2",
            "[10, 20][1]",
            "LIMITS[1] - LIMITS[0]",
            "SIZE > 2 ? LIMITS[1] : LIMITS[0]",
        ];
        for e in agrees {
            let folded = value(src, e);
            let run = interpreted(src, e);
            let run = run.as_ref().ok().and_then(|v| v.as_ref());
            assert!(
                matches!((folded.as_ref(), run), (Some(v), Some(w)) if v.same(w) && w.same(v)),
                "{e}: the folder says {folded:?}, the interpreter {run:?}"
            );
        }
        // Both refuse: the left side of a boolean operation that is not a boolean, an order an overload would define, a remainder by zero, a power that is not a number.
        for e in [
            "1 && true",
            "\"a\" || false",
            "true < false",
            "undefined < 1",
            "1 % 0",
            "(-4) ^ 0.5",
            "WIDE ? 1 % 0 : 2",
            "[1, 2][2]",
            "[1, 2][0.5]",
            "[1, 2][\"0\"]",
        ] {
            assert_eq!(value(src, e), None, "{e}: the folder");
            assert!(interpreted(src, e).is_err(), "{e}: the interpreter");
        }
    }

    #[test]
    fn a_ternary_is_the_branch_its_condition_selects() {
        let src = "FeatureScript 3132;\nconst WIDE = true;\nconst SIZE = 3;\n";
        assert_eq!(number(src, "WIDE ? 4 : 0"), Some(4.0));
        assert_eq!(number(src, "!WIDE ? 4 : 0"), Some(0.0));
        assert_eq!(number(src, "SIZE > 2 ? SIZE + 1 : 0 * millimeter"), Some(4.0));
        assert_eq!(value("", "true ? \"a\" ~ \"b\" : \"c\""), Some(ConstValue::Str("ab".to_string())));
        assert_eq!(value("", "false ? 1 : 2 * millimeter").unwrap().mm(), Some(2.0));
        // Only the branch taken is read: the other may have no value.
        assert_eq!(number("", "true ? 1 : 1 / 0"), Some(1.0));
        assert_eq!(number("", "false ? 1 / 0 : 2"), Some(2.0));
        // A condition that is not a boolean, or whose value is not known, selects nothing.
        assert_eq!(value("", "1 ? 1 : 2"), None);
        assert_eq!(value("", "undefined ? 1 : 2"), None);
        assert_eq!(shadowed(src, "v ? 1 : 2", &["v"]), None);
    }

    #[test]
    fn an_element_of_a_known_array_is_read_at_a_whole_index_within_it() {
        let src = "FeatureScript 3132;\nconst LIMITS = [0, 10];\nconst FIRST = LIMITS[0];\nconst HALF = 2;\n";
        assert_eq!(number(src, "LIMITS[1] - LIMITS[0]"), Some(10.0));
        assert_eq!(number(src, "FIRST"), Some(0.0));
        assert_eq!(number(src, "[10, 20][HALF / 2]"), Some(20.0));
        assert_eq!(value("", "vector(1, 2)[0]"), Some(ConstValue::Number(1.0)));
        // Out of bounds, negative, not whole, not a number, or an array the folder does not know.
        assert_eq!(value("", "[1, 2][2]"), None);
        assert_eq!(value("", "[1, 2][-1]"), None);
        assert_eq!(value("", "[1, 2][1.5]"), None);
        assert_eq!(value("", "[1, 2][\"0\"]"), None);
        assert_eq!(value("", "[1, 2][1 / 0]"), None);
        assert_eq!(shadowed(src, "LIMITS[0]", &["LIMITS"]), None);
    }

    #[test]
    fn two_values_are_compared_as_the_interpreter_compares_them() {
        let b = |v: bool| Some(ConstValue::Bool(v));
        let src = "FeatureScript 3132;\nenum E { A, B }\n";
        // Numbers and strings are ordered; anything else is compared by an overload, which the folder does not call.
        assert_eq!(value("", "1 < 2"), b(true));
        assert_eq!(value("", "2 <= 1 || 2 >= 2 && 3 > 2"), b(true));
        assert_eq!(value("", "\"a\" < \"b\""), b(true));
        assert_eq!(value("", "\"b\" >= \"b\""), b(true));
        assert_eq!(value("", "\"ab\" < \"b\""), b(true));
        assert_eq!(value("", "true < false"), None);
        assert_eq!(value("", "1 * meter < 2 * meter"), None);
        assert_eq!(value("", "vector(1, 2) < vector(2, 3)"), None);
        // Equal in structure: two values of one dimension by their size in the canonical unit, an array and a vector of the same elements, two members of one enum.
        assert_eq!(value("", "true == true"), b(true));
        assert_eq!(value("", "false != true"), b(true));
        assert_eq!(value("", "1 == \"1\""), b(false));
        assert_eq!(value("", "1 != \"1\""), b(true));
        assert_eq!(value("", "undefined == undefined"), b(true));
        assert_eq!(value("", "undefined != 1"), b(true));
        assert_eq!(value("", "1 * meter == 1000 * millimeter"), b(true));
        assert_eq!(value("", "1 * meter == 1 * second"), b(false));
        // The same size in the canonical unit of another dimension is another value.
        assert_eq!(value("", "1 * millimeter == 1 * second"), b(false));
        assert_eq!(value("", "1 * millimeter != 1 * second"), b(true));
        assert_eq!(value("", "1 == 1 * meter"), b(false));
        assert_eq!(value("", "[1, 2] == vector(1, 2)"), b(true));
        assert_eq!(value("", "[1, 2] != vector(1, 3)"), b(true));
        assert_eq!(value(src, "E.A == E.A"), b(true));
        assert_eq!(value(src, "E.A == E.B"), b(false));
        // A side the folder cannot read leaves the comparison unread.
        assert_eq!(value("", "1 == 1 / 0"), None);
        assert_eq!(shadowed(src, "1 == v", &["v"]), None);
    }

    #[test]
    fn boolean_logic_reads_the_right_side_only_where_the_left_lets_it() {
        let b = |v: bool| Some(ConstValue::Bool(v));
        // As at run time: the right side is not evaluated where the left decides.
        assert_eq!(value("", "false && (1 / 0 > 0)"), b(false));
        assert_eq!(value("", "true || (1 / 0 > 0)"), b(true));
        assert_eq!(value("", "true && (1 / 0 > 0)"), None);
        assert_eq!(value("", "false || (1 / 0 > 0)"), None);
        // `!` binds tighter than `&&` (parser.rs, the precedence table).
        assert_eq!(value("", "!true && !false"), b(false));
        assert_eq!(value("", "!false && !false"), b(true));
        // The left side must be a boolean.
        assert_eq!(value("", "1 && true"), None);
        assert_eq!(value("", "\"a\" || false"), None);
        assert_eq!(value("", "undefined && false"), None);
        // `??` is the left side where it is not `undefined`, and the right side otherwise.
        assert_eq!(value("", "undefined ?? 1"), Some(ConstValue::Number(1.0)));
        assert_eq!(value("", "2 ?? 1"), Some(ConstValue::Number(2.0)));
        assert_eq!(value("", "undefined ?? 2 * millimeter").unwrap().mm(), Some(2.0));
        assert_eq!(value("", "undefined ?? (1 / 0)"), None);
        assert_eq!(value("", "1 ?? (1 / 0)"), Some(ConstValue::Number(1.0)));
    }

    #[test]
    fn modulo_takes_the_sign_of_its_divisor_and_a_power_may_have_no_value() {
        assert_eq!(number("", "7 % 3"), Some(1.0));
        // Onshape 3132 evaluates `-3 % 2` to 1 (syntax.html, Operators; onshape-cases P15.07).
        assert_eq!(number("", "-3 % 2"), Some(1.0));
        assert_eq!(number("", "3 % -2"), Some(-1.0));
        assert_eq!(number("", "5 % 0"), None);
        assert_eq!(number("", "2 ^ 10"), Some(1024.0));
        // Onshape 3132 throws "Invalid number (NaN)" for `-4 ^ 0.5` (onshape-cases P15.04).
        assert_eq!(number("", "(-4) ^ 0.5"), None);
        assert_eq!(number("", "2 ^ 0.5"), Some(2.0f64.sqrt()));
        assert_eq!(value("", "3 * meter % 2"), None);
    }
}
