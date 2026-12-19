pub fn mix_112(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(129);
    acc = helper_112_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2904);
    acc = helper_112_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2905);
    acc = helper_112_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2906);
    acc = helper_112_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2907);
    acc = helper_112_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2908);
    acc = helper_112_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2909);
    acc = helper_112_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2910);
    acc = helper_112_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2911);
    acc = helper_112_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2912);
    acc = helper_112_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2913);
    acc = helper_112_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2914);
    acc = helper_112_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2915);
    acc = helper_112_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2916);
    acc = helper_112_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2917);
    acc = helper_112_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2918);
    acc = helper_112_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2919);
    acc = helper_112_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2920);
    acc = helper_112_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2921);
    acc = helper_112_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2922);
    acc = helper_112_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2923);
    acc = helper_112_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2924);
    acc = helper_112_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2925);
    acc = helper_112_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2926);
    acc = helper_112_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2927);
    acc = helper_112_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2928);
    acc = helper_112_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2929);
    acc = helper_112_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2930);
    acc = helper_112_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2931);
    acc = helper_112_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2932);
    acc = helper_112_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2933);
    acc = helper_112_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2934);
    acc = helper_112_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2935);
    acc = helper_112_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2936);
    acc = helper_112_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2937);
    acc = helper_112_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2938);
    acc = helper_112_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2939);
    acc
}

pub fn helper_112_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(112);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3472)
}

pub fn helper_112_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(113);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3473)
}

pub fn helper_112_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(114);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3474)
}

pub fn helper_112_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(115);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3475)
}

pub fn helper_112_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(116);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3476)
}

pub fn helper_112_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(117);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3477)
}

pub fn helper_112_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(118);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3478)
}

pub fn helper_112_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(119);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3479)
}

pub fn helper_112_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(120);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3480)
}

pub fn helper_112_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(121);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3481)
}

pub fn helper_112_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(122);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3482)
}

pub fn helper_112_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(123);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3483)
}

pub fn helper_112_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(124);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3484)
}

pub fn helper_112_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(125);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3485)
}

pub fn helper_112_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(126);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3486)
}

pub fn helper_112_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(127);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3487)
}

pub fn helper_112_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(128);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3488)
}

pub fn helper_112_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(129);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3489)
}

pub fn helper_112_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(130);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3490)
}

pub fn helper_112_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(131);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3491)
}

pub fn helper_112_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(132);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3492)
}

pub fn helper_112_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(133);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3493)
}

pub fn helper_112_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(134);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3494)
}

pub fn helper_112_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(135);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3495)
}

pub fn helper_112_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(136);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3496)
}

pub fn helper_112_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(137);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3497)
}

pub fn helper_112_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(138);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3498)
}

pub fn helper_112_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(139);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3499)
}

pub fn helper_112_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(140);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3500)
}

pub fn helper_112_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(141);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3501)
}

pub fn helper_112_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(142);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3502)
}

pub fn helper_112_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(143);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3503)
}

pub fn helper_112_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(144);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3504)
}

pub fn helper_112_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(145);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3505)
}

pub fn helper_112_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(146);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3506)
}

pub fn helper_112_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(147);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3507)
}
