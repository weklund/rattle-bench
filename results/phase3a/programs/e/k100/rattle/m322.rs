pub fn mix_322(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(339);
    acc = helper_322_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6474);
    acc = helper_322_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6475);
    acc = helper_322_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6476);
    acc = helper_322_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6477);
    acc = helper_322_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6478);
    acc = helper_322_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6479);
    acc = helper_322_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6480);
    acc = helper_322_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6481);
    acc = helper_322_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6482);
    acc = helper_322_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6483);
    acc = helper_322_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6484);
    acc = helper_322_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6485);
    acc = helper_322_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6486);
    acc = helper_322_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6487);
    acc = helper_322_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6488);
    acc = helper_322_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6489);
    acc = helper_322_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6490);
    acc = helper_322_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6491);
    acc = helper_322_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6492);
    acc = helper_322_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6493);
    acc = helper_322_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6494);
    acc = helper_322_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6495);
    acc = helper_322_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6496);
    acc = helper_322_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6497);
    acc = helper_322_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6498);
    acc = helper_322_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6499);
    acc = helper_322_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6500);
    acc = helper_322_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6501);
    acc = helper_322_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6502);
    acc = helper_322_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6503);
    acc = helper_322_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6504);
    acc = helper_322_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6505);
    acc = helper_322_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6506);
    acc = helper_322_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6507);
    acc = helper_322_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6508);
    acc = helper_322_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6509);
    acc
}

pub fn helper_322_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(322);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9982)
}

pub fn helper_322_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(323);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9983)
}

pub fn helper_322_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(324);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9984)
}

pub fn helper_322_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(325);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9985)
}

pub fn helper_322_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(326);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9986)
}

pub fn helper_322_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(327);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9987)
}

pub fn helper_322_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(328);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9988)
}

pub fn helper_322_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(329);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9989)
}

pub fn helper_322_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(330);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9990)
}

pub fn helper_322_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(331);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9991)
}

pub fn helper_322_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(332);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9992)
}

pub fn helper_322_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(333);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9993)
}

pub fn helper_322_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(334);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9994)
}

pub fn helper_322_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(335);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9995)
}

pub fn helper_322_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(336);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9996)
}

pub fn helper_322_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(337);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9997)
}

pub fn helper_322_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(338);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9998)
}

pub fn helper_322_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(339);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9999)
}

pub fn helper_322_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(340);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10000)
}

pub fn helper_322_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(341);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10001)
}

pub fn helper_322_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(342);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10002)
}

pub fn helper_322_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(343);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10003)
}

pub fn helper_322_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(344);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10004)
}

pub fn helper_322_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(345);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10005)
}

pub fn helper_322_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(346);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10006)
}

pub fn helper_322_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(347);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10007)
}

pub fn helper_322_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(348);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10008)
}

pub fn helper_322_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(349);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10009)
}

pub fn helper_322_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(350);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10010)
}

pub fn helper_322_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(351);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10011)
}

pub fn helper_322_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(352);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10012)
}

pub fn helper_322_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(353);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10013)
}

pub fn helper_322_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(354);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10014)
}

pub fn helper_322_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(355);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10015)
}

pub fn helper_322_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(356);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10016)
}

pub fn helper_322_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(357);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10017)
}
