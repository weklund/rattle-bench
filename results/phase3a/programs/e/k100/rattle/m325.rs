pub fn mix_325(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(342);
    acc = helper_325_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6525);
    acc = helper_325_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6526);
    acc = helper_325_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6527);
    acc = helper_325_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6528);
    acc = helper_325_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6529);
    acc = helper_325_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6530);
    acc = helper_325_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6531);
    acc = helper_325_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6532);
    acc = helper_325_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6533);
    acc = helper_325_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6534);
    acc = helper_325_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6535);
    acc = helper_325_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6536);
    acc = helper_325_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6537);
    acc = helper_325_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6538);
    acc = helper_325_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6539);
    acc = helper_325_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6540);
    acc = helper_325_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6541);
    acc = helper_325_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6542);
    acc = helper_325_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6543);
    acc = helper_325_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6544);
    acc = helper_325_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6545);
    acc = helper_325_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6546);
    acc = helper_325_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6547);
    acc = helper_325_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6548);
    acc = helper_325_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6549);
    acc = helper_325_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6550);
    acc = helper_325_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6551);
    acc = helper_325_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6552);
    acc = helper_325_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6553);
    acc = helper_325_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6554);
    acc = helper_325_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6555);
    acc = helper_325_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6556);
    acc = helper_325_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6557);
    acc = helper_325_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6558);
    acc = helper_325_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6559);
    acc = helper_325_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6560);
    acc
}

pub fn helper_325_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(325);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10075)
}

pub fn helper_325_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(326);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10076)
}

pub fn helper_325_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(327);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10077)
}

pub fn helper_325_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(328);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10078)
}

pub fn helper_325_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(329);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10079)
}

pub fn helper_325_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(330);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10080)
}

pub fn helper_325_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(331);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10081)
}

pub fn helper_325_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(332);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10082)
}

pub fn helper_325_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(333);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10083)
}

pub fn helper_325_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(334);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10084)
}

pub fn helper_325_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(335);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10085)
}

pub fn helper_325_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(336);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10086)
}

pub fn helper_325_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(337);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10087)
}

pub fn helper_325_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(338);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10088)
}

pub fn helper_325_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(339);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10089)
}

pub fn helper_325_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(340);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10090)
}

pub fn helper_325_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(341);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10091)
}

pub fn helper_325_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(342);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10092)
}

pub fn helper_325_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(343);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10093)
}

pub fn helper_325_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(344);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10094)
}

pub fn helper_325_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(345);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10095)
}

pub fn helper_325_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(346);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10096)
}

pub fn helper_325_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(347);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10097)
}

pub fn helper_325_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(348);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10098)
}

pub fn helper_325_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(349);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10099)
}

pub fn helper_325_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(350);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10100)
}

pub fn helper_325_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(351);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10101)
}

pub fn helper_325_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(352);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10102)
}

pub fn helper_325_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(353);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10103)
}

pub fn helper_325_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(354);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10104)
}

pub fn helper_325_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(355);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10105)
}

pub fn helper_325_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(356);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10106)
}

pub fn helper_325_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(357);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10107)
}

pub fn helper_325_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(358);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10108)
}

pub fn helper_325_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(359);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10109)
}

pub fn helper_325_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(360);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10110)
}
