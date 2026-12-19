pub fn mix_136(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(153);
    acc = helper_136_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3312);
    acc = helper_136_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3313);
    acc = helper_136_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3314);
    acc = helper_136_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3315);
    acc = helper_136_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3316);
    acc = helper_136_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3317);
    acc = helper_136_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3318);
    acc = helper_136_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3319);
    acc = helper_136_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3320);
    acc = helper_136_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3321);
    acc = helper_136_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3322);
    acc = helper_136_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3323);
    acc = helper_136_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3324);
    acc = helper_136_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3325);
    acc = helper_136_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3326);
    acc = helper_136_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3327);
    acc = helper_136_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3328);
    acc = helper_136_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3329);
    acc = helper_136_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3330);
    acc = helper_136_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3331);
    acc = helper_136_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3332);
    acc = helper_136_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3333);
    acc = helper_136_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3334);
    acc = helper_136_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3335);
    acc = helper_136_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3336);
    acc = helper_136_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3337);
    acc = helper_136_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3338);
    acc = helper_136_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3339);
    acc = helper_136_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3340);
    acc = helper_136_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3341);
    acc = helper_136_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3342);
    acc = helper_136_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3343);
    acc = helper_136_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3344);
    acc = helper_136_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3345);
    acc = helper_136_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3346);
    acc = helper_136_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3347);
    acc
}

pub fn helper_136_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(136);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4216)
}

pub fn helper_136_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(137);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4217)
}

pub fn helper_136_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(138);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4218)
}

pub fn helper_136_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(139);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4219)
}

pub fn helper_136_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(140);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4220)
}

pub fn helper_136_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(141);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4221)
}

pub fn helper_136_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(142);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4222)
}

pub fn helper_136_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(143);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4223)
}

pub fn helper_136_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(144);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4224)
}

pub fn helper_136_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(145);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4225)
}

pub fn helper_136_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(146);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4226)
}

pub fn helper_136_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(147);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4227)
}

pub fn helper_136_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(148);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4228)
}

pub fn helper_136_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(149);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4229)
}

pub fn helper_136_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(150);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4230)
}

pub fn helper_136_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(151);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4231)
}

pub fn helper_136_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(152);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4232)
}

pub fn helper_136_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(153);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4233)
}

pub fn helper_136_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(154);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4234)
}

pub fn helper_136_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(155);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4235)
}

pub fn helper_136_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(156);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4236)
}

pub fn helper_136_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(157);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4237)
}

pub fn helper_136_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(158);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4238)
}

pub fn helper_136_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(159);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4239)
}

pub fn helper_136_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(160);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4240)
}

pub fn helper_136_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(161);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4241)
}

pub fn helper_136_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(162);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4242)
}

pub fn helper_136_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(163);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4243)
}

pub fn helper_136_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(164);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4244)
}

pub fn helper_136_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(165);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4245)
}

pub fn helper_136_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(166);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4246)
}

pub fn helper_136_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(167);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4247)
}

pub fn helper_136_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(168);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4248)
}

pub fn helper_136_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(169);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4249)
}

pub fn helper_136_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(170);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4250)
}

pub fn helper_136_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(171);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4251)
}
