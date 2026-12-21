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
    let cy = head_h / 2.0;

    let mut out = Vec::new();
    // Base flange on Z = 0..plate_t
    out.push(block_step(
        0,
        true,
        "Wheelbase Dash Mount",
        &Block::centred(cx, base_h / 2.0, base_w, base_h, 0.0, plate_t),
        "new",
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

    // Forward neck + tilted display head bridge
    let neck_w = 40.0;
    let tilt_rise = head_h * r.tilt_deg.to_radians().sin() * 0.4;
    out.extend(extruded_profile(
        0,
        "YZ",
        cx - neck_w / 2.0,
        polygon(&[
            [base_h * 0.5, plate_t - 1.0],
            [base_h + r.arm_length, plate_t + tilt_rise],
            [base_h + r.arm_length, plate_t + tilt_rise + 8.0],
            [base_h * 0.5, plate_t + 8.0],
        ]),
        neck_w,
        0,
        false,
        "",
        "join",
    ));

    // Display head plate at top of arm
    let head_cy = base_h + r.arm_length + head_h / 2.0 - 10.0;
    let hz0 = plate_t + tilt_rise;
    out.push(block_step(
        0,
        false,
        "",
        &Block::centred(cx, head_cy, head_w, head_h, hz0, hz0 + plate_t),
        "join",
    ));

    // 4x display M4 mounting holes
    for dx in [-r.hole_x / 2.0, r.hole_x / 2.0] {
        for dy in [-r.hole_y / 2.0, r.hole_y / 2.0] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx + dx, head_cy + dy, hz0 - OVERRUN],
                4.4,
                plate_t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }
    let _ = cy;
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
