# Copy und Clone

Schlagwörter: copy, clone, kopieren, duplizieren, trait, derive, integer, i32, stack
Quelle: The Rust Programming Language, Kapitel 4.1 „Stack-Only Data: Copy“ (https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#stack-only-data-copy) und Dokumentation des Traits `Clone` (https://doc.rust-lang.org/std/clone/trait.Clone.html)
Aktualisierungsstand: 2026-12-08

## Erklärung

Typen mit dem Trait `Copy` (z. B. `i32`, `bool`, `char`, Tupel aus `Copy`-Typen) werden bei Zuweisung bitweise kopiert; das Original bleibt nutzbar. Typen mit Heap-Daten wie `String` oder `Vec` sind nicht `Copy`, sie werden verschoben. Eine explizite, teurere Kopie erzeugt man mit `.clone()` (Trait `Clone`). `Copy` und `Clone` lassen sich mit `#[derive(Clone, Copy)]` ableiten, `Copy` nur, wenn alle Felder `Copy` sind.

## Beispiel

```rust
#[derive(Clone, Copy)]
struct Punkt { x: i32, y: i32 }

fn main() {
    let a = 5;
    let b = a; // Copy: a bleibt gültig
    println!("{a} {b}");

    let s1 = String::from("hi");
    let s2 = s1.clone(); // explizite Kopie, s1 bleibt gültig
    println!("{s1} {s2}");

    let p = Punkt { x: 1, y: 2 };
    let q = p; // Copy
    println!("{} {}", p.x, q.y);
}
```
