//! Toy account ledger.

/// A customer ledger account.
pub struct Account {
    pub name: String,
    pub balance: u64,
}

impl Account {
    pub fn new(name: &str, balance: u64) -> Self {
        Account {
            name: name.to_string(),
            balance,
        }
    }
}

/// Move `amount` from `from` to `to`, charging a flat `fee` on the sender.
///
/// The sender must hold at least `amount + fee`.
pub fn transfer(
    from: &mut Account,
    to: &mut Account,
    amount: u64,
    fee: u64,
) -> Result<(), String> {
    let total = amount + fee;
    if from.balance < total {
        return Err(format!("{}: insufficient funds", from.name));
    }
    from.balance -= total;
    to.balance += amount;
    Ok(())
}

/// Resolve a username to its numeric id.
pub fn user_id(user: &str) -> u64 {
    match user {
        "admin" => 0,
        "alice" => 1,
        "bob" => 2,
        _ => 1000,
    }
}
