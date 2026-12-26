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
/// The sender must hold at least `amount + fee`. If `amount + fee` or the
/// recipient's new balance does not fit in a `u64`, the transfer is rejected
/// and neither account changes.
pub fn transfer(
    from: &mut Account,
    to: &mut Account,
    amount: u64,
    fee: u64,
) -> Result<(), String> {
    let total = amount
        .checked_add(fee)
        .ok_or_else(|| format!("{}: amount plus fee overflows", from.name))?;
    if from.balance < total {
        return Err(format!("{}: insufficient funds", from.name));
    }
    let credited = to
        .balance
        .checked_add(amount)
        .ok_or_else(|| format!("{}: recipient balance overflows", to.name))?;
    from.balance -= total;
    to.balance = credited;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_rejects_amount_plus_fee_overflow() {
        let mut from = Account::new("alice", 100);
        let mut to = Account::new("bob", 0);
        let result = transfer(&mut from, &mut to, u64::MAX, 101);
        assert!(result.is_err());
        assert_eq!(from.balance, 100);
        assert_eq!(to.balance, 0);
    }

    #[test]
    fn transfer_rejects_recipient_balance_overflow() {
        let mut from = Account::new("alice", 100);
        let mut to = Account::new("bob", u64::MAX);
        let result = transfer(&mut from, &mut to, 1, 0);
        assert!(result.is_err());
        assert_eq!(from.balance, 100);
        assert_eq!(to.balance, u64::MAX);
    }

    #[test]
    fn transfer_moves_funds_with_fee() {
        let mut from = Account::new("alice", 100);
        let mut to = Account::new("bob", 0);
        transfer(&mut from, &mut to, 60, 5).unwrap();
        assert_eq!(from.balance, 35);
        assert_eq!(to.balance, 60);
    }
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
