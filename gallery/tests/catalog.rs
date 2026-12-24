//! Controla que `catalog.toml` y los archivos coincidan.
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use toml::Table;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn table(path: &str) -> Table {
    fs::read_to_string(root().join(path))
        .unwrap()
        .parse()
        .unwrap()
}

fn strings(item: &toml::Value, key: &str) -> Vec<String> {
    item.get(key)
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn every_file_belongs_to_one_item() {
    let mut indexed: Vec<_> = table("catalog.toml")
        .values()
        .flat_map(|item| strings(item, "files"))
        .collect();
    let mut present = Vec::new();
    for folder in fs::read_dir(root()).unwrap().map(|entry| entry.unwrap()) {
        let name = folder.file_name().into_string().unwrap();
        // Las carpetas del catálogo son las que tienen un `mod.rs`.
        if !folder.path().join("mod.rs").exists() {
            continue;
        }
        for file in fs::read_dir(folder.path()).unwrap() {
            let file = file.unwrap().file_name().into_string().unwrap();
            if file != "mod.rs" {
                present.push(format!("{name}/{file}"));
            }
        }
    }
    indexed.sort();
    present.sort();
    assert_eq!(indexed, present);
}

/// La galería usa este `init`, así que también prueba que las líneas compilen.
#[test]
fn every_init_line_is_in_mod_rs() {
    let source = fs::read_to_string(root().join("mod.rs")).unwrap();
    for (name, item) in &table("catalog.toml") {
        if let Some(line) = item.get("init") {
            assert!(source.contains(line.as_str().unwrap()), "{name}");
        }
    }
}

#[test]
fn every_requirement_exists() {
    let catalog = table("catalog.toml");
    for (name, item) in &catalog {
        for required in strings(item, "requires") {
            assert!(catalog.contains_key(&required), "{name}: {required}");
        }
    }
}

#[test]
fn headless_needs_only_headless_and_crates() {
    for (name, item) in &table("catalog.toml") {
        if !name.starts_with("headless/") {
            continue;
        }
        for required in strings(item, "requires") {
            assert!(
                required.starts_with("headless/") || required.starts_with("crates/"),
                "{name} necesita {required}"
            );
        }
        for file in strings(item, "files") {
            let source = fs::read_to_string(root().join(&file)).unwrap();
            assert!(!source.contains("super::super"), "{file}");
        }
    }
}

/// La galería tiene que probar las mismas dependencias que se instalan.
#[test]
fn gallery_uses_the_catalog_crates() {
    let version = |crate_: &toml::Value| {
        crate_
            .as_str()
            .or_else(|| crate_.get("version")?.as_str())
            .unwrap()
            .to_owned()
    };
    let gallery: BTreeSet<_> = table("gallery/Cargo.toml")["dependencies"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(name, crate_)| (name.clone(), version(crate_)))
        .collect();
    let catalog: BTreeSet<_> = table("catalog.toml")
        .values()
        .filter_map(|item| item.get("crates")?.as_table())
        .flatten()
        .map(|(name, crate_)| (name.clone(), version(crate_)))
        .collect();
    assert_eq!(gallery, catalog);
}
