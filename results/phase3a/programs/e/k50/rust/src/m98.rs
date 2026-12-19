pub fn mix_98(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(115);
    acc = helper_98_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2666);
    acc = helper_98_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2667);
    acc = helper_98_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2668);
    acc = helper_98_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2669);
    acc = helper_98_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2670);
    acc = helper_98_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2671);
    acc = helper_98_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2672);
    acc = helper_98_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2673);
    acc = helper_98_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2674);
    acc = helper_98_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2675);
    acc = helper_98_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2676);
    acc = helper_98_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2677);
    acc = helper_98_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2678);
    acc = helper_98_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2679);
    acc = helper_98_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2680);
    acc = helper_98_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2681);
    acc = helper_98_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2682);
    acc = helper_98_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2683);
    acc = helper_98_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2684);
    acc = helper_98_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2685);
    acc = helper_98_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2686);
    acc = helper_98_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2687);
    acc = helper_98_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2688);
    acc = helper_98_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2689);
    acc = helper_98_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2690);
    acc = helper_98_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2691);
    acc = helper_98_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2692);
    acc = helper_98_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2693);
    acc = helper_98_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2694);
    acc = helper_98_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2695);
    acc = helper_98_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2696);
    acc = helper_98_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2697);
    acc = helper_98_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2698);
    acc = helper_98_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2699);
    acc = helper_98_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2700);
    acc = helper_98_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2701);
    acc
}

pub fn helper_98_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(98);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3038)
}

pub fn helper_98_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(99);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3039)
}

pub fn helper_98_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(100);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3040)
}

pub fn helper_98_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(101);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3041)
}

pub fn helper_98_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(102);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3042)
}

pub fn helper_98_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(103);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3043)
}

pub fn helper_98_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(104);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3044)
}

pub fn helper_98_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(105);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3045)
}

pub fn helper_98_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(106);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3046)
}

pub fn helper_98_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(107);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3047)
}

pub fn helper_98_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(108);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3048)
}

pub fn helper_98_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(109);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3049)
}

pub fn helper_98_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(110);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3050)
}

pub fn helper_98_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(111);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3051)
}

pub fn helper_98_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(112);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3052)
}

pub fn helper_98_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(113);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3053)
}

pub fn helper_98_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(114);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3054)
}

pub fn helper_98_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(115);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3055)
}

pub fn helper_98_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(116);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3056)
}

pub fn helper_98_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(117);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3057)
}

pub fn helper_98_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(118);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3058)
}

pub fn helper_98_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(119);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3059)
}

pub fn helper_98_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(120);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3060)
}

pub fn helper_98_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(121);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3061)
}

pub fn helper_98_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(122);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3062)
}

pub fn helper_98_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(123);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3063)
}

pub fn helper_98_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(124);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3064)
}

pub fn helper_98_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(125);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3065)
}

pub fn helper_98_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(126);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3066)
}

pub fn helper_98_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(127);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3067)
}

pub fn helper_98_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(128);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3068)
}

pub fn helper_98_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(129);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3069)
}

pub fn helper_98_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(130);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3070)
}

pub fn helper_98_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(131);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3071)
}

pub fn helper_98_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(132);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3072)
}

pub fn helper_98_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(133);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3073)
}
