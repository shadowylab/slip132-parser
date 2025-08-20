use slip132_parser::prelude::*;

fn main() {
    let zpub = "zpub6qUQGY8YyN3ZztQBDdN8gUrFNvgCdTdFyTNorQ79VfkfkmhMR6D4cHBZ4EnXdFog1e2ugyCJqTcyDE4ZpTGqcMiCEnyPEyJFKbPVL9knhKU";
    let xpub = Xpub::from_slip132(zpub).unwrap();
    println!("Xpub: {xpub}");
}
