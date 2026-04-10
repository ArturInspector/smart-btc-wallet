mod utxo;
mod fee;
mod fee_estimator;
mod policy;
mod tx_plan;
mod selection;
mod wallet;
mod chain;

use std::io::{self, Write as IoWrite};
use std::env;
use utxo::Utxo;
use wallet::Wallet;
use policy::{WalletPolicy, SelectionStrategy, ChangeStrategy};
use fee_estimator::{estimate_by_blocks, describe_target};

fn main() {
    let mut wallet = Wallet::new(WalletPolicy::default());

    let args: Vec<String> = env::args().collect();
    if let Some(address) = args.get(1) {
        cmd_load_address(&mut wallet, address);
    } else {
        load_mock(&mut wallet);
    }

    loop {
        print_header(&wallet);
        let choice = prompt("Выбор: ");

        match choice.trim() {
            "1" => cmd_show(&wallet),
            "2" => cmd_pay(&mut wallet),
            "3" => cmd_consolidate(&mut wallet),
            "4" => cmd_fee_table(),
            "5" => cmd_set_policy(&mut wallet),
            "6" => {
                let addr = prompt("  Bitcoin адрес: ");
                cmd_load_address(&mut wallet, addr.trim());
            }
            "q" => break,
            _   => println!("  Неизвестная команда\n"),
        }
    }
}

fn load_mock(wallet: &mut Wallet) {
    wallet.add_utxo(Utxo::new("aaaa", 0,       500,  6));
    wallet.add_utxo(Utxo::new("bbbb", 0,     2_000,  3));
    wallet.add_utxo(Utxo::new("cccc", 0,     5_500,  1));
    wallet.add_utxo(Utxo::new("dddd", 0,    50_000, 10));
    wallet.add_utxo(Utxo::new("eeee", 0,   150_000,  5));
    wallet.add_utxo(Utxo::new("ffff", 0, 1_000_000, 20));
    wallet.add_utxo(Utxo::new("gggg", 0, 2_500_000, 50));
    wallet.add_utxo(Utxo::new("hhhh", 0,     8_900,  0));
}

fn cmd_load_address(wallet: &mut Wallet, address: &str) {
    print!("  Загружаем UTXO для {}... ", address);
    io::stdout().flush().unwrap();

    match chain::fetch_utxos(address) {
        Ok(utxos) => {
            let count = utxos.len();
            wallet.utxos.clear();
            for u in utxos {
                wallet.add_utxo(u);
            }
            println!("загружено {} UTXO", count);
        }
        Err(e) => {
            println!("ошибка: {}", e);
            println!("  Используем mock данные.");
            if wallet.utxos.is_empty() {
                load_mock(wallet);
            }
        }
    }
    println!();
}

fn print_header(wallet: &Wallet) {
    println!("\n╔══════════════════════════════════════╗");
    println!("║          UTXO Wallet CLI             ║");
    println!("╚══════════════════════════════════════╝");
    println!(
        "  Баланс: {} sat  |  Unconfirmed: {} sat",
        wallet.balance(),
        wallet.unconfirmed_balance()
    );
    println!(
        "  Policy: {:?}  |  {} блок(ов) → {} sat/vb",
        wallet.policy.selection,
        wallet.policy.target_blocks,
        wallet.policy.fee_rate()
    );
    println!();
    println!("  [1] Показать UTXO");
    println!("  [2] Отправить (coin selection)");
    println!("  [3] Consolidate мелкие UTXO");
    println!("  [4] Таблица комиссий");
    println!("  [5] Настроить policy");
    println!("  [6] Загрузить адрес с mempool.space");
    println!("  [q] Выход");
    println!();
}

fn cmd_show(wallet: &Wallet) {
    println!();
    wallet.print_utxos();
    println!();
}

fn cmd_pay(wallet: &mut Wallet) {
    println!();
    let amount_str = prompt("  Сумма (sat): ");
    let target: u64 = match amount_str.trim().parse() {
        Ok(v) => v,
        Err(_) => { println!("  Неверный формат\n"); return; }
    };

    println!("\n  Скорость подтверждения:");
    println!("    [1] 1 блок   — {}", describe_target(1));
    println!("    [3] 3 блока  — {}", describe_target(3));
    println!("    [6] 6 блоков — {}", describe_target(6));
    println!("    [d] 1 день   — {}", describe_target(144));

    let blocks: u32 = match prompt("  Выбор: ").trim() {
        "1" => 1,
        "3" => 3,
        "6" => 6,
        "d" => 144,
        _   => 6,
    };
    wallet.policy.target_blocks = blocks;

    println!("\n  Стратегия выбора:");
    println!("    [e] Economy    — минимум fee (largest-first)");
    println!("    [p] Privacy    — случайный выбор UTXO");
    println!("    [x] ExactMatch — без сдачи (knapsack)");

    wallet.policy.selection = match prompt("  Выбор: ").trim() {
        "p" => SelectionStrategy::Privacy,
        "x" => SelectionStrategy::ExactMatch,
        _   => SelectionStrategy::Economy,
    };

    println!("\n  Правило сдачи:");
    println!("    [n] Normal   — сдача если > {} sat", wallet.policy.dust_threshold);
    println!("    [b] BurnDust — всё остаточное идёт в fee");

    wallet.policy.change = match prompt("  Выбор: ").trim() {
        "b" => ChangeStrategy::BurnDust,
        _   => ChangeStrategy::Normal,
    };

    println!();
    match wallet.select_coins(target) {
        Some(plan) => {
            println!("  === Transaction Plan ===");
            plan.print();

            let confirm = prompt("\n  Применить (потратить UTXO)? [y/N]: ");
            if confirm.trim().eq_ignore_ascii_case("y") {
                wallet.spend(&plan);
                println!("  Готово. Баланс: {} sat", wallet.balance());
            }
        }
        None => println!("  Недостаточно подтверждённых средств"),
    }
    println!();
}

fn cmd_consolidate(wallet: &mut Wallet) {
    println!();
    let prev = wallet.policy.selection.clone();
    wallet.policy.selection = SelectionStrategy::Consolidate;

    match wallet.select_coins(0) {
        Some(plan) => {
            println!("  === Consolidation Plan ===");
            println!("  Объединяем {} UTXO < {} sat:", plan.inputs.len(), wallet.policy.consolidate_threshold);
            plan.print();

            let confirm = prompt("\n  Применить? [y/N]: ");
            if confirm.trim().eq_ignore_ascii_case("y") {
                wallet.spend(&plan);
                let result = plan.change_output.unwrap_or(plan.target_output);
                wallet.add_utxo(Utxo::new("consolidated", 0, result, 0));
                println!("  Новый UTXO: {} sat (unconfirmed)", result);
            }
        }
        None => println!("  Нечего консолидировать"),
    }

    wallet.policy.selection = prev;
    println!();
}

fn cmd_fee_table() {
    println!();
    println!("  {:>8}  {:>10}  {}", "Blocks", "sat/vbyte", "Описание");
    println!("  {}", "-".repeat(50));
    for &b in &[1u32, 3, 6, 12, 144] {
        println!("  {:>8}  {:>10}  {}", b, estimate_by_blocks(b), describe_target(b));
    }
    println!();
    println!("  Размер транзакции P2PKH при 10 sat/vb:");
    println!("  {:>8}  {:>12}", "Inputs", "Fee (sat)");
    println!("  {}", "-".repeat(24));
    for &n in &[1usize, 2, 3, 5, 10] {
        println!("  {:>8}  {:>12}", n, fee::estimate_fee(n, 2, 10));
    }
    println!();
}

fn cmd_set_policy(wallet: &mut Wallet) {
    println!();
    let d = prompt(&format!("  Dust threshold [{}]: ", wallet.policy.dust_threshold));
    if let Ok(v) = d.trim().parse::<u64>() {
        wallet.policy.dust_threshold = v;
    }
    let c = prompt(&format!("  Consolidate threshold [{}]: ", wallet.policy.consolidate_threshold));
    if let Ok(v) = c.trim().parse::<u64>() {
        wallet.policy.consolidate_threshold = v;
    }
    println!();
}

fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    buf
}
