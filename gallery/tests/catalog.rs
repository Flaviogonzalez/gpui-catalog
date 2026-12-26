//! Checks that `catalog.toml` and the files match.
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

fn rust_files(folder: &Path, files: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else {
            let path = path.strip_prefix(root()).unwrap().to_owned();
            files.push(path.to_str().unwrap().replace('\\', "/"));
        }
    }
}

#[test]
fn every_file_belongs_to_one_item() {
    let mut indexed: Vec<_> = table("catalog.toml")
        .values()
        .flat_map(|item| strings(item, "files"))
        .collect();
    let mut present = Vec::new();
    for folder in fs::read_dir(root()).unwrap().map(|entry| entry.unwrap()) {
        // The folders of the catalog are the ones with a `mod.rs`.
        if folder.path().join("mod.rs").exists() {
            rust_files(&folder.path(), &mut present);
        }
    }
    // The CLI writes the `mod.rs` of each folder of the catalog.
    present.retain(|file| file.matches('/').count() > 1 || !file.ends_with("/mod.rs"));
    indexed.sort();
    present.sort();
    assert_eq!(indexed, present);
}

/// The gallery uses this `init`, so it also checks that the lines compile.
#[test]
fn every_init_line_is_in_the_gallery() {
    let source = fs::read_to_string(root().join("gallery/src/registry.rs")).unwrap();
    for (name, item) in &table("catalog.toml") {
        for line in item
            .get("init")
            .and_then(|line| line.as_str())
            .unwrap_or("")
            .split_inclusive(';')
        {
            assert!(source.contains(line.trim()), "{name}: {line}");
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
                "{name} requires {required}"
            );
        }
        for file in strings(item, "files") {
            let source = fs::read_to_string(root().join(&file)).unwrap();
            for other in [
                "super::super",
                "crate::styles",
                "crate::themes",
                "crate::components",
            ] {
                assert!(!source.contains(other), "{file}: {other}");
            }
        }
    }
}

/// Name, version, features and system of each crate in a table of dependencies.
fn crates(table: &Table, target: Option<&str>) -> BTreeSet<String> {
    let describe = |(name, crate_): (&String, &toml::Value)| {
        let version = crate_
            .as_str()
            .or_else(|| crate_.get("version")?.as_str())
            .unwrap();
        let target = crate_
            .get("target")
            .and_then(|target| target.as_str())
            .or(target)
            .unwrap_or("all");
        let features = strings(crate_, "features");
        let default = crate_
            .get("default-features")
            .is_none_or(|on| on.as_bool() == Some(true));
        format!("{name} {version} {features:?} {default} {target}")
    };
    table.iter().map(describe).collect()
}

/// The gallery must test the same dependencies that are installed.
#[test]
fn gallery_uses_the_catalog_crates() {
    let manifest = table("gallery/Cargo.toml");
    let mut gallery = crates(manifest["dependencies"].as_table().unwrap(), None);
    for (target, tables) in manifest["target"].as_table().unwrap() {
        let table = tables["dependencies"].as_table().unwrap();
        gallery.extend(crates(table, Some(target)));
    }
    let catalog: BTreeSet<_> = table("catalog.toml")
        .values()
        .filter_map(|item| item.get("crates")?.as_table())
        .flat_map(|table| crates(table, None))
        .collect();
    assert_eq!(gallery, catalog);
}
