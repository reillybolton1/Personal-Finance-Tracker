///Creates 2 types of transactions, Income or Expense.
/// Limits choices to these 2 options.
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionType {
    Income,
    Expense,
}
///Creates the structure for a transaction.
/// Includes description, amount, category, and transaction type.
#[derive(Debug, Clone)]
pub struct Transaction {
    pub description: String,
    pub amount: f64,
    pub category: String,
    pub transaction_type: TransactionType,
}
///Function that creates the transaction.
///Checks that info is valid before entering.
impl Transaction {
    pub fn new(
        description: String,
        amount: f64,
        category: String,
        transaction_type: TransactionType,
    ) -> Result<Transaction, String> {
        if amount <= 0.0 {
            return Err("Amount must be greater than zero.".to_string());
        }

        if !amount.is_finite() {
            return Err("Amount must be a valid number.".to_string());
        }

        if description.trim().is_empty() {
            return Err("Description cannot be empty.".to_string());
        }

        if category.trim().is_empty() {
            return Err("Category cannot be empty.".to_string());
        }

        Ok(Transaction {
            description,
            amount,
            category,
            transaction_type,
        })
    }
}
// This module is only compiled when running `cargo test`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_income_transaction() {
        let result = Transaction::new(
            "Paycheck".to_string(),
            2000.0,
            "Salary".to_string(),
            TransactionType::Income,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_create_expense_transaction() {
        let result = Transaction::new(
            "Groceries".to_string(),
            75.0,
            "Food".to_string(),
            TransactionType::Expense,
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_reject_zero_amount() {
        let result = Transaction::new(
            "Groceries".to_string(),
            0.0,
            "Food".to_string(),
            TransactionType::Expense,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_reject_negative_amount() {
        let result = Transaction::new(
            "Groceries".to_string(),
            -50.0,
            "Food".to_string(),
            TransactionType::Expense,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_reject_empty_description() {
        let result = Transaction::new(
            "".to_string(),
            50.0,
            "Food".to_string(),
            TransactionType::Expense,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_reject_empty_category() {
        let result = Transaction::new(
            "Groceries".to_string(),
            50.0,
            "".to_string(),
            TransactionType::Expense,
        );

        assert!(result.is_err());
    }
}
