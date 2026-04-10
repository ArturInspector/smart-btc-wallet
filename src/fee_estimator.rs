pub fn estimate_by_blocks(target_blocks: u32) -> u64 {
    match target_blocks {
        0..=1   => 50,
        2..=3   => 20,
        4..=6   => 10,
        7..=12  => 5,
        _       => 1,
    }
}

pub fn describe_target(target_blocks: u32) -> &'static str {
    match target_blocks {
        0..=1  => "~10 min  (высокий приоритет)",
        2..=3  => "~30 min  (средний)",
        4..=6  => "~1 час   (стандарт)",
        7..=12 => "~2 часа  (низкий)",
        _      => "~1 день  (минимум)",
    }
}
