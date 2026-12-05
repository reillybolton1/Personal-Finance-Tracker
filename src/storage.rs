use crate::transaction::{Transaction, TransactionType};
use std::error::Error;
use std::fs::File;

pub fn save_transactions(
    transactions: &[Transaction],
    filename: &str,
) -> Result<(), Box<dyn Error>> {
    let file = File::create(filename)?;
    let mut writer = csv::Writer::from_writer(file);

    writer.write_record(["description", "amount", "category", "transaction_type"])?;

    for transaction in transactions {
        let transaction_type = match transaction.transaction_type {
            TransactionType::Income => "Income",
            TransactionType::Expense => "Expense",
        };

        writer.write_record([
            transaction.description.as_str(),
            &transaction.amount.to_string(),
            transaction.category.as_str(),
            transaction_type,
        ])?;
    }

    writer.flush()?;
    Ok(())
}

pub fn load_transactions(filename: &str) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let file = File::open(filename)?;
    let mut reader = csv::Reader::from_reader(file);

    let mut transactions = Vec::new();

    for result in reader.records() {
        let record = result?;

        let description = record[0].to_string();
        let amount: f64 = record[1].parse()?;
        let category = record[2].to_string();

        let transaction_type = match &record[3] {
            "Income" => TransactionType::Income,
            "Expense" => TransactionType::Expense,
            _ => return Err("Invalid transaction type".into()),
        };

        let transaction = Transaction::new(description, amount, category, transaction_type)?;

        transactions.push(transaction);
    }

    Ok(transactions)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_save_and_load_transactions() {
        let filename = "test_transactions.csv";

        let transactions = vec![
            Transaction::new(
                "Paycheck".to_string(),
                2000.0,
                "Salary".to_string(),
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
        ];

        save_transactions(&transactions, filename).unwrap();

        let loaded = load_transactions(filename).unwrap();

        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].description, "Paycheck");
        assert_eq!(loaded[0].amount, 2000.0);
        assert_eq!(loaded[1].description, "Groceries");
        assert_eq!(loaded[1].amount, 75.0);

        fs::remove_file(filename).unwrap();
    }

    #[test]
    fn test_load_missing_file() {
        let result = load_transactions("file_that_does_not_exist.csv");

        assert!(result.is_err());
    }
}
