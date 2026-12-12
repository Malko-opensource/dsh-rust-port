use crate::profile_condition::Frame;
use crate::profile_tree::truthy;
use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{json, Value};
use sha1_smol::Sha1;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

include!("module_graph_contract.rs");

#[derive(Deserialize)]
struct Face {
    id: String,
    rev: String,
    inject: Option<Vec<String>>,
    #[serde(rename = "configPath")]
    config_path: Option<String>,
    #[serde(default)]
    external: Vec<String>,
    #[serde(default)]
    immediately: bool,
}

static FACES: LazyLock<HashMap<String, Face>> = LazyLock::new(|| {
    let rows: Vec<Face> = serde_json::from_str(include_str!("../resources/packaged-modules.json"))
        .expect("generated client module catalog");
    rows.into_iter().map(|row| (row.id.clone(), row)).collect()
});

struct Active<'a> {
    isolation: Option<&'a str>,
    config: Option<&'a Value>,
}

fn collect<'a>(
    rows: &'a [Value],
    faces: &HashMap<String, Face>,
    selected: &mut IndexMap<String, Active<'a>>,
    parent: &Frame<'_>,
) -> Result<(), String> {
    for row in rows {
        let frame = parent.child(row);
        let unresolved = match frame.disabled() {
            Some(true) => continue,
            Some(false) => false,
            None => true,
        };
        let name = row["name"].as_str();
        if !unresolved {
            if let Some(crate::host_faces::HostFace::Plugin(apply)) =
                name.and_then(crate::host_faces::lookup)
            {
                apply();
            }
        }
        if let Some(face) = name.and_then(|id| faces.get(id)) {
            if unresolved {
                return Err(format!(
                    "{} has a disabled expression that requires the plugin loader",
                    face.id
                ));
            }
            let isolation = match row.get("__unstable_enable_client_isolation") {
                None | Some(Value::Null) => None,
                Some(value) => match value.as_str() {
                    Some(mode @ ("style" | "script" | "scriptandstyle")) => Some(mode),
                    _ => {
                        return Err(format!(
                            "client-modules: invalid isolation for {}: {value}",
                            face.id
                        ))
                    }
                },
            };
            if matches!(isolation, Some("script" | "scriptandstyle")) && face.immediately {
                return Err(format!("client-modules: {} is a stage-one (immediately) row and cannot isolate its scripts",face.id));
            }
            selected.insert(
                face.id.clone(),
                Active {
                    isolation,
                    config: row.get("config"),
                },
            );
        }
        if truthy(row.get("group")) {
            if let Some(children) = row["config"].as_array() {
                collect(children, faces, selected, &frame)?;
            }
        }
    }
    Ok(())
}

fn ordered<'a>(
    faces: &HashMap<String, Face>,
    selected: &'a IndexMap<String, Active<'_>>,
) -> Result<Vec<&'a str>, String> {
    fn visit<'a>(
        id: &'a str,
        faces: &HashMap<String, Face>,
        selected: &'a IndexMap<String, Active<'_>>,
        done: &mut HashSet<&'a str>,
        open: &mut Vec<&'a str>,
        out: &mut Vec<&'a str>,
    ) -> Result<(), String> {
        if done.contains(id) {
            return Ok(());
        }
        if let Some(first) = open.iter().position(|v| *v == id) {
            let mut cycle = open[first..].to_vec();
            cycle.push(id);
            return Err(format!("client-modules: module graph cycle {} — a requested package row must precede its consumers, and factory-form CJS cannot deliver partial exports", cycle.join(" -> ")));
        }
        open.push(id);
        for name in &faces[id].external {
            if let Some((dep, _)) = selected.get_key_value(name).or_else(|| {
                name.strip_suffix("/client")
                    .and_then(|s| selected.get_key_value(s))
            }) {
                if dep == id {
                    return Err(format!("client-modules: \"{id}\" requests module \"{name}\" that it answers itself — a row must not declare its own package in dsh.client.external"));
                }
                visit(dep, faces, selected, done, open, out)?;
            }
        }
        open.pop();
        done.insert(id);
        out.push(id);
        Ok(())
    }
    let mut out = Vec::new();
    let mut done = HashSet::new();
    let mut open = Vec::new();
    for id in selected.keys() {
        visit(id, faces, selected, &mut done, &mut open, &mut out)?;
    }
    Ok(out)
}

fn reference(ids: &[&str], revision: &str, map: bool) -> String {
    let file = if map { "/client.js.map" } else { "/client.js" };
    let resources = ids
        .iter()
        .map(|id| format!("{id}{file}"))
        .collect::<Vec<_>>()
        .join(",");
    format!("{PREFIX}/??{resources}&rev={revision}")
}

fn batch(phase: &str, ids: &[&str], faces: &HashMap<String, Face>) -> Value {
    let mut hash = Sha1::from(b"combo\0");
    for &id in ids {
        for value in [id, faces[id].rev.as_str()] {
            hash.update(format!("{}:", value.len()).as_bytes());
            hash.update(value.as_bytes());
        }
    }
    let rev = hash.digest().to_string();
    let rev = &rev[..WIDTH];
    json!({"phase":phase,"url":reference(ids,rev,false),"rev":rev,"entries":ids})
}

fn batches(
    phase: &str,
    ids: &[&str],
    faces: &HashMap<String, Face>,
    out: &mut Vec<Value>,
) -> Result<(), String> {
    let mut start = 0;
    for (i, id) in ids.iter().enumerate() {
        if reference(&ids[start..=i], PLACEHOLDER, true).len() <= LIMIT {
            continue;
        }
        if start == i || reference(&ids[i..=i], PLACEHOLDER, true).len() > LIMIT {
            return Err(format!(
                "client-modules: {id} exceeds the {LIMIT}-byte combo URL limit"
            ));
        }
        out.push(batch(phase, &ids[start..i], faces));
        start = i;
    }
    if start < ids.len() {
        out.push(batch(phase, &ids[start..], faces));
    }
    Ok(())
}

fn compose(rows: &[Value], faces: &HashMap<String, Face>) -> Result<Value, String> {
    let mut active = IndexMap::new();
    collect(rows, faces, &mut active, &Frame::desktop())?;
    let order = ordered(faces, &active)?;
    let mut entries = Vec::new();
    let mut bootstrap = Vec::new();
    let mut application = Vec::new();
    for id in order {
        let face = &faces[id];
        let isolation = active[id].isolation;
        let mut entry = json!({"id":id,"url":reference(&[id],&face.rev,false),"rev":face.rev});
        if let Some(inject) = &face.inject {
            entry["inject"] = json!(inject);
        }
        if face.immediately {
            entry["immediately"] = json!(true);
        }
        if !face.external.is_empty() {
            entry["external"] = json!(face.external);
        }
        if let Some(mode) = isolation {
            entry["isolation"] = json!(mode);
        }
        if let Some(path) = &face.config_path {
            match crate::plugin_config::boot_synced(id, path, active[id].config) {
                Ok(Some(values)) => entry["config"] = values,
                Ok(None) => {}
                Err(_) => eprintln!("client-modules: unable to publish configuration for {id}"),
            }
        }
        entries.push(entry);
        if id == BOOTSTRAP {
            bootstrap.push(id);
        } else if !matches!(isolation, Some("script" | "scriptandstyle")) {
            application.push(id);
        }
    }
    let mut descriptors = Vec::new();
    batches("bootstrap", &bootstrap, faces, &mut descriptors)?;
    batches("application", &application, faces, &mut descriptors)?;
    let mut graph = json!({"entries":entries,"batches":descriptors});
    let revision = Sha1::from(crate::entry_yaml::snapshot(&graph))
        .digest()
        .to_string();
    graph["rev"] = json!(&revision[..WIDTH]);
    Ok(graph)
}

pub(crate) fn desktop(rows: &[Value]) -> Result<Value, String> {
    compose(rows, &FACES)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faces(externals: &[(&str, &[&str])]) -> HashMap<String, Face> {
        externals
            .iter()
            .map(|(id, external)| {
                (
                    (*id).to_owned(),
                    Face {
                        id: (*id).to_owned(),
                        rev: "123456789abc".into(),
                        inject: None,
                        config_path: None,
                        immediately: false,
                        external: external.iter().map(|s| (*s).to_owned()).collect(),
                    },
                )
            })
            .collect()
    }

    #[test]
    fn external_order_resolves_aliases_and_reports_cycles() {
        let mut catalog = faces(&[
            ("app", &["left/client", "right"]),
            ("left", &["vendor"]),
            ("right", &["vendor"]),
            ("vendor", &[]),
        ]);
        let rows = ["app", "left", "right", "vendor"].map(|name| json!({"name":name}));
        let graph = compose(&rows, &catalog).unwrap();
        let order: Vec<_> = graph["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        assert_eq!(order, ["vendor", "left", "right", "app"]);
        catalog.get_mut("left").unwrap().external = vec!["app".into()];
        assert!(compose(&rows, &catalog)
            .unwrap_err()
            .contains("app -> left -> app"));
        catalog.get_mut("app").unwrap().external = vec!["app/client".into()];
        assert!(compose(&rows, &catalog)
            .unwrap_err()
            .contains("answers itself"));
    }

    #[test]
    fn partition_uses_the_source_map_reference_utf8_length() {
        let empty = reference(&[""], PLACEHOLDER, true).len();
        let id = "é".repeat((LIMIT - empty) / 2) + &"x".repeat((LIMIT - empty) % 2);
        assert_eq!(reference(&[&id], PLACEHOLDER, true).len(), LIMIT);
        let catalog = faces(&[(&id, &[]), ("other", &[])]);
        let mut out = Vec::new();
        batches("application", &[&id, "other"], &catalog, &mut out).unwrap();
        assert_eq!(out.len(), 2);
        let too_long = id + "x";
        assert!(
            batches("application", &[&too_long], &catalog, &mut Vec::new())
                .unwrap_err()
                .contains("byte combo URL limit")
        );
    }

    #[test]
    fn desktop_condition_and_disabled_parent_are_resolved_before_isolation() {
        let catalog = faces(&[("browser", &[])]);
        let desktop = json!({"__jsExpr":"ctx.get('profileContext')?.name !== 'desktop'"});
        let rows = [
            json!({"name":"browser","disabled":desktop,"__unstable_enable_client_isolation":"style"}),
            json!({"group":true,"disabled":true,"config":[{"name":"browser","__unstable_enable_client_isolation":"bad"}]}),
        ];
        let graph = compose(&rows, &catalog).unwrap();
        assert_eq!(graph["entries"][0]["isolation"], "style");
        assert!(compose(
            &[json!({"name":"browser","disabled":{"__jsExpr":"custom()"}})],
            &catalog
        )
        .is_err());
    }
}
