pub fn mix_103(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(120);
    acc = helper_103_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2751);
    acc = helper_103_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2752);
    acc = helper_103_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2753);
    acc = helper_103_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2754);
    acc = helper_103_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2755);
    acc = helper_103_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2756);
    acc = helper_103_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2757);
    acc = helper_103_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2758);
    acc = helper_103_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2759);
    acc = helper_103_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2760);
    acc = helper_103_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2761);
    acc = helper_103_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2762);
    acc = helper_103_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2763);
    acc = helper_103_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2764);
    acc = helper_103_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2765);
    acc = helper_103_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2766);
    acc = helper_103_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2767);
    acc = helper_103_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2768);
    acc = helper_103_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2769);
    acc = helper_103_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2770);
    acc = helper_103_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2771);
    acc = helper_103_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2772);
    acc = helper_103_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2773);
    acc = helper_103_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2774);
    acc = helper_103_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2775);
    acc = helper_103_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2776);
    acc = helper_103_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2777);
    acc = helper_103_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2778);
    acc = helper_103_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2779);
    acc = helper_103_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2780);
    acc = helper_103_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2781);
    acc = helper_103_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2782);
    acc = helper_103_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2783);
    acc = helper_103_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2784);
    acc = helper_103_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2785);
    acc = helper_103_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2786);
    acc
}

pub fn helper_103_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(103);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3193)
}

pub fn helper_103_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(104);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3194)
}

pub fn helper_103_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(105);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3195)
}

pub fn helper_103_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(106);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3196)
}

pub fn helper_103_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(107);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3197)
}

pub fn helper_103_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(108);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3198)
}

pub fn helper_103_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(109);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3199)
}

pub fn helper_103_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(110);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3200)
}

pub fn helper_103_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(111);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3201)
}

pub fn helper_103_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(112);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3202)
}

pub fn helper_103_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(113);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3203)
}

pub fn helper_103_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(114);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3204)
}

pub fn helper_103_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(115);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3205)
}

pub fn helper_103_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(116);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3206)
}

pub fn helper_103_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(117);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3207)
}

pub fn helper_103_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(118);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3208)
}

pub fn helper_103_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(119);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3209)
}

pub fn helper_103_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(120);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3210)
}

pub fn helper_103_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(121);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3211)
}

pub fn helper_103_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(122);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3212)
}

pub fn helper_103_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(123);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3213)
}

pub fn helper_103_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(124);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3214)
}

pub fn helper_103_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(125);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3215)
}

pub fn helper_103_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(126);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3216)
}

pub fn helper_103_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(127);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3217)
}

pub fn helper_103_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(128);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3218)
}

pub fn helper_103_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(129);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3219)
}

pub fn helper_103_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(130);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3220)
}

pub fn helper_103_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(131);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3221)
}

pub fn helper_103_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(132);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3222)
}

pub fn helper_103_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(133);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3223)
}

pub fn helper_103_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(134);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3224)
}

pub fn helper_103_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(135);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3225)
}

pub fn helper_103_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(136);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3226)
}

pub fn helper_103_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(137);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3227)
}

pub fn helper_103_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(138);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3228)
}
