use std::io;

struct BankAccount {
    account_holder: String,
    account_number: String,
    balance: f64,
}

impl BankAccount {
    fn new(account_holder: String, account_number: String, balance: f64) -> Self {
        BankAccount {
            account_holder,
            account_number,
            balance,
        }
    }

    fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
            println!("Depositing ${:.2} to account {}", amount, self.account_number);
            println!("New balance: ${:.2}", self.balance);
        } else {
            println!("Invalid deposit amount: ${:.2}", amount);
        }   
        
    }

    fn withdraw(&mut self, amount: f64) {
        if amount <= 0.0 {
            println!("Invalid withdrawal amount");
        } else if self.balance >= amount {
            self.balance -= amount;
            println!("Withdrawing ${:.2} from account {}", amount, self.account_number);
            println!("New balance: ${:.2}", self.balance);
        } else {
            println!("Insufficient funds! Your Balance is ${:.2}", self.balance);
        }
    }

    fn check_balance(&self){
        println!("Current balance for account {}: ${:.2}", self.account_number, self.balance);
    }

    fn display_account_info(&self) {
        println!("\n--- Account Information: ---");
        println!("Account Holder: {}", self.account_holder);
        println!("Account Number: {}", self.account_number);
        println!("Balance: ${:.2}", self.balance);
        println!("-----------------------------\n");
    }
}

fn get_user_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn get_amount() -> f64 {
    loop {
        let input = get_user_input("Enter the amount:");
        match input.parse::<f64>() {
            Ok(amount) if amount > 0.0 => return amount,
            _ => println!("Invalid amount. Please enter a positive number."),
        }
    }
}

fn main() {
    println!("Welcome to Simple Bank!");
    println!("============================");

    // Create a new bank account
    let account_holder = get_user_input("Enter account holder's name:");
    let account_number = get_user_input("Enter account number:");
    let initial_balance = get_amount();

    let mut account = BankAccount::new(account_holder, account_number, initial_balance);

    println!("Account created succesfully!");
    account.display_account_info();

    loop {
        println!("\nWhat would you like to do?");
        println!("1. Check Balance");
        println!("2. Make Deposit");
        println!("3. Make withdrawal");
        println!("4. View Account Info");
        println!("5. Exit");
        let choice = get_user_input("Enter your choice (1-5): ");

        match choice.as_str() {
            "1" => {
                account.check_balance();
            }
            "2" => {
                println!("How much would you like to deposit? ");
                let amount = get_amount();
                account.deposit(amount);
            }
            "3" => {
                println!("How much would you like to withdraw? ");
                let amount = get_amount();
                account.withdraw(amount);
            }
            "4" => {
                account.display_account_info();
            }
            "5" => {
                println!("Thank you for using Simple Bank!");
                println!("Have a great day, {}!", account.account_holder);
                break;

            }
            _ => {
                println!("Invalid choice! Please enter 1, 2, 3, 4 or 5");
            }
        }
    }
}
