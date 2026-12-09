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

#[cfg(test)]
mod tests {
    use super::*;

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
