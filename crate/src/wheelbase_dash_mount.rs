use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, extruded_profile, number,
    polygon, round,
};

#[derive(Debug, Clone)]
pub struct DashMountRequest {
    pub mount_target: String,
    pub display_preset: String,
    pub hole_x: f64,
    pub hole_y: f64,
    pub tilt_deg: f64,
    pub arm_length: f64,
}

pub fn request(params: &Value) -> Result<DashMountRequest, PlanError> {
    let mount_target = choice(
        params,
        "mount_target",
        "pcd-145",
        &["pcd-145", "pcd-135", "bottom-78x66", "profile-4040"],
    )?;
    let display_preset = choice(
        params,
        "display_preset",
        "5.0in",
        &["4.3in", "5.0in", "6.8in", "custom"],
    )?;
    let (hx, hy) = match display_preset.as_str() {
        "4.3in" => (75.0, 50.0),
        "5.0in" => (92.0, 62.0),
        "6.8in" => (120.0, 55.0),
        _ => (
            number(params, "custom_hole_x", 90.0, (20.0, 200.0))?,
            number(params, "custom_hole_y", 60.0, (20.0, 140.0))?,
        ),
    };
    let tilt_deg = number(params, "tilt_deg", 15.0, (0.0, 45.0))?;
    let arm_length = number(params, "arm_length", 35.0, (15.0, 100.0))?;
    Ok(DashMountRequest {
        mount_target,
        display_preset,
        hole_x: hx,
        hole_y: hy,
        tilt_deg,
        arm_length,
    })
}

pub fn steps(r: &DashMountRequest, origin_x: f64) -> Vec<Step> {
    let (base_w, base_h, bolt_dx, bolt_d) = match r.mount_target.as_str() {
        "pcd-145" => (125.0, 26.0, 51.265, 8.4),
        "pcd-135" => (118.0, 26.0, 47.730, 8.4),
        "bottom-78x66" => (102.0, 24.0, 39.2, 6.4),
        _ => (64.0, 28.0, 20.0, 8.4),
    };
    let head_w = (r.hole_x + 22.0).max(base_w);
    let head_h = r.hole_y + 22.0;
    let plate_t = 6.0;
    let cx = origin_x + head_w / 2.0;

    let mut out = Vec::new();
    // Base flange on Z = 0..plate_t
    out.push(block_step(
        0,
        true,
        "Wheelbase Dash Mount",
        &Block::centred(cx, base_h / 2.0, base_w, base_h, 0.0, plate_t),
        "new",
    ));

    // Display plate, leaning up from its near edge. f runs up the plate, n out of its front.
    let (st, ct) = r.tilt_deg.to_radians().sin_cos();
    let near_y = base_h + r.arm_length - 10.0;
    let at = |f: f64, n: f64| [near_y + f * ct - n * st, plate_t + f * st + n * ct];

    // Neck from the base flange, carrying on under the plate as a wedge. It stays clear of the
    // base bolts and between the display holes.
    let neck_w = (r.hole_x - 10.0).clamp(10.0, 40.0);
    let neck_y0 = if bolt_dx - bolt_d / 2.0 - 4.0 > neck_w / 2.0 {
        base_h * 0.5
    } else {
        base_h * 0.5 + bolt_d / 2.0 + 4.0
    };
    let carried = head_h * 0.6;
    let mut neck = vec![[neck_y0, 0.0], [at(carried, 0.0)[0], 0.0], at(carried, 0.5)];
    neck.extend([at(0.0, plate_t - 0.5), [neck_y0, 2.0 * plate_t - 0.5]]);
    out.extend(extruded_profile(
        0,
        "YZ",
        cx - neck_w / 2.0,
        polygon(&neck),
        neck_w,
        0,
        false,
        "",
        "join",
    ));
    out.extend(extruded_profile(
        1,
        "YZ",
        cx - head_w / 2.0,
        polygon(&[at(0.0, 0.0), at(head_h, 0.0), at(head_h, plate_t), at(0.0, plate_t)]),
        head_w,
        0,
        false,
        "",
        "join",
    ));

    // Base mounting bolts
    for dx in [-bolt_dx, bolt_dx] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + dx, base_h / 2.0, -OVERRUN],
            bolt_d,
            plate_t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // 4x display M4 mounting holes, square to the plate
    for dx in [-r.hole_x / 2.0, r.hole_x / 2.0] {
        for dy in [-r.hole_y / 2.0, r.hole_y / 2.0] {
            let [y, z] = at(head_h / 2.0 + dy, -OVERRUN);
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx + dx, y, z],
                4.4,
                plate_t + 2.0 * OVERRUN,
                Some([0.0, -st, ct]),
                "cut",
            ));
        }
    }
    out
}

pub fn reply(r: &DashMountRequest, body: &str) -> Value {
    json!({
        "body": body,
        "mount_target": r.mount_target,
        "display_preset": r.display_preset,
        "hole_pattern_mm": [round(r.hole_x), round(r.hole_y)]
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, along};

    #[test]
    fn display_plate_is_tilted_and_drilled_square() {
        for target in ["pcd-145", "pcd-135", "bottom-78x66", "profile-4040"] {
            for (tilt, preset) in [(0.0, "4.3in"), (15.0, "5.0in"), (45.0, "6.8in"), (45.0, "custom")] {
                let p = json!({"mount_target": target, "display_preset": preset, "tilt_deg": tilt, "custom_hole_x": 30.0});
                let r = request(&p).unwrap();
                let s = steps(&r, 0.0);
                let m = Model::new(&s, 0);
                let t = f64::to_radians(tilt);
                let (f, n) = ([0.0, t.cos(), t.sin()], [0.0, -t.sin(), t.cos()]);
                let holes: Vec<[f64; 3]> = s
                    .iter()
                    .filter(|s| s.command == "solid.cylinder" && s.params["diameter"] == json!(4.4))
                    .map(|s| [0, 1, 2].map(|i| s.params["base"][i].as_f64().unwrap()))
                    .collect();
                assert_eq!(holes.len(), 4);
                for h in &holes {
                    // Open through the plate and behind it for the screw head, solid around it.
                    assert!(m.clear(along(*h, n, -20.0), n, 60.0), "{p}: hole {h:?} is not square to the tilted plate");
                    assert!(m.solid(along(along(*h, f, 4.0), n, 3.5)), "{p}: no plate around {h:?}");
                    // Nothing in front of the display plate.
                    assert!(m.clear(along(along(*h, f, 4.0), n, 6.6), n, 60.0), "{p}: display blocked");
                }
                let d = [holes[1][1] - holes[0][1], holes[1][2] - holes[0][2]];
                assert!((d[0].hypot(d[1]) - r.hole_y).abs() < 0.01, "{p}: hole spacing");
            }
        }
    }

    /// Base screws can be put in from the front.
    #[test]
    fn base_bolts_are_free() {
        for target in ["pcd-145", "pcd-135", "bottom-78x66", "profile-4040"] {
            let r = request(&json!({"mount_target": target})).unwrap();
            let s = steps(&r, 0.0);
            let m = Model::new(&s, 0);
            let bolts: Vec<_> = s.iter().filter(|s| s.command == "solid.cylinder" && s.params["diameter"] != json!(4.4)).collect();
            assert_eq!(bolts.len(), 2);
            for b in bolts {
                let c = [0, 1].map(|i| b.params["base"][i].as_f64().unwrap());
                for (dx, dy) in [(0.0, 0.0), (3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)] {
                    assert!(m.clear([c[0] + dx, c[1] + dy, -1.0], crate::probe::Z, 14.0), "{target}: bolt blocked");
                }
            }
        }
    }
}
