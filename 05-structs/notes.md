# Chapter 5 — Using Structs to Structure Related Data

Source: [The Book Chapter 5](https://doc.rust-lang.org/book/ch05-00-structs.html)

## What I learned

### Defining and instantiating structs

I can use a struct to group related values into a type with a meaningful name. In a named-field struct, each field has a name and a type. I create an instance with a struct literal, read a field with `book.title`, and use `let mut` on the binding when I need to change a field.

- If my variable and field have the same name, I can write `title` as shorthand for `title: title`.
- I can put `..book` at the end of a struct literal to fill in the remaining fields. A `Copy` field such as `bool` is copied. An owned `String` is moved, so I can still use the remaining fields individually after the partial move.
- A tuple struct such as `PixelPosition(u32, u32)` gives positional fields their own type. I can read them with `.0` and `.1`, or unpack them with `let PixelPosition(x, y) = position`. A unit-like struct such as `Pixels` gives me a type with no fields, which I can use as a marker.

A `String` field lets my struct own its text. If I store a reference such as `&'a str`, the lifetime ties the struct's use to the borrowed text. I can also borrow two distinct fields directly. For example, I can read `book.title` while `book.pages` is mutably borrowed, with access to the whole `book` available again after that borrow's last use. [Defining and Instantiating Structs](https://rust-book.cs.brown.edu/ch05-01-defining-structs.html)

### A rectangle example

I can group `width` and `height` in a `Rectangle` so the area calculation reads `rectangle.width * rectangle.height` and the function only needs a `&Rectangle`. Borrowing the rectangle leaves it available to the caller after the calculation.

I can add `#[derive(Debug)]` to inspect the fields with `{:?}` or use `{:#?}` for multiline formatting. Plain `{}` uses `Display`, which is a separate trait. `dbg!` prints the expression's value and source location to stderr, then returns the value. With `dbg!(&rectangle)`, the value passed in is a reference, so I keep ownership of the rectangle. [An Example Program Using Structs](https://rust-book.cs.brown.edu/ch05-02-example-structs.html)

### Methods and associated functions

I define behavior for `Rectangle` inside `impl Rectangle`. A method has a `self` receiver, so I can call it on an instance with `rectangle.area()`. I can include more parameters after `self`. For example, `rectangle.fits_inside(&container)` checks both dimensions while borrowing both rectangles.

An associated function without a `self` receiver is called on the type with `::`. I call `Rectangle::square(8)` to create a rectangle whose sides are both 8. Inside `impl Rectangle`, `Self` is an alias for `Rectangle`. I can use multiple `impl` blocks for one type, so the playground puts the constructor in its own block. [Methods](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html#methods)

### Method calls and ownership

The receiver I choose determines how the method uses the value.

- `&self` borrows the instance for reading. `rectangle.area()` is equivalent to `Rectangle::area(&rectangle)`.
- `&mut self` borrows the instance exclusively so it can change fields. `rectangle.set_width(16)` is equivalent to `Rectangle::set_width(&mut rectangle, 16)` for a mutable binding.
- `self` takes the instance by value. `rectangle.into_dimensions()` moves the playground's `Rectangle` and returns its width and height. For a type that implements `Copy`, a by-value receiver instead gets a copy.

Rust borrows or dereferences the receiver as needed when I call a method with dot syntax. I still need the access that the method asks for. A shared reference gives me access to `area`, and changing the width requires a mutable borrow. A mutable reference also leaves ownership with the caller, so I cannot move a non-`Copy` instance out of it by calling a method that takes `self`. [Method Calls](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html#method-calls-are-syntactic-sugar-for-function-calls), [Methods and Ownership](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html#methods-and-ownership)

My takeaway is that the struct names the data, the `impl` groups the operations that belong to it, and the receiver tells me what the call can do with the instance. [Chapter Summary](https://rust-book.cs.brown.edu/ch05-03-method-syntax.html#summary)
