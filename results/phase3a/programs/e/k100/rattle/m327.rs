pub fn mix_327(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(344);
    acc = helper_327_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6559);
    acc = helper_327_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6560);
    acc = helper_327_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6561);
    acc = helper_327_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6562);
    acc = helper_327_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6563);
    acc = helper_327_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6564);
    acc = helper_327_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6565);
    acc = helper_327_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6566);
    acc = helper_327_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6567);
    acc = helper_327_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6568);
    acc = helper_327_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6569);
    acc = helper_327_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6570);
    acc = helper_327_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6571);
    acc = helper_327_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6572);
    acc = helper_327_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6573);
    acc = helper_327_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6574);
    acc = helper_327_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6575);
    acc = helper_327_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6576);
    acc = helper_327_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6577);
    acc = helper_327_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6578);
    acc = helper_327_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6579);
    acc = helper_327_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6580);
    acc = helper_327_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6581);
    acc = helper_327_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6582);
    acc = helper_327_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6583);
    acc = helper_327_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6584);
    acc = helper_327_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6585);
    acc = helper_327_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6586);
    acc = helper_327_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6587);
    acc = helper_327_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6588);
    acc = helper_327_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6589);
    acc = helper_327_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6590);
    acc = helper_327_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6591);
    acc = helper_327_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6592);
    acc = helper_327_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6593);
    acc = helper_327_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6594);
    acc
}

pub fn helper_327_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(327);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10137)
}

pub fn helper_327_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(328);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10138)
}

pub fn helper_327_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(329);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10139)
}

pub fn helper_327_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(330);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10140)
}

pub fn helper_327_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(331);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10141)
}

pub fn helper_327_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(332);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10142)
}

pub fn helper_327_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(333);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10143)
}

pub fn helper_327_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(334);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10144)
}

pub fn helper_327_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(335);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10145)
}

pub fn helper_327_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(336);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10146)
}

pub fn helper_327_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(337);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10147)
}

pub fn helper_327_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(338);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10148)
}

pub fn helper_327_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(339);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10149)
}

pub fn helper_327_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(340);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10150)
}

pub fn helper_327_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(341);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10151)
}

pub fn helper_327_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(342);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10152)
}

pub fn helper_327_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(343);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10153)
}

pub fn helper_327_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(344);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10154)
}

pub fn helper_327_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(345);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10155)
}

pub fn helper_327_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(346);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10156)
}

pub fn helper_327_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(347);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10157)
}

pub fn helper_327_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(348);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10158)
}

pub fn helper_327_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(349);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10159)
}

pub fn helper_327_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(350);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10160)
}

pub fn helper_327_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(351);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10161)
}

pub fn helper_327_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(352);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10162)
}

pub fn helper_327_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(353);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10163)
}

pub fn helper_327_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(354);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10164)
}

pub fn helper_327_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(355);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10165)
}

pub fn helper_327_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(356);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10166)
}

pub fn helper_327_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(357);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10167)
}

pub fn helper_327_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(358);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10168)
}

pub fn helper_327_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(359);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10169)
}

pub fn helper_327_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(360);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10170)
}

pub fn helper_327_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(361);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10171)
}

pub fn helper_327_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(362);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10172)
}
