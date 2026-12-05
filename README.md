# Personal-Finance-Tracker
# PocketLedger

A command-line personal finance tracker built with Rust.

## Overview

Pocket Ledger is a simple personal finance management tool designed to help users track their income and expenses directly from the terminal. It provides an organized way to track expenses, monitor spending, and calculate overall balance. 

The goal of PocketLedger is to make personal financial tracking straightforward and accessible. Users can add income and expense transactions, organize them by category, view financial summaries, and save their information locally using CSV files. By keeping track of where money comes from and where it goes, PocketLedger helps users better understand their spending habits and manage their personal finances.

## Features

- **Add Transactions:** Record income and expenses with a description, amount, and category.
- **Input Validation:** Prevent invalid transactions, including negative or zero amounts and missing descriptions or categories.
- **View Transactions:** Display all recorded transactions, including their descriptions, amounts, categories, and types.
- **Delete Transactions:** Remove transactions that were entered incorrectly or are no longer needed.
- **Financial Summary:** Calculate total income, total expenses, and current balance.
- **Spending by Category:** View expense totals organized by category.
- **CSV Storage:** Save transactions to a CSV file and load previously saved transactions.
- **Automatic Saving and Loading:** Load existing transactions when the application starts and save changes when transactions are added or deleted.

## Technologies Used

- **Rust:** Main programming language.
- **Cargo:** Rust package manager and build system.
- **CSV:** Used to store and retrieve transaction data.
- **Git and GitHub:** Version control and project hosting.

## Installation

### Prerequisites

Before installing PocketLedger, make sure you have:

- A computer with a terminal or command-line interface.
- Rust and Cargo installed.
- Git installed.

You can check whether Rust and Cargo are installed by running:

```bash
rustc --version
cargo --version
```

If Rust is not installed, follow the instructions at https://www.rust-lang.org/tools/install.

### Download the Project

1. Clone the GitHub repository:

```bash
git clone <YOUR_GITHUB_REPOSITORY_URL>
```

2. Navigate into the project directory:

```bash
cd personal-finance-tracker
```

3. Build the application:

```bash
cargo build
```

Cargo automatically downloads and installs the dependencies listed in `Cargo.toml`.

## Usage

### Running PocketLedger

Start the application by running:

```bash
cargo run
```

PocketLedger will attempt to load previously saved transactions from `transactions.csv`. If no saved file exists, the application starts with an empty transaction list.

The main menu will look similar to this:

```text
Welcome to PocketLedger!

------------------------
What would you like to do?
1. Add a transaction
2. View all transactions
3. View financial summary
4. Save transactions
5. Load transactions
6. Exit
7. Delete a transaction
Enter your choice:
```

### Menu Options

| Option | Function |
|---|---|
| 1 | Add a new income or expense transaction |
| 2 | View all recorded transactions |
| 3 | View total income, expenses, balance, and spending by category |
| 4 | Manually save transactions to the CSV file |
| 5 | Manually load transactions from the CSV file |
| 6 | Exit the application |
| 7 | Delete an existing transaction |

### Example 1: Adding an Expense

Select option `1` and enter the transaction information:

```text
Add a Transaction
Description: Groceries
Amount: 85.50
Category: Food
1. Income
2. Expense
Transaction type: 2

Transaction added and saved successfully!
```

This records an $85.50 expense under the Food category.

### Example 2: Viewing a Financial Summary

Select option `3` to view your financial totals.

For example, if your transactions include $2,300 in income and $120 in expenses, the output will look like:

```text
Financial Summary
------------------------
Total transactions: 4
Total income: $2300.00
Total expenses: $120.00
Current balance: $2180.00

Spending by category:
Food: $75.00
Transportation: $45.00
```

The balance is calculated by subtracting total expenses from total income.

### Example 3: Deleting a Transaction

Select option `7` to remove a transaction.

PocketLedger displays your transactions and asks which transaction number you want to delete.

For example:

```text
Enter the number of the transaction to delete: 2

Deleted 'Groceries' and saved your changes.
```

The transaction is removed from the list and the updated information is saved to the CSV file.

## Data Storage

PocketLedger uses a local file named `transactions.csv` to store transaction information.

The CSV file contains the following fields:

- Description
- Amount
- Category
- Transaction Type

Transactions are automatically loaded when the program starts. Adding or deleting a transaction automatically saves the updated information.

The application also provides manual save and load options through its menu.

The generated CSV file is kept locally and is excluded from version control through `.gitignore`.

## Running Tests

PocketLedger includes unit tests for transaction validation, financial calculations, category summaries, and CSV storage.

To run the test suite, use:

```bash
cargo test
```

To format the Rust code, use:

```bash
cargo fmt
```

The project currently includes 13 unit tests covering its core functionality.

## Known Limitations and Future Improvements

PocketLedger currently provides basic personal finance tracking through a CLI. Future improvements include:

- Adding transaction dates.
- Editing existing transactions.
- Generating monthly financial reports.
- Filtering transactions by category.
- Exporting more detailed financial reports.
- Improving error handling for missing or corrupted CSV files.

## Project Purpose

This project was developed as a Rust programming project to demonstrate practical coding proficiency that was learned over the semester. It focuses on developing a useful personal finance tool while building on coding skills learned through this class.

