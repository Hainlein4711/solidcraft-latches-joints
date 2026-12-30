use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const BASE_NAME: &str = "Toggle Latch Base";
const CATCH_NAME: &str = "Toggle Latch Catch";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub width: f64,
    pub length: f64,
    pub screw_size: String,
    pub wall: f64,
    pub clearance: f64,
}

fn screw_hole_d(size: &str) -> f64 {
    match size {
        "m5" => 5.4,
        "m4" => 4.4,
        "#6-32" => 3.8,
        "#8-32" => 4.5,
        "#10-24" => 5.1,
        _ => 3.4,
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        width: common::number(params, "width", 24.0, (16.0, 45.0))?,
        length: common::number(params, "length", 54.0, (35.0, 90.0))?,
        screw_size: common::choice(
            params,
            "screw_size",
            "m3",
            &["m3", "m4", "m5", "#6-32", "#8-32", "#10-24"],
        )?,
        wall: common::number(params, "wall", 3.2, (2.4, 6.0))?,
        clearance: common::number(params, "clearance", 0.35, (0.2, 0.8))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let hole_d = screw_hole_d(&r.screw_size);
    let base_len = r.length * 0.56;
    let arm_h = r.wall + 8.0;
    let pin_d = 3.2;

    // 1. Toggle Latch Base plate
    let mut out = vec![common::block_step(
        0,
        true,
        BASE_NAME,
        &Block::new([x0, 0.0, 0.0], [x0 + base_len, r.width, r.wall]),
        "new",
    )];

    // Two side pivot clevis ears on the base
    let ear_t = r.wall.max(3.0);
    let ear_x0 = x0 + base_len * 0.35;
    let ear_x1 = x0 + base_len - 2.0;
    for (y0, y1) in [(0.0, ear_t), (r.width - ear_t, r.width)] {
        out.push(common::block_step(
            0,
            false,
            BASE_NAME,
            &Block::new([ear_x0, y0, r.wall - 0.2], [ear_x1, y1, arm_h]),
            "join",
        ));
    }
    // Pivot pin bore through both ears
    out.push(common::cylinder_step(
        0,
        false,
        BASE_NAME,
        [(ear_x0 + ear_x1) * 0.5, -OVERRUN, arm_h - 4.0],
        pin_d + r.clearance,
        r.width + 2.0 * OVERRUN,
        Some([0.0, 1.0, 0.0]),
        "cut",
    ));

    // Mounting screw holes on base
    let hx = x0 + base_len * 0.18;
    for hy in [r.width * 0.28, r.width * 0.72] {
        out.push(common::cylinder_step(
            0,
            false,
            BASE_NAME,
            [hx, hy, -OVERRUN],
            hole_d,
            r.wall + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // 2. Toggle Latch Catch hook plate beside base
    let cx0 = x0 + base_len + 12.0;
    let catch_len = r.length * 0.40;
    out.push(common::block_step(
        1,
        true,
        CATCH_NAME,
        &Block::new([cx0, 0.0, 0.0], [cx0 + catch_len, r.width, r.wall]),
        "new",
    ));
    // Hook lip
    let hook_w = r.width - 2.0 * (ear_t + r.clearance);
    let hy0 = (r.width - hook_w) * 0.5;
    out.push(common::block_step(
        1,
        false,
        CATCH_NAME,
        &Block::new(
            [cx0, hy0, r.wall - 0.2],
            [cx0 + r.wall * 1.4, hy0 + hook_w, arm_h],
        ),
        "join",
    ));
    out.push(common::block_step(
        1,
        false,
        CATCH_NAME,
        &Block::new(
            [cx0 + r.wall * 1.2, hy0, arm_h - r.wall],
            [cx0 + r.wall * 2.5, hy0 + hook_w, arm_h],
        ),
        "join",
    ));

    // Mounting screw holes on catch
    let chx = cx0 + catch_len * 0.72;
    for hy in [r.width * 0.28, r.width * 0.72] {
        out.push(common::cylinder_step(
            1,
            false,
            CATCH_NAME,
            [chx, hy, -OVERRUN],
            hole_d,
            r.wall + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    json!({
        "bodies": names,
        "width_mm": r.width,
        "length_mm": r.length,
        "screw_size": r.screw_size,
        "print_orientation": "Print both parts flat on Z = 0 with no supports.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_creates_two_bodies() {
        let r = request(&json!({})).unwrap();
        assert_eq!(steps(&r, 0.0).iter().filter(|s| s.creates).count(), 2);
        let r_us = request(&json!({"screw_size": "#8-32"})).unwrap();
        assert_eq!(r_us.screw_size, "#8-32");
        let r_us2 = request(&json!({"screw_size": "#10-24"})).unwrap();
        assert_eq!(r_us2.screw_size, "#10-24");
    }
}
