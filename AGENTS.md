
# PocketLedger - Project Instructions

## Project Overview
PocketLedger is a command-line personal finance tracker built with Rust. It allows users to record income and expenses, view transactions, calculate financial summaries, and store transaction data in a CSV file.

## Technology
- Rust
- Cargo
- CSV crate for data storage
- Git and GitHub
- GitHub Actions for continuous integration (CI)

## Project Structure
- `src/main.rs`: Main application and interactive menu.
- `src/transaction.rs`: Transaction data structure and validation.
- `src/summary.rs`: Financial calculations and summaries.
- `src/storage.rs`: CSV saving and loading.
- `Cargo.toml`: Project dependencies and configuration.
- `.github/workflows/ci.yml`: GitHub Actions CI workflow.
- `README.md`: Project overview and usage instructions.
- `AGENTS.md`: Instructions for AI coding agents.
- `AI_USAGE.md`: Documentation of AI assistance used during development.

## General Development Guidelines
- Keep code organized into separate modules.
- Use meaningful function and variable names.
- Validate transaction information before adding it.
- Handle invalid user input without crashing.
- Follow standard Rust coding conventions.
- Keep changes focused on the task being requested.
- Read existing code before making modifications.
- Explain major proposed changes before implementing them.
- Avoid rewriting entire files when a smaller change will work.
- Do not add new dependencies without explaining why they are needed.
- Preserve the existing project structure unless a change is necessary.

## AI Agent Guidelines

AI coding agents should follow these instructions when working on PocketLedger:

- Do not make unnecessary changes to existing functionality.
- Do not remove working features to simplify the code.
- Do not assume permission to redesign or restructure the application.
- Explain significant changes and their purpose.
- Ask for clarification before making changes that could significantly affect existing functionality.
- Do not fabricate test results or claim that unverified changes work.

## Areas Requiring Extra Care

### `src/transaction.rs`
- Do not remove or weaken transaction validation.
- Transactions must have a positive, finite amount.
- Descriptions and categories must not be blank.

### `src/summary.rs`
- Preserve existing income calculations.
- Preserve existing expense calculations.
- Preserve balance calculations.
- Preserve expense totals grouped by category.
- Ensure financial calculations remain accurate.

### `src/storage.rs`
- Maintain CSV saving and loading functionality.
- Preserve compatibility with previously saved transaction data.
- Do not change the CSV format without explaining the impact.

### `src/main.rs`
- Preserve all existing menu options.
- Maintain automatic loading of saved transactions when the application starts.
- Maintain automatic saving when transactions are added or deleted.
- Preserve transaction deletion functionality.
- Do not remove existing functionality without permission.

### `.github/workflows/ci.yml`
- Do not disable or remove automated build and test steps.
- Preserve the workflow that runs on pushes and pull requests to `main`.
- Ensure changes do not prevent GitHub Actions from running successfully.

### `.gitignore`
- Do not remove existing ignored files without explaining why.
- Avoid committing generated transaction data or temporary test files.

## Testing Requirements
- Run `cargo fmt` after making Rust code changes.
- Run `cargo test` to verify that existing tests pass.
- Add or update unit tests when introducing new functionality.
- Do not remove existing tests simply to make the test suite pass.
- Fix errors introduced by code changes before considering the task complete.

## Git and GitHub Guidelines
- Do not commit or push changes without the user's permission.
- Do not overwrite existing Git history.
- Do not force-push to the repository.
- Use clear and descriptive commit messages when authorized to commit.
- Keep the GitHub repository and local project synchronized.

## Project Goals
PocketLedger should remain a simple, reliable, beginner-friendly personal finance tracker.

Future improvements should prioritize:
- Code readability.
- Accurate financial calculations.
- Reliable transaction storage.
- Input validation.
- Automated testing.
- Maintainability.

Avoid adding unnecessary complexity or features that do not support the project's core purpose.
