use toml_edit::{DocumentMut, Item, Table, Value};

pub(crate) fn merge_into_existing(existing: &str, fresh: &str) -> Option<String> {
    let mut document: DocumentMut = existing.parse().ok()?;
    let incoming: DocumentMut = fresh.parse().ok()?;
    merge_table(document.as_table_mut(), incoming.as_table());
    Some(document.to_string())
}

fn merge_table(target: &mut Table, source: &Table) {
    let stale: Vec<String> = target
        .iter()
        .map(|(key, _)| key.to_owned())
        .filter(|key| !source.contains_key(key))
        .collect();
    for key in stale {
        target.remove(&key);
    }
    for (key, incoming) in source {
        match (target.get_mut(key), incoming) {
            (Some(Item::Table(existing)), Item::Table(incoming)) => {
                merge_table(existing, incoming);
            }
            (Some(Item::Value(existing)), Item::Value(incoming)) => {
                replace_value(existing, incoming);
            }
            _ => {
                target.insert(key, incoming.clone());
            }
        }
    }
}

fn replace_value(existing: &mut Value, incoming: &Value) {
    if bare(existing) == bare(incoming) {
        return;
    }
    let decor = existing.decor().clone();
    *existing = incoming.clone();
    *existing.decor_mut() = decor;
}

fn bare(value: &Value) -> String {
    let mut plain = value.clone();
    plain.decor_mut().clear();
    plain.to_string()
}
