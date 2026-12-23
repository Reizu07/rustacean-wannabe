enum OrderStatus {
    Pending,
    Shipped(String),
    Delivered { days: u32 },
}

impl OrderStatus {
    fn description(&self) -> String {
        match self {
            Self::Pending => String::from("Pending"),
            Self::Shipped(_) => String::from("Shipped"),
            Self::Delivered { days } => format!("Delivered in {days} days"),
        }
    }

    fn tracking_code(&self) -> Option<&str> {
        let Self::Shipped(code) = self else {
            return None;
        };

        Some(code.as_str())
    }
}

fn main() {
    let orders = [
        OrderStatus::Pending,
        OrderStatus::Shipped(String::from("ABC123")),
        OrderStatus::Delivered { days: 3 },
    ];

    for order in &orders {
        println!("{}", order.description());

        if let Some(code) = order.tracking_code() {
            println!("  Tracking code: {code}");
        } else {
            println!("  No tracking code available");
        }
    }
}
