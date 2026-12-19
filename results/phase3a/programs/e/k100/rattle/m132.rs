pub fn mix_132(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(149);
    acc = helper_132_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3244);
    acc = helper_132_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3245);
    acc = helper_132_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3246);
    acc = helper_132_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3247);
    acc = helper_132_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3248);
    acc = helper_132_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3249);
    acc = helper_132_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3250);
    acc = helper_132_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3251);
    acc = helper_132_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3252);
    acc = helper_132_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3253);
    acc = helper_132_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3254);
    acc = helper_132_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3255);
    acc = helper_132_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3256);
    acc = helper_132_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3257);
    acc = helper_132_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3258);
    acc = helper_132_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3259);
    acc = helper_132_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3260);
    acc = helper_132_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3261);
    acc = helper_132_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3262);
    acc = helper_132_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3263);
    acc = helper_132_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3264);
    acc = helper_132_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3265);
    acc = helper_132_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3266);
    acc = helper_132_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3267);
    acc = helper_132_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3268);
    acc = helper_132_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3269);
    acc = helper_132_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3270);
    acc = helper_132_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3271);
    acc = helper_132_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3272);
    acc = helper_132_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3273);
    acc = helper_132_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3274);
    acc = helper_132_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3275);
    acc = helper_132_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3276);
    acc = helper_132_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3277);
    acc = helper_132_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3278);
    acc = helper_132_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3279);
    acc
}

pub fn helper_132_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(132);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4092)
}

pub fn helper_132_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(133);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4093)
}

pub fn helper_132_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(134);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4094)
}

pub fn helper_132_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(135);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4095)
}

pub fn helper_132_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(136);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4096)
}

pub fn helper_132_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(137);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4097)
}

pub fn helper_132_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(138);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4098)
}

pub fn helper_132_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(139);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4099)
}

pub fn helper_132_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(140);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4100)
}

pub fn helper_132_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(141);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4101)
}

pub fn helper_132_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(142);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4102)
}

pub fn helper_132_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(143);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4103)
}

pub fn helper_132_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(144);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4104)
}

pub fn helper_132_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(145);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4105)
}

pub fn helper_132_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(146);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4106)
}

pub fn helper_132_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(147);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4107)
}

pub fn helper_132_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(148);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4108)
}

pub fn helper_132_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(149);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4109)
}

pub fn helper_132_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(150);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4110)
}

pub fn helper_132_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(151);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4111)
}

pub fn helper_132_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(152);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4112)
}

pub fn helper_132_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(153);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4113)
}

pub fn helper_132_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(154);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4114)
}

pub fn helper_132_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(155);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4115)
}

pub fn helper_132_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(156);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4116)
}

pub fn helper_132_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(157);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4117)
}

pub fn helper_132_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(158);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4118)
}

pub fn helper_132_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(159);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4119)
}

pub fn helper_132_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(160);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4120)
}

pub fn helper_132_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(161);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4121)
}

pub fn helper_132_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(162);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4122)
}

pub fn helper_132_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(163);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4123)
}

pub fn helper_132_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(164);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4124)
}

pub fn helper_132_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(165);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4125)
}

pub fn helper_132_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(166);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4126)
}

pub fn helper_132_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(167);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4127)
}
