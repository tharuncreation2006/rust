trait Account {
    fn deposit(&mut self, amount: f64) -> Result<(), &'static str>;
    fn withdraw(&mut self, amount: f64) -> Result<(), &'static str>;
    fn balance(&mut self) -> f64;
}

struct BankAccount {
    account_number: u64,
    holder_name: String,
    balance: f64,
}

impl Account for BankAccount {
    fn deposit(&mut self, amount: f64) -> Result<(), &'static str> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("Deposit amount must be greater than zero.");
        }

        self.balance += amount;
        Ok(())
    }

    fn withdraw(&mut self, amount: f64) -> Result<(), &'static str> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("Withdrawal amount must be greater than zero.");
        }

        if amount > self.balance {
            return Err("Insufficient funds.");
        }

        self.balance -= amount;
        Ok(())
    }

    fn balance(&mut self) -> f64 {
        self.balance
    }
}

fn main() {
    let mut account1 = BankAccount {
        account_number: 1001,
        holder_name: String::from("Arun"),
        balance: 1_000.0,
    };

    let mut account2 = BankAccount {
        account_number: 1002,
        holder_name: String::from("Priya"),
        balance: 2_000.0,
    };

    println!("--- Banking System ---");

    match account1.deposit(500.0) {
        Ok(()) => println!("Deposit of 500.00 successful for {}.", account1.holder_name),
        Err(error) => println!("Deposit failed: {error}"),
    }

    match account2.withdraw(300.0) {
        Ok(()) => println!("Withdrawal of 300.00 successful for {}.", account2.holder_name),
        Err(error) => println!("Withdrawal failed: {error}"),
    }

    println!("\n--- Account Balances ---");
    println!(
        "Account {} ({}) balance: {:.2}",
        account1.account_number,
        account1.holder_name,
        account1.balance()
    );
    println!(
        "Account {} ({}) balance: {:.2}",
        account2.account_number,
        account2.holder_name,
        account2.balance()
    );
}
