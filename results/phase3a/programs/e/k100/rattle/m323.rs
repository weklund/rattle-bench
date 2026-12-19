pub fn mix_323(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(340);
    acc = helper_323_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6491);
    acc = helper_323_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6492);
    acc = helper_323_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6493);
    acc = helper_323_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6494);
    acc = helper_323_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6495);
    acc = helper_323_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6496);
    acc = helper_323_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6497);
    acc = helper_323_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6498);
    acc = helper_323_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6499);
    acc = helper_323_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6500);
    acc = helper_323_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6501);
    acc = helper_323_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6502);
    acc = helper_323_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6503);
    acc = helper_323_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6504);
    acc = helper_323_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6505);
    acc = helper_323_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6506);
    acc = helper_323_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6507);
    acc = helper_323_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6508);
    acc = helper_323_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6509);
    acc = helper_323_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6510);
    acc = helper_323_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6511);
    acc = helper_323_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6512);
    acc = helper_323_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6513);
    acc = helper_323_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6514);
    acc = helper_323_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6515);
    acc = helper_323_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6516);
    acc = helper_323_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6517);
    acc = helper_323_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6518);
    acc = helper_323_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6519);
    acc = helper_323_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6520);
    acc = helper_323_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6521);
    acc = helper_323_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6522);
    acc = helper_323_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6523);
    acc = helper_323_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6524);
    acc = helper_323_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6525);
    acc = helper_323_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6526);
    acc
}

pub fn helper_323_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(323);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10013)
}

pub fn helper_323_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(324);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10014)
}

pub fn helper_323_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(325);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10015)
}

pub fn helper_323_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(326);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10016)
}

pub fn helper_323_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(327);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10017)
}

pub fn helper_323_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(328);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10018)
}

pub fn helper_323_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(329);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10019)
}

pub fn helper_323_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(330);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10020)
}

pub fn helper_323_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(331);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10021)
}

pub fn helper_323_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(332);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10022)
}

pub fn helper_323_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(333);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10023)
}

pub fn helper_323_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(334);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10024)
}

pub fn helper_323_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(335);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10025)
}

pub fn helper_323_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(336);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10026)
}

pub fn helper_323_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(337);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10027)
}

pub fn helper_323_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(338);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10028)
}

pub fn helper_323_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(339);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10029)
}

pub fn helper_323_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(340);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10030)
}

pub fn helper_323_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(341);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10031)
}

pub fn helper_323_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(342);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10032)
}

pub fn helper_323_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(343);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10033)
}

pub fn helper_323_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(344);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10034)
}

pub fn helper_323_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(345);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10035)
}

pub fn helper_323_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(346);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10036)
}

pub fn helper_323_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(347);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10037)
}

pub fn helper_323_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(348);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10038)
}

pub fn helper_323_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(349);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10039)
}

pub fn helper_323_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(350);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10040)
}

pub fn helper_323_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(351);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10041)
}

pub fn helper_323_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(352);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10042)
}

pub fn helper_323_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(353);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10043)
}

pub fn helper_323_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(354);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10044)
}

pub fn helper_323_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(355);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10045)
}

pub fn helper_323_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(356);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10046)
}

pub fn helper_323_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(357);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10047)
}

pub fn helper_323_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(358);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10048)
}
