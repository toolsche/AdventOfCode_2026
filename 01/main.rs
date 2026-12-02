use std::collections::HashMap;

// const entspricht 'static final' in java
// mit include_str! wird zur Compile-Zeit eingebettet
const INPUT: &str = include_str!("input.txt");

fn main() {
    // Vec<i64> ist ein wachsendes Array auf dem Heap, entspricht ArrayList<Long>, speichert die Werte aber ungeboxt.
    // split_whitespace => Iterator über &str-Teilstücke => lazy wie Java-Stream
    // |s| ist ein Closure und entspricht s -> ...
    // s.parse() ist generisch: parse::<T>() gibt Result<T, Fehler> zurück
    // .unwrap() holt den Wert aus dem Result
    // .collect() enstpricht .collect(Collectors.toList())
    let zahlen: Vec<i64> = INPUT
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();

    println!("{} Zahlen gelesen", zahlen.len());

    // Dictionary ist HashMap in Rust
    let mut haeufigkeit: HashMap<i64, usize> = HashMap::new();

    for s in INPUT.split_whitespace() {
        let zahl: i64 = s.parse().unwrap();

        // Some() ist Pattern-Matching => läuft nur, wenn ein Wert da ist
        if let Some(anzahl) = haeufigkeit.get_mut(&zahl) {
            *anzahl += 1;
        } else {
            haeufigkeit.insert(zahl, 1);
        }
    }

    // {:?} gibt die Map mit dem Debug-Format aus, ähnlich wie toString().
    println!("Häufigkeit aller Zahlen: {:?}", haeufigkeit);

    // into_iter() => Besitzwechsel der Map zum Vector => haeufigkeit ist danach nicht mehr nutzbar
    // Vector nötig zum Sortieren
    let mut paare: Vec<(i64, usize)> = haeufigkeit.into_iter().collect();

    // entspricht paare.sort(comparingLong(Paar::anzahl).reversed().thenComparingLong(Paar::zahl))
    paare.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));


    let mut prd: i64 = 1;

    println!("3 häufigste Zahlen: ");
    for (zahl, anzahl) in paare.iter().take(3) {
        println!("{zahl}: {anzahl}x");
        prd = prd * zahl;
    }

    println!("Lösung: {prd}");
}
