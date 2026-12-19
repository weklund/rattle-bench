pub fn mix_119(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(136);
    acc = helper_119_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3023);
    acc = helper_119_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3024);
    acc = helper_119_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3025);
    acc = helper_119_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3026);
    acc = helper_119_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3027);
    acc = helper_119_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3028);
    acc = helper_119_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3029);
    acc = helper_119_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3030);
    acc = helper_119_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3031);
    acc = helper_119_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3032);
    acc = helper_119_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3033);
    acc = helper_119_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3034);
    acc = helper_119_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3035);
    acc = helper_119_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3036);
    acc = helper_119_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3037);
    acc = helper_119_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3038);
    acc = helper_119_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3039);
    acc = helper_119_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3040);
    acc = helper_119_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3041);
    acc = helper_119_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3042);
    acc = helper_119_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3043);
    acc = helper_119_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3044);
    acc = helper_119_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3045);
    acc = helper_119_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3046);
    acc = helper_119_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3047);
    acc = helper_119_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3048);
    acc = helper_119_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3049);
    acc = helper_119_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3050);
    acc = helper_119_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3051);
    acc = helper_119_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3052);
    acc = helper_119_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3053);
    acc = helper_119_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3054);
    acc = helper_119_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3055);
    acc = helper_119_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3056);
    acc = helper_119_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3057);
    acc = helper_119_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3058);
    acc
}

pub fn helper_119_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(119);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3689)
}

pub fn helper_119_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(120);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3690)
}

pub fn helper_119_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(121);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3691)
}

pub fn helper_119_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(122);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3692)
}

pub fn helper_119_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(123);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3693)
}

pub fn helper_119_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(124);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3694)
}

pub fn helper_119_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(125);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3695)
}

pub fn helper_119_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(126);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3696)
}

pub fn helper_119_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(127);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3697)
}

pub fn helper_119_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(128);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3698)
}

pub fn helper_119_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(129);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3699)
}

pub fn helper_119_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(130);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3700)
}

pub fn helper_119_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(131);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3701)
}

pub fn helper_119_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(132);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3702)
}

pub fn helper_119_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(133);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3703)
}

pub fn helper_119_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(134);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3704)
}

pub fn helper_119_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(135);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3705)
}

pub fn helper_119_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(136);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3706)
}

pub fn helper_119_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(137);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3707)
}

pub fn helper_119_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(138);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3708)
}

pub fn helper_119_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(139);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3709)
}

pub fn helper_119_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(140);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3710)
}

pub fn helper_119_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(141);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3711)
}

pub fn helper_119_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(142);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3712)
}

pub fn helper_119_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(143);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3713)
}

pub fn helper_119_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(144);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3714)
}

pub fn helper_119_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(145);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3715)
}

pub fn helper_119_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(146);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3716)
}

pub fn helper_119_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(147);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3717)
}

pub fn helper_119_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(148);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3718)
}

pub fn helper_119_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(149);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3719)
}

pub fn helper_119_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(150);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3720)
}

pub fn helper_119_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(151);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3721)
}

pub fn helper_119_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(152);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3722)
}

pub fn helper_119_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(153);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3723)
}

pub fn helper_119_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(154);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3724)
}
