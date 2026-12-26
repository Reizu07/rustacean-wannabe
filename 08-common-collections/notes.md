# Chapter 8 — Common Collections

I choose a collection based on how I need to use the data. In a book catalog, I keep the display order in a vector, store each title as a string, and look up stock by book ID in a hash map. [Brown Rust Book, Chapter 8](https://rust-book.cs.brown.edu/ch08-00-common-collections.html)

## What I learned

### `Vec<T>` for an ordered list

I use `Vec<Book>` when I want an ordered list of books that can grow. Each element has the same type, and `push` adds an element at the end. I use `catalog.get(index)` when a position might be out of bounds. It returns `Option<&Book>`, so I get `Some(book)` for a valid index or `None` for a missing one. Direct indexing with `catalog[index]` panics if the index is out of bounds. [Vectors](https://rust-book.cs.brown.edu/ch08-01-vectors.html)

### `String` for owned UTF-8 text

I use `String` when a value needs to own text and `&str` when I only need to borrow text. In the playground, I build a title with `String::from("Café")` and append `" Atlas"` with `push_str`. The result takes 11 bytes and contains 10 Rust `char` values because `é` takes two bytes in UTF-8. `len()` counts bytes, and `chars()` iterates over Unicode scalar values. [Strings](https://rust-book.cs.brown.edu/ch08-02-strings.html)

### `HashMap<K, V>` for lookup by key

I use a `HashMap<u32, u32>` to find a stock quantity by book ID. `get(&id)` returns `Option<&u32>`, so I get a borrowed quantity when the ID exists and `None` when there is no record. `insert` sets the quantity and replaces any previous value for that ID. `entry(id).or_insert(0)` gives me a mutable reference to the quantity, creating an entry with zero when needed. I use `*` to update that quantity through the reference. The catalog follows vector order and displays zero stock for books with no stock record. [Hash Maps](https://rust-book.cs.brown.edu/ch08-03-hash-maps.html)

### Ownership Inventory #2

I use the inventory questions to practice spotting moves and borrows. In the example, moving `title` into a `Book` gives the book ownership of the string. Calling `push` then gives the vector ownership of the book. `catalog.get(index)` and `for book in &catalog` borrow books for reading. If I keep using a reference to an element, Rust prevents me from pushing to that vector while the borrow is active, since a push can move the elements to a new allocation. [Ownership Inventory #2](https://rust-book.cs.brown.edu/ch08-04-inventory.html)

## Playground

The [catalog example](playground/src/main.rs) adds a book, compares byte and `char` counts, looks up valid and missing positions, and updates stock by ID.

Run from the repository root.

```sh
cargo run --manifest-path 08-common-collections/playground/Cargo.toml
```

```text
Title: Café Atlas (11 bytes, 10 chars)
Book at index 1: Café Atlas
Book at index 5: none
Catalog:
  101: Rust Basics (3 in stock)
  102: Café Atlas (1 in stock)
Stock record for book 999: None
```
