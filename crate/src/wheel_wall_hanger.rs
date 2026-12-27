use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct WheelHangerRequest {
    pub mount_target: String,
    pub hub_type: String,
    pub spigot_diameter: f64,
    pub tilt_deg: f64,
}

pub fn request(params: &Value) -> Result<WheelHangerRequest, PlanError> {
    Ok(WheelHangerRequest {
        mount_target: choice(
            params,
            "mount_target",
            "profile-4040",
            &["profile-4040", "wall"],
        )?,
        hub_type: choice(params, "hub_type", "pcd-70", &["pcd-70", "qr-spigot"])?,
        spigot_diameter: number(params, "spigot_diameter", 50.0, (25.0, 75.0))?,
        tilt_deg: number(params, "tilt_deg", 10.0, (0.0, 25.0))?,
    })
}

const BASE_WIDTH: f64 = 50.0;
const FLANGE_DIAMETER: f64 = 86.0;

/// Middle of the hanger across, from its left edge: the hub can be wider than the base plate.
fn middle(r: &WheelHangerRequest) -> f64 {
    let hub = if r.hub_type == "pcd-70" { FLANGE_DIAMETER } else { r.spigot_diameter };
    hub.max(BASE_WIDTH) / 2.0
}

pub fn steps(r: &WheelHangerRequest, origin_x: f64) -> Vec<Step> {
    let base_h = 80.0;
    let base_t = 8.0;
    let cx = origin_x + middle(r);
    let base_x = cx - BASE_WIDTH / 2.0;
    let cy = base_h / 2.0;

    let mut out = Vec::new();
    // Base mounting plate
    out.push(block_step(
        0,
        true,
        "Wheel Hanger",
        &Block::new([base_x, 0.0, 0.0], [base_x + BASE_WIDTH, base_h, base_t]),
        "new",
    ));

    let hole_d = if r.mount_target == "profile-4040" {
        8.4
    } else {
        5.2
    };
    for dy in [-22.0, 22.0] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy + dy, -OVERRUN],
            hole_d,
            base_t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // Standoff neck
    let neck_h = 28.0;
    out.push(cylinder_step(
        0,
        false,
        "",
        [cx, cy, base_t],
        36.0,
        neck_h,
        None,
        "join",
    ));

    let z_head = base_t + neck_h;
    let (st, ct) = r.tilt_deg.to_radians().sin_cos();
    let tilted = r.tilt_deg.abs() >= 0.1;
    let tilt_axis = if tilted { Some([0.0, st, ct]) } else { None };
    // A point on the tilted hub: u across, v up the flange, t out along its axis.
    let at = |u: f64, v: f64, t: f64| [cx + u, cy + v * ct + t * st, z_head - 2.0 - v * st + t * ct];
    if tilted {
        // The hub leans away from the straight neck, so the neck turns to follow it.
        out.push(cylinder_step(0, false, "", at(0.0, 0.0, -14.0), 36.0, 15.0, tilt_axis, "join"));
    }

    if r.hub_type == "pcd-70" {
        let flange_t = 10.0;
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy, z_head - 2.0],
            FLANGE_DIAMETER,
            flange_t + 2.0,
            tilt_axis,
            "join",
        ));
        // 6x M5 holes on 70 mm PCD (radius 35 mm)
        for i in 0..6 {
            let a = f64::from(i) * std::f64::consts::FRAC_PI_3;
            out.push(cylinder_step(
                0,
                false,
                "",
                at(35.0 * a.cos(), 35.0 * a.sin(), -1.0),
                5.4,
                flange_t + 4.0,
                tilt_axis,
                "cut",
            ));
        }
    } else {
        // Quick-release cylindrical spigot
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy, z_head - 2.0],
            r.spigot_diameter,
            42.0,
            tilt_axis,
            "join",
        ));
    }

    out
}

pub fn reply(r: &WheelHangerRequest, body: &str) -> Value {
    json!({
        "body": body,
        "mount_target": r.mount_target,
        "hub_type": r.hub_type,
        "tilt_deg": round(r.tilt_deg)
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, along};

    #[test]
    fn flange_holes_go_square_through_the_tilted_flange() {
        for tilt in [0.0, 10.0, 25.0] {
            let r = request(&json!({"tilt_deg": tilt})).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let t = f64::to_radians(tilt);
            let (n, v) = ([0.0, t.sin(), t.cos()], [0.0, t.cos(), -t.sin()]);
            for i in 0..6 {
                let a = f64::from(i) * std::f64::consts::FRAC_PI_3;
                let c = along(along([middle(&r), 40.0, 34.0], [1.0, 0.0, 0.0], 35.0 * a.cos()), v, 35.0 * a.sin());
                assert!(m.clear(along(c, n, -5.0), n, 60.0), "{tilt}: hole {i} is blocked");
                let out = along(along(c, [1.0, 0.0, 0.0], 4.0 * a.cos()), v, 4.0 * a.sin());
                assert!(m.solid(along(out, n, 6.0)), "{tilt}: no flange around hole {i}");
            }
        }
    }

    /// The next part is placed right of this one, so nothing may stand out left of the origin.
    #[test]
    fn nothing_stands_left_of_the_origin() {
        for (hub, spigot) in [("pcd-70", 50.0), ("qr-spigot", 25.0), ("qr-spigot", 75.0)] {
            let r = request(&json!({"hub_type": hub, "spigot_diameter": spigot, "tilt_deg": 0.0})).unwrap();
            let m = Model::new(&steps(&r, 100.0), 0);
            let left = [4.0, 38.0]
                .iter()
                .flat_map(|z| m.runs([0.0, 40.0, *z], [1.0, 0.0, 0.0], 200.0))
                .map(|(start, _)| start)
                .fold(f64::INFINITY, f64::min);
            assert!((left - 100.0).abs() < 0.05, "{hub} {spigot}: starts at {left}");
        }
    }

    /// The neck carries the flange all round, also when the flange leans away from it.
    #[test]
    fn neck_meets_the_flange_all_round() {
        for hub in ["pcd-70", "qr-spigot"] {
            for tilt in [0.0, 25.0] {
                let r = request(&json!({"hub_type": hub, "tilt_deg": tilt, "spigot_diameter": 50.0})).unwrap();
                let m = Model::new(&steps(&r, 0.0), 0);
                let t = f64::to_radians(tilt);
                let (n, v) = ([0.0, t.sin(), t.cos()], [0.0, t.cos(), -t.sin()]);
                for i in 0..12 {
                    let a = f64::from(i) * std::f64::consts::FRAC_PI_6;
                    let c = along(along([middle(&r), 40.0, 34.0], [1.0, 0.0, 0.0], 17.0 * a.cos()), v, 17.0 * a.sin());
                    assert!(m.solid(along(c, n, -0.3)), "{hub} {tilt}: gap below the flange at {i}");
                }
            }
        }
    }
}
