pub fn mix_102(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(119);
    acc = helper_102_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2734);
    acc = helper_102_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2735);
    acc = helper_102_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2736);
    acc = helper_102_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2737);
    acc = helper_102_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2738);
    acc = helper_102_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2739);
    acc = helper_102_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2740);
    acc = helper_102_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2741);
    acc = helper_102_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2742);
    acc = helper_102_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2743);
    acc = helper_102_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2744);
    acc = helper_102_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2745);
    acc = helper_102_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2746);
    acc = helper_102_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2747);
    acc = helper_102_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2748);
    acc = helper_102_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2749);
    acc = helper_102_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2750);
    acc = helper_102_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2751);
    acc = helper_102_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2752);
    acc = helper_102_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2753);
    acc = helper_102_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2754);
    acc = helper_102_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2755);
    acc = helper_102_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2756);
    acc = helper_102_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2757);
    acc = helper_102_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2758);
    acc = helper_102_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2759);
    acc = helper_102_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2760);
    acc = helper_102_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2761);
    acc = helper_102_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2762);
    acc = helper_102_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2763);
    acc = helper_102_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2764);
    acc = helper_102_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2765);
    acc = helper_102_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2766);
    acc = helper_102_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2767);
    acc = helper_102_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2768);
    acc = helper_102_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2769);
    acc
}

pub fn helper_102_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(102);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3162)
}

pub fn helper_102_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(103);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3163)
}

pub fn helper_102_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(104);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3164)
}

pub fn helper_102_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(105);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3165)
}

pub fn helper_102_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(106);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3166)
}

pub fn helper_102_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(107);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3167)
}

pub fn helper_102_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(108);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3168)
}

pub fn helper_102_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(109);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3169)
}

pub fn helper_102_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(110);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3170)
}

pub fn helper_102_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(111);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3171)
}

pub fn helper_102_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(112);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3172)
}

pub fn helper_102_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(113);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3173)
}

pub fn helper_102_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(114);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3174)
}

pub fn helper_102_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(115);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3175)
}

pub fn helper_102_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(116);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3176)
}

pub fn helper_102_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(117);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3177)
}

pub fn helper_102_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(118);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3178)
}

pub fn helper_102_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(119);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3179)
}

pub fn helper_102_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(120);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3180)
}

pub fn helper_102_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(121);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3181)
}

pub fn helper_102_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(122);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3182)
}

pub fn helper_102_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(123);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3183)
}

pub fn helper_102_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(124);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3184)
}

pub fn helper_102_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(125);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3185)
}

pub fn helper_102_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(126);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3186)
}

pub fn helper_102_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(127);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3187)
}

pub fn helper_102_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(128);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3188)
}

pub fn helper_102_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(129);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3189)
}

pub fn helper_102_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(130);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3190)
}

pub fn helper_102_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(131);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3191)
}

pub fn helper_102_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(132);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3192)
}

pub fn helper_102_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(133);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3193)
}

pub fn helper_102_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(134);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3194)
}

pub fn helper_102_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(135);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3195)
}

pub fn helper_102_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(136);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3196)
}

pub fn helper_102_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(137);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3197)
}
