pub fn mix_302(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(319);
    acc = helper_302_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6134);
    acc = helper_302_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6135);
    acc = helper_302_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6136);
    acc = helper_302_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6137);
    acc = helper_302_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6138);
    acc = helper_302_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6139);
    acc = helper_302_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6140);
    acc = helper_302_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6141);
    acc = helper_302_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6142);
    acc = helper_302_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6143);
    acc = helper_302_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6144);
    acc = helper_302_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6145);
    acc = helper_302_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6146);
    acc = helper_302_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6147);
    acc = helper_302_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6148);
    acc = helper_302_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6149);
    acc = helper_302_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6150);
    acc = helper_302_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6151);
    acc = helper_302_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6152);
    acc = helper_302_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6153);
    acc = helper_302_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6154);
    acc = helper_302_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6155);
    acc = helper_302_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6156);
    acc = helper_302_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6157);
    acc = helper_302_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6158);
    acc = helper_302_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6159);
    acc = helper_302_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6160);
    acc = helper_302_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6161);
    acc = helper_302_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6162);
    acc = helper_302_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6163);
    acc = helper_302_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6164);
    acc = helper_302_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6165);
    acc = helper_302_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6166);
    acc = helper_302_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6167);
    acc = helper_302_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6168);
    acc = helper_302_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6169);
    acc
}

pub fn helper_302_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(302);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9362)
}

pub fn helper_302_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(303);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9363)
}

pub fn helper_302_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(304);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9364)
}

pub fn helper_302_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(305);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9365)
}

pub fn helper_302_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(306);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9366)
}

pub fn helper_302_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(307);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9367)
}

pub fn helper_302_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(308);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9368)
}

pub fn helper_302_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(309);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9369)
}

pub fn helper_302_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(310);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9370)
}

pub fn helper_302_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(311);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9371)
}

pub fn helper_302_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(312);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9372)
}

pub fn helper_302_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(313);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9373)
}

pub fn helper_302_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(314);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9374)
}

pub fn helper_302_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(315);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9375)
}

pub fn helper_302_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(316);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9376)
}

pub fn helper_302_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(317);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9377)
}

pub fn helper_302_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(318);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9378)
}

pub fn helper_302_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(319);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9379)
}

pub fn helper_302_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(320);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9380)
}

pub fn helper_302_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(321);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9381)
}

pub fn helper_302_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(322);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9382)
}

pub fn helper_302_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(323);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9383)
}

pub fn helper_302_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(324);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9384)
}

pub fn helper_302_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(325);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9385)
}

pub fn helper_302_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(326);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9386)
}

pub fn helper_302_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(327);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9387)
}

pub fn helper_302_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(328);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9388)
}

pub fn helper_302_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(329);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9389)
}

pub fn helper_302_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(330);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9390)
}

pub fn helper_302_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(331);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9391)
}

pub fn helper_302_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(332);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9392)
}

pub fn helper_302_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(333);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9393)
}

pub fn helper_302_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(334);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9394)
}

pub fn helper_302_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(335);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9395)
}

pub fn helper_302_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(336);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9396)
}

pub fn helper_302_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(337);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9397)
}
