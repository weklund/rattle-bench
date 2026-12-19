pub fn mix_109(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(126);
    acc = helper_109_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2853);
    acc = helper_109_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2854);
    acc = helper_109_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2855);
    acc = helper_109_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2856);
    acc = helper_109_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2857);
    acc = helper_109_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2858);
    acc = helper_109_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2859);
    acc = helper_109_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2860);
    acc = helper_109_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2861);
    acc = helper_109_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2862);
    acc = helper_109_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2863);
    acc = helper_109_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2864);
    acc = helper_109_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2865);
    acc = helper_109_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2866);
    acc = helper_109_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2867);
    acc = helper_109_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2868);
    acc = helper_109_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2869);
    acc = helper_109_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2870);
    acc = helper_109_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2871);
    acc = helper_109_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2872);
    acc = helper_109_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2873);
    acc = helper_109_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2874);
    acc = helper_109_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2875);
    acc = helper_109_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2876);
    acc = helper_109_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2877);
    acc = helper_109_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2878);
    acc = helper_109_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2879);
    acc = helper_109_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2880);
    acc = helper_109_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2881);
    acc = helper_109_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2882);
    acc = helper_109_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2883);
    acc = helper_109_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2884);
    acc = helper_109_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2885);
    acc = helper_109_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2886);
    acc = helper_109_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2887);
    acc = helper_109_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2888);
    acc
}

pub fn helper_109_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(109);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3379)
}

pub fn helper_109_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(110);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3380)
}

pub fn helper_109_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(111);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3381)
}

pub fn helper_109_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(112);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3382)
}

pub fn helper_109_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(113);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3383)
}

pub fn helper_109_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(114);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3384)
}

pub fn helper_109_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(115);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3385)
}

pub fn helper_109_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(116);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3386)
}

pub fn helper_109_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(117);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3387)
}

pub fn helper_109_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(118);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3388)
}

pub fn helper_109_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(119);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3389)
}

pub fn helper_109_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(120);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3390)
}

pub fn helper_109_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(121);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3391)
}

pub fn helper_109_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(122);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3392)
}

pub fn helper_109_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(123);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3393)
}

pub fn helper_109_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(124);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3394)
}

pub fn helper_109_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(125);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3395)
}

pub fn helper_109_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(126);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3396)
}

pub fn helper_109_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(127);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3397)
}

pub fn helper_109_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(128);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3398)
}

pub fn helper_109_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(129);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3399)
}

pub fn helper_109_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(130);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3400)
}

pub fn helper_109_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(131);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3401)
}

pub fn helper_109_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(132);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3402)
}

pub fn helper_109_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(133);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3403)
}

pub fn helper_109_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(134);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3404)
}

pub fn helper_109_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(135);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3405)
}

pub fn helper_109_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(136);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3406)
}

pub fn helper_109_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(137);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3407)
}

pub fn helper_109_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(138);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3408)
}

pub fn helper_109_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(139);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3409)
}

pub fn helper_109_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(140);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3410)
}

pub fn helper_109_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(141);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3411)
}

pub fn helper_109_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(142);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3412)
}

pub fn helper_109_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(143);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3413)
}

pub fn helper_109_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(144);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3414)
}
