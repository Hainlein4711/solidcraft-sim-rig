#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod button_box_plate;
#[allow(dead_code)]
mod common;
mod host;
#[cfg(test)]
mod probe;
mod hotas_plate;
mod vesa_profile_mount;
mod wheel_wall_hanger;
mod wheelbase_dash_mount;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{
        button_box_plate, hotas_plate, vesa_profile_mount, wheel_wall_hanger,
        wheelbase_dash_mount,
    };

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        common::object(&params).map_err(from_plan)?;
        let preview = is_preview();
        let result = match entry {
            "vesa-profile-mount" => run_vesa(&params),
            "wheelbase-dash-mount" => run_dash(&params),
            "button-box-plate" => run_button_box(&params, preview),
            "hotas-plate" => run_hotas(&params),
            "wheel-wall-hanger" => run_wheel_hanger(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn is_preview() -> bool {
        commands::run("plugin.preview", "{}")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("preview")?.as_bool())
            .unwrap_or(false)
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_vesa(params: &Value) -> Result<String, PluginError> {
        let r = vesa_profile_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&vesa_profile_mount::steps(&r, x), vec!["VESA Profile Mount".into()])?;
        Ok(vesa_profile_mount::reply(&r, first(&names)).to_string())
    }

    fn run_dash(params: &Value) -> Result<String, PluginError> {
        let r = wheelbase_dash_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&wheelbase_dash_mount::steps(&r, x), vec!["Wheelbase Dash Mount".into()])?;
        Ok(wheelbase_dash_mount::reply(&r, first(&names)).to_string())
    }

    fn run_button_box(params: &Value, preview: bool) -> Result<String, PluginError> {
        let r = button_box_plate::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &button_box_plate::steps(&r, x, preview),
            vec!["Button-Box Faceplate".into()],
        )?;
        Ok(button_box_plate::reply(&r, first(&names)).to_string())
    }

    fn run_hotas(params: &Value) -> Result<String, PluginError> {
        let r = hotas_plate::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&hotas_plate::steps(&r, x), vec!["HOTAS Plate".into()])?;
        Ok(hotas_plate::reply(&r, first(&names)).to_string())
    }

    fn run_wheel_hanger(params: &Value) -> Result<String, PluginError> {
        let r = wheel_wall_hanger::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&wheel_wall_hanger::steps(&r, x), vec!["Wheel Hanger".into()])?;
        Ok(wheel_wall_hanger::reply(&r, first(&names)).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        button_box_plate, hotas_plate, vesa_profile_mount, wheel_wall_hanger,
        wheelbase_dash_mount,
    };

    #[test]
    fn all_sim_rig_entries_plan_valid_steps() {
        let v = vesa_profile_mount::request(&json!({})).unwrap();
        assert!(vesa_profile_mount::steps(&v, 0.0).len() >= 10);

        let d = wheelbase_dash_mount::request(&json!({})).unwrap();
        assert!(wheelbase_dash_mount::steps(&d, 0.0).len() >= 10);

        let b = button_box_plate::request(&json!({})).unwrap();
        assert!(button_box_plate::steps(&b, 0.0, false).len() >= 15);

        let h = hotas_plate::request(&json!({})).unwrap();
        assert!(hotas_plate::steps(&h, 0.0).len() >= 10);

        let w = wheel_wall_hanger::request(&json!({})).unwrap();
        assert!(wheel_wall_hanger::steps(&w, 0.0).len() >= 10);
    }

    #[test]
    fn rejects_crowded_button_box() {
        assert!(
            button_box_plate::request(&json!({
                "plate_width": 70.0,
                "button_cols": 6,
                "button_diameter": 16.0
            }))
            .is_err()
        );
    }

    #[test]
    fn plates_lie_on_the_bed_with_the_tabs_on_top() {
        let p = json!({});
        let hotas = hotas_plate::steps(&hotas_plate::request(&p).unwrap(), 0.0);
        let vesa = vesa_profile_mount::steps(&vesa_profile_mount::request(&p).unwrap(), 0.0);
        for steps in [&hotas, &vesa] {
            assert_eq!(steps[0].params["offset"], json!(0.0));
            let tab = steps.iter().find(|s| s.command == "solid.box").unwrap();
            assert_eq!(tab.params["corner"][2], json!(7.5));
            assert_eq!(tab.params["height"], json!(4.0));
        }
    }
}
