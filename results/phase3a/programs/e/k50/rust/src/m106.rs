pub fn mix_106(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(123);
    acc = helper_106_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2802);
    acc = helper_106_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2803);
    acc = helper_106_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2804);
    acc = helper_106_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2805);
    acc = helper_106_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2806);
    acc = helper_106_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2807);
    acc = helper_106_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2808);
    acc = helper_106_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2809);
    acc = helper_106_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2810);
    acc = helper_106_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2811);
    acc = helper_106_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2812);
    acc = helper_106_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2813);
    acc = helper_106_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2814);
    acc = helper_106_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2815);
    acc = helper_106_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2816);
    acc = helper_106_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2817);
    acc = helper_106_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2818);
    acc = helper_106_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2819);
    acc = helper_106_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2820);
    acc = helper_106_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2821);
    acc = helper_106_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2822);
    acc = helper_106_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2823);
    acc = helper_106_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2824);
    acc = helper_106_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2825);
    acc = helper_106_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2826);
    acc = helper_106_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2827);
    acc = helper_106_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2828);
    acc = helper_106_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2829);
    acc = helper_106_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2830);
    acc = helper_106_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2831);
    acc = helper_106_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2832);
    acc = helper_106_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2833);
    acc = helper_106_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2834);
    acc = helper_106_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2835);
    acc = helper_106_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2836);
    acc = helper_106_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2837);
    acc
}

pub fn helper_106_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(106);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3286)
}

pub fn helper_106_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(107);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3287)
}

pub fn helper_106_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(108);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3288)
}

pub fn helper_106_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(109);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3289)
}

pub fn helper_106_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(110);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3290)
}

pub fn helper_106_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(111);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3291)
}

pub fn helper_106_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(112);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3292)
}

pub fn helper_106_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(113);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3293)
}

pub fn helper_106_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(114);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3294)
}

pub fn helper_106_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(115);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3295)
}

pub fn helper_106_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(116);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3296)
}

pub fn helper_106_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(117);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3297)
}

pub fn helper_106_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(118);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3298)
}

pub fn helper_106_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(119);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3299)
}

pub fn helper_106_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(120);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3300)
}

pub fn helper_106_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(121);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3301)
}

pub fn helper_106_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(122);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3302)
}

pub fn helper_106_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(123);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3303)
}

pub fn helper_106_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(124);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3304)
}

pub fn helper_106_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(125);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3305)
}

pub fn helper_106_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(126);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3306)
}

pub fn helper_106_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(127);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3307)
}

pub fn helper_106_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(128);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3308)
}

pub fn helper_106_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(129);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3309)
}

pub fn helper_106_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(130);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3310)
}

pub fn helper_106_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(131);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3311)
}

pub fn helper_106_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(132);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3312)
}

pub fn helper_106_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(133);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3313)
}

pub fn helper_106_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(134);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3314)
}

pub fn helper_106_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(135);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3315)
}

pub fn helper_106_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(136);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3316)
}

pub fn helper_106_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(137);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3317)
}

pub fn helper_106_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(138);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3318)
}

pub fn helper_106_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(139);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3319)
}

pub fn helper_106_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(140);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3320)
}

pub fn helper_106_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(141);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3321)
}
