pub fn mix_114(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(131);
    acc = helper_114_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2938);
    acc = helper_114_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2939);
    acc = helper_114_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2940);
    acc = helper_114_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2941);
    acc = helper_114_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2942);
    acc = helper_114_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2943);
    acc = helper_114_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2944);
    acc = helper_114_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2945);
    acc = helper_114_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2946);
    acc = helper_114_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2947);
    acc = helper_114_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2948);
    acc = helper_114_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2949);
    acc = helper_114_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2950);
    acc = helper_114_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2951);
    acc = helper_114_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2952);
    acc = helper_114_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2953);
    acc = helper_114_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2954);
    acc = helper_114_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2955);
    acc = helper_114_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2956);
    acc = helper_114_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2957);
    acc = helper_114_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2958);
    acc = helper_114_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2959);
    acc = helper_114_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2960);
    acc = helper_114_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2961);
    acc = helper_114_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2962);
    acc = helper_114_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2963);
    acc = helper_114_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2964);
    acc = helper_114_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2965);
    acc = helper_114_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2966);
    acc = helper_114_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2967);
    acc = helper_114_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2968);
    acc = helper_114_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2969);
    acc = helper_114_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2970);
    acc = helper_114_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2971);
    acc = helper_114_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2972);
    acc = helper_114_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2973);
    acc
}

pub fn helper_114_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(114);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3534)
}

pub fn helper_114_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(115);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3535)
}

pub fn helper_114_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(116);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3536)
}

pub fn helper_114_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(117);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3537)
}

pub fn helper_114_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(118);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3538)
}

pub fn helper_114_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(119);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3539)
}

pub fn helper_114_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(120);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3540)
}

pub fn helper_114_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(121);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3541)
}

pub fn helper_114_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(122);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3542)
}

pub fn helper_114_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(123);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3543)
}

pub fn helper_114_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(124);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3544)
}

pub fn helper_114_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(125);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3545)
}

pub fn helper_114_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(126);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3546)
}

pub fn helper_114_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(127);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3547)
}

pub fn helper_114_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(128);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3548)
}

pub fn helper_114_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(129);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3549)
}

pub fn helper_114_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(130);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3550)
}

pub fn helper_114_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(131);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3551)
}

pub fn helper_114_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(132);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3552)
}

pub fn helper_114_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(133);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3553)
}

pub fn helper_114_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(134);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3554)
}

pub fn helper_114_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(135);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3555)
}

pub fn helper_114_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(136);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3556)
}

pub fn helper_114_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(137);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3557)
}

pub fn helper_114_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(138);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3558)
}

pub fn helper_114_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(139);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3559)
}

pub fn helper_114_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(140);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3560)
}

pub fn helper_114_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(141);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3561)
}

pub fn helper_114_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(142);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3562)
}

pub fn helper_114_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(143);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3563)
}

pub fn helper_114_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(144);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3564)
}

pub fn helper_114_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(145);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3565)
}

pub fn helper_114_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(146);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3566)
}

pub fn helper_114_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(147);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3567)
}

pub fn helper_114_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(148);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3568)
}

pub fn helper_114_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(149);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3569)
}
