pub fn mix_142(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(159);
    acc = helper_142_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3414);
    acc = helper_142_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3415);
    acc = helper_142_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3416);
    acc = helper_142_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3417);
    acc = helper_142_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3418);
    acc = helper_142_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3419);
    acc = helper_142_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3420);
    acc = helper_142_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3421);
    acc = helper_142_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3422);
    acc = helper_142_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3423);
    acc = helper_142_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3424);
    acc = helper_142_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3425);
    acc = helper_142_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3426);
    acc = helper_142_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3427);
    acc = helper_142_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3428);
    acc = helper_142_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3429);
    acc = helper_142_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3430);
    acc = helper_142_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3431);
    acc = helper_142_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3432);
    acc = helper_142_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3433);
    acc = helper_142_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3434);
    acc = helper_142_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3435);
    acc = helper_142_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3436);
    acc = helper_142_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3437);
    acc = helper_142_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3438);
    acc = helper_142_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3439);
    acc = helper_142_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3440);
    acc = helper_142_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3441);
    acc = helper_142_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3442);
    acc = helper_142_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3443);
    acc = helper_142_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3444);
    acc = helper_142_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3445);
    acc = helper_142_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3446);
    acc = helper_142_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3447);
    acc = helper_142_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3448);
    acc = helper_142_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3449);
    acc
}

pub fn helper_142_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(142);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4402)
}

pub fn helper_142_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(143);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4403)
}

pub fn helper_142_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(144);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4404)
}

pub fn helper_142_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(145);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4405)
}

pub fn helper_142_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(146);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4406)
}

pub fn helper_142_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(147);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4407)
}

pub fn helper_142_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(148);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4408)
}

pub fn helper_142_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(149);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4409)
}

pub fn helper_142_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(150);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4410)
}

pub fn helper_142_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(151);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4411)
}

pub fn helper_142_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(152);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4412)
}

pub fn helper_142_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(153);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4413)
}

pub fn helper_142_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(154);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4414)
}

pub fn helper_142_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(155);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4415)
}

pub fn helper_142_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(156);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4416)
}

pub fn helper_142_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(157);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4417)
}

pub fn helper_142_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(158);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4418)
}

pub fn helper_142_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(159);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4419)
}

pub fn helper_142_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(160);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4420)
}

pub fn helper_142_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(161);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4421)
}

pub fn helper_142_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(162);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4422)
}

pub fn helper_142_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(163);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4423)
}

pub fn helper_142_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(164);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4424)
}

pub fn helper_142_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(165);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4425)
}

pub fn helper_142_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(166);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4426)
}

pub fn helper_142_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(167);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4427)
}

pub fn helper_142_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(168);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4428)
}

pub fn helper_142_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(169);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4429)
}

pub fn helper_142_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(170);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4430)
}

pub fn helper_142_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(171);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4431)
}

pub fn helper_142_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(172);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4432)
}

pub fn helper_142_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(173);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4433)
}

pub fn helper_142_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(174);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4434)
}

pub fn helper_142_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(175);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4435)
}

pub fn helper_142_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(176);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4436)
}

pub fn helper_142_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(177);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4437)
}
