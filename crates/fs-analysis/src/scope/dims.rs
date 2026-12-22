//! What the functions of the module require of their arguments, and what they
//! return, dimension-wise ([`FunctionDimSummaries`]). Every function that is
//! called by name is read once the way its callers see it, before the module
//! is walked, and each call is checked against the summaries of its overloads.
//!
//! Only the scope pass reads them. No other pass has a rule that needs what a
//! function requires of a parameter's dimension: the 2D pass reads literal
//! points and stations from `ConstEval`, the operation pass reads IDs and
//! queries, `bounds.rs` the units of a spec map, `feature.rs` parameter kinds.
//! So they are not exported, and `scope::check` does not return them.
//!
//! A requirement is recorded only from code that surely runs when the function
//! is called: what a branch, a loop body or a `try` computes may never execute,
//! and the linter reports a failure only when nothing can prevent it.

use super::{at, Resolver};
use crate::facts_ir::{Body, CallGraph, PreconditionFacts};
use crate::units::ExprDim;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

/// What one function does, dimension-wise, with its parameters and its return
/// value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DimSummary {
    /// Per parameter: the dimensions its value is added to, or subtracted
    /// from, by code that surely runs.
    pub required: Vec<BTreeSet<ExprDim>>,
    /// Pairs of parameters the function surely adds or subtracts from each
    /// other: the two must have one dimension.
    pub together: BTreeSet<(usize, usize)>,
    /// The dimension of what it returns, where every `return` agrees.
    pub ret: Option<ExprDim>,
    /// The parameter whose value it returns, where every `return` agrees.
    pub ret_param: Option<usize>,
}

/// What the read of a function finds about its parameters while it is summarized.
#[derive(Debug, Default)]
pub(super) struct SummaryCx {
    /// Do the statements being read surely run when the function is called?
    pub must: bool,
    pub required: Vec<BTreeSet<ExprDim>>,
    pub together: BTreeSet<(usize, usize)>,
    /// Per `return`: the dimension of the value, and the parameter whose value it is.
    pub returns: Vec<(Option<ExprDim>, Option<usize>)>,
}

/// How often a function that takes part in a call cycle is read again: what it
/// finds feeds its callers', which feed it back.
const MAX_ROUNDS: usize = 6;

/// The dimension summaries of a module's functions, by call-graph unit. Read
/// by the scope pass alone.
#[derive(Debug, Default)]
pub struct FunctionDimSummaries {
    per_unit: Vec<Option<DimSummary>>,
}

impl FunctionDimSummaries {
    pub fn build(graph: &CallGraph, facts: &PreconditionFacts, assigned: &HashSet<String>) -> Self {
        let count = graph.units().len();
        let mut called = vec![false; count];
        for caller in 0..count {
            for &callee in graph.callees(caller) {
                if let Some(slot) = called.get_mut(callee) {
                    *slot = true;
                }
            }
        }
        let mut summaries = Self { per_unit: vec![None; count] };
        let mut settled = false;
        for _ in 0..MAX_ROUNDS {
            let mut changed = false;
            for &unit in graph.order() {
                // A function outside every call cycle is read once its callees are known; the others are read until they settle.
                let again = graph.unsettled(unit) || summaries.of(unit).is_none();
                if called.get(unit) == Some(&true) && again {
                    let summary = summarize(graph, facts, unit, &summaries, assigned);
                    changed |= summaries.of(unit) != Some(&summary);
                    if let Some(slot) = summaries.per_unit.get_mut(unit) {
                        *slot = Some(summary);
                    }
                }
            }
            if !changed {
                settled = true;
                break;
            }
        }
        if !settled {
            // A cycle that did not settle: nothing that depends on it is relied on.
            for (unit, slot) in summaries.per_unit.iter_mut().enumerate() {
                if graph.unsettled(unit) {
                    *slot = None;
                }
            }
        }
        summaries
    }

    /// The summary of one call-graph unit (`None`: it is not called by name,
    /// or it depends on a call cycle that did not settle).
    pub fn of(&self, unit: usize) -> Option<&DimSummary> {
        self.per_unit.get(unit).and_then(Option::as_ref)
    }
}

/// Read one function as the code that calls it sees it: each of its parameters
/// stands for whatever a caller passes. The findings of this read are the
/// walk's own and are dropped: the module is walked for them afterwards.
fn summarize(
    graph: &CallGraph,
    facts: &PreconditionFacts,
    unit: usize,
    dims: &FunctionDimSummaries,
    assigned: &HashSet<String>,
) -> DimSummary {
    let Some(u) = graph.units().get(unit) else { return DimSummary::default() };
    let mut scratch = Vec::new();
    let mut r = Resolver::new(graph.model(), facts, graph, dims, assigned, &HashSet::new(), &mut scratch);
    let context = SummaryCx { must: true, required: vec![BTreeSet::new(); u.params.len()], ..SummaryCx::default() };
    r.summary = Some(RefCell::new(context));
    r.push();
    r.enter_function();
    for (i, p) in u.params.iter().enumerate() {
        r.param(p, Some(i));
    }
    let saved = r.enter_body();
    r.returns.push(u.returns.cloned());
    match u.body {
        Body::Block(block) => r.block_at(block, at(block.span)),
        Body::Expr(expr) => {
            r.expr(expr, false);
            r.returned(Some(expr));
        }
    }
    r.returns.pop();
    r.leave_body(saved);
    r.pop();
    r.summary.take().map_or_else(DimSummary::default, |context| DimSummary::from(context.into_inner()))
}

impl From<SummaryCx> for DimSummary {
    fn from(context: SummaryCx) -> Self {
        DimSummary {
            required: context.required,
            together: context.together,
            ret: agreed(context.returns.iter().map(|(dim, _)| *dim)).flatten(),
            ret_param: agreed(context.returns.iter().map(|(_, param)| *param)).flatten(),
        }
    }
}

/// What every item is, where they all are the same one.
fn agreed<T: Copy + PartialEq>(items: impl IntoIterator<Item = T>) -> Option<T> {
    let mut items = items.into_iter();
    let first = items.next()?;
    items.all(|item| item == first).then_some(first)
}
