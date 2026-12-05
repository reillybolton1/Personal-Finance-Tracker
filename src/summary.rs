//! Calculations for the financial summary: total income, total expenses,
//! overall balance, and spending broken down by category.
//!
//! These functions only read the transaction list; they never modify it.

use crate::transaction::{Transaction, TransactionType};
use std::collections::HashMap;
/// Returns the current balance: total income minus total expenses.
/// A negative result means more has been spent than earned.
pub fn calculate_balance(transactions: &[Transaction]) -> f64 {
    calculate_income(transactions) - calculate_expenses(transactions)
}
/// Adds up the amounts of all income transactions.
pub fn calculate_income(transactions: &[Transaction]) -> f64 {
    let mut total = 0.0;

    for transaction in transactions {
        if transaction.transaction_type == TransactionType::Income {
            total += transaction.amount;
        }
    }

    total
}
/// Adds up the amounts of all expense transactions.
pub fn calculate_expenses(transactions: &[Transaction]) -> f64 {
    let mut total = 0.0;

    for transaction in transactions {
        if transaction.transaction_type == TransactionType::Expense {
            total += transaction.amount;
        }
    }

    total
}
/// Returns the total spent in each category, e.g. {"Food": 75.0, "Gas": 45.0}.
/// Income transactions are ignored. Note that a HashMap has no guaranteed
/// order, so categories may print in a different order each run.
pub fn expenses_by_category(transactions: &[Transaction]) -> HashMap<String, f64> {
    let mut totals = HashMap::new();

    for transaction in transactions {
        if transaction.transaction_type == TransactionType::Expense {
            let category = transaction.category.clone();

            let total = totals.entry(category).or_insert(0.0);
            *total += transaction.amount;
        }
    }

    totals
}
// This module is only compiled when running `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::transaction::Transaction;

    fn sample_transactions() -> Vec<Transaction> {
        vec![
            Transaction::new(
                "Paycheck".to_string(),
                2000.0,
                "Salary".to_string(),
                TransactionType::Income,
            )
            .unwrap(),
            Transaction::new(
                "Freelance".to_string(),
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
        ]
    }

    #[test]
    fn test_calculate_income() {
        let transactions = sample_transactions();
        assert_eq!(calculate_income(&transactions), 2300.0);
    }

    #[test]
    fn test_calculate_expenses() {
        let transactions = sample_transactions();
        assert_eq!(calculate_expenses(&transactions), 120.0);
    }

    #[test]
    fn test_calculate_balance() {
        let transactions = sample_transactions();
        assert_eq!(calculate_balance(&transactions), 2180.0);
    }

    #[test]
    fn test_empty_transactions() {
        let transactions: Vec<Transaction> = vec![];
        assert_eq!(calculate_balance(&transactions), 0.0);
    }
    #[test]
    fn test_expenses_by_category() {
        let transactions = sample_transactions();
        let totals = expenses_by_category(&transactions);

        assert_eq!(totals.get("Food"), Some(&75.0));
        assert_eq!(totals.get("Transportation"), Some(&45.0));
        assert_eq!(totals.len(), 2);
    }
}
