use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const LEAF_A: &str = "Hinge Leaf A";
const LEAF_B: &str = "Hinge Leaf B";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub length: f64,
    pub leaf_width: f64,
    pub thickness: f64,
    pub pin_diameter: f64,
    pub knuckles: u32,
    pub clearance: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    let knuckles = common::integer(params, "knuckles", 5, (3, 7))?;
    if knuckles % 2 == 0 {
        return Err(common::field("knuckles", "must be an odd number (3, 5, or 7)"));
    }
    let thickness = common::number(params, "thickness", 4.0, (2.5, 8.0))?;
    let pin_diameter = common::number(params, "pin_diameter", 3.2, (2.0, 6.0))?;
    if pin_diameter >= thickness * 1.4 {
        return Err(common::field("pin_diameter", "too large for leaf thickness"));
    }
    Ok(Request {
        length: common::number(params, "length", 50.0, (25.0, 120.0))?,
        leaf_width: common::number(params, "leaf_width", 22.0, (14.0, 50.0))?,
        thickness,
        pin_diameter,
        knuckles,
        clearance: common::number(params, "clearance", 0.3, (0.15, 0.6))?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let barrel_d = (r.pin_diameter + 2.8).max(r.thickness * 1.35);
    let barrel_r = barrel_d * 0.5;
    let barrel_cx = x0 + r.leaf_width + barrel_r + 1.0;
    let barrel_cz = barrel_r;
    let leaf_b_x0 = barrel_cx + barrel_r + 1.0;

    let mut out = vec![
        // Leaf A
        common::block_step(
            0,
            true,
            LEAF_A,
            &Block::new([x0, 0.0, 0.0], [barrel_cx, r.length, r.thickness]),
            "new",
        ),
        // Leaf B
        common::block_step(
            1,
            true,
            LEAF_B,
            &Block::new(
                [barrel_cx, 0.0, 0.0],
                [leaf_b_x0 + r.leaf_width, r.length, r.thickness],
            ),
            "new",
        ),
    ];

    let seg_len = r.length / f64::from(r.knuckles);
    for k in 0..r.knuckles {
        let part = usize::from(k % 2 == 1);
        let name = if part == 0 { LEAF_A } else { LEAF_B };
        let y0 = f64::from(k) * seg_len + if k > 0 { r.clearance * 0.5 } else { 0.0 };
        let y1 = f64::from(k + 1) * seg_len - if k + 1 < r.knuckles { r.clearance * 0.5 } else { 0.0 };
        out.push(common::cylinder_step(
            part,
            false,
            name,
            [barrel_cx, y0, barrel_cz],
            barrel_d,
            y1 - y0,
            Some([0.0, 1.0, 0.0]),
            "join",
        ));
    }

    // Pin bores through both leaves
    let bore_d = r.pin_diameter + r.clearance;
    for (part, name) in [(0, LEAF_A), (1, LEAF_B)] {
        out.push(common::cylinder_step(
            part,
            false,
            name,
            [barrel_cx, -OVERRUN, barrel_cz],
            bore_d,
            r.length + 2.0 * OVERRUN,
            Some([0.0, 1.0, 0.0]),
            "cut",
        ));
    }

    // Mounting screw holes (2 per leaf)
    let hole_d = 3.6;
    for hy in [r.length * 0.25, r.length * 0.75] {
        out.push(common::cylinder_step(
            0,
            false,
            LEAF_A,
            [x0 + r.leaf_width * 0.45, hy, -OVERRUN],
            hole_d,
            r.thickness + 2.0 * OVERRUN,
            None,
            "cut",
        ));
        out.push(common::cylinder_step(
            1,
            false,
            LEAF_B,
            [leaf_b_x0 + r.leaf_width * 0.55, hy, -OVERRUN],
            hole_d,
            r.thickness + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    json!({
        "bodies": names,
        "length_mm": r.length,
        "knuckles": r.knuckles,
        "pin_diameter_mm": r.pin_diameter,
        "print_orientation": "Print both leaves flat on Z = 0; insert filament or steel pin after printing.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hinge_requires_odd_knuckles() {
        assert!(request(&json!({"knuckles": 4})).is_err());
        assert!(request(&json!({"knuckles": 5})).is_ok());
    }
}
