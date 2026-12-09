use std::io;

fn main() {
    section("Variables and Mutability");
    variables_and_mutability();

    section("Constants");
    constants();

    section("Shadowing");
    shadowing();

    section("Scalar Types");
    scalar_types();

    section("Compound Types");
    compound_types();

    section("Functions");
    another_function(5);
    print_labeled_measurement(5, 'm');
    statement_and_expression();
    println!("five() = {}", five());
    println!("plus_one(5) = {}", plus_one(5));

    section("Control Flow");
    control_flow();

    // Interactive demo goes last so it doesn't block everything above
    section("Array Bounds Demo");
    array_bounds_demo();
}

fn section(title: &str) {
    println!("\n== {title} ==");
}

// --- Variables and Mutability ----------------------------------------------

fn variables_and_mutability() {
    let x = 5; // immutable by default
    println!("The value of x is: {x}");

    let mut y = 10; // `mut` allows reassignment
    println!("The initial value of y is: {y}");

    y += 5;
    println!("The modified value of y is: {y}");
}

fn constants() {
    const MAX_POINTS: u32 = 100_000;
    println!("The maximum points are: {MAX_POINTS}");
}

fn shadowing() {
    let x = 5;

    // A new `x` shadows the previous one; the old value still exists but is hidden.
    let x = x + 1;

    {
        let x = x * 2; // shadowed again inside this block only
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x in the outer scope is: {x}");
}

// --- Scalar Types -----------------------------------------------------------

fn scalar_types() {
    let integer: i32 = 42;

    let x = 2.0; // inferred as f64
    let y: f32 = 3.0;

    let sum = 5 + 10;
    let difference = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // integer division truncates toward zero
    let remainder = 43 % 5;

    let t = true;
    let f: bool = false;

    let c = 'z';
    let z: char = 'ℤ';
    let heart_eyed_cat = '😻'; // Unicode scalar value

    println!("Integer: {integer}");
    println!("Floating-point values: f64 = {x:.1}, f32 = {y:.1}");
    println!("Sum: {sum}, difference: {difference}, product: {product}");
    println!("Quotient: {quotient}, truncated: {truncated}, remainder: {remainder}");
    println!("Boolean values: {t}, {f}");
    println!("Characters: {c}, {z}, {heart_eyed_cat}");
}

// --- Compound Types ---------------------------------------------------------

fn compound_types() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, y, z) = tup; // destructuring
    println!("Tuple destructured: x = {x}, y = {y}, z = {z}");

    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;
    println!("Tuple by index: {five_hundred}, {six_point_four}, {one}");

    let a = [1, 2, 3, 4, 5];
    let months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    println!("The value of a is: {a:?}");
    println!("The value of months is: {months:?}");

    let first = a[0];
    let second = a[1];
    println!("The first element of a is: {first}");
    println!("The second element of a is: {second}");
}

fn array_bounds_demo() {
    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index (0-4).");

    let mut index = String::new();
    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    // Rust panics here if `index` is out of bounds.
    let element = a[index];
    println!("The value of the element at index {index} is: {element}");
}

// --- Functions --------------------------------------------------------------

fn another_function(x: i32) {
    println!("Another function with parameter: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn statement_and_expression() {
    let y = {
        let x = 3; // statement
        x + 1 // expression; the block evaluates to this value
    };
    println!("The value of y is: {y}");
}

fn five() -> i32 {
    5 // implicit return
}

fn plus_one(x: i32) -> i32 {
    x + 1 // no semicolon, so this is the return value
}

// --- Control Flow -----------------------------------------------------------

fn control_flow() {
    let number = 6;
    if number < 5 {
        println!("Condition was true");
    } else {
        println!("Condition was false");
    }

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {number}");

    loop {
        println!("This will loop forever");
        break; // exit immediately
    }

    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // `break` can return a value
        }
    };
    println!("The result of the loop is: {result}");

    // Labels let you break out of an outer loop from inside an inner one.
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    let mut number = 3;

    while number != 0 {
        println!("{number}!");
        number -= 1;
    }
    println!("LIFTOFF!!!");

    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("The value is: {}", a[index]);
        index += 1;
    }

    for element in a {
        println!("The value is: {element}");
    }

    for number in (1..4).rev() {
        println!("{number}!");
    }
}
