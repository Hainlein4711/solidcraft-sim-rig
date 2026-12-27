use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, extruded_profile, number,
    rectangle, round, sketch_step,
};

#[derive(Debug, Clone)]
pub struct HotasPlateRequest {
    pub profile: String,
    pub device_preset: String,
    pub pattern_x: f64,
    pub pattern_y: f64,
    pub hole_diameter: f64,
    pub thickness: f64,
}

pub fn request(params: &Value) -> Result<HotasPlateRequest, PlanError> {
    Ok(HotasPlateRequest {
        profile: choice(params, "profile", "4080", &["4040", "4080"])?,
        device_preset: choice(
            params,
            "device_preset",
            "universal-slots",
            &["universal-slots", "custom"],
        )?,
        pattern_x: number(params, "pattern_x", 80.0, (20.0, 180.0))?,
        pattern_y: number(params, "pattern_y", 100.0, (20.0, 200.0))?,
        hole_diameter: number(params, "hole_diameter", 6.4, (4.2, 9.0))?,
        thickness: number(params, "thickness", 8.0, (5.0, 16.0))?,
    })
}

pub fn steps(r: &HotasPlateRequest, origin_x: f64) -> Vec<Step> {
    let plate_w = if r.device_preset == "custom" {
        (r.pattern_x + 30.0).max(110.0)
    } else {
        130.0
    };
    let plate_h = if r.device_preset == "custom" {
        (r.pattern_y + 30.0).max(120.0)
    } else {
        140.0
    };
    let cx = origin_x + plate_w / 2.0;
    let cy = plate_h / 2.0;
    let tab_h = 3.5;
    // The plate lies on the bed and the slot tabs point up, so nothing overhangs.
    let top = r.thickness + tab_h;

    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle(
            [origin_x, 0.0],
            [origin_x + plate_w, plate_h],
            6.0,
        ),
        r.thickness,
        0,
        true,
        "HOTAS Plate",
        "new",
    ));

    // Anti-twist slot tabs
    let offsets = if r.profile == "4080" {
        vec![-20.0, 20.0]
    } else {
        vec![0.0]
    };
    for dx in &offsets {
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx + dx, cy, 7.7, 36.0, r.thickness - 0.5, top),
            "join",
        ));
    }

    // Profile M8 bolt holes
    for dx in &offsets {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + dx, cy, -OVERRUN],
            8.4,
            top + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // Device bolt pattern / universal slots
    if r.device_preset == "universal-slots" {
        let mut idx = 1_usize;
        for sx in [-42.0, 42.0] {
            for sy in [-50.0, 50.0] {
                out.extend(extruded_profile(
                    idx,
                    "XY",
                    -OVERRUN,
                    sketch_step(
                        "sketch.slot.center_to_center",
                        json!({
                            "p0": [round(cx + sx - 12.0), round(cy + sy)],
                            "p1": [round(cx + sx + 12.0), round(cy + sy)],
                            "width": 6.4
                        }),
                    ),
                    r.thickness + 2.0 * OVERRUN,
                    0,
                    false,
                    "",
                    "cut",
                ));
                idx += 1;
            }
        }
    } else {
        for dx in [-r.pattern_x / 2.0, r.pattern_x / 2.0] {
            for dy in [-r.pattern_y / 2.0, r.pattern_y / 2.0] {
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [cx + dx, cy + dy, -OVERRUN],
                    r.hole_diameter,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
            }
        }
    }

    out
}

pub fn reply(r: &HotasPlateRequest, body: &str) -> Value {
    json!({
        "body": body,
        "profile": r.profile,
        "device_preset": r.device_preset
    })
}
