fn main() {
    // `first` owns the heap data stored in this String.
    let first = String::from("Hello, Rust!");
    println!("Before the move: {first}");

    // Assignment moves ownership from `first` to `second`.
    let second = first;
    println!("After the move: {second}");

    // Uncomment this line to see error E0382: use of a moved value.
    // println!("Previous owner: {first}");

    // Passing the String to a function moves ownership again.
    take_ownership(second);

    // `second` is no longer usable after the function call.
    // println!("Previous owner: {second}");

    borrowing_example();
    fixing_ownership_errors_example();
    slices_example();
}

fn take_ownership(message: String) {
    println!("Inside the function: {message}");
    // `message` goes out of scope here, so Rust frees its heap data.
}

fn borrowing_example() {
    let mut greeting = String::from("Hello");

    // Shared references borrow the same String without taking ownership.
    let reader_one = &greeting;
    let reader_two = &greeting;

    // Uncomment to see E0502: mutation conflicts with readers used below.
    // greeting.push_str(", Rust!");
    println!("Shared references: {reader_one} / {reader_two}");

    // Both readers have had their last use, so a mutable borrow is allowed.
    let writer = &mut greeting;
    writer.push_str(", Rust!"); // Method calls dereference implicitly.
    println!("Mutable reference: {writer}");

    // The mutable borrow has ended. The owner can access the String again.
    println!("Still owned by greeting: {greeting}");

    let mut count = 1;
    let count_ref = &mut count;
    *count_ref += 1; // Explicit dereferencing changes the original number.
    println!("After dereferencing: {count}");
}

fn fixing_ownership_errors_example() {
    let message = String::from("This string still has an owner.");
    let borrowed_message = &message;

    // Moving drop(message) above this print would cause E0505.
    // Dropping the String there would invalidate borrowed_message.
    println!("Before dropping the String: {borrowed_message}");
    drop(message);

    let mut values = [10, 20, 30, 40];

    // Uncomment these lines to see E0502. The indices refer to separate elements.
    // let second = &mut values[1];
    // let third = &values[2];
    // *second += *third;

    // Splitting at index 2 gives two non-overlapping slices.
    let (left, right) = values.split_at_mut(2);
    left[1] += right[0];
    println!("After adding the third element to the second: {values:?}");
}

fn slices_example() {
    let mut text = String::from("café menu");
    let word_end = 5; // The first word takes five bytes because é takes two.
    let word: &str = &text[..word_end];

    // Uncomment to see E0502. `word` still borrows `text` for the print below.
    // text.clear();
    println!("String slice: {word} ({} bytes)", word.len());

    // The borrow ends after the print. The saved index still holds its old value.
    text.clear();
    println!(
        "Saved end index: {word_end}, current string length: {}",
        text.len()
    );

    let numbers = [10, 20, 30, 40];
    let middle: &[i32] = &numbers[1..3]; // Includes indices 1 and 2.
    println!("Array slice: {middle:?} ({} elements)", middle.len());
}
