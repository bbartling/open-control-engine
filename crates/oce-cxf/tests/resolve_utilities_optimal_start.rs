//! Source-verified Utilities.OptimalStart composite import tests (four specializations).

use crate::bless;
use crate::render;

use std::path::PathBuf;

use oce_cxf::{ResolveOptions, import_cxf};
use oce_diag::{DiagCode, Severity};
use oce_model::ModelGraph;

fn import_ok(src: &str) -> ModelGraph {
    let (graph, report) = import_cxf(src.as_bytes(), &ResolveOptions::default())
        .expect("Utilities OptimalStart fixture should import");
    assert!(
        report.is_empty(),
        "fixture should not warn: {:?}",
        report.diagnostics
    );
    graph
}

fn import_ok_allow_unused_zone_temp(src: &str) -> ModelGraph {
    let (graph, report) = import_cxf(src.as_bytes(), &ResolveOptions::default())
        .expect("Utilities OptimalStart (no heat/cool) fixture should import");
    assert!(
        report.diagnostics.len() == 1
            && report.diagnostics.iter().all(|d| {
                d.severity == Severity::Warning
                    && d.code == DiagCode::UnusedBoundaryInput
                    && d.subject.as_deref()
                        == Some("http://example.org#utilities.source.optimal_start_none.TZon")
            }),
        "unexpected diagnostics: {:?}",
        report.diagnostics
    );
    graph
}

fn golden_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn assert_import(
    fixture: &str,
    model: &str,
    class: &str,
    child_blocks: usize,
    inputs: usize,
    outputs: usize,
) {
    let parsed: serde_json::Value =
        serde_json::from_str(fixture).expect("OptimalStart fixture JSON");
    let top = parsed["@graph"]
        .as_array()
        .expect("@graph array")
        .iter()
        .find(|node| node["@id"] == serde_json::json!(model))
        .expect("top OptimalStart composite node");
    assert_eq!(top["@type"], serde_json::json!(class));
    assert_eq!(
        top["S231:containsBlock"]
            .as_array()
            .expect("children")
            .len(),
        child_blocks
    );
    assert_eq!(
        top["S231:hasInput"].as_array().expect("inputs").len(),
        inputs
    );
    assert_eq!(
        top["S231:hasOutput"].as_array().expect("outputs").len(),
        outputs
    );
    let graph = import_ok(fixture);
    assert_eq!(graph.blocks.len(), child_blocks);
}

fn assert_golden(fixture: &str, golden_rel: &str) {
    let actual = render::render(&import_ok(fixture));
    let path = golden_path(golden_rel);
    if bless::enabled() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(path)
        .expect("golden snapshot missing; regenerate with OCE_BLESS=1");
    assert_eq!(
        actual, expected,
        "source-verified Utilities OptimalStart ModelGraph diverged from golden"
    );
}

const CLASS: &str = "http://example.org#Buildings.Controls.OBC.Utilities.OptimalStart";

#[test]
fn source_verified_utilities_optimal_start_heating_imports() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_heating.jsonld");
    assert_import(
        FIXTURE,
        "http://example.org#utilities.source.optimal_start_heating",
        CLASS,
        40,
        3,
        2,
    );
}

#[test]
fn golden_utilities_optimal_start_heating_modelgraph() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_heating.jsonld");
    assert_golden(
        FIXTURE,
        "tests/fixtures/golden/utilities_optimal_start_heating.modelgraph.txt",
    );
}

#[test]
fn source_verified_utilities_optimal_start_cooling_imports() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_cooling.jsonld");
    assert_import(
        FIXTURE,
        "http://example.org#utilities.source.optimal_start_cooling",
        CLASS,
        40,
        3,
        2,
    );
}

#[test]
fn golden_utilities_optimal_start_cooling_modelgraph() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_cooling.jsonld");
    assert_golden(
        FIXTURE,
        "tests/fixtures/golden/utilities_optimal_start_cooling.modelgraph.txt",
    );
}

#[test]
fn source_verified_utilities_optimal_start_heating_cooling_imports() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_heating_cooling.jsonld");
    assert_import(
        FIXTURE,
        "http://example.org#utilities.source.optimal_start_heating_cooling",
        CLASS,
        71,
        4,
        2,
    );
}

#[test]
fn golden_utilities_optimal_start_heating_cooling_modelgraph() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_heating_cooling.jsonld");
    assert_golden(
        FIXTURE,
        "tests/fixtures/golden/utilities_optimal_start_heating_cooling.modelgraph.txt",
    );
}

#[test]
fn source_verified_utilities_optimal_start_none_imports() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_none.jsonld");
    let parsed: serde_json::Value =
        serde_json::from_str(FIXTURE).expect("OptimalStart fixture JSON");
    let top = parsed["@graph"]
        .as_array()
        .expect("@graph array")
        .iter()
        .find(|node| {
            node["@id"]
                == serde_json::json!("http://example.org#utilities.source.optimal_start_none")
        })
        .expect("top OptimalStart composite node");
    assert_eq!(top["@type"], serde_json::json!(CLASS));
    assert_eq!(
        top["S231:containsBlock"]
            .as_array()
            .expect("children")
            .len(),
        9
    );
    assert_eq!(top["S231:hasInput"].as_array().expect("inputs").len(), 2);
    assert_eq!(top["S231:hasOutput"].as_array().expect("outputs").len(), 2);
    let graph = import_ok_allow_unused_zone_temp(FIXTURE);
    assert_eq!(graph.blocks.len(), 9);
}

#[test]
fn golden_utilities_optimal_start_none_modelgraph() {
    const FIXTURE: &str = include_str!("fixtures/utilities/optimal_start_none.jsonld");
    let actual = render::render(&import_ok_allow_unused_zone_temp(FIXTURE));
    let path = golden_path("tests/fixtures/golden/utilities_optimal_start_none.modelgraph.txt");
    if bless::enabled() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(path)
        .expect("golden snapshot missing; regenerate with OCE_BLESS=1");
    assert_eq!(
        actual, expected,
        "source-verified Utilities OptimalStart ModelGraph diverged from golden"
    );
}
