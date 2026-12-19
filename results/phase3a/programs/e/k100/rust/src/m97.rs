pub fn mix_97(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(114);
    acc = helper_97_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2649);
    acc = helper_97_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2650);
    acc = helper_97_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2651);
    acc = helper_97_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2652);
    acc = helper_97_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2653);
    acc = helper_97_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2654);
    acc = helper_97_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2655);
    acc = helper_97_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2656);
    acc = helper_97_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2657);
    acc = helper_97_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2658);
    acc = helper_97_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2659);
    acc = helper_97_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2660);
    acc = helper_97_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2661);
    acc = helper_97_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2662);
    acc = helper_97_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2663);
    acc = helper_97_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2664);
    acc = helper_97_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2665);
    acc = helper_97_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2666);
    acc = helper_97_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2667);
    acc = helper_97_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2668);
    acc = helper_97_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2669);
    acc = helper_97_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2670);
    acc = helper_97_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2671);
    acc = helper_97_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2672);
    acc = helper_97_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2673);
    acc = helper_97_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2674);
    acc = helper_97_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2675);
    acc = helper_97_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2676);
    acc = helper_97_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2677);
    acc = helper_97_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2678);
    acc = helper_97_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2679);
    acc = helper_97_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2680);
    acc = helper_97_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2681);
    acc = helper_97_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2682);
    acc = helper_97_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2683);
    acc = helper_97_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2684);
    acc
}

pub fn helper_97_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(97);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3007)
}

pub fn helper_97_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(98);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3008)
}

pub fn helper_97_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(99);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3009)
}

pub fn helper_97_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(100);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3010)
}

pub fn helper_97_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(101);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3011)
}

pub fn helper_97_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(102);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3012)
}

pub fn helper_97_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(103);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3013)
}

pub fn helper_97_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(104);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3014)
}

pub fn helper_97_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(105);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3015)
}

pub fn helper_97_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(106);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3016)
}

pub fn helper_97_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(107);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3017)
}

pub fn helper_97_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(108);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3018)
}

pub fn helper_97_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(109);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3019)
}

pub fn helper_97_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(110);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3020)
}

pub fn helper_97_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(111);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3021)
}

pub fn helper_97_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(112);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3022)
}

pub fn helper_97_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(113);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3023)
}

pub fn helper_97_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(114);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3024)
}

pub fn helper_97_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(115);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3025)
}

pub fn helper_97_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(116);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3026)
}

pub fn helper_97_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(117);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3027)
}

pub fn helper_97_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(118);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3028)
}

pub fn helper_97_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(119);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3029)
}

pub fn helper_97_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(120);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3030)
}

pub fn helper_97_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(121);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3031)
}

pub fn helper_97_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(122);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3032)
}

pub fn helper_97_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(123);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3033)
}

pub fn helper_97_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(124);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3034)
}

pub fn helper_97_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(125);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3035)
}

pub fn helper_97_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(126);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3036)
}

pub fn helper_97_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(127);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3037)
}

pub fn helper_97_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(128);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3038)
}

pub fn helper_97_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(129);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3039)
}

pub fn helper_97_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(130);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3040)
}

pub fn helper_97_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(131);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3041)
}

pub fn helper_97_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(132);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3042)
}
