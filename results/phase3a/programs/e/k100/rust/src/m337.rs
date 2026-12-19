pub fn mix_337(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(354);
    acc = helper_337_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6729);
    acc = helper_337_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6730);
    acc = helper_337_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6731);
    acc = helper_337_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6732);
    acc = helper_337_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6733);
    acc = helper_337_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6734);
    acc = helper_337_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6735);
    acc = helper_337_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6736);
    acc = helper_337_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6737);
    acc = helper_337_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6738);
    acc = helper_337_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6739);
    acc = helper_337_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6740);
    acc = helper_337_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6741);
    acc = helper_337_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6742);
    acc = helper_337_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6743);
    acc = helper_337_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6744);
    acc = helper_337_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6745);
    acc = helper_337_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6746);
    acc = helper_337_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6747);
    acc = helper_337_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6748);
    acc = helper_337_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6749);
    acc = helper_337_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6750);
    acc = helper_337_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6751);
    acc = helper_337_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6752);
    acc = helper_337_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6753);
    acc = helper_337_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6754);
    acc = helper_337_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6755);
    acc = helper_337_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6756);
    acc = helper_337_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6757);
    acc = helper_337_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6758);
    acc = helper_337_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6759);
    acc = helper_337_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6760);
    acc = helper_337_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6761);
    acc = helper_337_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6762);
    acc = helper_337_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6763);
    acc = helper_337_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6764);
    acc
}

pub fn helper_337_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(337);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10447)
}

pub fn helper_337_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(338);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10448)
}

pub fn helper_337_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(339);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10449)
}

pub fn helper_337_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(340);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10450)
}

pub fn helper_337_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(341);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10451)
}

pub fn helper_337_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(342);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10452)
}

pub fn helper_337_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(343);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10453)
}

pub fn helper_337_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(344);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10454)
}

pub fn helper_337_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(345);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10455)
}

pub fn helper_337_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(346);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10456)
}

pub fn helper_337_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(347);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10457)
}

pub fn helper_337_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(348);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10458)
}

pub fn helper_337_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(349);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10459)
}

pub fn helper_337_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(350);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10460)
}

pub fn helper_337_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(351);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10461)
}

pub fn helper_337_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(352);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10462)
}

pub fn helper_337_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(353);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10463)
}

pub fn helper_337_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(354);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10464)
}

pub fn helper_337_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(355);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10465)
}

pub fn helper_337_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(356);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10466)
}

pub fn helper_337_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(357);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10467)
}

pub fn helper_337_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(358);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10468)
}

pub fn helper_337_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(359);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10469)
}

pub fn helper_337_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(360);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10470)
}

pub fn helper_337_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(361);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10471)
}

pub fn helper_337_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(362);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10472)
}

pub fn helper_337_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(363);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10473)
}

pub fn helper_337_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(364);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10474)
}

pub fn helper_337_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(365);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10475)
}

pub fn helper_337_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(366);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10476)
}

pub fn helper_337_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(367);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10477)
}

pub fn helper_337_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(368);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10478)
}

pub fn helper_337_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(369);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10479)
}

pub fn helper_337_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(370);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10480)
}

pub fn helper_337_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(371);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10481)
}

pub fn helper_337_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(372);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10482)
}
