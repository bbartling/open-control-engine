//! Shared closed-loop tick helpers for LBNL/Dymola reference replay (Buildings validation models).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use oce_api::{CompletedFrame, Engine, Value};

/// One LBNL reference variable as a time series (Dymola `variable=[t0,..,t1]` export format).
pub struct LbnlSeries {
    pub names: BTreeMap<String, Vec<f64>>,
}

/// Parse an LBNL Buildings `ReferenceResults` text file (`name=[v0,v1,...]` lines).
pub fn parse_lbnl(path: &Path) -> LbnlSeries {
    let mut names = BTreeMap::new();
    let text =
        fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
    for line in text.lines() {
        let Some((name, rest)) = line.split_once("=[") else {
            continue;
        };
        let Some(body) = rest.strip_suffix(']') else {
            continue;
        };
        if !name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        {
            continue;
        }
        let vals: Vec<f64> = body
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().parse::<f64>().expect("LBNL numeric"))
            .collect();
        names.insert(name.to_string(), vals);
    }
    LbnlSeries { names }
}

fn short(path: &str) -> &str {
    path.rsplit(['.', '#', '/']).next().unwrap_or(path)
}

fn as_f64(v: &Value) -> f64 {
    match v {
        Value::Real(x) => *x,
        Value::Integer(x) => *x as f64,
        Value::Boolean(x) => {
            if *x {
                1.0
            } else {
                0.0
            }
        }
        _ => f64::NAN,
    }
}

fn output_map(frame: &CompletedFrame) -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    for (k, v) in frame.outputs() {
        m.insert(k.clone(), as_f64(v));
        m.insert(short(k).to_string(), as_f64(v));
    }
    m
}

/// Occupancy schedule and seconds until next occupied period (Buildings validation plant).
pub fn occupancy_schedule(t: f64) -> (bool, f64) {
    let s = ((t % 86400.0) + 86400.0) % 86400.0;
    let occupied = (7.0 * 3600.0..19.0 * 3600.0).contains(&s);
    let t_nex = if s < 7.0 * 3600.0 {
        7.0 * 3600.0 - s
    } else {
        7.0 * 3600.0 + 86400.0 - s
    };
    (occupied, t_nex)
}

/// Closed-loop plant configuration for OptimalStart validation replays.
pub struct OptimalStartPlant {
    pub t_roo0: f64,
    pub k: f64,
    pub ua: f64,
    pub q: f64,
    pub ti: f64,
    pub sign: f64,
    pub t_set_hea: f64,
    pub t_set_coo: f64,
    pub t_out: fn(f64) -> f64,
    pub setpoint: fn(bool, bool) -> f64,
}

/// Match counts for `tOpt` and `optOn` against an LBNL reference prefix (`optStaHea`, `optStaCoo`, …).
pub struct OptimalStartMatch {
    pub points: usize,
    pub t_opt_matched: usize,
    pub opt_on_matched: usize,
    pub first_t_opt_mismatch: Option<(usize, f64, f64, f64)>,
    pub first_opt_on_mismatch: Option<(usize, f64, f64)>,
}

/// Replay OptimalStart with the validation first-order zone plant (1 s HostTick, 20 PI substeps/s).
pub fn tick_optimal_start(
    fixture: &[u8],
    reference: &LbnlSeries,
    ref_prefix: &str,
    plant: OptimalStartPlant,
) -> OptimalStartMatch {
    let mut engine = Engine::new();
    engine.load_cxf(fixture).expect("load OptimalStart fixture");
    let defs = engine.input_definitions().expect("input defs");
    let key = |n: &str| {
        defs.iter()
            .find(|d| short(&d.path) == n)
            .map(|d| d.path.clone())
            .unwrap_or_else(|| n.to_string())
    };
    let k_tzon = key("TZon");
    let k_tnex = key("tNexOcc");
    let k_hea = defs
        .iter()
        .find(|d| short(&d.path) == "TSetZonHea")
        .map(|d| d.path.clone());
    let k_coo = defs
        .iter()
        .find(|d| short(&d.path) == "TSetZonCoo")
        .map(|d| d.path.clone());

    let t0 = reference.names["time"][0];
    let t1 = *reference.names["time"].last().expect("time series");
    let t_opt_ref = &reference.names[&format!("{ref_prefix}.tOpt")];
    let opt_on_ref = &reference.names[&format!("{ref_prefix}.optOn")];
    let n = t_opt_ref.len();
    let grid: Vec<f64> = (0..n)
        .map(|i| t0 + (t1 - t0) * (i as f64) / ((n - 1) as f64))
        .collect();

    let mut t_roo = plant.t_roo0;
    let mut i_term = 0.0;
    let mut gi = 0usize;
    let mut samples: Vec<(f64, f64, f64)> = Vec::with_capacity(n);
    let mut t = t0;
    while t <= t1 + 1e-6 {
        let (occupied, t_nex) = occupancy_schedule(t);
        let mut inputs = vec![
            (k_tnex.as_str(), Value::Real(t_nex)),
            (k_tzon.as_str(), Value::Real(t_roo)),
        ];
        if let Some(ref k) = k_hea {
            inputs.push((k.as_str(), Value::Real(plant.t_set_hea)));
        }
        if let Some(ref k) = k_coo {
            inputs.push((k.as_str(), Value::Real(plant.t_set_coo)));
        }
        let plan = engine
            .prepare_frame(t, &inputs)
            .unwrap_or_else(|e| panic!("prepare t={t}: {e:?}"));
        let done = engine
            .execute_frame(plan)
            .unwrap_or_else(|e| panic!("execute t={t}: {e:?}"));
        let out = output_map(&done);
        let t_opt = *out.get("tOpt").expect("tOpt output");
        let opt_on = *out.get("optOn").expect("optOn output") != 0.0;
        while gi < n && grid[gi] <= t + 1e-6 {
            samples.push((grid[gi], t_opt, if opt_on { 1.0 } else { 0.0 }));
            gi += 1;
        }
        let sp = (plant.setpoint)(occupied, opt_on);
        let t_out = (plant.t_out)(t);
        for _ in 0..20 {
            let e = plant.sign * (sp - t_roo);
            let y_un = e + i_term / plant.ti;
            let y = y_un.clamp(0.0, 1.0);
            i_term += 0.05 * (e + (y - y_un) / 0.9);
            t_roo += plant.k * 0.05 * (plant.ua * (t_out - t_roo) + plant.q * y);
        }
        t += 1.0;
    }

    let mut t_opt_ok = 0usize;
    let mut opt_on_ok = 0usize;
    let mut first_topt = None;
    let mut first_opt_on = None;
    for (i, (_tg, got_topt, got_on)) in samples.iter().enumerate() {
        let exp_t = t_opt_ref[i];
        let exp_on = opt_on_ref[i];
        let tol = (60.0_f64).max(0.02 * exp_t.abs());
        if (got_topt - exp_t).abs() <= tol {
            t_opt_ok += 1;
        } else if first_topt.is_none() {
            first_topt = Some((i, *got_topt, exp_t, tol));
        }
        if (*got_on - exp_on).abs() < 0.5 {
            opt_on_ok += 1;
        } else if first_opt_on.is_none() {
            first_opt_on = Some((i, *got_on, exp_on));
        }
    }
    OptimalStartMatch {
        points: n,
        t_opt_matched: t_opt_ok,
        opt_on_matched: opt_on_ok,
        first_t_opt_mismatch: first_topt,
        first_opt_on_mismatch: first_opt_on,
    }
}

fn pulse(width: f64, period: f64, shift: f64, t: f64) -> bool {
    let t0 = ((shift % period) + period) % period;
    let s = (((t - t0) % period) + period) % period;
    s < width * period
}

fn requests(t: f64) -> i64 {
    const TABLE: [i64; 12] = [0, 1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1];
    let s = ((t % 1800.0) + 1800.0) % 1800.0;
    TABLE[(s / 150.0).floor() as usize]
}

/// Match counts for `yChiWatPlaRes` against an LBNL ChilledWaterPlantReset validation instance.
pub struct ChilledWaterResetMatch {
    pub points: usize,
    pub matched: usize,
    pub first_mismatch: Option<(usize, f64, f64, f64, Option<f64>)>,
}

/// Replay ChilledWaterPlantReset with the validation input plant (`plaRes` or `devRes` column family).
pub fn tick_chilled_water_plant_reset(
    fixture: &[u8],
    reference: &LbnlSeries,
    which: &str,
) -> ChilledWaterResetMatch {
    let mut engine = Engine::new();
    engine
        .load_cxf(fixture)
        .expect("load ChilledWaterPlantReset");
    let defs = engine.input_definitions().expect("input defs");
    let key = |n: &str| {
        defs.iter()
            .find(|d| short(&d.path) == n)
            .map(|d| d.path.clone())
            .unwrap_or_else(|| n.to_string())
    };
    let k1 = key("uChiWatPum_1");
    let k2 = key("uChiWatPum_2");
    let k_req = key("TChiWatSupResReq");
    let k_cha = key("chaPro");
    let col = if which == "plaRes" {
        "plaRes.yChiWatPlaRes"
    } else {
        "devRes.yChiWatPlaRes"
    };
    let yref = &reference.names[col];
    let n = yref.len();
    let t1 = 9000.0;
    let grid: Vec<f64> = (0..n).map(|i| t1 * (i as f64) / ((n - 1) as f64)).collect();
    let mut gi = 0usize;
    let mut samples: Vec<(f64, f64, Option<f64>)> = Vec::with_capacity(n);
    let mut prev: Option<f64> = None;
    for t in 0..=9000 {
        let tf = t as f64;
        let off = pulse(0.3, 9500.0, -2000.0, tf);
        let (p1, p2, req, cha) = if which == "plaRes" {
            (true, false, requests(tf), pulse(0.5, 3600.0, 0.0, tf))
        } else {
            let on = !off;
            (
                on,
                on,
                if off { 0 } else { requests(tf) },
                if on {
                    pulse(0.4, 4800.0, 0.0, tf)
                } else {
                    false
                },
            )
        };
        let inputs = [
            (k1.as_str(), Value::Boolean(p1)),
            (k2.as_str(), Value::Boolean(p2)),
            (k_req.as_str(), Value::Integer(req)),
            (k_cha.as_str(), Value::Boolean(cha)),
        ];
        let plan = engine
            .prepare_frame(tf, &inputs)
            .unwrap_or_else(|e| panic!("prepare t={tf}: {e:?}"));
        let done = engine
            .execute_frame(plan)
            .unwrap_or_else(|e| panic!("execute t={tf}: {e:?}"));
        let y = *output_map(&done)
            .get("yChiWatPlaRes")
            .expect("yChiWatPlaRes");
        while gi < n && grid[gi] <= tf {
            samples.push((grid[gi], y, prev));
            gi += 1;
        }
        prev = Some(y);
    }
    let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
    let mut ok_n = 0usize;
    let mut first = None;
    for (i, (tg, y, before)) in samples.iter().enumerate() {
        let exp = yref[i];
        let ok = near(*y, exp) || before.is_some_and(|b| near(b, exp));
        if ok {
            ok_n += 1;
        } else if first.is_none() {
            first = Some((i, *tg, exp, *y, *before));
        }
    }
    ChilledWaterResetMatch {
        points: n,
        matched: ok_n,
        first_mismatch: first,
    }
}
