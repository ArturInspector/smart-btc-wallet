use std::process::Command;
use serde::Deserialize;
use crate::utxo::Utxo;

#[derive(Deserialize)]
struct MempoolUtxo {
    txid: String,
    vout: u32,
    value: u64,
    status: MempoolStatus,
}

#[derive(Deserialize)]
struct MempoolStatus {
    confirmed: bool,
    #[serde(default)]
    block_height: Option<u64>,
}

fn curl_get(url: &str) -> Result<String, String> {
    let out = Command::new("curl")
        .args(["-s", "-f", "--max-time", "10", url])
        .output()
        .map_err(|_| "curl не найден".to_string())?;

    if out.status.success() {
        String::from_utf8(out.stdout).map_err(|e| e.to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

pub fn fetch_utxos(address: &str) -> Result<Vec<Utxo>, String> {
    let url = format!("https://mempool.space/api/address/{}/utxo", address);
    let body = curl_get(&url)?;

    let raw: Vec<MempoolUtxo> = serde_json::from_str(&body)
        .map_err(|e| format!("Ошибка парсинга: {}", e))?;

    let tip = fetch_tip_height().unwrap_or(0);

    let utxos = raw.into_iter().map(|u| {
        let confirmations = if u.status.confirmed {
            u.status.block_height
                .map(|h| (tip.saturating_sub(h) + 1) as u32)
                .unwrap_or(1)
        } else {
            0
        };
        Utxo::new(u.txid, u.vout, u.value, confirmations)
    }).collect();

    Ok(utxos)
}

fn fetch_tip_height() -> Option<u64> {
    curl_get("https://mempool.space/api/blocks/tip/height")
        .ok()?
        .trim()
        .parse()
        .ok()
}
