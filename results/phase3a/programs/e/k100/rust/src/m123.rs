pub fn mix_123(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(140);
    acc = helper_123_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3091);
    acc = helper_123_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3092);
    acc = helper_123_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3093);
    acc = helper_123_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3094);
    acc = helper_123_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3095);
    acc = helper_123_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3096);
    acc = helper_123_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3097);
    acc = helper_123_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3098);
    acc = helper_123_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3099);
    acc = helper_123_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3100);
    acc = helper_123_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3101);
    acc = helper_123_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3102);
    acc = helper_123_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3103);
    acc = helper_123_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3104);
    acc = helper_123_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3105);
    acc = helper_123_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3106);
    acc = helper_123_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3107);
    acc = helper_123_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3108);
    acc = helper_123_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3109);
    acc = helper_123_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3110);
    acc = helper_123_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3111);
    acc = helper_123_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3112);
    acc = helper_123_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3113);
    acc = helper_123_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3114);
    acc = helper_123_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3115);
    acc = helper_123_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3116);
    acc = helper_123_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3117);
    acc = helper_123_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3118);
    acc = helper_123_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3119);
    acc = helper_123_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3120);
    acc = helper_123_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3121);
    acc = helper_123_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3122);
    acc = helper_123_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3123);
    acc = helper_123_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3124);
    acc = helper_123_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3125);
    acc = helper_123_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3126);
    acc
}

pub fn helper_123_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(123);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3813)
}

pub fn helper_123_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(124);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3814)
}

pub fn helper_123_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(125);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3815)
}

pub fn helper_123_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(126);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3816)
}

pub fn helper_123_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(127);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3817)
}

pub fn helper_123_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(128);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3818)
}

pub fn helper_123_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(129);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3819)
}

pub fn helper_123_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(130);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3820)
}

pub fn helper_123_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(131);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3821)
}

pub fn helper_123_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(132);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3822)
}

pub fn helper_123_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(133);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3823)
}

pub fn helper_123_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(134);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3824)
}

pub fn helper_123_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(135);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3825)
}

pub fn helper_123_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(136);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3826)
}

pub fn helper_123_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(137);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3827)
}

pub fn helper_123_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(138);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3828)
}

pub fn helper_123_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(139);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3829)
}

pub fn helper_123_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(140);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3830)
}

pub fn helper_123_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(141);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3831)
}

pub fn helper_123_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(142);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3832)
}

pub fn helper_123_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(143);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3833)
}

pub fn helper_123_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(144);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3834)
}

pub fn helper_123_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(145);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3835)
}

pub fn helper_123_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(146);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3836)
}

pub fn helper_123_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(147);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3837)
}

pub fn helper_123_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(148);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3838)
}

pub fn helper_123_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(149);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3839)
}

pub fn helper_123_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(150);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3840)
}

pub fn helper_123_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(151);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3841)
}

pub fn helper_123_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(152);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3842)
}

pub fn helper_123_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(153);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3843)
}

pub fn helper_123_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(154);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3844)
}

pub fn helper_123_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(155);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3845)
}

pub fn helper_123_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(156);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3846)
}

pub fn helper_123_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(157);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3847)
}

pub fn helper_123_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(158);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3848)
}
