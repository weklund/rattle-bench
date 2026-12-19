pub fn mix_138(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(155);
    acc = helper_138_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3346);
    acc = helper_138_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3347);
    acc = helper_138_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3348);
    acc = helper_138_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3349);
    acc = helper_138_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3350);
    acc = helper_138_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3351);
    acc = helper_138_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3352);
    acc = helper_138_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3353);
    acc = helper_138_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3354);
    acc = helper_138_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3355);
    acc = helper_138_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3356);
    acc = helper_138_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3357);
    acc = helper_138_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3358);
    acc = helper_138_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3359);
    acc = helper_138_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3360);
    acc = helper_138_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3361);
    acc = helper_138_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3362);
    acc = helper_138_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3363);
    acc = helper_138_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3364);
    acc = helper_138_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3365);
    acc = helper_138_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3366);
    acc = helper_138_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3367);
    acc = helper_138_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3368);
    acc = helper_138_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3369);
    acc = helper_138_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3370);
    acc = helper_138_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3371);
    acc = helper_138_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3372);
    acc = helper_138_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3373);
    acc = helper_138_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3374);
    acc = helper_138_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3375);
    acc = helper_138_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3376);
    acc = helper_138_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3377);
    acc = helper_138_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3378);
    acc = helper_138_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3379);
    acc = helper_138_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3380);
    acc = helper_138_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3381);
    acc
}

pub fn helper_138_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(138);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4278)
}

pub fn helper_138_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(139);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4279)
}

pub fn helper_138_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(140);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4280)
}

pub fn helper_138_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(141);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4281)
}

pub fn helper_138_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(142);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4282)
}

pub fn helper_138_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(143);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4283)
}

pub fn helper_138_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(144);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4284)
}

pub fn helper_138_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(145);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4285)
}

pub fn helper_138_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(146);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4286)
}

pub fn helper_138_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(147);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4287)
}

pub fn helper_138_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(148);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4288)
}

pub fn helper_138_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(149);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4289)
}

pub fn helper_138_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(150);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4290)
}

pub fn helper_138_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(151);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4291)
}

pub fn helper_138_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(152);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4292)
}

pub fn helper_138_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(153);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4293)
}

pub fn helper_138_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(154);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4294)
}

pub fn helper_138_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(155);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4295)
}

pub fn helper_138_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(156);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4296)
}

pub fn helper_138_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(157);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4297)
}

pub fn helper_138_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(158);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4298)
}

pub fn helper_138_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(159);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4299)
}

pub fn helper_138_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(160);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4300)
}

pub fn helper_138_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(161);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4301)
}

pub fn helper_138_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(162);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4302)
}

pub fn helper_138_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(163);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4303)
}

pub fn helper_138_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(164);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4304)
}

pub fn helper_138_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(165);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4305)
}

pub fn helper_138_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(166);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4306)
}

pub fn helper_138_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(167);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4307)
}

pub fn helper_138_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(168);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4308)
}

pub fn helper_138_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(169);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4309)
}

pub fn helper_138_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(170);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4310)
}

pub fn helper_138_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(171);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4311)
}

pub fn helper_138_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(172);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4312)
}

pub fn helper_138_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(173);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4313)
}
