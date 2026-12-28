use phf_codegen::Set;
use std::env;
use std::fs::{read_to_string, write};
use std::path::Path;

fn main() {
    let filter_path = "filters/deny_list.txt";
    println!("cargo:rerun-if-changed={filter_path}");

    let hosts = read_to_string(filter_path).expect("read filters/deny_list.txt");
    let mut builder = Set::new();
    for host in
        hosts.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        builder.entry(host);
    }

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR set by cargo");
    let dest_path = Path::new(&out_dir).join("deny_list.rs");
    let generated = format!("{}\n", builder.build());
    write(dest_path, generated).expect("write generated deny_list.rs");
}
