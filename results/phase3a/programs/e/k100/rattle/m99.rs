pub fn mix_99(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(116);
    acc = helper_99_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2683);
    acc = helper_99_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2684);
    acc = helper_99_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2685);
    acc = helper_99_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2686);
    acc = helper_99_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2687);
    acc = helper_99_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2688);
    acc = helper_99_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2689);
    acc = helper_99_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2690);
    acc = helper_99_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2691);
    acc = helper_99_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2692);
    acc = helper_99_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2693);
    acc = helper_99_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2694);
    acc = helper_99_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2695);
    acc = helper_99_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2696);
    acc = helper_99_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2697);
    acc = helper_99_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2698);
    acc = helper_99_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2699);
    acc = helper_99_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2700);
    acc = helper_99_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2701);
    acc = helper_99_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2702);
    acc = helper_99_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2703);
    acc = helper_99_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2704);
    acc = helper_99_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2705);
    acc = helper_99_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2706);
    acc = helper_99_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2707);
    acc = helper_99_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2708);
    acc = helper_99_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2709);
    acc = helper_99_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2710);
    acc = helper_99_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2711);
    acc = helper_99_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2712);
    acc = helper_99_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2713);
    acc = helper_99_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2714);
    acc = helper_99_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2715);
    acc = helper_99_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2716);
    acc = helper_99_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2717);
    acc = helper_99_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2718);
    acc
}

pub fn helper_99_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(99);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3069)
}

pub fn helper_99_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(100);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3070)
}

pub fn helper_99_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(101);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3071)
}

pub fn helper_99_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(102);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3072)
}

pub fn helper_99_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(103);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3073)
}

pub fn helper_99_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(104);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3074)
}

pub fn helper_99_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(105);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3075)
}

pub fn helper_99_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(106);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3076)
}

pub fn helper_99_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(107);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3077)
}

pub fn helper_99_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(108);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3078)
}

pub fn helper_99_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(109);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3079)
}

pub fn helper_99_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(110);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3080)
}

pub fn helper_99_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(111);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3081)
}

pub fn helper_99_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(112);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3082)
}

pub fn helper_99_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(113);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3083)
}

pub fn helper_99_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(114);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3084)
}

pub fn helper_99_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(115);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3085)
}

pub fn helper_99_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(116);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3086)
}

pub fn helper_99_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(117);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3087)
}

pub fn helper_99_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(118);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3088)
}

pub fn helper_99_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(119);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3089)
}

pub fn helper_99_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(120);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3090)
}

pub fn helper_99_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(121);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3091)
}

pub fn helper_99_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(122);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3092)
}

pub fn helper_99_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(123);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3093)
}

pub fn helper_99_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(124);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3094)
}

pub fn helper_99_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(125);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3095)
}

pub fn helper_99_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(126);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3096)
}

pub fn helper_99_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(127);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3097)
}

pub fn helper_99_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(128);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3098)
}

pub fn helper_99_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(129);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3099)
}

pub fn helper_99_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(130);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3100)
}

pub fn helper_99_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(131);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3101)
}

pub fn helper_99_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(132);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3102)
}

pub fn helper_99_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(133);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3103)
}

pub fn helper_99_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(134);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3104)
}
