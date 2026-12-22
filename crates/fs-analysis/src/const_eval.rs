//! The one constant folder of the analysis (layer 1): the value of an
//! expression built from literals (`undefined` and a member of an enum among
//! them), unit constants, arithmetic and constants.
//! It evaluates nothing that can fail or loop: a call has a value only through
//! `vector`, and a reference cycle is cut.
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
            ExprKind::Binary { op, lhs, rhs } => {
                let l = self.read(lhs, scope, inner)?;
                let r = self.read(rhs, scope, inner)?;
                match op {
                    BinaryOp::Add => l.plus(&r),
                    BinaryOp::Sub => l.minus(&r),
                    BinaryOp::Mul => l.times(&r),
                    BinaryOp::Div => l.over(&r),
                    BinaryOp::Concat => match (l, r) {
                        (ConstValue::Str(a), ConstValue::Str(b)) => Some(ConstValue::Str(a + &b)),
                        _ => None,
                    },
                    _ => None,
                }
            }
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
}
