pub const SEED: u64 = 0x1234_5678_9ABC_DEF0;

pub fn tweak(x: u64) -> u64 {
    x.wrapping_add(SEED)
}
