pub fn mix_152(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(169);
    acc = helper_152_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3584);
    acc = helper_152_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3585);
    acc = helper_152_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3586);
    acc = helper_152_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3587);
    acc = helper_152_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3588);
    acc = helper_152_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3589);
    acc = helper_152_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3590);
    acc = helper_152_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3591);
    acc = helper_152_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3592);
    acc = helper_152_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3593);
    acc = helper_152_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3594);
    acc = helper_152_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3595);
    acc = helper_152_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3596);
    acc = helper_152_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3597);
    acc = helper_152_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3598);
    acc = helper_152_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3599);
    acc = helper_152_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3600);
    acc = helper_152_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3601);
    acc = helper_152_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3602);
    acc = helper_152_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3603);
    acc = helper_152_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3604);
    acc = helper_152_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3605);
    acc = helper_152_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3606);
    acc = helper_152_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3607);
    acc = helper_152_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3608);
    acc = helper_152_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3609);
    acc = helper_152_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3610);
    acc = helper_152_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3611);
    acc = helper_152_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3612);
    acc = helper_152_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3613);
    acc = helper_152_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3614);
    acc = helper_152_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3615);
    acc = helper_152_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3616);
    acc = helper_152_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3617);
    acc = helper_152_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3618);
    acc = helper_152_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3619);
    acc
}

pub fn helper_152_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(152);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4712)
}

pub fn helper_152_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(153);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4713)
}

pub fn helper_152_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(154);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4714)
}

pub fn helper_152_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(155);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4715)
}

pub fn helper_152_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(156);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4716)
}

pub fn helper_152_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(157);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4717)
}

pub fn helper_152_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(158);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4718)
}

pub fn helper_152_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(159);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4719)
}

pub fn helper_152_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(160);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4720)
}

pub fn helper_152_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(161);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4721)
}

pub fn helper_152_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(162);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4722)
}

pub fn helper_152_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(163);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4723)
}

pub fn helper_152_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(164);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4724)
}

pub fn helper_152_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(165);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4725)
}

pub fn helper_152_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(166);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4726)
}

pub fn helper_152_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(167);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4727)
}

pub fn helper_152_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(168);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4728)
}

pub fn helper_152_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(169);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4729)
}

pub fn helper_152_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(170);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4730)
}

pub fn helper_152_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(171);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4731)
}

pub fn helper_152_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(172);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4732)
}

pub fn helper_152_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(173);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 4733)
}

pub fn helper_152_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(174);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 4734)
}

pub fn helper_152_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(175);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 4735)
}

pub fn helper_152_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(176);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 4736)
}

pub fn helper_152_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(177);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 4737)
}

pub fn helper_152_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(178);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 4738)
}

pub fn helper_152_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(179);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 4739)
}

pub fn helper_152_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(180);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 4740)
}

pub fn helper_152_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(181);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 4741)
}

pub fn helper_152_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(182);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 4742)
}

pub fn helper_152_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(183);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 4743)
}

pub fn helper_152_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(184);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 4744)
}

pub fn helper_152_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(185);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 4745)
}

pub fn helper_152_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(186);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 4746)
}

pub fn helper_152_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(187);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 4747)
}
