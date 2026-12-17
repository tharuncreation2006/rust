trait Account {
    fn deposit(&mut self, amount: f64) -> Result<(), String>;
    fn withdraw(&mut self, amount: f64) -> Result<(), String>;
    fn balance(&self) -> f64;
}

struct BankAccount {
    account_number: u32,
    holder_name: String,
    balance: f64,
}

impl BankAccount {
    fn new(account_number: u32, holder_name: &str, initial_balance: f64) -> Self {
        Self {
            account_number,
            holder_name: holder_name.to_string(),
            balance: initial_balance,
        }
    }
}

impl Account for BankAccount {
    fn deposit(&mut self, amount: f64) -> Result<(), String> {
        if amount <= 0.0 {
            return Err("Deposit amount must be greater than zero.".to_string());
        }

        self.balance += amount;
        Ok(())
    }

    fn withdraw(&mut self, amount: f64) -> Result<(), String> {
        if amount <= 0.0 {
            return Err("Withdrawal amount must be greater than zero.".to_string());
        }

        if amount > self.balance {
            return Err("Insufficient balance.".to_string());
        }

        self.balance -= amount;
        Ok(())
    }

    fn balance(&self) -> f64 {
        self.balance
    }
}

fn main() {
    let mut account1 = BankAccount::new(1001, "Arun", 1_000.0);
    let mut account2 = BankAccount::new(1002, "Kumar", 500.0);

    match account1.deposit(500.0) {
        Ok(()) => println!("Deposit successful for {}.", account1.holder_name),
        Err(error) => println!("Deposit failed: {}", error),
    }

    match account2.withdraw(700.0) {
        Ok(()) => println!("Withdrawal successful for {}.", account2.holder_name),
        Err(error) => println!("Withdrawal failed: {}", error),
    }

    println!(
        "Account {} ({}): balance = {:.2}",
        account1.account_number,
        account1.holder_name,
        account1.balance()
    );

    println!(
        "Account {} ({}): balance = {:.2}",
        account2.account_number,
        account2.holder_name,
        account2.balance()
    );
}
