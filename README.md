# rustacean-wannabe

This repo is where I document what I learn about Rust and share my progress on GitHub. I write down what I understand from each chapter and try the concepts in code so I can revisit them later.

I'm focusing on Rust, following The Rust Programming Language (The Book) from Chapter 1 through Chapter 20. These notes reflect my understanding as I learn. I'll update them when I find mistakes or a clearer way to explain something.

## What's in this repo

Each numbered folder covers one chapter. Its `notes.md` file is where I explain the material in my own words, record errors I run into, and keep questions I haven't figured out yet.

Code examples live in `playground/` folders or project folders such as `guessing-game/`, `minigrep/`, and `web-server/`.

So far, my Chapter 1 notes cover setting up Rust, Hello World, and using Cargo. The other chapter notes are still templates that I'll fill in as I go. Having a folder in place doesn't mean I've finished the chapter.

## Chapter notes

| Chapter | Topic |
| --- | --- |
| 01 | [Getting started](01-getting-started/notes.md) |
| 02 | [Guessing game](02-guessing-game/notes.md) |
| 03 | [Common programming concepts](03-common-programming-concepts/notes.md) |
| 04 | [Ownership](04-ownership/notes.md) |
| 05 | [Structs](05-structs/notes.md) |
| 06 | [Enums and pattern matching](06-enums-and-pattern-matching/notes.md) |
| 07 | [Packages, crates, and modules](07-packages-crates-modules/notes.md) |
| 08 | [Common collections](08-common-collections/notes.md) |
| 09 | [Error handling](09-error-handling/notes.md) |
| 10 | [Generics, traits, and lifetimes](10-generics-traits-lifetimes/notes.md) |
| 11 | [Automated tests](11-writing-automated-tests/notes.md) |
| 12 | [Minigrep: a command-line text search program](12-io-project-minigrep/notes.md) |
| 13 | [Iterators and closures](13-iterators-and-closures/notes.md) |
| 14 | [Cargo and crates.io](14-cargo-and-crates-io/notes.md) |
| 15 | [Smart pointers](15-smart-pointers/notes.md) |
| 16 | [Concurrency](16-fearless-concurrency/notes.md) |
| 17 | [Object-oriented programming features](17-oop-features/notes.md) |
| 18 | [Patterns and matching](18-patterns-and-matching/notes.md) |
| 19 | [Advanced features](19-advanced-features/notes.md) |
| 20 | [Final project: a multithreaded web server](20-final-project-web-server/notes.md) |

## Running the examples

For projects with a `Cargo.toml` file, run commands from that project's folder. For example, starting at the repo root:

```sh
cd 01-getting-started/hello_cargo
cargo run
```

## Learning resources

- [The Rust Programming Language (The Book)](https://doc.rust-lang.org/book/): my main resource, read chapter by chapter.
- [Rustlings](https://github.com/rust-lang/rustlings/): terminal exercises, with the goal of reaching 100% completion.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): a companion reference when I need an example or a syntax reminder.
