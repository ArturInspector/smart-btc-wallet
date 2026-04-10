use crate::fee_estimator;

#[derive(Debug, Clone, PartialEq)]
pub enum SelectionStrategy {
    Economy,
    Privacy,
    ExactMatch,
    Consolidate,
}

#[derive(Debug, Clone)]
pub enum ChangeStrategy {
    Normal,
    BurnDust,
}

#[derive(Debug, Clone)]
pub struct WalletPolicy {
    pub target_blocks: u32,
    pub selection: SelectionStrategy,
    pub change: ChangeStrategy,
    pub dust_threshold: u64,
    pub consolidate_threshold: u64,
}

impl WalletPolicy {
    pub fn fee_rate(&self) -> u64 {
        fee_estimator::estimate_by_blocks(self.target_blocks)
    }
}

impl Default for WalletPolicy {
    fn default() -> Self {
        Self {
            target_blocks: 6,
            selection: SelectionStrategy::Economy,
            change: ChangeStrategy::Normal,
            dust_threshold: 546,
            consolidate_threshold: 10_000,
        }
    }
}
