mod storage;
mod summary;
mod transaction;

use std::io::{self, Write};

use storage::{load_transactions, save_transactions};
use summary::{calculate_balance, calculate_expenses, calculate_income, expenses_by_category};
use transaction::{Transaction, TransactionType};

fn main() {
    let filename = "transactions.csv";

    let mut transactions: Vec<Transaction> = match load_transactions(filename) {
        Ok(loaded_transactions) => {
            println!("Previous transactions loaded successfully!");
            loaded_transactions
        }
        Err(_) => {
            println!("No previous transactions found. Starting fresh!");
            Vec::new()
        }
    };

    println!("Welcome to PocketLedger!");

    loop {
        println!("\n------------------------");
        println!("What would you like to do?");
        println!("1. Add a transaction");
        println!("2. View all transactions");
        println!("3. View financial summary");
        println!("4. Save transactions");
        println!("5. Load transactions");
        println!("6. Exit");
        println!("7. Delete a transaction");

        let choice = get_input("Enter your choice: ");

        match choice.as_str() {
            "1" => add_transaction(&mut transactions),
            "2" => view_transactions(&transactions),
            "3" => view_summary(&transactions),
            "4" => match save_transactions(&transactions, filename) {
                Ok(()) => println!("Transactions saved successfully!"),
                Err(error) => println!("Error saving transactions: {}", error),
            },
            "5" => match load_transactions(filename) {
                Ok(loaded_transactions) => {
                    transactions = loaded_transactions;
                    println!("Transactions loaded successfully!");
                }
                Err(error) => println!("Error loading transactions: {}", error),
            },
            "7" => delete_transaction(&mut transactions),
            "6" => {
                println!("Thanks for using PocketLedger!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 6."),
        }
    }
}

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn add_transaction(transactions: &mut Vec<Transaction>) {
    println!("\nAdd a Transaction");

    let description = get_input("Description: ");
    let amount_input = get_input("Amount: ");

    let amount: f64 = match amount_input.parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid amount. Please enter a number.");
            return;
        }
    };

    let category = get_input("Category: ");

    println!("1. Income");
    println!("2. Expense");

    let transaction_type = match get_input("Transaction type: ").as_str() {
        "1" => TransactionType::Income,
        "2" => TransactionType::Expense,
        _ => {
            println!("Invalid transaction type.");
            return;
        }
    };

    match Transaction::new(description, amount, category, transaction_type) {
        Ok(transaction) => {
            transactions.push(transaction);

            match save_transactions(transactions, "transactions.csv") {
                Ok(()) => println!("Transaction added and saved successfully!"),
                Err(error) => println!("Transaction added, but saving failed: {}", error),
            }
        }
        Err(error) => println!("Could not add transaction: {}", error),
    }
}

fn view_transactions(transactions: &[Transaction]) {
    println!("\nAll Transactions");
    println!("------------------------");

    if transactions.is_empty() {
        println!("No transactions found.");
        return;
    }

    for (index, transaction) in transactions.iter().enumerate() {
        let transaction_type = match &transaction.transaction_type {
            TransactionType::Income => "Income",
            TransactionType::Expense => "Expense",
        };

        println!(
            "{}. {} | ${:.2} | {} | {}",
            index + 1,
            transaction.description,
            transaction.amount,
            transaction.category,
            transaction_type
        );
    }
}

fn view_summary(transactions: &[Transaction]) {
    let balance = calculate_balance(transactions);
    let income = calculate_income(transactions);
    let expenses = calculate_expenses(transactions);
    let category_totals = expenses_by_category(transactions);

    println!("\nFinancial Summary");
    println!("------------------------");
    println!("Total transactions: {}", transactions.len());
    println!("Total income: ${:.2}", income);
    println!("Total expenses: ${:.2}", expenses);
    println!("Current balance: ${:.2}", balance);

    println!("\nSpending by category:");

    if category_totals.is_empty() {
        println!("No expenses recorded.");
    } else {
        for (category, amount) in &category_totals {
            println!("{}: ${:.2}", category, amount);
        }
    }
}
fn delete_transaction(transactions: &mut Vec<Transaction>) {
    if transactions.is_empty() {
        println!("There are no transactions to delete.");
        return;
    }

    view_transactions(transactions);

    let input = get_input("Enter the number of the transaction to delete: ");

    let index: usize = match input.parse::<usize>() {
        Ok(number) if number > 0 && number <= transactions.len() => number - 1,
        _ => {
            println!("Invalid transaction number.");
            return;
        }
    };

    let removed = transactions.remove(index);

    match save_transactions(transactions, "transactions.csv") {
        Ok(()) => println!("Deleted '{}' and saved your changes.", removed.description),
        Err(error) => println!("Transaction deleted, but saving failed: {}", error),
    }
}
