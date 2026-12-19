pub fn mix_331(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(348);
    acc = helper_331_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6627);
    acc = helper_331_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6628);
    acc = helper_331_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6629);
    acc = helper_331_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6630);
    acc = helper_331_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6631);
    acc = helper_331_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6632);
    acc = helper_331_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6633);
    acc = helper_331_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6634);
    acc = helper_331_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6635);
    acc = helper_331_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6636);
    acc = helper_331_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6637);
    acc = helper_331_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6638);
    acc = helper_331_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6639);
    acc = helper_331_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6640);
    acc = helper_331_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6641);
    acc = helper_331_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6642);
    acc = helper_331_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6643);
    acc = helper_331_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6644);
    acc = helper_331_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6645);
    acc = helper_331_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6646);
    acc = helper_331_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6647);
    acc = helper_331_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6648);
    acc = helper_331_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6649);
    acc = helper_331_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6650);
    acc = helper_331_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6651);
    acc = helper_331_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6652);
    acc = helper_331_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6653);
    acc = helper_331_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6654);
    acc = helper_331_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6655);
    acc = helper_331_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6656);
    acc = helper_331_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6657);
    acc = helper_331_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6658);
    acc = helper_331_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6659);
    acc = helper_331_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6660);
    acc = helper_331_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6661);
    acc = helper_331_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6662);
    acc
}

pub fn helper_331_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(331);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10261)
}

pub fn helper_331_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(332);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10262)
}

pub fn helper_331_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(333);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10263)
}

pub fn helper_331_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(334);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10264)
}

pub fn helper_331_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(335);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10265)
}

pub fn helper_331_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(336);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10266)
}

pub fn helper_331_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(337);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10267)
}

pub fn helper_331_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(338);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10268)
}

pub fn helper_331_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(339);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10269)
}

pub fn helper_331_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(340);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10270)
}

pub fn helper_331_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(341);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10271)
}

pub fn helper_331_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(342);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10272)
}

pub fn helper_331_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(343);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10273)
}

pub fn helper_331_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(344);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10274)
}

pub fn helper_331_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(345);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10275)
}

pub fn helper_331_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(346);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10276)
}

pub fn helper_331_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(347);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10277)
}

pub fn helper_331_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(348);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10278)
}

pub fn helper_331_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(349);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10279)
}

pub fn helper_331_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(350);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10280)
}

pub fn helper_331_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(351);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10281)
}

pub fn helper_331_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(352);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10282)
}

pub fn helper_331_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(353);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10283)
}

pub fn helper_331_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(354);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10284)
}

pub fn helper_331_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(355);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10285)
}

pub fn helper_331_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(356);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10286)
}

pub fn helper_331_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(357);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10287)
}

pub fn helper_331_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(358);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10288)
}

pub fn helper_331_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(359);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10289)
}

pub fn helper_331_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(360);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10290)
}

pub fn helper_331_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(361);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10291)
}

pub fn helper_331_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(362);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10292)
}

pub fn helper_331_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(363);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10293)
}

pub fn helper_331_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(364);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10294)
}

pub fn helper_331_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(365);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10295)
}

pub fn helper_331_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(366);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10296)
}
