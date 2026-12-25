# Chapter 7 — Managing Growing Projects with Packages, Crates, and Modules

I used a small book catalog to practice organizing related code and choosing what other crates can access. [Brown Rust Book, Chapter 7](https://rust-book.cs.brown.edu/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)

## What I learned

### Packages and crates

I use `Cargo.toml` to identify a Cargo package and configure how Cargo builds it. A package contains at least one crate, with at most one library crate and any number of binary crates. A crate is a unit that Rust compiles. In this playground, `src/main.rs` is the root of the binary crate and provides `main`, while `src/lib.rs` is the root of the library crate and provides the catalog code. Cargo also finds extra binaries in `src/bin/`. [Packages and Crates](https://rust-book.cs.brown.edu/ch07-01-packages-and-crates.html)

### Modules, scope, and privacy

I use `mod` to group related items inside a crate. I can write a module inline with `mod name { /* items */ }` or load its body from another file with `mod name;`. The crate root is the top of the module tree. The library's tree has `catalog` under the root and `books` under `catalog`. Each module has its own scope, which determines which names I can use directly. [Control Scope and Privacy with Modules](https://rust-book.cs.brown.edu/ch07-02-defining-modules-to-control-scope-and-privacy.html)

### Paths in the module tree

I use `::` to follow a path through the module tree. In `lib.rs`, `crate::catalog::books::Book` starts at the library root, so it is an absolute path. `self::catalog::books::Book` starts at the current module, which is also the root in this case. Both paths refer to the same type. From `main.rs`, I start with `ch07_playground` to reach the library because the binary has its own crate root. [Paths for Referring to an Item in the Module Tree](https://rust-book.cs.brown.edu/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#paths-for-referring-to-an-item-in-the-module-tree)

#### Exposing paths with `pub`

I start with private modules and items, then add `pub` where callers need access. Rust checks visibility along the path I use. The `catalog` module is private, so the binary cannot follow `ch07_playground::catalog::books`. The library re-exports the public `books` module so the binary can use `ch07_playground::books`. [Exposing Paths with the `pub` Keyword](https://rust-book.cs.brown.edu/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#exposing-paths-with-the-pub-keyword)

#### Starting a relative path with `super`

I use `super` to refer to the parent module. Inside `books`, `super::trim_title` reaches the private helper in `catalog`. A child module can access private items defined in its parent. [Starting Relative Paths with `super`](https://rust-book.cs.brown.edu/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#starting-relative-paths-with-super)

#### Making structs and enums public

I choose the visibility of each struct field separately. `Book` is public, `title` is public, and `genre` is private. I can create a book with `Book::new` and read its genre through `book.genre()`. For `pub enum Genre`, both variants are public wherever the enum is accessible. [Making Structs and Enums Public](https://rust-book.cs.brown.edu/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#making-structs-and-enums-public)

### Bringing paths into scope with `use`

I use `use` to give an accessible path a shorter name in the current scope. In `main.rs`, braces group paths with the same prefix and `as` gives `Genre` the local name `BookGenre`. I can use `as` to resolve a name collision, or import a function's parent module to show where the function comes from. In a grouped import such as `use std::fmt::{self, Display};`, `self` imports the module itself. A glob such as `use ch07_playground::books::*;` brings all accessible names from that module into scope, so I prefer explicit imports when I want to see which names I am using. [Bringing Paths into Scope with the `use` Keyword](https://rust-book.cs.brown.edu/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html)

I use `pub use` to give callers a public path to an item. Here, `pub use self::catalog::books;` gives the binary a shorter route into the library. For a third-party crate, I list the dependency in `Cargo.toml` and use its crate name in the path. `std` comes with Rust. [Re-exporting Names with `pub use`](https://rust-book.cs.brown.edu/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html#re-exporting-names-with-pub-use), [Using External Packages](https://rust-book.cs.brown.edu/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html#using-external-packages)

### Separating modules into files

I declare `mod catalog;` in `lib.rs` to load `src/catalog.rs`. Inside `catalog.rs`, `pub mod books;` loads `src/catalog/books.rs`. A module file can also use the `mod.rs` layout, such as `src/catalog/mod.rs`. I choose one location per module and declare it once in the tree. Code elsewhere refers to it by its module path. [Separating Modules into Different Files](https://rust-book.cs.brown.edu/ch07-05-separating-modules-into-different-files.html)

## Playground

The [binary](playground/src/main.rs) calls `sample_books` from the [library](playground/src/lib.rs), checks the trimmed titles and genres, and prints both books. The [catalog module](playground/src/catalog.rs) defines the trimming helper, and its [books submodule](playground/src/catalog/books.rs) defines `Book` and `Genre`.

Run from the repository root.

```sh
cargo run --manifest-path 07-packages-crates-modules/playground/Cargo.toml
```

```text
Rust Basics (Programming)
Moon Station (Fiction)
```
