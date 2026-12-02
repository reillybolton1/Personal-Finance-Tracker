
use crate::transaction::{Transaction, TransactionType};

pub fn calculate_balance(transactions: &[Transaction]) -> f64 {
    let mut balance = 0.0;

    for transaction in transactions {
        match transaction.transaction_type {
            TransactionType::Income => {
                balance += transaction.amount;
            }
            TransactionType::Expense => {
                balance -= transaction.amount;
            }
        }
    }

    balance
}
