pub fn mix_118(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(135);
    acc = helper_118_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3006);
    acc = helper_118_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3007);
    acc = helper_118_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3008);
    acc = helper_118_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3009);
    acc = helper_118_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3010);
    acc = helper_118_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3011);
    acc = helper_118_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3012);
    acc = helper_118_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3013);
    acc = helper_118_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3014);
    acc = helper_118_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3015);
    acc = helper_118_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3016);
    acc = helper_118_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3017);
    acc = helper_118_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3018);
    acc = helper_118_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3019);
    acc = helper_118_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3020);
    acc = helper_118_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3021);
    acc = helper_118_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3022);
    acc = helper_118_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3023);
    acc = helper_118_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3024);
    acc = helper_118_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3025);
    acc = helper_118_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3026);
    acc = helper_118_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3027);
    acc = helper_118_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3028);
    acc = helper_118_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3029);
    acc = helper_118_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3030);
    acc = helper_118_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3031);
    acc = helper_118_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3032);
    acc = helper_118_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3033);
    acc = helper_118_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3034);
    acc = helper_118_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3035);
    acc = helper_118_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3036);
    acc = helper_118_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3037);
    acc = helper_118_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3038);
    acc = helper_118_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3039);
    acc = helper_118_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3040);
    acc = helper_118_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3041);
    acc
}

pub fn helper_118_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(118);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3658)
}

pub fn helper_118_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(119);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3659)
}

pub fn helper_118_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(120);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3660)
}

pub fn helper_118_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(121);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3661)
}

pub fn helper_118_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(122);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3662)
}

pub fn helper_118_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(123);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3663)
}

pub fn helper_118_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(124);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3664)
}

pub fn helper_118_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(125);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3665)
}

pub fn helper_118_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(126);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3666)
}

pub fn helper_118_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(127);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3667)
}

pub fn helper_118_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(128);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3668)
}

pub fn helper_118_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(129);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3669)
}

pub fn helper_118_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(130);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3670)
}

pub fn helper_118_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(131);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3671)
}

pub fn helper_118_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(132);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3672)
}

pub fn helper_118_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(133);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3673)
}

pub fn helper_118_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(134);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3674)
}

pub fn helper_118_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(135);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3675)
}

pub fn helper_118_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(136);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3676)
}

pub fn helper_118_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(137);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3677)
}

pub fn helper_118_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(138);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3678)
}

pub fn helper_118_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(139);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3679)
}

pub fn helper_118_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(140);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3680)
}

pub fn helper_118_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(141);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3681)
}

pub fn helper_118_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(142);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3682)
}

pub fn helper_118_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(143);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3683)
}

pub fn helper_118_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(144);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3684)
}

pub fn helper_118_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(145);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3685)
}

pub fn helper_118_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(146);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3686)
}

pub fn helper_118_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(147);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3687)
}

pub fn helper_118_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(148);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3688)
}

pub fn helper_118_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(149);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3689)
}

pub fn helper_118_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(150);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3690)
}

pub fn helper_118_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(151);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3691)
}

pub fn helper_118_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(152);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3692)
}

pub fn helper_118_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(153);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3693)
}
