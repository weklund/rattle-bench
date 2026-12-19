pub fn mix_121(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(138);
    acc = helper_121_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3057);
    acc = helper_121_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3058);
    acc = helper_121_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3059);
    acc = helper_121_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3060);
    acc = helper_121_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3061);
    acc = helper_121_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3062);
    acc = helper_121_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3063);
    acc = helper_121_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3064);
    acc = helper_121_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3065);
    acc = helper_121_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3066);
    acc = helper_121_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3067);
    acc = helper_121_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3068);
    acc = helper_121_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3069);
    acc = helper_121_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3070);
    acc = helper_121_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3071);
    acc = helper_121_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3072);
    acc = helper_121_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3073);
    acc = helper_121_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3074);
    acc = helper_121_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3075);
    acc = helper_121_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3076);
    acc = helper_121_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3077);
    acc = helper_121_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3078);
    acc = helper_121_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3079);
    acc = helper_121_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3080);
    acc = helper_121_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3081);
    acc = helper_121_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3082);
    acc = helper_121_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3083);
    acc = helper_121_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3084);
    acc = helper_121_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3085);
    acc = helper_121_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3086);
    acc = helper_121_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3087);
    acc = helper_121_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3088);
    acc = helper_121_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3089);
    acc = helper_121_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3090);
    acc = helper_121_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3091);
    acc = helper_121_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3092);
    acc
}

pub fn helper_121_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(121);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3751)
}

pub fn helper_121_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(122);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3752)
}

pub fn helper_121_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(123);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3753)
}

pub fn helper_121_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(124);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3754)
}

pub fn helper_121_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(125);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3755)
}

pub fn helper_121_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(126);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3756)
}

pub fn helper_121_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(127);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3757)
}

pub fn helper_121_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(128);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3758)
}

pub fn helper_121_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(129);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3759)
}

pub fn helper_121_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(130);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3760)
}

pub fn helper_121_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(131);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3761)
}

pub fn helper_121_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(132);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3762)
}

pub fn helper_121_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(133);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3763)
}

pub fn helper_121_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(134);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3764)
}

pub fn helper_121_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(135);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3765)
}

pub fn helper_121_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(136);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3766)
}

pub fn helper_121_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(137);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3767)
}

pub fn helper_121_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(138);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3768)
}

pub fn helper_121_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(139);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3769)
}

pub fn helper_121_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(140);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3770)
}

pub fn helper_121_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(141);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3771)
}

pub fn helper_121_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(142);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3772)
}

pub fn helper_121_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(143);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3773)
}

pub fn helper_121_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(144);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3774)
}

pub fn helper_121_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(145);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3775)
}

pub fn helper_121_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(146);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3776)
}

pub fn helper_121_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(147);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3777)
}

pub fn helper_121_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(148);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3778)
}

pub fn helper_121_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(149);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3779)
}

pub fn helper_121_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(150);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3780)
}

pub fn helper_121_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(151);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3781)
}

pub fn helper_121_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(152);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3782)
}

pub fn helper_121_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(153);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3783)
}

pub fn helper_121_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(154);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3784)
}

pub fn helper_121_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(155);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3785)
}

pub fn helper_121_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(156);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3786)
}
