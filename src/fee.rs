const OVERHEAD_VBYTES: u64 = 10;
const INPUT_VBYTES: u64 = 148;
const OUTPUT_VBYTES: u64 = 34;

pub fn estimate_fee(inputs: usize, outputs: usize, fee_rate: u64) -> u64 {
    let vbytes = OVERHEAD_VBYTES + INPUT_VBYTES * inputs as u64 + OUTPUT_VBYTES * outputs as u64;
    vbytes * fee_rate
}

#[allow(dead_code)]
pub fn required_amount(target: u64, inputs: usize, outputs: usize, fee_rate: u64) -> u64 {
    target + estimate_fee(inputs, outputs, fee_rate)
}
