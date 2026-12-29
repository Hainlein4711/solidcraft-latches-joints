use std::f64::consts::PI;

use serde_json::{Value, json};

use crate::common::{self, Block, OVERRUN, PlanError, Step};

const STUD_NAME: &str = "Ball Stud";
const SOCKET_NAME: &str = "Ball Socket";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub ball_diameter: f64,
    pub stem_length: f64,
    pub wall: f64,
    pub clearance: f64,
    pub mount_holes: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    Ok(Request {
        ball_diameter: common::number(params, "ball_diameter", 16.0, (10.0, 30.0))?,
        stem_length: common::number(params, "stem_length", 18.0, (10.0, 45.0))?,
        wall: common::number(params, "wall", 2.8, (2.0, 5.0))?,
        clearance: common::number(params, "clearance", 0.2, (0.1, 0.5))?,
        mount_holes: common::boolean(params, "mount_holes", true)?,
    })
}

pub fn steps(r: &Request, x0: f64) -> Vec<Step> {
    let ball_r = r.ball_diameter * 0.5;
    let flange_d = (r.ball_diameter + 14.0).max(26.0);
    let flange_h = r.wall.max(3.0);
    let stem_d = (ball_r * 1.05).max(7.0);
    let stud_cx = x0 + flange_d * 0.5;
    let stud_cy = flange_d * 0.5;

    // 1. Ball Stud: flange + stem + revolved sphere
    let mut out = vec![
        common::cylinder_step(
            0,
            true,
            STUD_NAME,
            [stud_cx, stud_cy, 0.0],
            flange_d,
            flange_h,
            None,
            "new",
        ),
        common::cylinder_step(
            0,
            false,
            STUD_NAME,
            [stud_cx, stud_cy, flange_h - 0.2],
            stem_d,
            r.stem_length + 0.2,
            None,
            "join",
        ),
    ];

    let ball_cz = flange_h + r.stem_length + ball_r * 0.65;
    let mut semi = Vec::with_capacity(11);
    for i in 0..=10 {
        let ang = -PI * 0.5 + PI * (i as f64) / 10.0;
        let rx = (ball_r * ang.cos()).max(0.0);
        let rz = ball_cz + ball_r * ang.sin();
        semi.push([stud_cx + rx, rz]);
    }
    out.push(common::sketch_step(
        common::SKETCH_CREATE,
        json!({"plane": "XZ", "offset": common::round(stud_cy)}),
    ));
    out.push(common::polygon(&semi));
    out.push(common::sketch_step("sketch.finish", json!({})));
    out.push(Step {
        command: "solid.revolve",
        params: json!({
            "sketch": common::sketch_ref(0),
            "axis": {"origin": [common::round(stud_cx), common::round(stud_cy), 0.0], "dir": [0.0, 0.0, 1.0]},
            "angle": 360.0,
            "operation": "join",
            "targets": [STUD_NAME],
        }),
        part: 0,
        creates: false,
    });

    if r.mount_holes {
        let hr = flange_d * 0.36;
        for hx in [stud_cx - hr, stud_cx + hr] {
            out.push(common::cylinder_step(
                0,
                false,
                STUD_NAME,
                [hx, stud_cy, -OVERRUN],
                3.4,
                flange_h + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    // 2. Ball Socket beside stud
    let sock_in_r = ball_r + r.clearance;
    let sock_out_d = (sock_in_r + r.wall) * 2.0;
    let sock_h = sock_in_r * 1.45 + flange_h;
    let sock_cx = x0 + flange_d + 12.0 + sock_out_d * 0.5;
    let sock_cy = stud_cy;

    out.push(common::cylinder_step(
        1,
        true,
        SOCKET_NAME,
        [sock_cx, sock_cy, 0.0],
        sock_out_d,
        sock_h,
        None,
        "new",
    ));

    // Spherical socket pocket at top
    let sock_cz = sock_h - sock_in_r * 0.45;
    let mut sock_semi = Vec::with_capacity(12);
    for i in 0..=10 {
        let ang = -PI * 0.5 + PI * (i as f64) / 10.0;
        let rx = (sock_in_r * ang.cos()).max(0.0);
        let rz = sock_cz + sock_in_r * ang.sin();
        sock_semi.push([sock_cx + rx, rz]);
    }
    sock_semi.push([sock_cx, sock_h + OVERRUN]);
    out.push(common::sketch_step(
        common::SKETCH_CREATE,
        json!({"plane": "XZ", "offset": common::round(sock_cy)}),
    ));
    out.push(common::polygon(&sock_semi));
    out.push(common::sketch_step("sketch.finish", json!({})));
    out.push(Step {
        command: "solid.revolve",
        params: json!({
            "sketch": common::sketch_ref(1),
            "axis": {"origin": [common::round(sock_cx), common::round(sock_cy), 0.0], "dir": [0.0, 0.0, 1.0]},
            "angle": 360.0,
            "operation": "cut",
            "targets": [SOCKET_NAME],
        }),
        part: 1,
        creates: false,
    });

    // Flex relief slots on socket rim
    let slot_w = 2.0;
    let slot_z0 = flange_h;
    out.push(common::block_step(
        1,
        false,
        SOCKET_NAME,
        &Block::new(
            [sock_cx - sock_out_d * 0.6, sock_cy - slot_w * 0.5, slot_z0],
            [sock_cx + sock_out_d * 0.6, sock_cy + slot_w * 0.5, sock_h + OVERRUN],
        ),
        "cut",
    ));
    out.push(common::block_step(
        1,
        false,
        SOCKET_NAME,
        &Block::new(
            [sock_cx - slot_w * 0.5, sock_cy - sock_out_d * 0.6, slot_z0],
            [sock_cx + slot_w * 0.5, sock_cy + sock_out_d * 0.6, sock_h + OVERRUN],
        ),
        "cut",
    ));

    out
}

pub fn reply(r: &Request, names: &[String]) -> Value {
    json!({
        "bodies": names,
        "ball_diameter_mm": r.ball_diameter,
        "print_orientation": "Print both Ball Stud and Ball Socket upright on Z = 0; snap ball into socket.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ball_joint_creates_two_bodies() {
        let r = request(&json!({})).unwrap();
        assert_eq!(steps(&r, 0.0).iter().filter(|s| s.creates).count(), 2);
    }
}
