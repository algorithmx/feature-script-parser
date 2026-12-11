#![cfg(test)]

use fs_analysis::stdgraph::StdGraph;

#[test]
fn const_function_literals_collect_definition_field_facts() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/std-draft");
    let graph = StdGraph::load(&dir).expect("load the std graph");
    let facts = graph.field_facts("opDraft").expect("opDraft is a const function literal with documented fields");
    assert!(facts.known.contains("inferReferenceOptions"), "{facts:?}");
    assert!(facts.known.contains("partingLineSides"), "{facts:?}");
}
