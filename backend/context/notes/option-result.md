# Option und Result

Schlagwörter: option, result, some, none, ok, err, fehlerbehandlung, error handling, unwrap, match, fragezeichen, ?-operator
Quelle: The Rust Programming Language, Kapitel 6.1 „The Option Enum“ (https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values) und Kapitel 9.2 „Recoverable Errors with Result“ (https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
Aktualisierungsstand: 2026-12-08

## Erklärung

`Option<T>` steht für einen Wert, der fehlen kann: `Some(T)` oder `None`. Rust kennt kein `null`. `Result<T, E>` steht für eine Operation, die scheitern kann: `Ok(T)` oder `Err(E)`. Beide Typen werden mit `match`, `if let` oder Methoden wie `unwrap_or` ausgewertet. `unwrap` und `expect` lösen bei `None`/`Err` einen Panic aus und sind für Produktivcode zu vermeiden. Der `?`-Operator gibt in einer Funktion mit passendem Rückgabetyp `None` bzw. `Err` direkt an den Aufrufer weiter.

## Beispiel

```rust
use std::num::ParseIntError;

fn erstes_zeichen(s: &str) -> Option<char> {
    s.chars().next()
}

fn verdopple(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?; // bei Fehler: Err wird zurückgegeben
    Ok(n * 2)
}

fn main() {
    match erstes_zeichen("") {
        Some(c) => println!("{c}"),
        None => println!("leer"),
    }
    println!("{:?}", verdopple("21")); // Ok(42)
    println!("{:?}", verdopple("x"));  // Err(...)
}
```
