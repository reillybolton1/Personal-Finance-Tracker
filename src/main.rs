
mod transaction;
mod summary;

use transaction::{Transaction, TransactionType};
use summary::calculate_balance;

fn main() {
    let transactions = vec![
        Transaction::new(
            "Monthly paycheck".to_string(),
            2000.0,
            "Salary".to_string(),
            TransactionType::Income,
        ).unwrap(),

        Transaction::new(
            "Freelance work".to_string(),
            300.0,
            "Other Income".to_string(),
            TransactionType::Income,
        ).unwrap(),

        Transaction::new(
            "Groceries".to_string(),
            75.0,
            "Food".to_string(),
            TransactionType::Expense,
        ).unwrap(),

        Transaction::new(
            "Gas".to_string(),
            45.0,
            "Transportation".to_string(),
            TransactionType::Expense,
        ).unwrap(),
    ];

    let balance = calculate_balance(&transactions);

    println!("Welcome to PocketLedger!");
    println!("------------------------");
    println!("Total transactions: {}", transactions.len());
    println!("Current balance: ${:.2}", balance);
}
