pub fn mix_107(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(124);
    acc = helper_107_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2819);
    acc = helper_107_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2820);
    acc = helper_107_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2821);
    acc = helper_107_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2822);
    acc = helper_107_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2823);
    acc = helper_107_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2824);
    acc = helper_107_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2825);
    acc = helper_107_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2826);
    acc = helper_107_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2827);
    acc = helper_107_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2828);
    acc = helper_107_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2829);
    acc = helper_107_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2830);
    acc = helper_107_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2831);
    acc = helper_107_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2832);
    acc = helper_107_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2833);
    acc = helper_107_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2834);
    acc = helper_107_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2835);
    acc = helper_107_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2836);
    acc = helper_107_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2837);
    acc = helper_107_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2838);
    acc = helper_107_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2839);
    acc = helper_107_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2840);
    acc = helper_107_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2841);
    acc = helper_107_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2842);
    acc = helper_107_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2843);
    acc = helper_107_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2844);
    acc = helper_107_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2845);
    acc = helper_107_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2846);
    acc = helper_107_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2847);
    acc = helper_107_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2848);
    acc = helper_107_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2849);
    acc = helper_107_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2850);
    acc = helper_107_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2851);
    acc = helper_107_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2852);
    acc = helper_107_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2853);
    acc = helper_107_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2854);
    acc
}

pub fn helper_107_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(107);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3317)
}

pub fn helper_107_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(108);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3318)
}

pub fn helper_107_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(109);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3319)
}

pub fn helper_107_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(110);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3320)
}

pub fn helper_107_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(111);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3321)
}

pub fn helper_107_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(112);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3322)
}

pub fn helper_107_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(113);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3323)
}

pub fn helper_107_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(114);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3324)
}

pub fn helper_107_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(115);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3325)
}

pub fn helper_107_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(116);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3326)
}

pub fn helper_107_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(117);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3327)
}

pub fn helper_107_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(118);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3328)
}

pub fn helper_107_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(119);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3329)
}

pub fn helper_107_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(120);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3330)
}

pub fn helper_107_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(121);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3331)
}

pub fn helper_107_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(122);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3332)
}

pub fn helper_107_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(123);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3333)
}

pub fn helper_107_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(124);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3334)
}

pub fn helper_107_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(125);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3335)
}

pub fn helper_107_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(126);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3336)
}

pub fn helper_107_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(127);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3337)
}

pub fn helper_107_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(128);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3338)
}

pub fn helper_107_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(129);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3339)
}

pub fn helper_107_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(130);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3340)
}

pub fn helper_107_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(131);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3341)
}

pub fn helper_107_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(132);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3342)
}

pub fn helper_107_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(133);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3343)
}

pub fn helper_107_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(134);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3344)
}

pub fn helper_107_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(135);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3345)
}

pub fn helper_107_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(136);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3346)
}

pub fn helper_107_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(137);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3347)
}

pub fn helper_107_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(138);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3348)
}

pub fn helper_107_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(139);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3349)
}

pub fn helper_107_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(140);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3350)
}

pub fn helper_107_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(141);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3351)
}

pub fn helper_107_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(142);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3352)
}
