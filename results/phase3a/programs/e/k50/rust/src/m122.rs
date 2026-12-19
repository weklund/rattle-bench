pub fn mix_122(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(139);
    acc = helper_122_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3074);
    acc = helper_122_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3075);
    acc = helper_122_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3076);
    acc = helper_122_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3077);
    acc = helper_122_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3078);
    acc = helper_122_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3079);
    acc = helper_122_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3080);
    acc = helper_122_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3081);
    acc = helper_122_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3082);
    acc = helper_122_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3083);
    acc = helper_122_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3084);
    acc = helper_122_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3085);
    acc = helper_122_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3086);
    acc = helper_122_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3087);
    acc = helper_122_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3088);
    acc = helper_122_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3089);
    acc = helper_122_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3090);
    acc = helper_122_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3091);
    acc = helper_122_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3092);
    acc = helper_122_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3093);
    acc = helper_122_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3094);
    acc = helper_122_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3095);
    acc = helper_122_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3096);
    acc = helper_122_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3097);
    acc = helper_122_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3098);
    acc = helper_122_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3099);
    acc = helper_122_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3100);
    acc = helper_122_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3101);
    acc = helper_122_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3102);
    acc = helper_122_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3103);
    acc = helper_122_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3104);
    acc = helper_122_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3105);
    acc = helper_122_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3106);
    acc = helper_122_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3107);
    acc = helper_122_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3108);
    acc = helper_122_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3109);
    acc
}

pub fn helper_122_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(122);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3782)
}

pub fn helper_122_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(123);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3783)
}

pub fn helper_122_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(124);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3784)
}

pub fn helper_122_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(125);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3785)
}

pub fn helper_122_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(126);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3786)
}

pub fn helper_122_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(127);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3787)
}

pub fn helper_122_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(128);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3788)
}

pub fn helper_122_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(129);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3789)
}

pub fn helper_122_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(130);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3790)
}

pub fn helper_122_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(131);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3791)
}

pub fn helper_122_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(132);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3792)
}

pub fn helper_122_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(133);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3793)
}

pub fn helper_122_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(134);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3794)
}

pub fn helper_122_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(135);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3795)
}

pub fn helper_122_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(136);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3796)
}

pub fn helper_122_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(137);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3797)
}

pub fn helper_122_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(138);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3798)
}

pub fn helper_122_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(139);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3799)
}

pub fn helper_122_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(140);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3800)
}

pub fn helper_122_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(141);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3801)
}

pub fn helper_122_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(142);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3802)
}

pub fn helper_122_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(143);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3803)
}

pub fn helper_122_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(144);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3804)
}

pub fn helper_122_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(145);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3805)
}

pub fn helper_122_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(146);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3806)
}

pub fn helper_122_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(147);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3807)
}

pub fn helper_122_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(148);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3808)
}

pub fn helper_122_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(149);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3809)
}

pub fn helper_122_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(150);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3810)
}

pub fn helper_122_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(151);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3811)
}

pub fn helper_122_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(152);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3812)
}

pub fn helper_122_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(153);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3813)
}

pub fn helper_122_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(154);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3814)
}

pub fn helper_122_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(155);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3815)
}

pub fn helper_122_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(156);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3816)
}

pub fn helper_122_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(157);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3817)
}
