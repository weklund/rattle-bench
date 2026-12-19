pub fn mix_96(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(113);
    acc = helper_96_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2632);
    acc = helper_96_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2633);
    acc = helper_96_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2634);
    acc = helper_96_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2635);
    acc = helper_96_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2636);
    acc = helper_96_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2637);
    acc = helper_96_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2638);
    acc = helper_96_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2639);
    acc = helper_96_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2640);
    acc = helper_96_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2641);
    acc = helper_96_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2642);
    acc = helper_96_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2643);
    acc = helper_96_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2644);
    acc = helper_96_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2645);
    acc = helper_96_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2646);
    acc = helper_96_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2647);
    acc = helper_96_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2648);
    acc = helper_96_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2649);
    acc = helper_96_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2650);
    acc = helper_96_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2651);
    acc = helper_96_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2652);
    acc = helper_96_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2653);
    acc = helper_96_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2654);
    acc = helper_96_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2655);
    acc = helper_96_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2656);
    acc = helper_96_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2657);
    acc = helper_96_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2658);
    acc = helper_96_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2659);
    acc = helper_96_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2660);
    acc = helper_96_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2661);
    acc = helper_96_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2662);
    acc = helper_96_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2663);
    acc = helper_96_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2664);
    acc = helper_96_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2665);
    acc = helper_96_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2666);
    acc = helper_96_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2667);
    acc
}

pub fn helper_96_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(96);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2976)
}

pub fn helper_96_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(97);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2977)
}

pub fn helper_96_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(98);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2978)
}

pub fn helper_96_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(99);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2979)
}

pub fn helper_96_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(100);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2980)
}

pub fn helper_96_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(101);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2981)
}

pub fn helper_96_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(102);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2982)
}

pub fn helper_96_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(103);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2983)
}

pub fn helper_96_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(104);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2984)
}

pub fn helper_96_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(105);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2985)
}

pub fn helper_96_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(106);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2986)
}

pub fn helper_96_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(107);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2987)
}

pub fn helper_96_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(108);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2988)
}

pub fn helper_96_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(109);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2989)
}

pub fn helper_96_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(110);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2990)
}

pub fn helper_96_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(111);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2991)
}

pub fn helper_96_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(112);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2992)
}

pub fn helper_96_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(113);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2993)
}

pub fn helper_96_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(114);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2994)
}

pub fn helper_96_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(115);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2995)
}

pub fn helper_96_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(116);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2996)
}

pub fn helper_96_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(117);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2997)
}

pub fn helper_96_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(118);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2998)
}

pub fn helper_96_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(119);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2999)
}

pub fn helper_96_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(120);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3000)
}

pub fn helper_96_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(121);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3001)
}

pub fn helper_96_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(122);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3002)
}

pub fn helper_96_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(123);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3003)
}

pub fn helper_96_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(124);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3004)
}

pub fn helper_96_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(125);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3005)
}

pub fn helper_96_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(126);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3006)
}

pub fn helper_96_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(127);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3007)
}

pub fn helper_96_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(128);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3008)
}

pub fn helper_96_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(129);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3009)
}

pub fn helper_96_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(130);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3010)
}

pub fn helper_96_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(131);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3011)
}
