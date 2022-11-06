use std::env;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::Command;

fn setup_tnfs() {
    let curr_dir = env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let curr_dir = Path::new(&curr_dir);
    Command::new("git")
        .current_dir(curr_dir)
        .arg("submodule")
        .arg("update")
        .arg("--init")
        .status()
        .unwrap();
    let tree_sitter_dir = curr_dir.join("tree-sitter-firrtl");
    Command::new("npm")
        .current_dir(tree_sitter_dir)
        .arg("install")
        .status()
        .unwrap();
}

fn main() {
    let notif = ".tnfs_already_setup";
    if !Path::new(notif).exists() {
        setup_tnfs();
        // write a file notifier to cargo
        let mut setuped = File::create(notif).unwrap();
        setuped.write_all(b"").unwrap();
        setuped.flush().unwrap();
    }

    pyo3_build_config::add_extension_module_link_args();
}
