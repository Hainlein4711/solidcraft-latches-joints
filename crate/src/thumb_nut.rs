use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, OVERRUN, PlanError, Step};

const BODY_NAME: &str = "Thumb Knob";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub nut_size: String,
    pub outer_diameter: f64,
    pub height: f64,
    pub lobes: u32,
    pub clearance: f64,
}

fn nut_dims(size: &str) -> (f64, f64, f64) {
    // (bolt_bore_d, hex_flat_to_flat, nut_depth)
    match size {
        "m3" => (3.4, 5.5, 2.6),
        "m4" => (4.4, 7.0, 3.4),
        "m6" => (6.5, 10.0, 5.2),
        "m8" => (8.6, 13.0, 6.8),
        "#6-32" => (3.8, 7.94, 2.8),
        "#8-32" => (4.5, 8.73, 3.2),
        "#10-24" => (5.1, 9.53, 3.3),
        "1/4-20" => (6.7, 11.11, 5.6),
        _ => (5.4, 8.0, 4.2), // m5
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        nut_size: common::choice(
            params,
            "nut_size",
            "m5",
            &[
                "m3", "m4", "m5", "m6", "m8", "#6-32", "#8-32", "#10-24", "1/4-20",
            ],
        )?,
        outer_diameter: common::number(params, "outer_diameter", 28.0, (16.0, 60.0))?,
        height: common::number(params, "height", 12.0, (8.0, 28.0))?,
        lobes: common::integer(params, "lobes", 6, (5, 10))?,
        clearance: common::number(params, "clearance", 0.2, (0.1, 0.5))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let (bore_d, hex_flats, nut_depth) = nut_dims(&r.nut_size);
    let r_out = r.outer_diameter * 0.5;
    let cx = x0 + r_out;
    let cy = r_out;

    // Fluted star-knob outer profile via 36-point wavy polygon
    let segs = r.lobes as usize * 6;
    let mut star_pts = Vec::with_capacity(segs);
    let amp = r_out * 0.14;
    let r_mid = r_out - amp;
    for i in 0..segs {
        let ang = 2.0 * PI * (i as f64) / (segs as f64);
        let rad = r_mid + amp * (f64::from(r.lobes) * ang).cos();
        star_pts.push([
            common::round(cx + rad * ang.cos()),
            common::round(cy + rad * ang.sin()),
        ]);
    }

    let mut out = Vec::new();
    out.extend(common::extruded_profile(
        0,
        "XY",
        0.0,
        common::polygon(&star_pts),
        r.height,
        0,
        true,
        BODY_NAME,
        "new",
    ));

    // Hex nut pocket at top (+Z)
    let hex_r = ((hex_flats + 2.0 * r.clearance) * 0.5) / (PI / 6.0).cos();
    let hex_pts: Vec<[f64; 2]> = (0..6)
        .map(|i| {
            let a = PI / 3.0 * (i as f64);
            [common::round(cx + hex_r * a.cos()), common::round(cy + hex_r * a.sin())]
        })
        .collect();
    let pocket_d = (nut_depth + 0.6).min(r.height - 2.5);
    let pocket_z0 = r.height - pocket_d;
    out.extend(common::extruded_profile(
        1,
        "XY",
        pocket_z0,
        common::polygon(&hex_pts),
        pocket_d + OVERRUN,
        0,
        false,
        BODY_NAME,
        "cut",
    ));

    // Center bolt through-bore
    out.push(common::cylinder_step(
        0,
        false,
        BODY_NAME,
        [cx, cy, -OVERRUN],
        bore_d,
        r.height + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "nut_size": r.nut_size,
        "outer_diameter_mm": r.outer_diameter,
        "lobes": r.lobes,
        "print_orientation": "Print flat on Z = 0 with the hex pocket facing up.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_nut_defaults() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.nut_size, "m5");
        assert!(steps(&r, 0.0).len() >= 9);
        let r_us = request(&json!({"nut_size": "1/4-20"})).unwrap();
        assert_eq!(r_us.nut_size, "1/4-20");
        assert!(steps(&r_us, 0.0).len() >= 9);
    }
}
