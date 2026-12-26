use std::collections::HashMap;

struct Book {
    id: u32,
    title: String,
}

fn main() {
    let mut catalog = vec![Book {
        id: 101,
        title: String::from("Rust Basics"),
    }];

    let mut title = String::from("Café");
    title.push_str(" Atlas");
    let byte_count = title.len();
    let char_count = title.chars().count();
    assert_eq!((byte_count, char_count), (11, 10));
    println!("Title: {title} ({byte_count} bytes, {char_count} chars)");

    catalog.push(Book { id: 102, title });

    for index in [1, 5] {
        match catalog.get(index) {
            Some(book) => println!("Book at index {index}: {}", book.title),
            None => println!("Book at index {index}: none"),
        }
    }

    let mut stock_by_id: HashMap<u32, u32> = HashMap::new();
    stock_by_id.insert(101, 2);
    *stock_by_id.entry(101).or_insert(0) += 1;
    *stock_by_id.entry(102).or_insert(0) += 1;
    assert_eq!(stock_by_id.get(&101), Some(&3));
    assert_eq!(stock_by_id.get(&102), Some(&1));

    println!("Catalog:");
    for book in &catalog {
        let quantity = stock_by_id.get(&book.id).copied().unwrap_or(0);
        println!("  {}: {} ({quantity} in stock)", book.id, book.title);
    }

    println!("Stock record for book 999: {:?}", stock_by_id.get(&999));
}
