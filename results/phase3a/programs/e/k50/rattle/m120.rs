pub fn mix_120(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(137);
    acc = helper_120_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3040);
    acc = helper_120_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3041);
    acc = helper_120_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3042);
    acc = helper_120_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3043);
    acc = helper_120_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3044);
    acc = helper_120_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3045);
    acc = helper_120_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3046);
    acc = helper_120_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3047);
    acc = helper_120_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3048);
    acc = helper_120_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3049);
    acc = helper_120_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3050);
    acc = helper_120_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3051);
    acc = helper_120_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3052);
    acc = helper_120_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3053);
    acc = helper_120_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3054);
    acc = helper_120_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3055);
    acc = helper_120_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3056);
    acc = helper_120_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3057);
    acc = helper_120_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3058);
    acc = helper_120_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3059);
    acc = helper_120_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3060);
    acc = helper_120_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3061);
    acc = helper_120_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3062);
    acc = helper_120_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3063);
    acc = helper_120_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3064);
    acc = helper_120_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3065);
    acc = helper_120_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3066);
    acc = helper_120_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3067);
    acc = helper_120_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3068);
    acc = helper_120_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3069);
    acc = helper_120_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3070);
    acc = helper_120_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3071);
    acc = helper_120_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3072);
    acc = helper_120_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3073);
    acc = helper_120_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3074);
    acc = helper_120_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3075);
    acc
}

pub fn helper_120_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(120);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3720)
}

pub fn helper_120_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(121);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3721)
}

pub fn helper_120_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(122);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3722)
}

pub fn helper_120_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(123);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3723)
}

pub fn helper_120_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(124);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3724)
}

pub fn helper_120_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(125);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3725)
}

pub fn helper_120_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(126);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3726)
}

pub fn helper_120_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(127);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3727)
}

pub fn helper_120_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(128);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3728)
}

pub fn helper_120_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(129);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3729)
}

pub fn helper_120_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(130);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3730)
}

pub fn helper_120_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(131);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3731)
}

pub fn helper_120_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(132);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3732)
}

pub fn helper_120_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(133);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3733)
}

pub fn helper_120_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(134);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3734)
}

pub fn helper_120_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(135);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3735)
}

pub fn helper_120_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(136);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3736)
}

pub fn helper_120_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(137);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3737)
}

pub fn helper_120_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(138);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3738)
}

pub fn helper_120_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(139);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3739)
}

pub fn helper_120_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(140);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3740)
}

pub fn helper_120_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(141);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3741)
}

pub fn helper_120_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(142);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3742)
}

pub fn helper_120_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(143);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3743)
}

pub fn helper_120_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(144);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3744)
}

pub fn helper_120_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(145);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3745)
}

pub fn helper_120_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(146);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3746)
}

pub fn helper_120_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(147);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3747)
}

pub fn helper_120_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(148);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3748)
}

pub fn helper_120_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(149);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3749)
}

pub fn helper_120_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(150);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3750)
}

pub fn helper_120_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(151);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3751)
}

pub fn helper_120_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(152);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3752)
}

pub fn helper_120_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(153);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3753)
}

pub fn helper_120_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(154);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3754)
}

pub fn helper_120_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(155);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3755)
}
