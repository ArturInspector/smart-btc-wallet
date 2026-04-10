use crate::utxo::Utxo;
use crate::policy::SelectionStrategy;

#[derive(Debug)]
pub struct TransactionPlan {
    pub inputs: Vec<Utxo>,
    pub target_output: u64,
    pub change_output: Option<u64>,
    pub fee: u64,
    pub fee_rate: u64,
    pub strategy: SelectionStrategy,
}

impl TransactionPlan {
    #[allow(dead_code)]
    pub fn total_input(&self) -> u64 {
        self.inputs.iter().map(|u| u.amount).sum()
    }

    pub fn print(&self) {
        println!("  Inputs ({}):", self.inputs.len());
        for u in &self.inputs {
            println!("    {} → {} sat", u.outpoint(), u.amount);
        }
        println!("  Target output:  {} sat", self.target_output);
        match self.change_output {
            Some(c) => println!("  Change output:  {} sat", c),
            None    => println!("  Change output:  none (burned to fee или dust)"),
        }
        println!("  Fee:            {} sat  ({} sat/vbyte)", self.fee, self.fee_rate);
        println!("  Strategy:       {:?}", self.strategy);
    }
}
