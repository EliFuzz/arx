mod generate;

use generate::dict::{generate_allowed_map, generate_english_map, generate_word_map};
use generate::varcon::generate_varcon_trie;
use std::env::var_os;
use std::path::Path;
use std::thread::scope;

fn main() {
    let out_dir_os = var_os("OUT_DIR").expect("OUT_DIR");
    let out_dir = Path::new(&out_dir_os);
    scope(|s| {
        s.spawn(|| generate_word_map(out_dir));
        s.spawn(|| generate_english_map(out_dir));
        s.spawn(|| generate_allowed_map(out_dir));
        s.spawn(|| generate_varcon_trie(out_dir));
    });
}
