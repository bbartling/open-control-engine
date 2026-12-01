//! G36 ChilledWaterPlantReset closed-loop replay against LBNL/Dymola reference traces.

use std::path::PathBuf;

use crate::lbnl_validation_tick::{parse_lbnl, tick_chilled_water_plant_reset};

const FIXTURE: &str =
    include_str!("../../oce-cxf/tests/fixtures/g36/chilled_water_plant_reset.jsonld");

fn reference_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
        "tests/fixtures/lbnl/Buildings_Controls_OBC_ASHRAE_G36_Plants_Chillers_SetPoints_Validation_ChilledWaterPlantReset.txt",
    )
}

#[test]
fn g36_chilled_water_plant_reset_pla_res_matches_lbnl_reference() {
    let reference = parse_lbnl(&reference_path());
    let m = tick_chilled_water_plant_reset(FIXTURE.as_bytes(), &reference, "plaRes");
    assert_eq!(m.points, 101);
    assert_eq!(
        m.matched, m.points,
        "plaRes.yChiWatPlaRes should match LBNL; first mismatch {:?}",
        m.first_mismatch
    );
}

#[test]
fn g36_chilled_water_plant_reset_dev_res_matches_lbnl_reference() {
    let reference = parse_lbnl(&reference_path());
    let m = tick_chilled_water_plant_reset(FIXTURE.as_bytes(), &reference, "devRes");
    assert_eq!(m.points, 101);
    assert_eq!(
        m.matched, m.points,
        "devRes.yChiWatPlaRes should match LBNL; first mismatch {:?}",
        m.first_mismatch
    );
}
