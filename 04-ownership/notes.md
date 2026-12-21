# Chapter 4 — Understanding Ownership

Source: [The Book Chapter 4](https://doc.rust-lang.org/book/ch04-00-ownership.html)

Additional reading: [Ownership and heap management](https://rust-book.cs.brown.edu/ch04-01-what-is-ownership.html#footnote-pointer-management)

## What I learned

### Ownership

I learned that ownership mainly governs how Rust manages heap data:

- Each piece of heap data has exactly one variable as its owner.
- When the owner goes out of scope, Rust frees the heap data it owns.
- Assignments and function calls can move ownership to another variable.
- After a move, only the current owner can access that data. The previous owner can no longer use it.

### References and borrowing

Reading: [References and borrowing summary](https://rust-book.cs.brown.edu/ch04-02-references-and-borrowing.html#summary)

I can borrow data through a reference while its owner keeps ownership.

- `&value` creates a shared reference for reading. Multiple shared references can be used together.
- `&mut value` creates a mutable reference for reading and writing. It needs exclusive access to the borrowed data while it is in use.
- `*reference` accesses the referenced data. Rust often dereferences implicitly, such as when calling a method.

The borrow checker tracks read, write, and own permissions. Variables normally start with read and own permissions; `let mut` also allows writing. Borrowing temporarily changes these permissions without moving ownership.

With a shared borrow, I can still read the original data, but I cannot change, move, or drop it while the reference is in use. With a mutable borrow, I use the reference to access the borrowed data until that borrow ends.

Permissions return when the reference's lifetime ends, often after its last use, even before the enclosing scope ends. The data must remain valid for every reference that points to it.

### Fixing ownership errors

When the borrow checker rejects my code, I first ask whether the rejected operation could cause undefined behavior.

- If the reference would outlive its data, I fix the lifetime problem. For example, if I still need a reference to a `String`, I keep the owner alive until after the reference's last use.
- If the operations are safe, I look for a way to make that clear to the borrow checker. For example, two different array indices refer to separate elements, but the borrow checker can reject separate borrows through indexing. `split_at_mut` gives me two non-overlapping slices so I can read from one while updating the other.

Safe Rust enforces memory safety. When I write `unsafe` code or call an unsafe component, such as a C function, I must uphold its safety requirements to avoid undefined behavior. [Fixing Ownership Errors summary](https://rust-book.cs.brown.edu/ch04-03-fixing-ownership-errors.html#summary)

### Slices

I can use a slice to borrow a contiguous part of a string, array, or vector without copying its contents or taking ownership. With `&values[start..end]`, the start is included and the end is excluded.

A slice reference is a fat pointer. It carries the address where the borrowed range begins and the length of that range. For a string slice (`&str`), the length and indices are measured in bytes, and both ends must fall on UTF-8 character boundaries. For an element slice such as `&[i32]`, the length counts elements.

A saved index can become stale if I change the original sequence. A shared slice borrows the data itself, so the borrow checker prevents operations such as clearing the original `String` before the slice's last use. [The Slice Type summary](https://rust-book.cs.brown.edu/ch04-04-slices.html#summary)
