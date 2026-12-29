use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const KNOB_NAME: &str = "Cam Knob";
const PAWL_NAME: &str = "Cam Pawl";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub panel_thickness: f64,
    pub hole_diameter: f64,
    pub cam_reach: f64,
    pub clearance: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        panel_thickness: common::number(params, "panel_thickness", 3.0, (1.5, 12.0))?,
        hole_diameter: common::number(params, "hole_diameter", 16.0, (10.0, 24.0))?,
        cam_reach: common::number(params, "cam_reach", 24.0, (14.0, 45.0))?,
        clearance: common::number(params, "clearance", 0.25, (0.15, 0.5))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let head_d = r.hole_diameter + 10.0;
    let head_h = 8.0;
    let shaft_d = r.hole_diameter - 2.0 * r.clearance;
    let shaft_h = r.panel_thickness + 5.0;
    let cx = x0 + head_d * 0.5;
    let cy = head_d * 0.5;

    // 1. Cam Knob (flange + grip bar + shaft + M4 screw bore)
    let mut out = vec![
        common::cylinder_step(0, true, KNOB_NAME, [cx, cy, 0.0], head_d, 3.0, None, "new"),
        common::block_step(
            0,
            false,
            KNOB_NAME,
            &Block::centred(cx, cy, head_d * 0.92, 6.0, 2.8, head_h),
            "join",
        ),
        common::cylinder_step(
            0,
            false,
            KNOB_NAME,
            [cx, cy, 2.8],
            shaft_d,
            shaft_h + 0.2,
            None,
            "join",
        ),
        // M4 center screw bore from top of shaft
        common::cylinder_step(
            0,
            false,
            KNOB_NAME,
            [cx, cy, 3.5],
            3.3,
            shaft_h + 1.0,
            None,
            "cut",
        ),
    ];

    // 2. Cam Pawl beside knob
    let px0 = x0 + head_d + 12.0;
    let pawl_w = (r.hole_diameter * 0.85).max(12.0);
    let pawl_t = 4.0;
    let py0 = cy - pawl_w * 0.5;
    out.push(common::block_step(
        1,
        true,
        PAWL_NAME,
        &Block::new([px0, py0, 0.0], [px0 + r.cam_reach, py0 + pawl_w, pawl_t]),
        "new",
    ));
    // M4 mounting hole at one end of pawl
    out.push(common::cylinder_step(
        1,
        false,
        PAWL_NAME,
        [px0 + pawl_w * 0.5, cy, -OVERRUN],
        4.3,
        pawl_t + 2.0 * OVERRUN,
        None,
        "cut",
    ));

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    json!({
        "bodies": names,
        "panel_thickness_mm": r.panel_thickness,
        "hole_diameter_mm": r.hole_diameter,
        "cam_reach_mm": r.cam_reach,
        "print_orientation": "Print both Cam Knob and Cam Pawl flat on Z = 0; fasten pawl with an M4 screw.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cam_creates_two_bodies() {
        let r = request(&json!({})).unwrap();
        assert_eq!(steps(&r, 0.0).iter().filter(|s| s.creates).count(), 2);
    }
}
