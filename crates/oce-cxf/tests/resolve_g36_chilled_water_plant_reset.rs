//! Source-verified G36 ChilledWaterPlantReset composite import tests.

use crate::bless;
use crate::render;

use std::path::PathBuf;

use oce_cxf::{ResolveOptions, import_cxf};
use oce_model::ModelGraph;
use serde_json::{Value as JsonValue, json};

const CHILLED_WATER_PLANT_RESET: &str =
    include_str!("fixtures/g36/chilled_water_plant_reset.jsonld");
const CHILLED_WATER_PLANT_RESET_GOLDEN_REL: &str =
    "tests/fixtures/golden/g36_chilled_water_plant_reset.modelgraph.txt";
const CHILLED_WATER_PLANT_RESET_MODEL: &str =
    "http://example.org#g36.source.chilled_water_plant_reset";
const CHILLED_WATER_PLANT_RESET_CLASS: &str = "http://example.org#Buildings.Controls.OBC.ASHRAE.G36.Plants.Chillers.SetPoints.ChilledWaterPlantReset";

fn import_ok(src: &str) -> ModelGraph {
    let (graph, report) = import_cxf(src.as_bytes(), &ResolveOptions::default())
        .expect("G36 ChilledWaterPlantReset fixture should import");
    assert!(
        report.is_empty(),
        "fixture should not warn: {:?}",
        report.diagnostics
    );
    graph
}

fn golden_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn source_verified_g36_chilled_water_plant_reset_imports_specialized_n_pum_two() {
    let parsed: JsonValue = serde_json::from_str(CHILLED_WATER_PLANT_RESET).expect("fixture JSON");
    let top = parsed["@graph"]
        .as_array()
        .expect("@graph array")
        .iter()
        .find(|node| node["@id"] == json!(CHILLED_WATER_PLANT_RESET_MODEL))
        .expect("top ChilledWaterPlantReset composite node");
    assert_eq!(top["@type"], json!(CHILLED_WATER_PLANT_RESET_CLASS));
    assert_eq!(
        top["S231:containsBlock"]
            .as_array()
            .expect("children")
            .len(),
        50,
        "ChilledWaterPlantReset nPum=2 specialization should preserve active child instances"
    );
    assert_eq!(top["S231:hasInput"].as_array().expect("inputs").len(), 4);
    assert_eq!(top["S231:hasOutput"].as_array().expect("outputs").len(), 1);

    let graph = import_ok(CHILLED_WATER_PLANT_RESET);
    assert_eq!(graph.blocks.len(), 50);
    let instances = graph
        .blocks
        .iter()
        .map(|block| block.instance_iri.as_deref().expect("source path"))
        .collect::<Vec<_>>();
    for suffix in [".uChiWatPum_1", ".uChiWatPum_2", ".triRes.sampler"] {
        assert!(
            instances.iter().any(|iri| iri.ends_with(suffix)),
            "missing source component {suffix}"
        );
    }
}

#[test]
fn golden_g36_chilled_water_plant_reset_modelgraph() {
    let actual = render::render(&import_ok(CHILLED_WATER_PLANT_RESET));
    let path = golden_path(CHILLED_WATER_PLANT_RESET_GOLDEN_REL);
    if bless::enabled() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(path)
        .expect("golden snapshot missing; regenerate with OCE_BLESS=1");
    assert_eq!(
        actual, expected,
        "source-verified G36 ChilledWaterPlantReset ModelGraph diverged from golden"
    );
}
