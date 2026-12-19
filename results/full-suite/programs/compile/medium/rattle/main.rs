// matched compile program medium
mod leaf;
mod m0;
mod m1;
mod m2;
mod m3;
mod m4;
mod m5;
mod m6;
mod m7;
mod m8;
mod m9;

fn checksum() -> u64 {
    let mut acc = leaf::tweak(leaf::SEED);
    acc = m0::mix_0(acc);
    acc = acc.wrapping_add(m0::helper_0_0(acc));
    acc = m1::mix_1(acc);
    acc = acc.wrapping_add(m1::helper_1_0(acc));
    acc = m2::mix_2(acc);
    acc = acc.wrapping_add(m2::helper_2_0(acc));
    acc = m3::mix_3(acc);
    acc = acc.wrapping_add(m3::helper_3_0(acc));
    acc = m4::mix_4(acc);
    acc = acc.wrapping_add(m4::helper_4_0(acc));
    acc = m5::mix_5(acc);
    acc = acc.wrapping_add(m5::helper_5_0(acc));
    acc = m6::mix_6(acc);
    acc = acc.wrapping_add(m6::helper_6_0(acc));
    acc = m7::mix_7(acc);
    acc = acc.wrapping_add(m7::helper_7_0(acc));
    acc = m8::mix_8(acc);
    acc = acc.wrapping_add(m8::helper_8_0(acc));
    acc = m9::mix_9(acc);
    acc = acc.wrapping_add(m9::helper_9_0(acc));
    acc
}

fn main() {
    println!("{}", checksum());
}
