#[derive(Debug, Clone)]
pub struct Utxo {
    pub txid: String,
    pub vout: u32,
    pub amount: u64,
    pub confirmations: u32,
}

impl Utxo {
    pub fn new(txid: impl Into<String>, vout: u32, amount: u64, confirmations: u32) -> Self {
        Self { txid: txid.into(), vout, amount, confirmations }
    }

    pub fn outpoint(&self) -> String {
        format!("{}:{}", self.txid, self.vout)
    }

    pub fn is_confirmed(&self) -> bool {
        self.confirmations > 0
    }
}
