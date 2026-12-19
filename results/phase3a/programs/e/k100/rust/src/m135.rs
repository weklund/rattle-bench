pub fn mix_135(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(152);
    acc = helper_135_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3295);
    acc = helper_135_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3296);
    acc = helper_135_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3297);
    acc = helper_135_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3298);
    acc = helper_135_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3299);
    acc = helper_135_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3300);
    acc = helper_135_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3301);
    acc = helper_135_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3302);
    acc = helper_135_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3303);
    acc = helper_135_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3304);
    acc = helper_135_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3305);
    acc = helper_135_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3306);
    acc = helper_135_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3307);
    acc = helper_135_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3308);
    acc = helper_135_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3309);
    acc = helper_135_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3310);
    acc = helper_135_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3311);
    acc = helper_135_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3312);
    acc = helper_135_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3313);
    acc = helper_135_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3314);
    acc = helper_135_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3315);
    acc = helper_135_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3316);
    acc = helper_135_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3317);
    acc = helper_135_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3318);
    acc = helper_135_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3319);
    acc = helper_135_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3320);
    acc = helper_135_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3321);
    acc = helper_135_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3322);
    acc = helper_135_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3323);
    acc = helper_135_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3324);
    acc = helper_135_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3325);
    acc = helper_135_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3326);
    acc = helper_135_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3327);
    acc = helper_135_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3328);
    acc = helper_135_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3329);
    acc = helper_135_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3330);
    acc
}

pub fn helper_135_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(135);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4185)
}

pub fn helper_135_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(136);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4186)
}

pub fn helper_135_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(137);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4187)
}

pub fn helper_135_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(138);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4188)
}

pub fn helper_135_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(139);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4189)
}

pub fn helper_135_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(140);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4190)
}

pub fn helper_135_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(141);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4191)
}

pub fn helper_135_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(142);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4192)
}

pub fn helper_135_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(143);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4193)
}

pub fn helper_135_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(144);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4194)
}

pub fn helper_135_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(145);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4195)
}

pub fn helper_135_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(146);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4196)
}

pub fn helper_135_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(147);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4197)
}

pub fn helper_135_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(148);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4198)
}

pub fn helper_135_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(149);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4199)
}

pub fn helper_135_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(150);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4200)
}

pub fn helper_135_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(151);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4201)
}

pub fn helper_135_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(152);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4202)
}

pub fn helper_135_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(153);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4203)
}

pub fn helper_135_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(154);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4204)
}

pub fn helper_135_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(155);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4205)
}

pub fn helper_135_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(156);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4206)
}

pub fn helper_135_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(157);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4207)
}

pub fn helper_135_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(158);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4208)
}

pub fn helper_135_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(159);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4209)
}

pub fn helper_135_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(160);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4210)
}

pub fn helper_135_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(161);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4211)
}

pub fn helper_135_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(162);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4212)
}

pub fn helper_135_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(163);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4213)
}

pub fn helper_135_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(164);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4214)
}

pub fn helper_135_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(165);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4215)
}

pub fn helper_135_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(166);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4216)
}

pub fn helper_135_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(167);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4217)
}

pub fn helper_135_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(168);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4218)
}

pub fn helper_135_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(169);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4219)
}

pub fn helper_135_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(170);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4220)
}
