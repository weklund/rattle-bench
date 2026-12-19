pub fn mix_113(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(130);
    acc = helper_113_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2921);
    acc = helper_113_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2922);
    acc = helper_113_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2923);
    acc = helper_113_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2924);
    acc = helper_113_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2925);
    acc = helper_113_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2926);
    acc = helper_113_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2927);
    acc = helper_113_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2928);
    acc = helper_113_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2929);
    acc = helper_113_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2930);
    acc = helper_113_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2931);
    acc = helper_113_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2932);
    acc = helper_113_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2933);
    acc = helper_113_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2934);
    acc = helper_113_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2935);
    acc = helper_113_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2936);
    acc = helper_113_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2937);
    acc = helper_113_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2938);
    acc = helper_113_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2939);
    acc = helper_113_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2940);
    acc = helper_113_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2941);
    acc = helper_113_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2942);
    acc = helper_113_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2943);
    acc = helper_113_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2944);
    acc = helper_113_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2945);
    acc = helper_113_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2946);
    acc = helper_113_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2947);
    acc = helper_113_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2948);
    acc = helper_113_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2949);
    acc = helper_113_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2950);
    acc = helper_113_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2951);
    acc = helper_113_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2952);
    acc = helper_113_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2953);
    acc = helper_113_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2954);
    acc = helper_113_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2955);
    acc = helper_113_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2956);
    acc
}

pub fn helper_113_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(113);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3503)
}

pub fn helper_113_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(114);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3504)
}

pub fn helper_113_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(115);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3505)
}

pub fn helper_113_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(116);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3506)
}

pub fn helper_113_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(117);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3507)
}

pub fn helper_113_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(118);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3508)
}

pub fn helper_113_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(119);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3509)
}

pub fn helper_113_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(120);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3510)
}

pub fn helper_113_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(121);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3511)
}

pub fn helper_113_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(122);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3512)
}

pub fn helper_113_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(123);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3513)
}

pub fn helper_113_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(124);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3514)
}

pub fn helper_113_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(125);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3515)
}

pub fn helper_113_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(126);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3516)
}

pub fn helper_113_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(127);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3517)
}

pub fn helper_113_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(128);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3518)
}

pub fn helper_113_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(129);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3519)
}

pub fn helper_113_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(130);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3520)
}

pub fn helper_113_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(131);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3521)
}

pub fn helper_113_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(132);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3522)
}

pub fn helper_113_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(133);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3523)
}

pub fn helper_113_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(134);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3524)
}

pub fn helper_113_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(135);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3525)
}

pub fn helper_113_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(136);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3526)
}

pub fn helper_113_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(137);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3527)
}

pub fn helper_113_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(138);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3528)
}

pub fn helper_113_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(139);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3529)
}

pub fn helper_113_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(140);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3530)
}

pub fn helper_113_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(141);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3531)
}

pub fn helper_113_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(142);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3532)
}

pub fn helper_113_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(143);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3533)
}

pub fn helper_113_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(144);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3534)
}

pub fn helper_113_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(145);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3535)
}

pub fn helper_113_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(146);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3536)
}

pub fn helper_113_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(147);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3537)
}

pub fn helper_113_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(148);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3538)
}
