// matched compile program small
mod leaf;
mod m0;
mod m1;

fn checksum() -> u64 {
    let mut acc = leaf::tweak(leaf::SEED);
    acc = m0::mix_0(acc);
    acc = acc.wrapping_add(m0::helper_0_0(acc));
    acc = m1::mix_1(acc);
    acc = acc.wrapping_add(m1::helper_1_0(acc));
    acc
}

fn main() {
    println!("{}", checksum());
}
