#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

struct PixelPosition(u32, u32);

#[derive(Debug)]
struct Pixels;

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(side: u32) -> Self {
        Self {
            width: side,
            height: side,
        }
    }
}

impl Rectangle {
    fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    fn fits_inside(&self, container: &Self) -> bool {
        self.width <= container.width && self.height <= container.height
    }

    fn set_width(&mut self, width: u32) {
        self.width = width;
    }

    fn into_dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

fn main() {
    book_example();
    position_example();
    rectangle_example();
}

fn book_example() {
    let title = String::from("Field Notes");
    let mut book = Book {
        title,
        pages: 24,
        finished: false,
    };
    println!("Original book: {book:?}");

    // The mutable borrow of pages leaves the title available to read.
    let pages = &mut book.pages;
    println!("Adding a page to {}", book.title);
    *pages += 1;

    // Update syntax moves the title and copies the finished flag.
    let expanded = Book { pages: 40, ..book };
    println!("Expanded edition: {expanded:?}");
    println!("Original page count after the edit: {}", book.pages);
    assert_eq!(book.pages, 25);
    assert!(!expanded.finished);
}

fn position_example() {
    let position = PixelPosition(3, 7);
    let unit = Pixels;
    println!("Horizontal position: {}", position.0);

    let PixelPosition(x, y) = position;
    println!("Position: ({x}, {y}) {unit:?}");
}

fn rectangle_example() {
    let mut rectangle = Rectangle {
        width: 12,
        height: 8,
    };
    println!("Rectangle: {rectangle:?}");

    let area = rectangle.area();
    assert_eq!(area, Rectangle::area(&rectangle));
    assert_eq!(area, 96);
    println!("Area: {area} square pixels");

    let square = Rectangle::square(8);
    let square_fits = square.fits_inside(&rectangle);
    let rectangle_fits = rectangle.fits_inside(&square);
    println!("Square fits inside rectangle: {square_fits}");
    println!("Rectangle fits inside square: {rectangle_fits}");
    assert!(square_fits);
    assert!(!rectangle_fits);

    rectangle.set_width(16);
    println!("After setting the width: {rectangle:?}");
    assert_eq!(rectangle.area(), 128);

    let (width, height) = rectangle.into_dimensions();
    println!("Dimensions after consuming the rectangle: {width} × {height}");
    assert_eq!((width, height), (16, 8));

    // Uncomment to see E0382. The method moved rectangle.
    // println!("{rectangle:?}");
}
