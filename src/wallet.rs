use crate::utxo::Utxo;
use crate::policy::WalletPolicy;
use crate::tx_plan::TransactionPlan;
use crate::selection::select_coins;

pub struct Wallet {
    pub utxos: Vec<Utxo>,
    pub policy: WalletPolicy,
}

impl Wallet {
    pub fn new(policy: WalletPolicy) -> Self {
        Self { utxos: Vec::new(), policy }
    }

    pub fn add_utxo(&mut self, utxo: Utxo) {
        self.utxos.push(utxo);
    }

    pub fn balance(&self) -> u64 {
        self.utxos.iter().filter(|u| u.is_confirmed()).map(|u| u.amount).sum()
    }

    pub fn unconfirmed_balance(&self) -> u64 {
        self.utxos.iter().filter(|u| !u.is_confirmed()).map(|u| u.amount).sum()
    }

    pub fn select_coins(&self, target: u64) -> Option<TransactionPlan> {
        select_coins(&self.utxos, target, &self.policy)
    }

    pub fn spend(&mut self, plan: &TransactionPlan) {
        let outpoints: Vec<String> = plan.inputs.iter().map(|u| u.outpoint()).collect();
        self.utxos.retain(|u| !outpoints.contains(&u.outpoint()));
    }

    pub fn print_utxos(&self) {
        println!("{:<20} {:>6} {:>12} {:>8}", "Outpoint", "Conf", "Amount(sat)", "Tier");
        println!("{}", "-".repeat(52));
        for u in &self.utxos {
            let tier = if u.amount < 546 { "DUST" }
                else if u.amount < 10_000 { "small" }
                else if u.amount < 1_000_000 { "medium" }
                else { "large" };
            let conf_label = if u.is_confirmed() {
                format!("{}", u.confirmations)
            } else {
                "unconf".to_string()
            };
            println!(
                "{:<20} {:>6} {:>12} {:>8}",
                &u.outpoint()[..u.outpoint().len().min(20)],
                conf_label, u.amount, tier
            );
        }
    }
}
