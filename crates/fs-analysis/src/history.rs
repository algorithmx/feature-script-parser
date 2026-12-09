//! At which FeatureScript versions each exported Standard Library name existed
//! (`data/std_name_history.json`, derived from the std mirror's git history and the std
//! snapshot by `tools/corpus/std_history.py`).
//!
//! The linter reads one std copy, while a file may target an older version whose std had
//! names that are gone since (check 11b: valid at header 1420) or lacked names that exist
//! now. The table says, per name, whether that is so; every unknown name in a file older
//! than the std copy used to be lowered to an info on the mere chance that it had existed.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
struct History {
    /// The recorded versions, ascending.
    versions: Vec<u64>,
    /// Per name, the inclusive ranges of indices into `versions` at which some std module
    /// exported it. A name that is not listed was never exported by the std.
    names: HashMap<String, Vec<(u16, u16)>>,
    /// Per exported callable, the change points of its parameter counts: the
    /// index into `versions` and the arities from that index on.
    #[serde(default)]
    arities: HashMap<String, Vec<(usize, Vec<usize>)>>,
    /// Per exported function, the change points of the definition-map fields
    /// its body reads: the index into `versions` and the fields from that
    /// index on.
    #[serde(default)]
    fields: HashMap<String, Vec<(usize, Vec<String>)>>,
}

fn history() -> &'static History {
    static HISTORY: OnceLock<History> = OnceLock::new();
    HISTORY.get_or_init(|| serde_json::from_str(include_str!("../data/std_name_history.json")).unwrap_or_default())
}

/// Did the Standard Library export `name` at FeatureScript version `version`?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Exported at the recorded versions around `version`.
    Existed,
    /// Exported at neither: it was not a Standard Library name then.
    Never,
    /// The recorded versions around `version` disagree (the name changed in between), or
    /// `version` is older than the first recorded one.
    Unknown,
}

pub fn presence(name: &str, version: u64) -> Presence {
    let h = history();
    let Some(ranges) = h.names.get(name) else { return Presence::Never };
    // The last recorded version at or before `version`, and the first after it.
    let lo = h.versions.partition_point(|v| *v <= version);
    if lo == 0 {
        return Presence::Unknown;
    }
    let at = |i: usize| h.versions.get(i).map(|_| ranges.iter().any(|&(a, b)| usize::from(a) <= i && i <= usize::from(b)));
    // At a recorded version its state; in between, both neighbours have to agree; beyond
    // the last recorded version the last recorded state stands.
    let before = lo.saturating_sub(1);
    if h.versions.get(before) == Some(&version) {
        return if at(before) == Some(true) { Presence::Existed } else { Presence::Never };
    }
    match (at(before), at(lo)) {
        (Some(true), Some(true) | None) => Presence::Existed,
        (Some(false), Some(false) | None) => Presence::Never,
        _ => Presence::Unknown,
    }
}

/// The index of the recorded version at or before `version`: `None` when the
/// version is older than the first recorded one.
fn index_at(h: &History, version: u64) -> Option<usize> {
    let lo = h.versions.partition_point(|v| *v <= version);
    if lo == 0 {
        None
    } else {
        Some(lo.saturating_sub(1))
    }
}

/// The value of a change-point table at `version`: the last change point at or
/// before it. `None` when the table says nothing about the name.
fn at_change_points<T: Clone>(points: Option<&Vec<(usize, T)>>, index: usize) -> Option<T> {
    let points = points?;
    let mut found: Option<&(usize, T)> = None;
    for p in points {
        if p.0 <= index {
            found = Some(p);
        } else {
            break;
        }
    }
    found.map(|(_, v)| v.clone())
}

/// The parameter counts the std's overloads of `name` had at `version`.
///
/// `None` when the history says nothing: the std never exported the name, or
/// the version is older than the first recorded one. A `Some` with an empty
/// list is the std's own record: the name was exported, with no parameter
/// count recorded for it.
pub fn arities_at(name: &str, version: u64) -> Option<Vec<usize>> {
    let h = history();
    let index = index_at(h, version)?;
    at_change_points(h.arities.get(name), index)
}

/// The definition-map fields the std's `name` read at `version`.
///
/// The linter reads the fields of a std operation from the copy it has; this
/// says what the std read at an older version, so that a file written against
/// that version is not reported for a field the std had then.
pub fn fields_at(name: &str, version: u64) -> Option<Vec<String>> {
    let h = history();
    let index = index_at(h, version)?;
    at_change_points(h.fields.get(name), index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arity_history_is_the_std_s_own_record() {
        // The std's overloads of a name changed over time: `createBendAttribute`
        // took six arguments at 975 and takes seven now.
        assert_eq!(super::arities_at("createBendAttribute", 975), Some(vec![6]));
        assert_eq!(super::arities_at("createBendAttribute", 2960), Some(vec![7]));
        // A name the std never exported: nothing is known about it.
        assert_eq!(super::arities_at("NoSuchStdFunctionAnywhere", 2000), None);
        // Older than the first recorded version: nothing is known.
        assert_eq!(super::arities_at("createBendAttribute", 10), None);
    }

    #[test]
    fn the_field_history_is_the_std_s_own_record() {
        // The fields a std operation read changed over time: `annotateSmSurfaceBodies`
        // read `thicknessDirection` at 1403 and does not read it now.
        let at1403 = super::fields_at("annotateSmSurfaceBodies", 1403).expect("the std is recorded");
        assert!(at1403.iter().any(|f| f == "thicknessDirection"), "{at1403:?}");
        assert!(at1403.iter().any(|f| f == "minimalClearance"), "{at1403:?}");
        assert!(at1403.iter().any(|f| f == "kFactorRolled"), "{at1403:?}");
        let at2960 = super::fields_at("annotateSmSurfaceBodies", 2960).expect("the std is recorded");
        assert!(!at2960.iter().any(|f| f == "thicknessDirection"), "{at2960:?}");
        assert_eq!(super::fields_at("NoSuchStdFunctionAnywhere", 2000), None);
    }

    #[test]
    fn recorded_cutoffs_of_the_checks() {
        // Checks 20c/20d: valid at header 1420 and 1521, flagged from 1540.
        assert_eq!(presence("SecondDirectionBoundingType", 1521), Presence::Existed);
        assert_eq!(presence("SecondDirectionBoundingType", 1540), Presence::Never);
        assert_eq!(presence("BoundingType.SYMMETRIC", 1420), Presence::Existed);
        assert_eq!(presence("BoundingType.SYMMETRIC", 1540), Presence::Never);
        // A public model at header 1403 uses it (v6 triage); the std removed it at 1540.
        assert_eq!(presence("SMExtrudeSecondDirectionBoundingType", 1403), Presence::Existed);
        assert_eq!(presence("SMExtrudeSecondDirectionBoundingType", 3132), Presence::Never);
        // Gained after the public mirror's last version: in the std snapshot at 3132.
        assert_eq!(presence("SMApplicationType", 2960), Presence::Never);
        assert_eq!(presence("SMApplicationType", 3132), Presence::Existed);
        // A name of a mutation, or a typo, was never a std name.
        assert_eq!(presence("mutantUndeclaredVar", 701), Presence::Never);
        assert_eq!(presence("NoSuchTypeAnywhere", 1000), Presence::Never);
        // Between the recorded versions 1521 and 1540 nothing is asserted.
        assert_eq!(presence("SecondDirectionBoundingType", 1530), Presence::Unknown);
        // Older than the first recorded version: not known.
        assert_eq!(presence("isLength", 10), Presence::Unknown);
    }
}
