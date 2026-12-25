use ch07_playground::{
    books::{Book, Genre as BookGenre},
    sample_books,
};

fn main() {
    let shelf: [Book; 2] = sample_books();
    assert_eq!(shelf[0].title, "Rust Basics");
    assert_eq!(shelf[0].genre(), BookGenre::Programming);
    assert_eq!(shelf[1].title, "Moon Station");
    assert_eq!(shelf[1].genre(), BookGenre::Fiction);

    for book in &shelf {
        println!("{} ({:?})", book.title, book.genre());
    }
}
