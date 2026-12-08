# Referenzen und Borrowing

Schlagwörter: referenz, reference, borrowing, ausleihen, borrow, mutable, &mut, &, lifetime, borrow checker
Quelle: The Rust Programming Language, Kapitel 4.2 „References and Borrowing“ (https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
Aktualisierungsstand: 2026-12-08

## Erklärung

Mit einer Referenz (`&T`) leiht man einen Wert aus, ohne den Besitz zu übernehmen. Regeln des Borrow Checkers: Zu einem Zeitpunkt gibt es entweder beliebig viele unveränderliche Referenzen (`&T`) oder genau eine veränderliche Referenz (`&mut T`). Referenzen müssen immer auf gültige Werte zeigen und dürfen den Besitzer nicht überleben.

## Beispiel

```rust
fn laenge(s: &String) -> usize {
    s.len()
}

fn anhaengen(s: &mut String) {
    s.push_str(" Welt");
}

fn main() {
    let mut text = String::from("Hallo");
    println!("{}", laenge(&text)); // ausleihen
    anhaengen(&mut text);          // veränderlich ausleihen
    println!("{text}");
}
```
