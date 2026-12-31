#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod ball_joint;
mod cam_lock;
#[allow(dead_code)]
mod common;
mod detent_hinge;
mod thumb_nut;
mod toggle_latch;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::{commands, forms, storage};
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::{ball_joint, cam_lock, detent_hinge, thumb_nut, toggle_latch};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            common::object(&params).map_err(from_plan)?;
            let result = match entry.as_str() {
                "toggle-latch" => run_toggle(&params),
                "detent-hinge" => run_hinge(&params),
                "thumb-nut" => run_thumb(&params),
                "ball-joint" => run_ball(&params),
                "cam-lock" => run_cam(&params),
                "edit-last" => run_edit_last(),
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() && entry != "edit-last" {
                let _ = commands::run("view.fit", "{}");
                if !is_preview() {
                    let saved = json!({ "entry": entry, "params": params });
                    let _ = storage::put_blob(
                        "last_run.json",
                        saved.to_string().as_bytes(),
                        false,
                        false,
                    );
                }
            }
            result
        }
    }

    fn is_preview() -> bool {
        commands::run("plugin.preview", "{}")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("preview")?.as_bool())
            .unwrap_or(false)
    }

    fn run_edit_last() -> Result<String, PluginError> {
        let Ok(bytes) = storage::get_blob(None, "last_run.json", 0, 1_048_576) else {
            return Err(invalid(
                "edit-last",
                "no previous latch or joint found in this design yet: create a part first",
            ));
        };
        if bytes.is_empty() {
            return Err(invalid(
                "edit-last",
                "no previous latch or joint found in this design yet: create a part first",
            ));
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| invalid("edit-last", format!("invalid stored UTF-8: {e}")))?;
        let saved: Value = serde_json::from_str(&text)
            .map_err(|e| invalid("edit-last", format!("invalid stored JSON: {e}")))?;
        let entry = saved
            .get("entry")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("edit-last", "stored run has no entry name"))?;
        let params = saved.get("params").cloned().unwrap_or_else(|| json!({}));
        match forms::open(entry, &params.to_string()) {
            Ok(()) => Ok(json!({"opened": true, "entry": entry, "params": params}).to_string()),
            Err(_) => Ok(json!({
                "opened": false,
                "entry": entry,
                "params": params,
                "note": "Run Edit Last Part interactively in SolidCraft to reopen the pre-filled dialog."
            })
            .to_string()),
        }
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && step.part != common::NO_BODY
                && !call.get("targets").is_some()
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

    fn run_toggle(params: &Value) -> Result<String, PluginError> {
        let r = toggle_latch::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &toggle_latch::steps(&r, x),
            vec!["Toggle Latch Base".into(), "Toggle Latch Catch".into()],
        )?;
        Ok(toggle_latch::reply(&r, &names).to_string())
    }

    fn run_hinge(params: &Value) -> Result<String, PluginError> {
        let r = detent_hinge::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &detent_hinge::steps(&r, x),
            vec!["Hinge Leaf A".into(), "Hinge Leaf B".into()],
        )?;
        Ok(detent_hinge::reply(&r, &names).to_string())
    }

    fn run_thumb(params: &Value) -> Result<String, PluginError> {
        let r = thumb_nut::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&thumb_nut::steps(&r, x), vec!["Thumb Knob".into()])?;
        Ok(thumb_nut::reply(&r, first(&names)).to_string())
    }

    fn run_ball(params: &Value) -> Result<String, PluginError> {
        let r = ball_joint::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &ball_joint::steps(&r, x),
            vec!["Ball Stud".into(), "Ball Socket".into()],
        )?;
        Ok(ball_joint::reply(&r, &names).to_string())
    }

    fn run_cam(params: &Value) -> Result<String, PluginError> {
        let r = cam_lock::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &cam_lock::steps(&r, x),
            vec!["Cam Knob".into(), "Cam Pawl".into()],
        )?;
        Ok(cam_lock::reply(&r, &names).to_string())
    }

    fn parse(reply: &str) -> Result<Value, PluginError> {
        serde_json::from_str(reply).map_err(|e| invalid("reply", e.to_string()))
    }

    fn created(reply: &str, default: &str) -> String {
        parse(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .or_else(|| v.get("body").and_then(Value::as_str))
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| default.to_owned())
    }

    fn from_plan(err: PlanError) -> PluginError {
        match err {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &'static str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
