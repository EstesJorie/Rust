struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn withdraw(&mut self, amount: f64){
        println!("Withdrawing ${} from {}'s account", amount, self.owner);
        self.balance -= amount;
        println!("New balance: ${}", self.balance);
    }

    fn check_balance(&self) {
        println!("{}'s account balance: ${}", self.owner, self.balance);
    }
}

fn main() {
    let mut account = BankAccount {
        owner: "Alice".to_string(),
        balance: 1055.55,
    };

    // immutable borrow to check bal
    account.check_balance();

    // mutable borrow to withdraw money
    account.withdraw(50.41);

    account.check_balance();
}
