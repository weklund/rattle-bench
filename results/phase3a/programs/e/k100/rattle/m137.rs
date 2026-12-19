pub fn mix_137(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(154);
    acc = helper_137_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3329);
    acc = helper_137_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3330);
    acc = helper_137_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3331);
    acc = helper_137_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3332);
    acc = helper_137_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3333);
    acc = helper_137_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3334);
    acc = helper_137_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3335);
    acc = helper_137_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3336);
    acc = helper_137_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3337);
    acc = helper_137_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3338);
    acc = helper_137_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3339);
    acc = helper_137_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3340);
    acc = helper_137_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3341);
    acc = helper_137_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3342);
    acc = helper_137_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3343);
    acc = helper_137_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3344);
    acc = helper_137_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3345);
    acc = helper_137_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3346);
    acc = helper_137_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3347);
    acc = helper_137_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3348);
    acc = helper_137_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3349);
    acc = helper_137_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3350);
    acc = helper_137_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3351);
    acc = helper_137_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3352);
    acc = helper_137_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3353);
    acc = helper_137_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3354);
    acc = helper_137_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3355);
    acc = helper_137_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3356);
    acc = helper_137_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3357);
    acc = helper_137_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3358);
    acc = helper_137_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3359);
    acc = helper_137_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3360);
    acc = helper_137_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3361);
    acc = helper_137_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3362);
    acc = helper_137_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3363);
    acc = helper_137_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3364);
    acc
}

pub fn helper_137_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(137);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4247)
}

pub fn helper_137_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(138);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4248)
}

pub fn helper_137_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(139);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4249)
}

pub fn helper_137_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(140);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4250)
}

pub fn helper_137_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(141);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4251)
}

pub fn helper_137_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(142);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4252)
}

pub fn helper_137_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(143);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4253)
}

pub fn helper_137_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(144);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4254)
}

pub fn helper_137_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(145);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4255)
}

pub fn helper_137_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(146);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4256)
}

pub fn helper_137_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(147);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4257)
}

pub fn helper_137_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(148);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4258)
}

pub fn helper_137_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(149);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4259)
}

pub fn helper_137_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(150);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4260)
}

pub fn helper_137_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(151);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4261)
}

pub fn helper_137_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(152);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4262)
}

pub fn helper_137_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(153);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4263)
}

pub fn helper_137_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(154);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4264)
}

pub fn helper_137_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(155);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4265)
}

pub fn helper_137_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(156);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4266)
}

pub fn helper_137_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(157);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4267)
}

pub fn helper_137_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(158);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4268)
}

pub fn helper_137_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(159);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4269)
}

pub fn helper_137_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(160);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4270)
}

pub fn helper_137_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(161);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4271)
}

pub fn helper_137_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(162);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4272)
}

pub fn helper_137_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(163);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4273)
}

pub fn helper_137_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(164);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4274)
}

pub fn helper_137_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(165);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4275)
}

pub fn helper_137_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(166);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4276)
}

pub fn helper_137_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(167);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4277)
}

pub fn helper_137_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(168);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4278)
}

pub fn helper_137_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(169);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4279)
}

pub fn helper_137_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(170);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4280)
}

pub fn helper_137_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(171);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4281)
}

pub fn helper_137_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(172);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4282)
}
