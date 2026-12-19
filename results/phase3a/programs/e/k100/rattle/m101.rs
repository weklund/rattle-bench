pub fn mix_101(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(118);
    acc = helper_101_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2717);
    acc = helper_101_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2718);
    acc = helper_101_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2719);
    acc = helper_101_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2720);
    acc = helper_101_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2721);
    acc = helper_101_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2722);
    acc = helper_101_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2723);
    acc = helper_101_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2724);
    acc = helper_101_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2725);
    acc = helper_101_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2726);
    acc = helper_101_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2727);
    acc = helper_101_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2728);
    acc = helper_101_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2729);
    acc = helper_101_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2730);
    acc = helper_101_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2731);
    acc = helper_101_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2732);
    acc = helper_101_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2733);
    acc = helper_101_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2734);
    acc = helper_101_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2735);
    acc = helper_101_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2736);
    acc = helper_101_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2737);
    acc = helper_101_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2738);
    acc = helper_101_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2739);
    acc = helper_101_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2740);
    acc = helper_101_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2741);
    acc = helper_101_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2742);
    acc = helper_101_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2743);
    acc = helper_101_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2744);
    acc = helper_101_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2745);
    acc = helper_101_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2746);
    acc = helper_101_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2747);
    acc = helper_101_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2748);
    acc = helper_101_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2749);
    acc = helper_101_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2750);
    acc = helper_101_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2751);
    acc = helper_101_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2752);
    acc
}

pub fn helper_101_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(101);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3131)
}

pub fn helper_101_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(102);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3132)
}

pub fn helper_101_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(103);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3133)
}

pub fn helper_101_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(104);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3134)
}

pub fn helper_101_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(105);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3135)
}

pub fn helper_101_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(106);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3136)
}

pub fn helper_101_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(107);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3137)
}

pub fn helper_101_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(108);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3138)
}

pub fn helper_101_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(109);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3139)
}

pub fn helper_101_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(110);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3140)
}

pub fn helper_101_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(111);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3141)
}

pub fn helper_101_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(112);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3142)
}

pub fn helper_101_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(113);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3143)
}

pub fn helper_101_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(114);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3144)
}

pub fn helper_101_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(115);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3145)
}

pub fn helper_101_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(116);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3146)
}

pub fn helper_101_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(117);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3147)
}

pub fn helper_101_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(118);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3148)
}

pub fn helper_101_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(119);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3149)
}

pub fn helper_101_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(120);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3150)
}

pub fn helper_101_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(121);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3151)
}

pub fn helper_101_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(122);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3152)
}

pub fn helper_101_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(123);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3153)
}

pub fn helper_101_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(124);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3154)
}

pub fn helper_101_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(125);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3155)
}

pub fn helper_101_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(126);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3156)
}

pub fn helper_101_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(127);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3157)
}

pub fn helper_101_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(128);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3158)
}

pub fn helper_101_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(129);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3159)
}

pub fn helper_101_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(130);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3160)
}

pub fn helper_101_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(131);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3161)
}

pub fn helper_101_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(132);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3162)
}

pub fn helper_101_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(133);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3163)
}

pub fn helper_101_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(134);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3164)
}

pub fn helper_101_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(135);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3165)
}

pub fn helper_101_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(136);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3166)
}
