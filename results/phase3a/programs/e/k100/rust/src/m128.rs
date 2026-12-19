pub fn mix_128(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(145);
    acc = helper_128_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3176);
    acc = helper_128_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3177);
    acc = helper_128_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3178);
    acc = helper_128_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3179);
    acc = helper_128_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3180);
    acc = helper_128_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3181);
    acc = helper_128_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3182);
    acc = helper_128_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3183);
    acc = helper_128_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3184);
    acc = helper_128_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3185);
    acc = helper_128_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3186);
    acc = helper_128_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3187);
    acc = helper_128_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3188);
    acc = helper_128_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3189);
    acc = helper_128_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3190);
    acc = helper_128_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3191);
    acc = helper_128_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3192);
    acc = helper_128_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3193);
    acc = helper_128_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3194);
    acc = helper_128_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3195);
    acc = helper_128_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3196);
    acc = helper_128_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3197);
    acc = helper_128_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3198);
    acc = helper_128_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3199);
    acc = helper_128_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3200);
    acc = helper_128_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3201);
    acc = helper_128_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3202);
    acc = helper_128_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3203);
    acc = helper_128_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3204);
    acc = helper_128_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3205);
    acc = helper_128_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3206);
    acc = helper_128_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3207);
    acc = helper_128_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3208);
    acc = helper_128_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3209);
    acc = helper_128_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3210);
    acc = helper_128_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3211);
    acc
}

pub fn helper_128_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(128);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3968)
}

pub fn helper_128_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(129);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3969)
}

pub fn helper_128_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(130);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3970)
}

pub fn helper_128_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(131);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3971)
}

pub fn helper_128_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(132);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3972)
}

pub fn helper_128_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(133);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3973)
}

pub fn helper_128_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(134);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3974)
}

pub fn helper_128_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(135);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3975)
}

pub fn helper_128_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(136);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3976)
}

pub fn helper_128_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(137);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3977)
}

pub fn helper_128_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(138);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3978)
}

pub fn helper_128_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(139);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3979)
}

pub fn helper_128_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(140);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3980)
}

pub fn helper_128_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(141);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3981)
}

pub fn helper_128_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(142);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3982)
}

pub fn helper_128_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(143);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3983)
}

pub fn helper_128_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(144);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3984)
}

pub fn helper_128_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(145);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3985)
}

pub fn helper_128_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(146);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3986)
}

pub fn helper_128_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(147);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3987)
}

pub fn helper_128_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(148);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3988)
}

pub fn helper_128_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(149);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3989)
}

pub fn helper_128_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(150);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3990)
}

pub fn helper_128_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(151);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3991)
}

pub fn helper_128_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(152);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3992)
}

pub fn helper_128_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(153);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3993)
}

pub fn helper_128_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(154);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3994)
}

pub fn helper_128_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(155);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3995)
}

pub fn helper_128_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(156);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3996)
}

pub fn helper_128_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(157);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3997)
}

pub fn helper_128_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(158);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3998)
}

pub fn helper_128_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(159);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3999)
}

pub fn helper_128_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(160);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4000)
}

pub fn helper_128_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(161);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4001)
}

pub fn helper_128_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(162);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4002)
}

pub fn helper_128_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(163);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4003)
}
