pub fn mix_124(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(141);
    acc = helper_124_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3108);
    acc = helper_124_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3109);
    acc = helper_124_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3110);
    acc = helper_124_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3111);
    acc = helper_124_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3112);
    acc = helper_124_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3113);
    acc = helper_124_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3114);
    acc = helper_124_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3115);
    acc = helper_124_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3116);
    acc = helper_124_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3117);
    acc = helper_124_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3118);
    acc = helper_124_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3119);
    acc = helper_124_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3120);
    acc = helper_124_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3121);
    acc = helper_124_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3122);
    acc = helper_124_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3123);
    acc = helper_124_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3124);
    acc = helper_124_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3125);
    acc = helper_124_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3126);
    acc = helper_124_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3127);
    acc = helper_124_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3128);
    acc = helper_124_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3129);
    acc = helper_124_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3130);
    acc = helper_124_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3131);
    acc = helper_124_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3132);
    acc = helper_124_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3133);
    acc = helper_124_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3134);
    acc = helper_124_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3135);
    acc = helper_124_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3136);
    acc = helper_124_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3137);
    acc = helper_124_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3138);
    acc = helper_124_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3139);
    acc = helper_124_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3140);
    acc = helper_124_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3141);
    acc = helper_124_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3142);
    acc = helper_124_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3143);
    acc
}

pub fn helper_124_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(124);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3844)
}

pub fn helper_124_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(125);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3845)
}

pub fn helper_124_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(126);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3846)
}

pub fn helper_124_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(127);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3847)
}

pub fn helper_124_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(128);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3848)
}

pub fn helper_124_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(129);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3849)
}

pub fn helper_124_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(130);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3850)
}

pub fn helper_124_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(131);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3851)
}

pub fn helper_124_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(132);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3852)
}

pub fn helper_124_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(133);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3853)
}

pub fn helper_124_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(134);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3854)
}

pub fn helper_124_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(135);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3855)
}

pub fn helper_124_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(136);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3856)
}

pub fn helper_124_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(137);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3857)
}

pub fn helper_124_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(138);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3858)
}

pub fn helper_124_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(139);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3859)
}

pub fn helper_124_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(140);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3860)
}

pub fn helper_124_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(141);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3861)
}

pub fn helper_124_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(142);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3862)
}

pub fn helper_124_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(143);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3863)
}

pub fn helper_124_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(144);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3864)
}

pub fn helper_124_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(145);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3865)
}

pub fn helper_124_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(146);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3866)
}

pub fn helper_124_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(147);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3867)
}

pub fn helper_124_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(148);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3868)
}

pub fn helper_124_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(149);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3869)
}

pub fn helper_124_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(150);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3870)
}

pub fn helper_124_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(151);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3871)
}

pub fn helper_124_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(152);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3872)
}

pub fn helper_124_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(153);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3873)
}

pub fn helper_124_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(154);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3874)
}

pub fn helper_124_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(155);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3875)
}

pub fn helper_124_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(156);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3876)
}

pub fn helper_124_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(157);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3877)
}

pub fn helper_124_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(158);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3878)
}

pub fn helper_124_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(159);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3879)
}
