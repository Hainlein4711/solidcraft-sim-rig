use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, extruded_profile,
    field, integer, number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct ButtonBoxRequest {
    pub plate_width: f64,
    pub plate_height: f64,
    pub thickness: f64,
    pub button_cols: u32,
    pub button_rows: u32,
    pub button_diameter: f64,
    pub encoders_count: u32,
    pub toggles_count: u32,
    pub oled_window: String,
    pub corner_holes: bool,
}

pub fn request(params: &Value) -> Result<ButtonBoxRequest, PlanError> {
    let plate_width = number(params, "plate_width", 160.0, (70.0, 300.0))?;
    let plate_height = number(params, "plate_height", 110.0, (50.0, 240.0))?;
    let thickness = number(params, "thickness", 4.0, (2.0, 8.0))?;
    let button_cols = integer(params, "button_cols", 4, (1, 8))?;
    let button_rows = integer(params, "button_rows", 2, (1, 5))?;
    let button_diameter = number(params, "button_diameter", 12.2, (6.0, 22.0))?;
    let encoders_count = integer(params, "encoders_count", 2, (0, 6))?;
    let toggles_count = integer(params, "toggles_count", 2, (0, 6))?;
    let oled_window = choice(
        params,
        "oled_window",
        "oled-096",
        &["none", "oled-096", "oled-130"],
    )?;
    let corner_holes = boolean(params, "corner_holes", true)?;

    let min_col_span = f64::from(button_cols) * (button_diameter + 6.0) + 24.0;
    if plate_width < min_col_span {
        return Err(field(
            "plate_width",
            format!("too narrow for {button_cols} columns of {button_diameter} mm buttons (needs >= {min_col_span:.0} mm)"),
        ));
    }
    let min_row_span = f64::from(button_rows) * (button_diameter + 6.0) + 34.0;
    if plate_height < min_row_span {
        return Err(field(
            "plate_height",
            format!("too short for {button_rows} rows + controls (needs >= {min_row_span:.0} mm)"),
        ));
    }

    Ok(ButtonBoxRequest {
        plate_width,
        plate_height,
        thickness,
        button_cols,
        button_rows,
        button_diameter,
        encoders_count,
        toggles_count,
        oled_window,
        corner_holes,
    })
}

pub fn steps(r: &ButtonBoxRequest, origin_x: f64, preview: bool) -> Vec<Step> {
    let cx = origin_x + r.plate_width / 2.0;
    let cy = r.plate_height / 2.0;
    let mut out = Vec::new();

    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle(
            [origin_x, 0.0],
            [origin_x + r.plate_width, r.plate_height],
            5.0,
        ),
        r.thickness,
        0,
        true,
        "Button-Box Faceplate",
        "new",
    ));

    // OLED status window near top center
    let top_y = r.plate_height - 18.0;
    match r.oled_window.as_str() {
        "oled-096" => {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx, top_y, 24.0, 13.0, -OVERRUN, r.thickness + OVERRUN),
                "cut",
            ));
        }
        "oled-130" => {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx, top_y, 31.0, 16.0, -OVERRUN, r.thickness + OVERRUN),
                "cut",
            ));
        }
        _ => {}
    }

    let total_holes = r.button_cols * r.button_rows + r.encoders_count + r.toggles_count;
    if !(preview && total_holes > 12) {
        let usable_w = r.plate_width - 36.0;
        let btn_y_top = if r.oled_window == "none" {
            r.plate_height - 20.0
        } else {
            r.plate_height - 36.0
        };
        let btn_y_bot = if r.encoders_count > 0 || r.toggles_count > 0 {
            34.0
        } else {
            18.0
        };

        for row in 0..r.button_rows {
            let y = if r.button_rows == 1 {
                (btn_y_top + btn_y_bot) / 2.0
            } else {
                btn_y_top
                    - f64::from(row) * (btn_y_top - btn_y_bot) / f64::from(r.button_rows - 1)
            };
            for col in 0..r.button_cols {
                let x = if r.button_cols == 1 {
                    cx
                } else {
                    cx - usable_w / 2.0
                        + f64::from(col) * usable_w / f64::from(r.button_cols - 1)
                };
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [x, y, -OVERRUN],
                    r.button_diameter,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
            }
        }

        // Bottom row: rotary encoders (left) + toggle switches (right)
        let bottom_total = r.encoders_count + r.toggles_count;
        if bottom_total > 0 {
            let mut idx = 0_u32;
            for _ in 0..r.encoders_count {
                let x = if bottom_total == 1 {
                    cx
                } else {
                    cx - usable_w / 2.0 + f64::from(idx) * usable_w / f64::from(bottom_total - 1)
                };
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [x, 16.0, -OVERRUN],
                    7.2,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
                idx += 1;
            }
            for _ in 0..r.toggles_count {
                let x = if bottom_total == 1 {
                    cx
                } else {
                    cx - usable_w / 2.0 + f64::from(idx) * usable_w / f64::from(bottom_total - 1)
                };
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [x, 16.0, -OVERRUN],
                    12.2,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
                idx += 1;
            }
        }
    }

    if r.corner_holes {
        for dx in [-(r.plate_width / 2.0 - 7.0), r.plate_width / 2.0 - 7.0] {
            for dy in [-(r.plate_height / 2.0 - 7.0), r.plate_height / 2.0 - 7.0] {
                out.push(cylinder_step(
                    0,
                    false,
                    "",
                    [cx + dx, cy + dy, -OVERRUN],
                    3.2,
                    r.thickness + 2.0 * OVERRUN,
                    None,
                    "cut",
                ));
            }
        }
    }

    out
}

pub fn reply(r: &ButtonBoxRequest, body: &str) -> Value {
    json!({
        "body": body,
        "plate_mm": [round(r.plate_width), round(r.plate_height)],
        "oled_window": r.oled_window,
        "buttons": r.button_cols * r.button_rows
    })
}
