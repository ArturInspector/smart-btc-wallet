# UTXO Wallet CLI

Учебный Bitcoin UTXO кошелёк с интерактивной консолью и тремя стратегиями coin selection.

![UTXO Wallet CLI](image.png)

## Запуск

```bash
# с мок-данными
cargo run

# с реальным Bitcoin адресом (данные с mempool.space)
cargo run -- bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh
```

## Что умеет

**Coin selection** — три стратегии выбора UTXO для транзакции:

| Стратегия | Алгоритм | Плюсы |
|-----------|----------|-------|
| Economy | Largest-first | Минимум fee |
| Privacy | Random shuffle | Непредсказуемый набор входов |
| ExactMatch | Branch-and-Bound | Нет выхода сдачи |

**Consolidation** — объединение мелких UTXO в один. Чистит кошелёк и снижает будущие комиссии.

**Fee policy** — `target_blocks → fee_rate`:

| Блоки | sat/vbyte | Время |
|-------|-----------|-------|
| 1 | 50 | ~10 мин |
| 3 | 20 | ~30 мин |
| 6 | 10 | ~1 час |
| 144 | 1 | ~1 день |

**Change rules** — Normal (dust threshold 546 sat) или BurnDust (остаток идёт в fee).

## Архитектура

```
target_blocks
    ↓
FeePolicy → fee_rate (sat/vbyte)
    ↓
WalletPolicy { selection, change, dust_threshold }
    ↓
select_coins(utxos, target, &policy)
    ↓
TransactionPlan { inputs, target_output, change_output, fee }
```

```
src/
├── utxo.rs           — структура UTXO
├── fee.rs            — оценка размера транзакции (vbytes)
├── fee_estimator.rs  — target_blocks → fee_rate
├── policy.rs         — WalletPolicy, SelectionStrategy, ChangeStrategy
├── selection.rs      — алгоритмы coin selection
├── tx_plan.rs        — TransactionPlan (результат выбора)
├── wallet.rs         — Wallet, spend()
├── chain.rs          — загрузка UTXO с mempool.space
└── main.rs           — интерактивная консоль
```

## Требования

- Rust 1.75+
- `curl` (для загрузки реальных данных)
