# Chapter 2 — Programming a Guessing Game

Source: [The Book Chapter 2](https://doc.rust-lang.org/book/ch02-00-guessing-game.html)

Companion reading: [Brown's interactive edition](https://rust-book.cs.brown.edu/ch02-00-guessing-game-tutorial.html)

## What I learned

I learned how a guessing game brings together user input, random numbers, and control flow. The player keeps guessing a number between 1 and 100 until they get it right.

I learned how to:

- Create variables with `let` and allow changes with `mut`.
- Create an empty `String` using the associated function `String::new()`.
- Read terminal input with `std::io` and `read_line(&mut guess)`, passing a mutable reference so the method can append input.
- Print variable values with placeholders such as `{guess}`.
- Add `rand` to `Cargo.toml` and generate a random number using `gen_range(1..=100)`, including both endpoints.
- Use `trim()` to remove surrounding whitespace before `parse()` converts input into a `u32`.
- Shadow a string variable with a numeric variable using the same name.
- Compare numbers with `cmp()` and handle `Ordering` variants using `match`.
- Repeat guesses with `loop`, skip invalid input with `continue`, and exit with `break`.

I also learned that `Result` represents success or failure. `expect()` panics on failure, while `match` lets me handle an error and keep the game running.

Cargo records resolved dependency versions in `Cargo.lock` so later builds can reuse them.
