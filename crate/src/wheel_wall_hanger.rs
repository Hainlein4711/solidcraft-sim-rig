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

pub fn steps(r: &WheelHangerRequest, origin_x: f64) -> Vec<Step> {
    let base_w = 50.0;
    let base_h = 80.0;
    let base_t = 8.0;
    let cx = origin_x + base_w / 2.0;
    let cy = base_h / 2.0;

    let mut out = Vec::new();
    // Base mounting plate
    out.push(block_step(
        0,
        true,
        "Wheel Hanger",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + base_w, base_h, base_t]),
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
    let tilt_axis = if r.tilt_deg.abs() < 0.1 {
        None
    } else {
        let rad = r.tilt_deg.to_radians();
        Some([0.0, rad.sin(), rad.cos()])
    };

    if r.hub_type == "pcd-70" {
        let flange_t = 10.0;
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy, z_head - 2.0],
            86.0,
            flange_t + 2.0,
            tilt_axis,
            "join",
        ));
        // 6x M5 holes on 70 mm PCD (radius 35 mm)
        for i in 0..6 {
            let a = f64::from(i) * std::f64::consts::FRAC_PI_3;
            let hx = cx + 35.0 * a.cos();
            let hy = cy + 35.0 * a.sin();
            out.push(cylinder_step(
                0,
                false,
                "",
                [hx, hy, z_head - 4.0],
                5.4,
                flange_t + 8.0,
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
