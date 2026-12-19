pub fn mix_131(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(148);
    acc = helper_131_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3227);
    acc = helper_131_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3228);
    acc = helper_131_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3229);
    acc = helper_131_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3230);
    acc = helper_131_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3231);
    acc = helper_131_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3232);
    acc = helper_131_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3233);
    acc = helper_131_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3234);
    acc = helper_131_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3235);
    acc = helper_131_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3236);
    acc = helper_131_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3237);
    acc = helper_131_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3238);
    acc = helper_131_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3239);
    acc = helper_131_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3240);
    acc = helper_131_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3241);
    acc = helper_131_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3242);
    acc = helper_131_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3243);
    acc = helper_131_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3244);
    acc = helper_131_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3245);
    acc = helper_131_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3246);
    acc = helper_131_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3247);
    acc = helper_131_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3248);
    acc = helper_131_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3249);
    acc = helper_131_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3250);
    acc = helper_131_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3251);
    acc = helper_131_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3252);
    acc = helper_131_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3253);
    acc = helper_131_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3254);
    acc = helper_131_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3255);
    acc = helper_131_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3256);
    acc = helper_131_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3257);
    acc = helper_131_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3258);
    acc = helper_131_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3259);
    acc = helper_131_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3260);
    acc = helper_131_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3261);
    acc = helper_131_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3262);
    acc
}

pub fn helper_131_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(131);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4061)
}

pub fn helper_131_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(132);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4062)
}

pub fn helper_131_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(133);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4063)
}

pub fn helper_131_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(134);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4064)
}

pub fn helper_131_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(135);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4065)
}

pub fn helper_131_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(136);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4066)
}

pub fn helper_131_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(137);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4067)
}

pub fn helper_131_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(138);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4068)
}

pub fn helper_131_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(139);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4069)
}

pub fn helper_131_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(140);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4070)
}

pub fn helper_131_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(141);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4071)
}

pub fn helper_131_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(142);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4072)
}

pub fn helper_131_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(143);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4073)
}

pub fn helper_131_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(144);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4074)
}

pub fn helper_131_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(145);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4075)
}

pub fn helper_131_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(146);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4076)
}

pub fn helper_131_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(147);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4077)
}

pub fn helper_131_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(148);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4078)
}

pub fn helper_131_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(149);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4079)
}

pub fn helper_131_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(150);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4080)
}

pub fn helper_131_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(151);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4081)
}

pub fn helper_131_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(152);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4082)
}

pub fn helper_131_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(153);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4083)
}

pub fn helper_131_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(154);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4084)
}

pub fn helper_131_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(155);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4085)
}

pub fn helper_131_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(156);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4086)
}

pub fn helper_131_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(157);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4087)
}

pub fn helper_131_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(158);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4088)
}

pub fn helper_131_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(159);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4089)
}

pub fn helper_131_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(160);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4090)
}

pub fn helper_131_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(161);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4091)
}

pub fn helper_131_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(162);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4092)
}

pub fn helper_131_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(163);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4093)
}

pub fn helper_131_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(164);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4094)
}

pub fn helper_131_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(165);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4095)
}

pub fn helper_131_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(166);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4096)
}
