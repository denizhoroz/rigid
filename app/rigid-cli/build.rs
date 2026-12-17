//! Lists the built HTML book in `rigid-docs/book/` for `rig docs --book`, which compiles it
//! into the binary. mdBook names files with content hashes, so the list is made at build time.
//! Without a built book the list is empty and `--book` says how to build it.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("rigid-docs/book");
    println!("cargo:rerun-if-changed=rigid-docs/book");
    let mut files = Vec::new();
    if root.is_dir() {
        collect(&root, &mut files);
    }
    files.sort();
    let mut out = String::from("&[\n");
    for path in files {
        let relative = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        out += &format!(
            "    ({relative:?}, include_bytes!({:?})),\n",
            path.to_string_lossy()
        );
    }
    out += "]\n";
    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("book_files.rs");
    fs::write(dest, out).unwrap();
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}
