use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile,
    number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct VesaMountRequest {
    pub vesa_pattern: String,
    pub profile: String,
    pub slot_width: f64,
    pub thickness: f64,
    pub anti_twist_tabs: bool,
}

pub fn request(params: &Value) -> Result<VesaMountRequest, PlanError> {
    let vesa_pattern = choice(
        params,
        "vesa_pattern",
        "combo",
        &["75x75", "100x100", "combo"],
    )?;
    let profile = choice(params, "profile", "4040", &["4040", "4080"])?;
    let slot_str = choice(params, "slot_width", "8", &["8", "10"])?;
    let slot_width = if slot_str == "10" { 10.0 } else { 8.0 };
    let thickness = number(params, "thickness", 8.0, (5.0, 16.0))?;
    let anti_twist_tabs = boolean(params, "anti_twist_tabs", true)?;
    Ok(VesaMountRequest {
        vesa_pattern,
        profile,
        slot_width,
        thickness,
        anti_twist_tabs,
    })
}

pub fn steps(r: &VesaMountRequest, origin_x: f64) -> Vec<Step> {
    let plate_w = if r.vesa_pattern == "75x75" { 100.0 } else { 122.0 };
    let plate_h = plate_w;
    let cx = origin_x + plate_w / 2.0;
    let cy = plate_h / 2.0;
    let tab_h = if r.anti_twist_tabs { 3.5 } else { 0.0 };
    let z0 = tab_h;

    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        "XY",
        z0,
        rectangle(
            [cx - plate_w / 2.0, cy - plate_h / 2.0],
            [cx + plate_w / 2.0, cy + plate_h / 2.0],
            6.0,
        ),
        r.thickness,
        0,
        true,
        "VESA Profile Mount",
        "new",
    ));

    // Anti-twist alignment tabs on Z = 0..tab_h
    if r.anti_twist_tabs {
        let tab_w = r.slot_width - 0.3;
        let offsets = if r.profile == "4080" {
            vec![-20.0, 20.0]
        } else {
            vec![0.0]
        };
        for dx in offsets {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx + dx, cy, tab_w, plate_h * 0.75, 0.0, tab_h + 0.5),
                "join",
            ));
        }
    }

    // VESA M4/M5 mounting holes (4.5 mm)
    let mut patterns = Vec::new();
    if r.vesa_pattern == "75x75" || r.vesa_pattern == "combo" {
        patterns.push(37.5);
    }
    if r.vesa_pattern == "100x100" || r.vesa_pattern == "combo" {
        patterns.push(50.0);
    }
    for half in patterns {
        for dx in [-half, half] {
            for dy in [-half, half] {
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [cx + dx, cy + dy, z0 - OVERRUN],
                    4.5,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
            }
        }
    }

    // Extrusion profile M8 mounting holes (8.4 mm)
    let px_list = if r.profile == "4080" {
        vec![-20.0, 20.0]
    } else {
        vec![0.0]
    };
    for dx in px_list {
        for dy in [-20.0, 20.0] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx + dx, cy + dy, -OVERRUN],
                8.4,
                tab_h + r.thickness + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &VesaMountRequest, body: &str) -> Value {
    json!({
        "body": body,
        "vesa_pattern": r.vesa_pattern,
        "profile": r.profile,
        "thickness_mm": round(r.thickness)
    })
}
