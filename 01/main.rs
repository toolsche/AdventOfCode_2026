const INPUT: &str = include_str!("input.txt"); // relativ zur .rs-Datei, wird zur Compile-Zeit eingebettet

fn main() {
    let zahlen: Vec<i64> = INPUT
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    println!("{} Zahlen gelesen", zahlen.len());
}
