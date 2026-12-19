pub fn mix_1(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(18);
    acc = helper_1_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1017);
    acc = helper_1_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1018);
    acc = helper_1_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1019);
    acc = helper_1_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1020);
    acc = helper_1_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1021);
    acc = helper_1_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1022);
    acc
}

pub fn helper_1_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(1);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 31)
}

pub fn helper_1_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(2);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 32)
}

pub fn helper_1_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(3);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 33)
}

pub fn helper_1_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(4);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 34)
}

pub fn helper_1_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(5);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 35)
}

pub fn helper_1_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(6);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 36)
}
