pub fn mix_129(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(146);
    acc = helper_129_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3193);
    acc = helper_129_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3194);
    acc = helper_129_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3195);
    acc = helper_129_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3196);
    acc = helper_129_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3197);
    acc = helper_129_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3198);
    acc = helper_129_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3199);
    acc = helper_129_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3200);
    acc = helper_129_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3201);
    acc = helper_129_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3202);
    acc = helper_129_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3203);
    acc = helper_129_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3204);
    acc = helper_129_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3205);
    acc = helper_129_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3206);
    acc = helper_129_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3207);
    acc = helper_129_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3208);
    acc = helper_129_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3209);
    acc = helper_129_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3210);
    acc = helper_129_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3211);
    acc = helper_129_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3212);
    acc = helper_129_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3213);
    acc = helper_129_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3214);
    acc = helper_129_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3215);
    acc = helper_129_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3216);
    acc = helper_129_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3217);
    acc = helper_129_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3218);
    acc = helper_129_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3219);
    acc = helper_129_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3220);
    acc = helper_129_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3221);
    acc = helper_129_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3222);
    acc = helper_129_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3223);
    acc = helper_129_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3224);
    acc = helper_129_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3225);
    acc = helper_129_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3226);
    acc = helper_129_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3227);
    acc = helper_129_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3228);
    acc
}

pub fn helper_129_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(129);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3999)
}

pub fn helper_129_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(130);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4000)
}

pub fn helper_129_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(131);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4001)
}

pub fn helper_129_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(132);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4002)
}

pub fn helper_129_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(133);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4003)
}

pub fn helper_129_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(134);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4004)
}

pub fn helper_129_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(135);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4005)
}

pub fn helper_129_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(136);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4006)
}

pub fn helper_129_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(137);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4007)
}

pub fn helper_129_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(138);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4008)
}

pub fn helper_129_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(139);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4009)
}

pub fn helper_129_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(140);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4010)
}

pub fn helper_129_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(141);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4011)
}

pub fn helper_129_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(142);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4012)
}

pub fn helper_129_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(143);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4013)
}

pub fn helper_129_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(144);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4014)
}

pub fn helper_129_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(145);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4015)
}

pub fn helper_129_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(146);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4016)
}

pub fn helper_129_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(147);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4017)
}

pub fn helper_129_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(148);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4018)
}

pub fn helper_129_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(149);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4019)
}

pub fn helper_129_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(150);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4020)
}

pub fn helper_129_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(151);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4021)
}

pub fn helper_129_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(152);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4022)
}

pub fn helper_129_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(153);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4023)
}

pub fn helper_129_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(154);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4024)
}

pub fn helper_129_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(155);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4025)
}

pub fn helper_129_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(156);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4026)
}

pub fn helper_129_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(157);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4027)
}

pub fn helper_129_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(158);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4028)
}

pub fn helper_129_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(159);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4029)
}

pub fn helper_129_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(160);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4030)
}

pub fn helper_129_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(161);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4031)
}

pub fn helper_129_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(162);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4032)
}

pub fn helper_129_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(163);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4033)
}

pub fn helper_129_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(164);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4034)
}
