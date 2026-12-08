# Ownership (Besitz)

Schlagwörter: ownership, besitz, move, drop, scope, stack, heap, string
Quelle: The Rust Programming Language, Kapitel 4.1 „What Is Ownership?“ (https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
Aktualisierungsstand: 2026-12-08

## Erklärung

Jeder Wert in Rust hat genau einen Besitzer (eine Variable). Es kann immer nur einen Besitzer gleichzeitig geben. Verlässt der Besitzer seinen Gültigkeitsbereich (Scope), wird der Wert freigegeben (`drop`). Wird ein Wert einer anderen Variable zugewiesen oder an eine Funktion übergeben, wird er bei Typen ohne `Copy` verschoben (move); die ursprüngliche Variable ist danach nicht mehr nutzbar.

## Beispiel

```rust
fn main() {
    let a = String::from("hallo");
    let b = a; // Besitz wandert von a nach b
    // println!("{a}"); // Fehler: a wurde verschoben
    println!("{b}");
} // b verlässt den Scope, der String wird freigegeben
```
