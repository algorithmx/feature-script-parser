// The integration test crate: the panic-class lints of the workspace are
// relaxed in test code (clippy.toml), and this marks the whole file as such.
#![cfg(test)]

//! How values print (docs/MEMORY_AUDIT.md, R1).
//!
//! A box that contains itself, directly or through other boxes, used to
//! overflow the stack the moment it was printed: by `@print`, in an error
//! message, or by a caller formatting the value. It now has a finite
//! representation, and everything else prints as it did: the first test pins
//! the output of the previous implementation.

use fs_interp::{Interp, MemoryLoader, StubKernel, Value};
use std::rc::Rc;

const ORDINARY_SRC: &str = "FeatureScript 2;\nenum E { A, B }\ntype T;\nconst S = new box(7);\nconst PAIR = [S, S];\n";

/// `<expression>` TAB `<Display>` [TAB `<Debug>`, where it differs], one
/// per line. The text is what the interpreter printed before boxes on the
/// path of writing were followed once only.
const ORDINARY: &str = r#"
[1, "a b", "c\"d", true, undefined]	[ 1 , "a b" , "c"d" , true , undefined ]
[[1, 2], [], ["x"]]	[ [ 1 , 2 ] , [] , [ "x" ] ]
{ "k": "v", "n": [1, 2], "e": {} }	{ "k" : "v" , "n" : [ 1 , 2 ] , "e" : {} }
new box(1)	box(1)
new box("s")	box("s")
new box(["s"])	box([ "s" ])
PAIR	[ box(7) , box(7) ]
[1, 2] as T	T [ 1 , 2 ]	([ 1 , 2 ] as T)
{ "a": "b" } as T	T { "a" : "b" }	({ "a" : "b" } as T)
["str" as T, 1 as T]	[ "str" , 1 ]
{ "t": "str" as T }	{ "t" : "str" }
E.A	A
[new box(new box(2))]	[ box(box(2)) ]
new box([1, 2] as T)	box(T [ 1 , 2 ])
[["deep"] as T]	[ T [ "deep" ] ]
{ "b": new box("in") }	{ "b" : box("in") }
"#;

/// Boxes that contain themselves, directly or through other boxes, and
/// shared boxes reached through them.
const CYCLIC_SRC: &str = concat!(
    "FeatureScript 2;\n",
    "const S = new box(7);\n",
    "type T typecheck isT;\npredicate isT(v) { v is number; }\n",
    "function itself() { var b = new box(0); b[] = b; return b; }\n",
    "function throughArray() { var b = new box(0); b[] = [b]; return b; }\n",
    "function throughMap() { var b = new box(0); b[] = { \"self\": b, \"q\\\"t\": \"s\" }; return b; }\n",
    "function twoBoxes() { var a = new box(\"a\"); var b = new box(\"b\"); a[] = b; b[] = a; return a; }\n",
    "function sharedGlobal() { var b = new box(0); b[] = [S, b, S]; return b; }\n",
    "function sharedLocal() { var b = new box(0); var c = new box(1); b[] = [c, b, c]; return b; }\n",
    "function quoted() { var b = new box(\"\\\"q\\\"\"); b[] = [b, \"x\\\"y\"]; return b; }\n",
    "function throwItself() { throw itself(); }\n",
);

/// `<call>` TAB `<text>`.
const CYCLIC: &str = r#"
itself()	box(box(…))
throughArray()	box([ box(…) ])
throughMap()	box({ "self" : box(…) , "q"t" : "s" })
twoBoxes()	box(box(box(…)))
sharedGlobal()	box([ box(7) , box(…) , box(7) ])
sharedLocal()	box([ box(1) , box(…) , box(1) ])
quoted()	box([ box(…) , "x"y" ])
"#;

/// An interpreter with `src` as `test/main.fs`, and the module.
fn interp(src: &str) -> Option<(Interp, Rc<fs_interp::env::ModuleEnv>)> {
    let mut loader = MemoryLoader::default();
    loader.modules.insert("test/main.fs".to_string(), src.to_string());
    let mut i = Interp::new(Box::new(StubKernel::new()), Box::new(loader));
    let m = i.load_module("test/main.fs").ok()?;
    Some((i, m))
}

/// The value of `expr`, or the evaluation's error.
fn eval(i: &mut Interp, m: &Rc<fs_interp::env::ModuleEnv>, expr: &str) -> Result<Value, String> {
    i.eval_in(m, expr).map_err(|e| e.to_string())
}

#[test]
fn ordinary_values_print_as_they_did() {
    let (mut i, m) = interp(ORDINARY_SRC).unwrap();
    for line in ORDINARY.lines().filter(|l| !l.trim().is_empty()) {
        let mut fields = line.split('\t');
        let expr = fields.next().expect("expression");
        let display = fields.next().expect("text");
        let debug = fields.next().unwrap_or(display);
        let v = eval(&mut i, &m, expr).unwrap();
        assert_eq!(v.to_string(), display, "`{expr}`");
        assert_eq!(v.to_fs_string(), display, "`{expr}` by to_fs_string");
        assert_eq!(format!("{v:?}"), debug, "`{expr}` by Debug");
    }
}

#[test]
fn a_cyclic_box_prints_as_a_box_of_itself() {
    let (mut i, m) = interp(CYCLIC_SRC).unwrap();
    for line in CYCLIC.lines().filter(|l| !l.trim().is_empty()) {
        let (call, text) = line.split_once('\t').expect("call and text");
        let v = eval(&mut i, &m, call).unwrap();
        assert_eq!(v.to_string(), text, "{call}");
        assert_eq!(v.to_fs_string(), text, "{call} by to_fs_string");
        assert_eq!(format!("{v:?}"), text, "{call} by Debug");
        // The same through `@print`, which converts the value to a string
        // (the stub kernel keeps everything printed so far).
        eval(&mut i, &m, &format!("@print({call})")).unwrap();
        let printed = i.kernel.as_any().downcast_ref::<StubKernel>().expect("stub kernel").output.borrow().clone();
        assert!(printed.ends_with(text), "{call} printed: {printed}");
    }
}

#[test]
fn a_cyclic_value_in_an_error_prints_too() {
    let (mut i, m) = interp(CYCLIC_SRC).unwrap();
    let e = i.eval_in(&m, "throwItself()").expect_err("throws");
    assert_eq!(e.to_string().lines().next().unwrap_or_default(), "uncaught throw: box(box(…))");
    // A failed typecheck quotes the value by `Debug`.
    let e = i.eval_in(&m, "itself() as T").expect_err("not a T");
    assert_eq!(e.to_string().lines().next().unwrap_or_default(), "type error: value does not satisfy typecheck `isT` for `T`: box(box(…))");
}
