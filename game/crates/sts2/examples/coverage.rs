//! Prints how much content is still unported: `cargo run -p sts2 --example coverage [-- -v]`.
fn main() {
    let verbose = std::env::args().any(|a| a == "-v");
    let list = sts2::unported();
    let mut kinds: Vec<&str> = list.iter().map(|(k, _)| *k).collect();
    kinds.dedup();
    for k in kinds {
        let names: Vec<&str> = list.iter().filter(|(kk, _)| *kk == k).map(|(_, n)| n.as_str()).collect();
        println!("{k:12} {:4} unported{}", names.len(), if verbose { format!(": {}", names.join(" ")) } else { String::new() });
    }
    println!("total        {:4} unported", list.len());
}
