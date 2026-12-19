pub fn mix_104(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(121);
    acc = helper_104_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2768);
    acc = helper_104_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2769);
    acc = helper_104_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2770);
    acc = helper_104_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2771);
    acc = helper_104_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2772);
    acc = helper_104_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2773);
    acc = helper_104_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2774);
    acc = helper_104_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2775);
    acc = helper_104_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2776);
    acc = helper_104_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2777);
    acc = helper_104_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2778);
    acc = helper_104_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2779);
    acc = helper_104_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2780);
    acc = helper_104_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2781);
    acc = helper_104_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2782);
    acc = helper_104_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2783);
    acc = helper_104_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2784);
    acc = helper_104_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2785);
    acc = helper_104_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2786);
    acc = helper_104_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2787);
    acc = helper_104_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2788);
    acc = helper_104_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2789);
    acc = helper_104_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2790);
    acc = helper_104_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2791);
    acc = helper_104_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2792);
    acc = helper_104_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2793);
    acc = helper_104_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2794);
    acc = helper_104_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2795);
    acc = helper_104_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2796);
    acc = helper_104_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2797);
    acc = helper_104_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2798);
    acc = helper_104_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2799);
    acc = helper_104_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2800);
    acc = helper_104_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2801);
    acc = helper_104_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2802);
    acc = helper_104_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2803);
    acc
}

pub fn helper_104_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(104);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3224)
}

pub fn helper_104_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(105);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3225)
}

pub fn helper_104_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(106);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3226)
}

pub fn helper_104_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(107);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3227)
}

pub fn helper_104_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(108);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3228)
}

pub fn helper_104_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(109);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3229)
}

pub fn helper_104_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(110);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3230)
}

pub fn helper_104_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(111);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3231)
}

pub fn helper_104_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(112);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3232)
}

pub fn helper_104_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(113);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3233)
}

pub fn helper_104_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(114);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3234)
}

pub fn helper_104_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(115);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3235)
}

pub fn helper_104_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(116);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3236)
}

pub fn helper_104_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(117);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3237)
}

pub fn helper_104_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(118);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3238)
}

pub fn helper_104_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(119);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3239)
}

pub fn helper_104_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(120);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3240)
}

pub fn helper_104_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(121);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3241)
}

pub fn helper_104_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(122);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3242)
}

pub fn helper_104_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(123);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3243)
}

pub fn helper_104_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(124);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3244)
}

pub fn helper_104_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(125);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3245)
}

pub fn helper_104_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(126);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3246)
}

pub fn helper_104_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(127);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3247)
}

pub fn helper_104_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(128);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3248)
}

pub fn helper_104_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(129);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3249)
}

pub fn helper_104_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(130);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3250)
}

pub fn helper_104_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(131);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3251)
}

pub fn helper_104_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(132);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3252)
}

pub fn helper_104_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(133);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3253)
}

pub fn helper_104_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(134);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3254)
}

pub fn helper_104_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(135);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3255)
}

pub fn helper_104_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(136);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3256)
}

pub fn helper_104_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(137);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3257)
}

pub fn helper_104_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(138);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3258)
}

pub fn helper_104_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(139);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3259)
}
