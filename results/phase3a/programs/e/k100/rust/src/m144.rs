pub fn mix_144(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(161);
    acc = helper_144_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3448);
    acc = helper_144_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3449);
    acc = helper_144_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3450);
    acc = helper_144_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3451);
    acc = helper_144_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3452);
    acc = helper_144_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3453);
    acc = helper_144_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3454);
    acc = helper_144_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3455);
    acc = helper_144_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3456);
    acc = helper_144_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3457);
    acc = helper_144_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3458);
    acc = helper_144_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3459);
    acc = helper_144_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3460);
    acc = helper_144_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3461);
    acc = helper_144_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3462);
    acc = helper_144_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3463);
    acc = helper_144_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3464);
    acc = helper_144_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3465);
    acc = helper_144_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3466);
    acc = helper_144_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3467);
    acc = helper_144_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3468);
    acc = helper_144_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3469);
    acc = helper_144_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3470);
    acc = helper_144_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3471);
    acc = helper_144_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3472);
    acc = helper_144_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3473);
    acc = helper_144_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3474);
    acc = helper_144_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3475);
    acc = helper_144_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3476);
    acc = helper_144_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3477);
    acc = helper_144_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3478);
    acc = helper_144_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3479);
    acc = helper_144_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3480);
    acc = helper_144_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3481);
    acc = helper_144_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3482);
    acc = helper_144_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3483);
    acc
}

pub fn helper_144_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(144);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4464)
}

pub fn helper_144_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(145);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4465)
}

pub fn helper_144_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(146);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4466)
}

pub fn helper_144_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(147);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4467)
}

pub fn helper_144_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(148);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4468)
}

pub fn helper_144_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(149);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4469)
}

pub fn helper_144_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(150);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4470)
}

pub fn helper_144_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(151);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4471)
}

pub fn helper_144_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(152);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4472)
}

pub fn helper_144_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(153);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4473)
}

pub fn helper_144_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(154);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4474)
}

pub fn helper_144_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(155);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4475)
}

pub fn helper_144_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(156);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4476)
}

pub fn helper_144_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(157);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4477)
}

pub fn helper_144_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(158);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4478)
}

pub fn helper_144_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(159);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4479)
}

pub fn helper_144_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(160);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4480)
}

pub fn helper_144_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(161);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4481)
}

pub fn helper_144_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(162);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4482)
}

pub fn helper_144_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(163);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4483)
}

pub fn helper_144_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(164);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4484)
}

pub fn helper_144_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(165);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4485)
}

pub fn helper_144_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(166);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4486)
}

pub fn helper_144_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(167);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4487)
}

pub fn helper_144_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(168);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4488)
}

pub fn helper_144_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(169);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4489)
}

pub fn helper_144_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(170);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4490)
}

pub fn helper_144_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(171);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4491)
}

pub fn helper_144_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(172);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4492)
}

pub fn helper_144_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(173);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4493)
}

pub fn helper_144_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(174);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4494)
}

pub fn helper_144_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(175);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4495)
}

pub fn helper_144_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(176);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4496)
}

pub fn helper_144_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(177);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4497)
}

pub fn helper_144_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(178);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4498)
}

pub fn helper_144_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(179);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4499)
}
