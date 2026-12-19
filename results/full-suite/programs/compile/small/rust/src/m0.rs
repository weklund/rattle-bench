pub fn mix_0(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(17);
    acc = helper_0_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 1000);
    acc = helper_0_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 1001);
    acc = helper_0_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 1002);
    acc = helper_0_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 1003);
    acc = helper_0_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 1004);
    acc = helper_0_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 1005);
    acc
}

pub fn helper_0_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(0);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 0)
}

pub fn helper_0_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(1);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 1)
}

pub fn helper_0_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(2);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2)
}

pub fn helper_0_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(3);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3)
}

pub fn helper_0_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(4);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4)
}

pub fn helper_0_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(5);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5)
}
