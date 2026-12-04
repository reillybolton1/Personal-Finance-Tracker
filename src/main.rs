mod storage;
mod summary;
mod transaction;

use storage::{load_transactions, save_transactions};
use summary::{calculate_balance, calculate_expenses, calculate_income, expenses_by_category};
use transaction::{Transaction, TransactionType};

fn main() {
    let transactions = vec![
        Transaction::new(
            "Monthly paycheck".to_string(),
            2000.0,
            "Salary".to_string(),
            TransactionType::Income,
        )
        .unwrap(),
        Transaction::new(
            "Freelance work".to_string(),
            300.0,
            "Other Income".to_string(),
            TransactionType::Income,
        )
        .unwrap(),
        Transaction::new(
            "Groceries".to_string(),
            75.0,
            "Food".to_string(),
            TransactionType::Expense,
        )
        .unwrap(),
        Transaction::new(
            "Gas".to_string(),
            45.0,
            "Transportation".to_string(),
            TransactionType::Expense,
        )
        .unwrap(),
    ];

    let balance = calculate_balance(&transactions);
    let income = calculate_income(&transactions);
    let expenses = calculate_expenses(&transactions);
    let category_totals = expenses_by_category(&transactions);

    println!("Welcome to PocketLedger!");
    println!("------------------------");
    println!("Total transactions: {}", transactions.len());
    println!("Total income: ${:.2}", income);
    println!("Total expenses: ${:.2}", expenses);
    println!("Current balance: ${:.2}", balance);
    println!("\nSpending by category:");

    for (category, amount) in &category_totals {
        println!("{}: ${:.2}", category, amount);
    }

    let filename = "transactions.csv";

    match save_transactions(&transactions, filename) {
        Ok(()) => println!("\nTransactions saved successfully!"),
        Err(error) => println!("Error saving transactions: {}", error),
    }

    match load_transactions(filename) {
        Ok(loaded_transactions) => {
            println!(
                "Transactions loaded successfully: {}",
                loaded_transactions.len()
            );
        }
        Err(error) => println!("Error loading transactions: {}", error),
    }
}
