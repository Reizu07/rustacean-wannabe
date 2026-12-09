# Chapter 3 — Common Programming Concepts

Source: [The Book Chapter 3](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)

Companion reading: [Brown's interactive edition](https://rust-book.cs.brown.edu/ch03-00-common-programming-concepts.html)

## What I learned

I learned the building blocks that show up in almost every Rust program: variables, data types, functions, comments, and control flow. Rust makes variables immutable by default, so changing a value is a deliberate choice rather than an accident.

I learned how to:

- Declare variables with `let`, make them changeable with `mut`, and create constants with `const`, which require an explicit type.
- Shadow a variable by declaring `let` again with the same name, which can even change its type.
- Choose from scalar types: signed and unsigned integers with fixed widths plus `isize`/`usize`, floating-point `f32`/`f64`, `bool`, and `char`, which holds a Unicode scalar value and takes four bytes.
- Understand integer overflow: Rust panics in debug builds and wraps around in release builds.
- Build compound types with tuples, which have a fixed length and can mix types, and arrays, which have a fixed length and one element type.
- Destructure a tuple or access its fields with `.0`, `.1`, and use `a[0]` to index an array, where an out-of-bounds index panics at runtime.
- Define functions with `fn`, give every parameter a type, and declare a return type with `->`.
- Tell statements and expressions apart: a statement performs an action and returns `()`, while an expression evaluates to a value.
- Return a value implicitly by ending the function with an expression and leaving off the semicolon.
- Write single-line comments with `//`, multi-line comments with `/* ... */`, and documentation comments with `///`.
- Use `if` as an expression, including assigning its result with `let`, knowing the condition must be a `bool`.
- Repeat code with `loop`, `while`, and `for`, return a value from a loop with `break value`, and break out of nested loops with a label such as `'outer`.

I also learned that the two branches of an `if` used as an expression must produce the same type, and that `for` with a range is usually safer than indexing an array in a `while` loop. Ranges like `1..4` exclude the end, while `1..=4` includes it, and `.rev()` lets me iterate backward.
