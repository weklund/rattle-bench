pub fn mix_141(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(158);
    acc = helper_141_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3397);
    acc = helper_141_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3398);
    acc = helper_141_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3399);
    acc = helper_141_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3400);
    acc = helper_141_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3401);
    acc = helper_141_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3402);
    acc = helper_141_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3403);
    acc = helper_141_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3404);
    acc = helper_141_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3405);
    acc = helper_141_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3406);
    acc = helper_141_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3407);
    acc = helper_141_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3408);
    acc = helper_141_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3409);
    acc = helper_141_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3410);
    acc = helper_141_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3411);
    acc = helper_141_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3412);
    acc = helper_141_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3413);
    acc = helper_141_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3414);
    acc = helper_141_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3415);
    acc = helper_141_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3416);
    acc = helper_141_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3417);
    acc = helper_141_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3418);
    acc = helper_141_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3419);
    acc = helper_141_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3420);
    acc = helper_141_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3421);
    acc = helper_141_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3422);
    acc = helper_141_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3423);
    acc = helper_141_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3424);
    acc = helper_141_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3425);
    acc = helper_141_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3426);
    acc = helper_141_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3427);
    acc = helper_141_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3428);
    acc = helper_141_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3429);
    acc = helper_141_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3430);
    acc = helper_141_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3431);
    acc = helper_141_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3432);
    acc
}

pub fn helper_141_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(141);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4371)
}

pub fn helper_141_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(142);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4372)
}

pub fn helper_141_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(143);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4373)
}

pub fn helper_141_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(144);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4374)
}

pub fn helper_141_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(145);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4375)
}

pub fn helper_141_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(146);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4376)
}

pub fn helper_141_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(147);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4377)
}

pub fn helper_141_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(148);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4378)
}

pub fn helper_141_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(149);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4379)
}

pub fn helper_141_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(150);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4380)
}

pub fn helper_141_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(151);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4381)
}

pub fn helper_141_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(152);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4382)
}

pub fn helper_141_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(153);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4383)
}

pub fn helper_141_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(154);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4384)
}

pub fn helper_141_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(155);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4385)
}

pub fn helper_141_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(156);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4386)
}

pub fn helper_141_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(157);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4387)
}

pub fn helper_141_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(158);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4388)
}

pub fn helper_141_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(159);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4389)
}

pub fn helper_141_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(160);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4390)
}

pub fn helper_141_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(161);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4391)
}

pub fn helper_141_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(162);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4392)
}

pub fn helper_141_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(163);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4393)
}

pub fn helper_141_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(164);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4394)
}

pub fn helper_141_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(165);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4395)
}

pub fn helper_141_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(166);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4396)
}

pub fn helper_141_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(167);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4397)
}

pub fn helper_141_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(168);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4398)
}

pub fn helper_141_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(169);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4399)
}

pub fn helper_141_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(170);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4400)
}

pub fn helper_141_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(171);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4401)
}

pub fn helper_141_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(172);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4402)
}

pub fn helper_141_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(173);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4403)
}

pub fn helper_141_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(174);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4404)
}

pub fn helper_141_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(175);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4405)
}

pub fn helper_141_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(176);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4406)
}
