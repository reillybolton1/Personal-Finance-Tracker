mod transaction;

use transaction::{Transaction, TransactionType};

fn main() {
    let paycheck = Transaction::new(
        "Monthly paycheck".to_string(),
        2000.00,
        "Salary".to_string(),
        TransactionType::Income,
    );

    match paycheck {
        Ok(transaction) => println!("{:#?}", transaction),
        Err(error) => println!("Error: {}", error),
    }
}