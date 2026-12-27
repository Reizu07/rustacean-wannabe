use stock_limit::{StockLimit, StockLimitError};

mod stock_limit {
    #[derive(Debug)]
    pub enum StockLimitError {
        InvalidNumber,
        OutOfRange,
    }

    pub struct StockLimit {
        value: i32,
    }

    impl StockLimit {
        pub fn new(value: i32) -> Result<Self, StockLimitError> {
            if (1..=100).contains(&value) {
                Ok(Self { value })
            } else {
                Err(StockLimitError::OutOfRange)
            }
        }

        pub fn parse(input: &str) -> Result<Self, StockLimitError> {
            let value = input
                .trim()
                .parse::<i32>()
                .map_err(|_| StockLimitError::InvalidNumber)?;
            Self::new(value)
        }

        pub fn value(&self) -> i32 {
            self.value
        }
    }
}

fn main() {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--panic")) {
        panic!("Intentional panic for the Chapter 9 demo");
    }

    let default_limit = StockLimit::new(20).expect("the built-in stock limit should be valid");
    assert_eq!(default_limit.value(), 20);
    println!("Default stock limit: {}", default_limit.value());

    for input in ["24", "many", "150", "30"] {
        match StockLimit::parse(input) {
            Ok(limit) => println!("{input:?}: accepted stock limit {}", limit.value()),
            Err(StockLimitError::InvalidNumber) => println!("{input:?}: enter a whole number"),
            Err(StockLimitError::OutOfRange) => println!("{input:?}: enter a number from 1 to 100"),
        }
    }
}
