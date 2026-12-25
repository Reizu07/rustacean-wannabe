mod catalog;

pub use self::catalog::books;

pub fn sample_books() -> [books::Book; 2] {
    [
        // Absolute path from the library crate root.
        crate::catalog::books::Book::new("  Rust Basics  ", books::Genre::Programming),
        // Relative path from the current module.
        self::catalog::books::Book::new("Moon Station", books::Genre::Fiction),
    ]
}
