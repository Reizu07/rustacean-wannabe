# Chapter 9 — Error Handling

I use `Result<T, E>` when an operation can fail and the caller can decide how to respond. I use `panic!` when an unexpected bug breaks an assumption the program needs to keep going. [Brown Rust Book, Chapter 9](https://rust-book.cs.brown.edu/ch09-00-error-handling.html), [The Rust Programming Language, Chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

## What I learned

### Unrecoverable errors with `panic!`

I can call `panic!` with a message, and operations like indexing a `Vec` out of bounds can panic on their own. If an index might be missing during normal use, I can call `get` and handle its `Option`. On a typical build, a panic unwinds the current thread's stack and drops local values along the way. The `panic = "abort"` setting in a Cargo profile ends the process immediately and skips that cleanup. When debugging, I run with `RUST_BACKTRACE=1` and look for the first stack frame from my own code. [Unrecoverable Errors with `panic!`](https://rust-book.cs.brown.edu/ch09-01-unrecoverable-errors-with-panic.html)

### Recoverable errors with `Result`

I read `Result<T, E>` as `Ok(T)` for success or `Err(E)` for failure. With `match`, I can use the success value or respond to a specific error. For example, a missing catalog label file can fall back to `"Book catalog"`. Other I/O errors, such as a permission failure, go back to the caller. [Matching on Different Errors](https://rust-book.cs.brown.edu/ch09-02-recoverable-errors-with-result.html#matching-on-different-errors)

```rust
use std::{fs, io, path::Path};

fn read_catalog_label(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(label) => Ok(label),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::from("Book catalog")),
        Err(error) => Err(error),
    }
}
```

I use `?` to take the value from `Ok` or return early with `Err`. The function needs a compatible return type, such as `Result<(), io::Error>` for a `main` that propagates I/O errors. In `StockLimit::parse`, I use `map_err` to turn the integer parsing error into `StockLimitError::InvalidNumber`. If parsing fails, `?` returns that error before the range check runs. `?` can also pull a value out of `Some` or return `None` early in a function returning `Option`. [Propagating Errors](https://rust-book.cs.brown.edu/ch09-02-recoverable-errors-with-result.html#propagating-errors)

### Choosing between `Result` and `panic!`

- **Examples, prototypes, and tests.** Both `unwrap` and `expect` take the value from `Ok` and panic on `Err`. I use `expect` when I want to include a message about what I assumed would succeed. A panic in a normal test marks that test as failed, so `expect` can point straight to a failed setup step. [Examples, Prototype Code, and Tests](https://rust-book.cs.brown.edu/ch09-03-to-panic-or-not-to-panic.html#examples-prototype-code-and-tests), [Shortcuts for Panic on Error](https://rust-book.cs.brown.edu/ch09-02-recoverable-errors-with-result.html#shortcuts-for-panic-on-error)
- **When I know more than the compiler.** I can see that the literal `20` is inside `1..=100`, but `StockLimit::new(20)` still returns a `Result`. I use `expect` with a message that explains why the built-in limit should always be valid. [When You Have More Information Than the Compiler](https://rust-book.cs.brown.edu/ch09-03-to-panic-or-not-to-panic.html#when-you-have-more-information-than-the-compiler)
- **Guidelines for error handling.** I return `Err` for expected failures like malformed input and let the caller report the problem, retry, or choose a fallback. I consider a panic when a programming bug breaks a contract that later code depends on. If a public function can panic, I document the conditions that cause it. [Guidelines for Error Handling](https://rust-book.cs.brown.edu/ch09-03-to-panic-or-not-to-panic.html#guidelines-for-error-handling)
- **Custom types for validation.** I put `StockLimit` in its own module with a private field and a constructor that checks the range `1..=100`. Code outside the module uses `new` or `parse` to build one and calls `value()` to read it. A function receiving a `StockLimit` can rely on that range without checking it again. The book's `Guess::new` panics on a broken caller contract. In my example, I return `Err` because an out-of-range stock limit is ordinary input the caller can reject. [Custom Types for Validation](https://rust-book.cs.brown.edu/ch09-03-to-panic-or-not-to-panic.html#custom-types-for-validation)

## Summary

I handle errors with `match` when I can make a decision there, use `?` when the caller should decide, and reserve panics for broken assumptions. A validated type lets me check a rule at the point where the value enters the program.

## Playground

The [stock limit example](playground/src/main.rs) tries four inputs. It accepts two numbers, reports why the other two inputs are invalid, and keeps going after each rejection.

Run from the repository root.

```sh
cargo run --manifest-path 09-error-handling/playground/Cargo.toml
```

```text
Default stock limit: 20
"24": accepted stock limit 24
"many": enter a whole number
"150": enter a number from 1 to 100
"30": accepted stock limit 30
```

Pass `--panic` to trigger an intentional panic with a backtrace. This run exits with an error status.

```sh
RUST_BACKTRACE=1 cargo run --manifest-path 09-error-handling/playground/Cargo.toml -- --panic
```
