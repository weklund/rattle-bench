pub fn mix_105(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(122);
    acc = helper_105_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2785);
    acc = helper_105_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2786);
    acc = helper_105_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2787);
    acc = helper_105_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2788);
    acc = helper_105_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2789);
    acc = helper_105_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2790);
    acc = helper_105_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2791);
    acc = helper_105_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2792);
    acc = helper_105_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2793);
    acc = helper_105_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2794);
    acc = helper_105_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2795);
    acc = helper_105_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2796);
    acc = helper_105_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2797);
    acc = helper_105_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2798);
    acc = helper_105_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2799);
    acc = helper_105_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2800);
    acc = helper_105_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2801);
    acc = helper_105_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2802);
    acc = helper_105_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2803);
    acc = helper_105_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2804);
    acc = helper_105_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2805);
    acc = helper_105_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2806);
    acc = helper_105_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2807);
    acc = helper_105_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2808);
    acc = helper_105_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2809);
    acc = helper_105_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2810);
    acc = helper_105_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2811);
    acc = helper_105_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2812);
    acc = helper_105_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2813);
    acc = helper_105_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2814);
    acc = helper_105_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2815);
    acc = helper_105_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2816);
    acc = helper_105_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2817);
    acc = helper_105_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2818);
    acc = helper_105_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2819);
    acc = helper_105_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2820);
    acc
}

pub fn helper_105_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(105);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3255)
}

pub fn helper_105_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(106);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3256)
}

pub fn helper_105_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(107);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3257)
}

pub fn helper_105_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(108);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3258)
}

pub fn helper_105_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(109);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3259)
}

pub fn helper_105_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(110);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3260)
}

pub fn helper_105_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(111);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3261)
}

pub fn helper_105_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(112);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3262)
}

pub fn helper_105_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(113);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3263)
}

pub fn helper_105_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(114);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3264)
}

pub fn helper_105_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(115);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3265)
}

pub fn helper_105_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(116);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3266)
}

pub fn helper_105_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(117);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3267)
}

pub fn helper_105_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(118);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3268)
}

pub fn helper_105_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(119);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3269)
}

pub fn helper_105_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(120);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3270)
}

pub fn helper_105_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(121);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3271)
}

pub fn helper_105_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(122);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3272)
}

pub fn helper_105_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(123);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3273)
}

pub fn helper_105_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(124);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3274)
}

pub fn helper_105_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(125);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3275)
}

pub fn helper_105_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(126);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3276)
}

pub fn helper_105_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(127);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3277)
}

pub fn helper_105_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(128);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3278)
}

pub fn helper_105_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(129);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3279)
}

pub fn helper_105_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(130);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3280)
}

pub fn helper_105_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(131);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3281)
}

pub fn helper_105_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(132);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3282)
}

pub fn helper_105_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(133);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3283)
}

pub fn helper_105_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(134);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3284)
}

pub fn helper_105_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(135);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3285)
}

pub fn helper_105_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(136);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3286)
}

pub fn helper_105_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(137);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3287)
}

pub fn helper_105_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(138);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3288)
}

pub fn helper_105_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(139);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3289)
}

pub fn helper_105_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(140);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3290)
}
