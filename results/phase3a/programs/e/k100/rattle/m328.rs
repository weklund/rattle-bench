pub fn mix_328(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(345);
    acc = helper_328_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6576);
    acc = helper_328_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6577);
    acc = helper_328_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6578);
    acc = helper_328_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6579);
    acc = helper_328_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6580);
    acc = helper_328_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6581);
    acc = helper_328_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6582);
    acc = helper_328_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6583);
    acc = helper_328_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6584);
    acc = helper_328_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6585);
    acc = helper_328_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6586);
    acc = helper_328_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6587);
    acc = helper_328_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6588);
    acc = helper_328_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6589);
    acc = helper_328_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6590);
    acc = helper_328_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6591);
    acc = helper_328_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6592);
    acc = helper_328_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6593);
    acc = helper_328_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6594);
    acc = helper_328_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6595);
    acc = helper_328_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6596);
    acc = helper_328_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6597);
    acc = helper_328_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6598);
    acc = helper_328_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6599);
    acc = helper_328_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6600);
    acc = helper_328_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6601);
    acc = helper_328_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6602);
    acc = helper_328_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6603);
    acc = helper_328_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6604);
    acc = helper_328_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6605);
    acc = helper_328_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6606);
    acc = helper_328_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6607);
    acc = helper_328_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6608);
    acc = helper_328_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6609);
    acc = helper_328_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6610);
    acc = helper_328_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6611);
    acc
}

pub fn helper_328_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(328);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10168)
}

pub fn helper_328_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(329);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10169)
}

pub fn helper_328_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(330);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10170)
}

pub fn helper_328_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(331);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10171)
}

pub fn helper_328_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(332);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10172)
}

pub fn helper_328_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(333);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10173)
}

pub fn helper_328_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(334);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10174)
}

pub fn helper_328_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(335);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10175)
}

pub fn helper_328_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(336);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10176)
}

pub fn helper_328_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(337);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10177)
}

pub fn helper_328_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(338);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10178)
}

pub fn helper_328_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(339);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10179)
}

pub fn helper_328_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(340);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10180)
}

pub fn helper_328_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(341);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10181)
}

pub fn helper_328_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(342);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10182)
}

pub fn helper_328_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(343);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10183)
}

pub fn helper_328_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(344);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10184)
}

pub fn helper_328_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(345);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10185)
}

pub fn helper_328_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(346);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10186)
}

pub fn helper_328_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(347);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10187)
}

pub fn helper_328_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(348);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10188)
}

pub fn helper_328_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(349);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10189)
}

pub fn helper_328_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(350);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10190)
}

pub fn helper_328_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(351);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10191)
}

pub fn helper_328_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(352);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10192)
}

pub fn helper_328_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(353);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10193)
}

pub fn helper_328_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(354);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10194)
}

pub fn helper_328_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(355);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10195)
}

pub fn helper_328_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(356);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10196)
}

pub fn helper_328_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(357);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10197)
}

pub fn helper_328_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(358);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10198)
}

pub fn helper_328_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(359);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10199)
}

pub fn helper_328_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(360);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10200)
}

pub fn helper_328_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(361);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10201)
}

pub fn helper_328_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(362);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10202)
}

pub fn helper_328_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(363);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10203)
}
