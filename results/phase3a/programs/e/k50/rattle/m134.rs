pub fn mix_134(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(151);
    acc = helper_134_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3278);
    acc = helper_134_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3279);
    acc = helper_134_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3280);
    acc = helper_134_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3281);
    acc = helper_134_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3282);
    acc = helper_134_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3283);
    acc = helper_134_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3284);
    acc = helper_134_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3285);
    acc = helper_134_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3286);
    acc = helper_134_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3287);
    acc = helper_134_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3288);
    acc = helper_134_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3289);
    acc = helper_134_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3290);
    acc = helper_134_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3291);
    acc = helper_134_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3292);
    acc = helper_134_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3293);
    acc = helper_134_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3294);
    acc = helper_134_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3295);
    acc = helper_134_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3296);
    acc = helper_134_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3297);
    acc = helper_134_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3298);
    acc = helper_134_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3299);
    acc = helper_134_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3300);
    acc = helper_134_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3301);
    acc = helper_134_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3302);
    acc = helper_134_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3303);
    acc = helper_134_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3304);
    acc = helper_134_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3305);
    acc = helper_134_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3306);
    acc = helper_134_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3307);
    acc = helper_134_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3308);
    acc = helper_134_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3309);
    acc = helper_134_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3310);
    acc = helper_134_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3311);
    acc = helper_134_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3312);
    acc = helper_134_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3313);
    acc
}

pub fn helper_134_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(134);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4154)
}

pub fn helper_134_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(135);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4155)
}

pub fn helper_134_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(136);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4156)
}

pub fn helper_134_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(137);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4157)
}

pub fn helper_134_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(138);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4158)
}

pub fn helper_134_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(139);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4159)
}

pub fn helper_134_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(140);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4160)
}

pub fn helper_134_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(141);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4161)
}

pub fn helper_134_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(142);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4162)
}

pub fn helper_134_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(143);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4163)
}

pub fn helper_134_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(144);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4164)
}

pub fn helper_134_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(145);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4165)
}

pub fn helper_134_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(146);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4166)
}

pub fn helper_134_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(147);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4167)
}

pub fn helper_134_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(148);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4168)
}

pub fn helper_134_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(149);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4169)
}

pub fn helper_134_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(150);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4170)
}

pub fn helper_134_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(151);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4171)
}

pub fn helper_134_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(152);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4172)
}

pub fn helper_134_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(153);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4173)
}

pub fn helper_134_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(154);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4174)
}

pub fn helper_134_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(155);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4175)
}

pub fn helper_134_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(156);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4176)
}

pub fn helper_134_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(157);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4177)
}

pub fn helper_134_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(158);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4178)
}

pub fn helper_134_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(159);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4179)
}

pub fn helper_134_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(160);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4180)
}

pub fn helper_134_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(161);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4181)
}

pub fn helper_134_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(162);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4182)
}

pub fn helper_134_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(163);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4183)
}

pub fn helper_134_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(164);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4184)
}

pub fn helper_134_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(165);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4185)
}

pub fn helper_134_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(166);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4186)
}

pub fn helper_134_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(167);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4187)
}

pub fn helper_134_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(168);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4188)
}

pub fn helper_134_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(169);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4189)
}
