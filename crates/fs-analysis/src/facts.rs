//! Observed Onshape behaviour as data (`data/onshape_facts.json`): facts that
//! refine the documentation index, each with the Onshape case that showed it.
//! Keeping them in a table (instead of name checks in the rules) means a new
//! observation is a data change with its evidence next to it.

use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct OptionalField {
    pub function: String,
    pub field: String,
    /// The field is not required when any of these fields is present; empty:
    /// never required.
    pub satisfied_by: Vec<String>,
    pub evidence: String,
}

/// A Standard Library name that existed in older versions. `symbol` is the
/// name, or `Enum.MEMBER` for an enum member.
#[derive(Debug, Deserialize)]
pub struct RemovedStdName {
    pub symbol: String,
    /// The file version from which Onshape reports it as missing (a version
    /// search found the first flagged version; the search's clean bound is in
    /// `evidence`).
    pub since: u64,
    pub evidence: String,
}

#[derive(Debug, Deserialize)]
pub struct ConditionalOptionalField {
    pub function: String,
    pub field: String,
    pub condition: crate::stdlib::StdClause,
    pub evidence: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct OnshapeFacts {
    pub optional_fields: Vec<OptionalField>,
    #[serde(default)]
    pub conditional_optional_fields: Vec<ConditionalOptionalField>,
    #[serde(default)]
    pub removed_std_names: Vec<RemovedStdName>,
}

impl OnshapeFacts {
    pub fn get() -> &'static OnshapeFacts {
        static FACTS: OnceLock<OnshapeFacts> = OnceLock::new();
        FACTS.get_or_init(|| serde_json::from_str(include_str!("../data/onshape_facts.json")).unwrap_or_default())
    }

    /// The file version from which `symbol` (a name, or `Enum.MEMBER`) is
    /// missing from the Standard Library, where a version search recorded it.
    pub fn removed_std_version(&self, symbol: &str) -> Option<u64> {
        self.removed_std_names.iter().find(|r| r.symbol == symbol).map(|r| r.since)
    }

    /// Is the documented-required `field` of `function` optional in practice,
    /// given the fields `present` in the definition map?
    pub fn field_not_required(&self, function: &str, field: &str, present: &HashSet<String>) -> bool {
        self.optional_fields.iter().any(|o| {
            o.function == function && o.field == field && (o.satisfied_by.is_empty() || o.satisfied_by.iter().any(|f| present.contains(f)))
        })
    }

    /// Could a value-aware exception apply, but its controlling value is unknown?
    pub fn conditional_field_unknown(
        &self,
        function: &str,
        field: &str,
        evaluate: impl Fn(&crate::stdlib::StdClause) -> Option<Option<bool>>,
    ) -> bool {
        self.conditional_optional_fields.iter().any(|o| o.function == function && o.field == field && evaluate(&o.condition) == Some(None))
    }

    /// Is a conditional field waived when its value-aware exception holds?
    pub fn conditional_field_not_required(
        &self,
        function: &str,
        field: &str,
        evaluate: impl Fn(&crate::stdlib::StdClause) -> Option<Option<bool>>,
    ) -> bool {
        self.conditional_optional_fields
            .iter()
            .any(|o| o.function == function && o.field == field && evaluate(&o.condition) == Some(Some(true)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_inference_waives_manual_options_only_when_true() {
        let f = OnshapeFacts::get();
        assert!(f.conditional_field_not_required("opDraft", "referenceEntityDraftOptions", |_| Some(Some(true))));
        assert!(!f.conditional_field_not_required("opDraft", "referenceEntityDraftOptions", |_| Some(Some(false))));
        assert!(!f.conditional_field_not_required("opDraft", "referenceEntityDraftOptions", |_| None));
        assert!(f.conditional_field_unknown("opDraft", "referenceEntityDraftOptions", |_| Some(None)));
        assert!(!f.conditional_field_unknown("opDraft", "referenceEntityDraftOptions", |_| Some(Some(true))));
        assert!(f.conditional_optional_fields.iter().all(|o| !o.evidence.is_empty()));
    }

    #[test]
    fn set_attribute_needs_name_or_attribute() {
        let f = OnshapeFacts::get();
        let with = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<HashSet<_>>();
        assert!(f.field_not_required("getAttributes", "name", &with(&[])));
        assert!(f.field_not_required("setAttribute", "name", &with(&["attribute"])));
        assert!(!f.field_not_required("setAttribute", "name", &with(&["entities"])));
        assert!(f.optional_fields.iter().all(|o| !o.evidence.is_empty()));
        assert!(f.removed_std_names.iter().all(|r| !r.evidence.is_empty()));
        assert_eq!(f.removed_std_version("SecondDirectionBoundingType"), Some(1540));
        assert_eq!(f.removed_std_version("BoundingType.SYMMETRIC"), Some(1540));
        assert_eq!(f.removed_std_version("vector"), None);
    }
}
