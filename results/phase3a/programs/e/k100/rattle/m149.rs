pub fn mix_149(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(166);
    acc = helper_149_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3533);
    acc = helper_149_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3534);
    acc = helper_149_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3535);
    acc = helper_149_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3536);
    acc = helper_149_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3537);
    acc = helper_149_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3538);
    acc = helper_149_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3539);
    acc = helper_149_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3540);
    acc = helper_149_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3541);
    acc = helper_149_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3542);
    acc = helper_149_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3543);
    acc = helper_149_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3544);
    acc = helper_149_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3545);
    acc = helper_149_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3546);
    acc = helper_149_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3547);
    acc = helper_149_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3548);
    acc = helper_149_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3549);
    acc = helper_149_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3550);
    acc = helper_149_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3551);
    acc = helper_149_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3552);
    acc = helper_149_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3553);
    acc = helper_149_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3554);
    acc = helper_149_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3555);
    acc = helper_149_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3556);
    acc = helper_149_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3557);
    acc = helper_149_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3558);
    acc = helper_149_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3559);
    acc = helper_149_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3560);
    acc = helper_149_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3561);
    acc = helper_149_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3562);
    acc = helper_149_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3563);
    acc = helper_149_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3564);
    acc = helper_149_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3565);
    acc = helper_149_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3566);
    acc = helper_149_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3567);
    acc = helper_149_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3568);
    acc
}

pub fn helper_149_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(149);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4619)
}

pub fn helper_149_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(150);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4620)
}

pub fn helper_149_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(151);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4621)
}

pub fn helper_149_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(152);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4622)
}

pub fn helper_149_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(153);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4623)
}

pub fn helper_149_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(154);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4624)
}

pub fn helper_149_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(155);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4625)
}

pub fn helper_149_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(156);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4626)
}

pub fn helper_149_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(157);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4627)
}

pub fn helper_149_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(158);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4628)
}

pub fn helper_149_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(159);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4629)
}

pub fn helper_149_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(160);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4630)
}

pub fn helper_149_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(161);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4631)
}

pub fn helper_149_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(162);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4632)
}

pub fn helper_149_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(163);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4633)
}

pub fn helper_149_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(164);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4634)
}

pub fn helper_149_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(165);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4635)
}

pub fn helper_149_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(166);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4636)
}

pub fn helper_149_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(167);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4637)
}

pub fn helper_149_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(168);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4638)
}

pub fn helper_149_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(169);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4639)
}

pub fn helper_149_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(170);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4640)
}

pub fn helper_149_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(171);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4641)
}

pub fn helper_149_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(172);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4642)
}

pub fn helper_149_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(173);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4643)
}

pub fn helper_149_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(174);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4644)
}

pub fn helper_149_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(175);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4645)
}

pub fn helper_149_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(176);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4646)
}

pub fn helper_149_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(177);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4647)
}

pub fn helper_149_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(178);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4648)
}

pub fn helper_149_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(179);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4649)
}

pub fn helper_149_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(180);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4650)
}

pub fn helper_149_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(181);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4651)
}

pub fn helper_149_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(182);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4652)
}

pub fn helper_149_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(183);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4653)
}

pub fn helper_149_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(184);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4654)
}
