use crate::utxo::Utxo;
use crate::policy::{WalletPolicy, SelectionStrategy, ChangeStrategy};
use crate::tx_plan::TransactionPlan;

pub fn select_coins(utxos: &[Utxo], target: u64, policy: &WalletPolicy) -> Option<TransactionPlan> {
    let fee_rate = policy.fee_rate();

    let selected_indices = match &policy.selection {
        SelectionStrategy::Economy    => largest_first(utxos, target, fee_rate, 2),
        SelectionStrategy::Privacy    => {
            let mut rng = rand::thread_rng();
            random(utxos, target, fee_rate, &mut rng)
        }
        SelectionStrategy::ExactMatch => knapsack(utxos, target, fee_rate),
        SelectionStrategy::Consolidate => consolidate(utxos, policy.consolidate_threshold),
    }?;

    let inputs: Vec<Utxo> = selected_indices.iter().map(|&i| utxos[i].clone()).collect();
    let total_input: u64 = inputs.iter().map(|u| u.amount).sum();
    let fee = crate::fee::estimate_fee(inputs.len(), 2, fee_rate);
    let remainder = total_input.saturating_sub(target + fee);

    let (change_output, actual_fee) = match &policy.change {
        ChangeStrategy::Normal => {
            if remainder > policy.dust_threshold {
                (Some(remainder), fee)
            } else {
                (None, fee + remainder)
            }
        }
        ChangeStrategy::BurnDust => (None, fee + remainder),
    };

    Some(TransactionPlan {
        inputs,
        target_output: target,
        change_output,
        fee: actual_fee,
        fee_rate,
        strategy: policy.selection.clone(),
    })
}

fn largest_first(utxos: &[Utxo], target: u64, fee_rate: u64, outputs: usize) -> Option<Vec<usize>> {
    let mut indexed: Vec<(usize, u64)> = utxos
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_confirmed())
        .map(|(i, u)| (i, u.amount))
        .collect();
    indexed.sort_by(|a, b| b.1.cmp(&a.1));

    let mut selected = Vec::new();
    let mut total = 0u64;

    for (idx, amount) in &indexed {
        selected.push(*idx);
        total += amount;
        let fee = crate::fee::estimate_fee(selected.len(), outputs, fee_rate);
        if total >= target + fee {
            return Some(selected);
        }
    }
    None
}

fn random(utxos: &[Utxo], target: u64, fee_rate: u64, rng: &mut impl rand::Rng) -> Option<Vec<usize>> {
    use rand::seq::SliceRandom;

    let mut candidates: Vec<usize> = utxos
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_confirmed())
        .map(|(i, _)| i)
        .collect();
    candidates.shuffle(rng);

    let mut selected = Vec::new();
    let mut total = 0u64;

    for idx in candidates {
        selected.push(idx);
        total += utxos[idx].amount;
        let fee = crate::fee::estimate_fee(selected.len(), 2, fee_rate);
        if total >= target + fee {
            return Some(selected);
        }
    }
    None
}

fn knapsack(utxos: &[Utxo], target: u64, fee_rate: u64) -> Option<Vec<usize>> {
    let confirmed: Vec<(usize, u64)> = utxos
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_confirmed())
        .map(|(i, u)| (i, u.amount))
        .collect();

    let fee_no_change = crate::fee::estimate_fee(confirmed.len().min(20), 1, fee_rate);
    let exact_target = target + fee_no_change;

    if let Some(sel) = bnb(&confirmed, exact_target, 0, 0, &mut Vec::new(), 0) {
        return Some(sel);
    }

    largest_first(utxos, target, fee_rate, 2)
}

fn consolidate(utxos: &[Utxo], threshold: u64) -> Option<Vec<usize>> {
    let small: Vec<usize> = utxos
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_confirmed() && u.amount < threshold)
        .map(|(i, _)| i)
        .collect();

    if small.len() < 2 { None } else { Some(small) }
}

fn bnb(
    candidates: &[(usize, u64)],
    target: u64,
    pos: usize,
    sum: u64,
    sel: &mut Vec<usize>,
    depth: usize,
) -> Option<Vec<usize>> {
    if sum == target { return Some(sel.clone()); }
    if depth > 20 || pos >= candidates.len() || sum > target { return None; }

    let (idx, amount) = candidates[pos];
    sel.push(idx);
    if let Some(r) = bnb(candidates, target, pos + 1, sum + amount, sel, depth + 1) {
        return Some(r);
    }
    sel.pop();
    bnb(candidates, target, pos + 1, sum, sel, depth + 1)
}
