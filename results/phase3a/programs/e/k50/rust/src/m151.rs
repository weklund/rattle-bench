pub fn mix_151(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(168);
    acc = helper_151_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3567);
    acc = helper_151_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3568);
    acc = helper_151_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3569);
    acc = helper_151_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3570);
    acc = helper_151_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3571);
    acc = helper_151_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3572);
    acc = helper_151_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3573);
    acc = helper_151_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3574);
    acc = helper_151_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3575);
    acc = helper_151_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3576);
    acc = helper_151_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3577);
    acc = helper_151_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3578);
    acc = helper_151_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3579);
    acc = helper_151_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3580);
    acc = helper_151_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3581);
    acc = helper_151_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3582);
    acc = helper_151_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3583);
    acc = helper_151_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3584);
    acc = helper_151_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3585);
    acc = helper_151_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3586);
    acc = helper_151_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3587);
    acc = helper_151_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3588);
    acc = helper_151_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3589);
    acc = helper_151_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3590);
    acc = helper_151_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3591);
    acc = helper_151_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3592);
    acc = helper_151_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3593);
    acc = helper_151_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3594);
    acc = helper_151_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3595);
    acc = helper_151_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3596);
    acc = helper_151_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3597);
    acc = helper_151_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3598);
    acc = helper_151_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3599);
    acc = helper_151_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3600);
    acc = helper_151_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3601);
    acc = helper_151_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3602);
    acc
}

pub fn helper_151_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(151);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4681)
}

pub fn helper_151_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(152);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4682)
}

pub fn helper_151_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(153);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4683)
}

pub fn helper_151_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(154);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4684)
}

pub fn helper_151_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(155);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4685)
}

pub fn helper_151_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(156);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4686)
}

pub fn helper_151_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(157);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4687)
}

pub fn helper_151_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(158);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4688)
}

pub fn helper_151_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(159);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4689)
}

pub fn helper_151_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(160);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4690)
}

pub fn helper_151_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(161);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4691)
}

pub fn helper_151_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(162);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4692)
}

pub fn helper_151_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(163);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4693)
}

pub fn helper_151_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(164);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4694)
}

pub fn helper_151_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(165);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4695)
}

pub fn helper_151_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(166);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4696)
}

pub fn helper_151_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(167);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4697)
}

pub fn helper_151_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(168);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4698)
}

pub fn helper_151_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(169);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4699)
}

pub fn helper_151_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(170);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4700)
}

pub fn helper_151_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(171);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4701)
}

pub fn helper_151_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(172);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4702)
}

pub fn helper_151_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(173);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4703)
}

pub fn helper_151_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(174);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4704)
}

pub fn helper_151_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(175);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4705)
}

pub fn helper_151_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(176);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4706)
}

pub fn helper_151_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(177);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4707)
}

pub fn helper_151_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(178);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4708)
}

pub fn helper_151_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(179);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4709)
}

pub fn helper_151_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(180);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4710)
}

pub fn helper_151_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(181);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4711)
}

pub fn helper_151_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(182);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4712)
}

pub fn helper_151_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(183);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4713)
}

pub fn helper_151_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(184);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4714)
}

pub fn helper_151_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(185);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4715)
}

pub fn helper_151_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(186);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4716)
}
