pub fn mix_100(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(117);
    acc = helper_100_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2700);
    acc = helper_100_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2701);
    acc = helper_100_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2702);
    acc = helper_100_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2703);
    acc = helper_100_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2704);
    acc = helper_100_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2705);
    acc = helper_100_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2706);
    acc = helper_100_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2707);
    acc = helper_100_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2708);
    acc = helper_100_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2709);
    acc = helper_100_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2710);
    acc = helper_100_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2711);
    acc = helper_100_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2712);
    acc = helper_100_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2713);
    acc = helper_100_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2714);
    acc = helper_100_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2715);
    acc = helper_100_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2716);
    acc = helper_100_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2717);
    acc = helper_100_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2718);
    acc = helper_100_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2719);
    acc = helper_100_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2720);
    acc = helper_100_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2721);
    acc = helper_100_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2722);
    acc = helper_100_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2723);
    acc = helper_100_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2724);
    acc = helper_100_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2725);
    acc = helper_100_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2726);
    acc = helper_100_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2727);
    acc = helper_100_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2728);
    acc = helper_100_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2729);
    acc = helper_100_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2730);
    acc = helper_100_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2731);
    acc = helper_100_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2732);
    acc = helper_100_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2733);
    acc = helper_100_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2734);
    acc = helper_100_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2735);
    acc
}

pub fn helper_100_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(100);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3100)
}

pub fn helper_100_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(101);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3101)
}

pub fn helper_100_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(102);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3102)
}

pub fn helper_100_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(103);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3103)
}

pub fn helper_100_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(104);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3104)
}

pub fn helper_100_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(105);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3105)
}

pub fn helper_100_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(106);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3106)
}

pub fn helper_100_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(107);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3107)
}

pub fn helper_100_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(108);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3108)
}

pub fn helper_100_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(109);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3109)
}

pub fn helper_100_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(110);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3110)
}

pub fn helper_100_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(111);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3111)
}

pub fn helper_100_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(112);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3112)
}

pub fn helper_100_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(113);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3113)
}

pub fn helper_100_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(114);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3114)
}

pub fn helper_100_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(115);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3115)
}

pub fn helper_100_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(116);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3116)
}

pub fn helper_100_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(117);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3117)
}

pub fn helper_100_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(118);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3118)
}

pub fn helper_100_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(119);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3119)
}

pub fn helper_100_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(120);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3120)
}

pub fn helper_100_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(121);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3121)
}

pub fn helper_100_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(122);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3122)
}

pub fn helper_100_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(123);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3123)
}

pub fn helper_100_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(124);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3124)
}

pub fn helper_100_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(125);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3125)
}

pub fn helper_100_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(126);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3126)
}

pub fn helper_100_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(127);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3127)
}

pub fn helper_100_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(128);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3128)
}

pub fn helper_100_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(129);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3129)
}

pub fn helper_100_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(130);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3130)
}

pub fn helper_100_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(131);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3131)
}

pub fn helper_100_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(132);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3132)
}

pub fn helper_100_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(133);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3133)
}

pub fn helper_100_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(134);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3134)
}

pub fn helper_100_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(135);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3135)
}
