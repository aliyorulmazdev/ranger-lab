use std::{env, fs, path::PathBuf};
fn main() {
    use std::hash::{DefaultHasher, Hasher};
    let mut h = DefaultHasher::new();
    for file in [
        "src/model.rs",
        "src/rrl.rs",
        "src/optimize.rs",
        "src/sim.rs",
        "data/frames.json",
        "data/timing.json",
        "data/effects.json",
        "data/skills.json",
        "data/zones.json",
    ] {
        println!("cargo:rerun-if-changed={file}");
        h.write(fs::read(file).unwrap().as_slice());
    }
    println!("cargo:rerun-if-changed=routes");
    let mut paths = fs::read_dir("routes")
        .unwrap()
        .map(|v| v.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rrl"))
        .collect::<Vec<_>>();
    paths.sort();
    let mut out = String::new();
    for p in paths {
        assert!(
            p.symlink_metadata().unwrap().file_type().is_file()
                && p.metadata().unwrap().len() <= 65536
        );
        out += &fs::read_to_string(p).unwrap();
        out.push('\n');
    }
    assert!(out.len() <= 262144);
    h.write(out.as_bytes());
    println!("cargo:rustc-env=RANGER_REVISION={:016x}", h.finish());
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("routes.txt"),
        out,
    )
    .unwrap();
}
