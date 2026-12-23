# Chapter 6 — Enums and Pattern Matching

## What I learned

### Enums and their variants

I use a struct to group related fields and an enum to describe a set of possible cases. Each enum value is one variant, and each variant can carry its own data. In the playground, `OrderStatus::Pending` has no fields, `OrderStatus::Shipped` holds a tracking code, and `OrderStatus::Delivered` has a named `days` field. Giving the status its own type lets the compiler check that callers pass an `OrderStatus` to functions that expect one. [Defining an Enum](https://rust-book.cs.brown.edu/ch06-01-defining-an-enum.html)

### `Option<T>` and pattern matching

I use `Option<T>` when a value might be absent. The playground returns `Option<&str>` for a tracking code. `Some(code)` holds the borrowed text, and `None` represents a status with no tracking code. The return type makes me account for that possibility before using the code as text. [The Option Enum](https://rust-book.cs.brown.edu/ch06-01-defining-an-enum.html#the-option-enum)

I use `match` to describe every order status. Rust checks the patterns from top to bottom and requires them to cover every possible value. A pattern like `Self::Delivered { days }` gives me a name for the field inside the variant. In `Self::Shipped(_)`, the wildcard lets me match the variant while ignoring its tracking code. Matching through `&self` borrows the data, so the order keeps ownership of its `String`. [The match Control Flow Construct](https://rust-book.cs.brown.edu/ch06-02-match.html)

### `if let` and `let...else`

I use `if let Some(code)` to print the tracking code when one is available. Inside `tracking_code`, I use `let...else` to return `None` early for `Pending` or `Delivered`. When the `Shipped` pattern matches, I can use `code` on the following line. [Concise Control Flow with if let and let...else](https://rust-book.cs.brown.edu/ch06-03-if-let.html)

I can now use structs and enums to express the data my program works with. Next, I’ll use modules to organize those types and choose which parts callers can access. [Chapter Summary](https://rust-book.cs.brown.edu/ch06-03-if-let.html#summary)

## Playground

The [order status example](playground/src/main.rs) prints a description for each variant and shows which status has a tracking code. Run it from the repository root.

```sh
cargo run --manifest-path 06-enums-and-pattern-matching/playground/Cargo.toml
```
