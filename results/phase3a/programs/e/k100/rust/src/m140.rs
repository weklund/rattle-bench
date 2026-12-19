pub fn mix_140(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(157);
    acc = helper_140_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3380);
    acc = helper_140_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3381);
    acc = helper_140_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3382);
    acc = helper_140_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3383);
    acc = helper_140_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3384);
    acc = helper_140_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3385);
    acc = helper_140_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3386);
    acc = helper_140_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3387);
    acc = helper_140_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3388);
    acc = helper_140_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3389);
    acc = helper_140_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3390);
    acc = helper_140_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3391);
    acc = helper_140_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3392);
    acc = helper_140_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3393);
    acc = helper_140_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3394);
    acc = helper_140_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3395);
    acc = helper_140_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3396);
    acc = helper_140_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3397);
    acc = helper_140_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3398);
    acc = helper_140_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3399);
    acc = helper_140_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3400);
    acc = helper_140_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3401);
    acc = helper_140_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3402);
    acc = helper_140_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3403);
    acc = helper_140_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3404);
    acc = helper_140_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3405);
    acc = helper_140_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3406);
    acc = helper_140_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3407);
    acc = helper_140_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3408);
    acc = helper_140_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3409);
    acc = helper_140_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3410);
    acc = helper_140_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3411);
    acc = helper_140_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3412);
    acc = helper_140_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3413);
    acc = helper_140_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3414);
    acc = helper_140_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3415);
    acc
}

pub fn helper_140_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(140);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4340)
}

pub fn helper_140_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(141);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4341)
}

pub fn helper_140_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(142);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4342)
}

pub fn helper_140_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(143);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4343)
}

pub fn helper_140_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(144);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4344)
}

pub fn helper_140_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(145);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4345)
}

pub fn helper_140_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(146);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4346)
}

pub fn helper_140_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(147);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4347)
}

pub fn helper_140_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(148);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4348)
}

pub fn helper_140_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(149);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4349)
}

pub fn helper_140_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(150);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4350)
}

pub fn helper_140_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(151);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4351)
}

pub fn helper_140_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(152);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4352)
}

pub fn helper_140_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(153);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4353)
}

pub fn helper_140_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(154);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4354)
}

pub fn helper_140_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(155);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4355)
}

pub fn helper_140_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(156);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4356)
}

pub fn helper_140_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(157);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4357)
}

pub fn helper_140_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(158);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4358)
}

pub fn helper_140_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(159);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4359)
}

pub fn helper_140_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(160);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4360)
}

pub fn helper_140_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(161);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4361)
}

pub fn helper_140_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(162);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4362)
}

pub fn helper_140_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(163);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4363)
}

pub fn helper_140_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(164);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4364)
}

pub fn helper_140_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(165);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4365)
}

pub fn helper_140_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(166);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4366)
}

pub fn helper_140_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(167);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4367)
}

pub fn helper_140_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(168);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4368)
}

pub fn helper_140_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(169);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4369)
}

pub fn helper_140_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(170);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4370)
}

pub fn helper_140_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(171);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4371)
}

pub fn helper_140_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(172);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4372)
}

pub fn helper_140_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(173);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4373)
}

pub fn helper_140_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(174);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4374)
}

pub fn helper_140_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(175);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4375)
}
