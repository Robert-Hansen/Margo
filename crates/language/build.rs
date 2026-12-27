//! Puts every file of `locales` into the program. A new language is a new folder there.
use std::{env, fs, path::Path};

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .expect("the folder locales")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn main() {
    let locales = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../locales");
    println!("cargo::rerun-if-changed={}", locales.display());
    let mut code = String::from("pub static LOCALES: &[(&str, &[(&str, &str)])] = &[\n");
    for tag in names(&locales) {
        code += &format!("({tag:?}, &[\n");
        for file in names(&locales.join(&tag)) {
            if let Some(topic) = file.strip_suffix(".ftl") {
                let path = locales.join(&tag).join(&file);
                code += &format!("({topic:?}, include_str!(r\"{}\")),\n", path.display());
            }
        }
        code += "]),\n";
    }
    code += "];\n";
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("locales.rs");
    fs::write(out, code).unwrap()
}
