pub fn mix_329(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(346);
    acc = helper_329_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6593);
    acc = helper_329_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6594);
    acc = helper_329_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6595);
    acc = helper_329_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6596);
    acc = helper_329_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6597);
    acc = helper_329_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6598);
    acc = helper_329_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6599);
    acc = helper_329_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6600);
    acc = helper_329_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6601);
    acc = helper_329_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6602);
    acc = helper_329_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6603);
    acc = helper_329_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6604);
    acc = helper_329_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6605);
    acc = helper_329_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6606);
    acc = helper_329_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6607);
    acc = helper_329_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6608);
    acc = helper_329_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6609);
    acc = helper_329_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6610);
    acc = helper_329_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6611);
    acc = helper_329_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6612);
    acc = helper_329_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6613);
    acc = helper_329_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6614);
    acc = helper_329_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6615);
    acc = helper_329_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6616);
    acc = helper_329_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6617);
    acc = helper_329_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6618);
    acc = helper_329_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6619);
    acc = helper_329_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6620);
    acc = helper_329_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6621);
    acc = helper_329_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6622);
    acc = helper_329_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6623);
    acc = helper_329_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6624);
    acc = helper_329_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6625);
    acc = helper_329_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6626);
    acc = helper_329_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6627);
    acc = helper_329_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6628);
    acc
}

pub fn helper_329_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(329);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10199)
}

pub fn helper_329_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(330);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10200)
}

pub fn helper_329_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(331);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10201)
}

pub fn helper_329_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(332);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10202)
}

pub fn helper_329_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(333);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10203)
}

pub fn helper_329_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(334);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10204)
}

pub fn helper_329_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(335);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10205)
}

pub fn helper_329_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(336);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10206)
}

pub fn helper_329_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(337);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10207)
}

pub fn helper_329_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(338);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10208)
}

pub fn helper_329_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(339);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10209)
}

pub fn helper_329_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(340);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10210)
}

pub fn helper_329_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(341);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10211)
}

pub fn helper_329_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(342);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10212)
}

pub fn helper_329_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(343);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10213)
}

pub fn helper_329_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(344);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10214)
}

pub fn helper_329_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(345);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10215)
}

pub fn helper_329_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(346);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10216)
}

pub fn helper_329_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(347);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10217)
}

pub fn helper_329_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(348);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10218)
}

pub fn helper_329_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(349);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10219)
}

pub fn helper_329_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(350);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10220)
}

pub fn helper_329_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(351);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10221)
}

pub fn helper_329_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(352);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10222)
}

pub fn helper_329_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(353);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10223)
}

pub fn helper_329_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(354);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10224)
}

pub fn helper_329_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(355);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10225)
}

pub fn helper_329_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(356);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10226)
}

pub fn helper_329_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(357);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10227)
}

pub fn helper_329_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(358);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10228)
}

pub fn helper_329_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(359);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10229)
}

pub fn helper_329_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(360);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10230)
}

pub fn helper_329_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(361);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10231)
}

pub fn helper_329_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(362);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10232)
}

pub fn helper_329_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(363);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10233)
}

pub fn helper_329_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(364);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10234)
}
