pub fn mix_108(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(125);
    acc = helper_108_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2836);
    acc = helper_108_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2837);
    acc = helper_108_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2838);
    acc = helper_108_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2839);
    acc = helper_108_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2840);
    acc = helper_108_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2841);
    acc = helper_108_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2842);
    acc = helper_108_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2843);
    acc = helper_108_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2844);
    acc = helper_108_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2845);
    acc = helper_108_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2846);
    acc = helper_108_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2847);
    acc = helper_108_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2848);
    acc = helper_108_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2849);
    acc = helper_108_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2850);
    acc = helper_108_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2851);
    acc = helper_108_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2852);
    acc = helper_108_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2853);
    acc = helper_108_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2854);
    acc = helper_108_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2855);
    acc = helper_108_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2856);
    acc = helper_108_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2857);
    acc = helper_108_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2858);
    acc = helper_108_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2859);
    acc = helper_108_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2860);
    acc = helper_108_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2861);
    acc = helper_108_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2862);
    acc = helper_108_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2863);
    acc = helper_108_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2864);
    acc = helper_108_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2865);
    acc = helper_108_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2866);
    acc = helper_108_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2867);
    acc = helper_108_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2868);
    acc = helper_108_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2869);
    acc = helper_108_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2870);
    acc = helper_108_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2871);
    acc
}

pub fn helper_108_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(108);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3348)
}

pub fn helper_108_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(109);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3349)
}

pub fn helper_108_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(110);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3350)
}

pub fn helper_108_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(111);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3351)
}

pub fn helper_108_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(112);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3352)
}

pub fn helper_108_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(113);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3353)
}

pub fn helper_108_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(114);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3354)
}

pub fn helper_108_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(115);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3355)
}

pub fn helper_108_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(116);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3356)
}

pub fn helper_108_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(117);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3357)
}

pub fn helper_108_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(118);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3358)
}

pub fn helper_108_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(119);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3359)
}

pub fn helper_108_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(120);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3360)
}

pub fn helper_108_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(121);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3361)
}

pub fn helper_108_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(122);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3362)
}

pub fn helper_108_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(123);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3363)
}

pub fn helper_108_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(124);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3364)
}

pub fn helper_108_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(125);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3365)
}

pub fn helper_108_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(126);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3366)
}

pub fn helper_108_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(127);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3367)
}

pub fn helper_108_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(128);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3368)
}

pub fn helper_108_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(129);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3369)
}

pub fn helper_108_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(130);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3370)
}

pub fn helper_108_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(131);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3371)
}

pub fn helper_108_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(132);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3372)
}

pub fn helper_108_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(133);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3373)
}

pub fn helper_108_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(134);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3374)
}

pub fn helper_108_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(135);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3375)
}

pub fn helper_108_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(136);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3376)
}

pub fn helper_108_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(137);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3377)
}

pub fn helper_108_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(138);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3378)
}

pub fn helper_108_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(139);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3379)
}

pub fn helper_108_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(140);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3380)
}

pub fn helper_108_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(141);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3381)
}

pub fn helper_108_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(142);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3382)
}

pub fn helper_108_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(143);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3383)
}
