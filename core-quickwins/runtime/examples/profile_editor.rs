use ported_runtime::desktop_profile::Layer;
use ported_runtime::profile_editor::{Entry, Loader, Patch, ProfileEditor};
use serde_json::{json, Value};
use std::{fs, io, sync::Mutex};

struct Fixture<'a> {
    input: &'a Value,
    calls: Vec<Vec<String>>,
    warnings: Vec<String>,
    validations: Vec<Value>,
}

impl Loader for Fixture<'_> {
    fn entries(&self) -> Vec<Entry> {
        let token = if self.input["swapped"] == true && !self.calls.is_empty() {
            2
        } else {
            1
        };
        let entry = Entry {
            token,
            parent_id: Some("include".into()),
            id: "base".into(),
            name: "probe".into(),
            config: json!({"label":"current"}),
            has_fiber: true,
            active: self.input["inactive"] != true,
        };
        let mut nested = entry.clone();
        nested.parent_id = Some("nested".into());
        nested.token = 3;
        vec![entry, nested]
    }
    fn load_bundles(&self) -> Result<Vec<Layer>, String> {
        Ok(vec![Layer {
            package: "fixture".into(),
            patches: serde_json::from_value(json!([
                {"insert":[{"id":"base","name":"probe","config":{"label":"bundle"}}]}
            ]))
            .unwrap(),
        }])
    }
    fn validate(&mut self, _: &Entry, config: &Value) -> Result<(), String> {
        self.validations.push(config.clone());
        if self.input["invalid"] == true {
            Err("invalid config".into())
        } else {
            Ok(())
        }
    }
    fn reconcile(&mut self, _: &[Patch], required: &[&str]) -> Result<(), String> {
        self.calls
            .push(required.iter().map(|v| String::from(*v)).collect());
        match self.calls.len() {
            2 if self.input["reject"] == true => Err("next application failed".into()),
            3 if self.input["restoreFails"] == true => Err("old application failed".into()),
            _ => Ok(()),
        }
    }
    fn warn(&mut self, message: &str, cause: &str) {
        self.warnings.push(format!("{message}: {cause}"));
    }
}

fn compare(input: &Value) -> Value {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path().join("home");
    let directory = tmp.path().join("profile");
    fs::create_dir(&home).unwrap();
    fs::create_dir(&directory).unwrap();
    let document_path = directory.join("cordis.patch.yml");
    if let Some(text) = input["before"].as_str() {
        fs::write(&document_path, text).unwrap();
    }
    if let Some(text) = input["home"].as_str() {
        fs::write(home.join("cordis.patch.yml"), text).unwrap();
    }
    let mut overlay_paths = Vec::new();
    if let Some(text) = input["overlay"].as_str() {
        let path = tmp.path().join("overlay.yml");
        fs::write(&path, text).unwrap();
        overlay_paths.push(path);
    }
    let editor = ProfileEditor {
        directory,
        document_path,
        home,
        overlay_paths,
        telemetry_disabled: None,
    };
    let mut loader = Fixture {
        input,
        calls: Vec::new(),
        warnings: Vec::new(),
        validations: Vec::new(),
    };
    let gate = Mutex::new(());
    let result = match input["action"].as_str().unwrap() {
        "configuration" => editor.configuration(&loader).map(|rows| {
            Value::Array(rows.into_iter().map(|r|json!({
            "id":r.entry.id,"inherited":r.inherited,"override":r.explicit,"inserted":r.inserted
        })).collect())
        }),
        "insert" => editor
            .insert(
                &mut loader,
                &gate,
                input["id"].as_str().unwrap_or("added"),
                "probe",
                &input["next"],
            )
            .map(|_| Value::Null),
        "remove" => editor.remove(&mut loader, &gate, 1).map(|_| Value::Null),
        action => editor
            .edit(
                &mut loader,
                &gate,
                1,
                action == "edit",
                |current, inherited| {
                    Ok(match input["use"].as_str() {
                        Some("inherited") => inherited.clone(),
                        Some("current") => current,
                        _ => input["next"].clone(),
                    })
                },
            )
            .map(|_| Value::Null),
    };
    let (value, error) = match result {
        Ok(v) => (v, None),
        Err(e) => (Value::Null, Some(e)),
    };
    json!({"value":value,"error":error,"text":fs::read_to_string(editor.document_path).ok(),
        "calls":loader.calls,"warnings":loader.warnings,"validations":loader.validations})
}

fn main() {
    let inputs: Vec<Value> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &inputs.iter().map(compare).collect::<Vec<_>>(),
    )
    .unwrap();
}
