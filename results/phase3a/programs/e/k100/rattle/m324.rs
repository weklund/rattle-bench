pub fn mix_324(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(341);
    acc = helper_324_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6508);
    acc = helper_324_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6509);
    acc = helper_324_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6510);
    acc = helper_324_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6511);
    acc = helper_324_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6512);
    acc = helper_324_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6513);
    acc = helper_324_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6514);
    acc = helper_324_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6515);
    acc = helper_324_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6516);
    acc = helper_324_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6517);
    acc = helper_324_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6518);
    acc = helper_324_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6519);
    acc = helper_324_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6520);
    acc = helper_324_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6521);
    acc = helper_324_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6522);
    acc = helper_324_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6523);
    acc = helper_324_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6524);
    acc = helper_324_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6525);
    acc = helper_324_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6526);
    acc = helper_324_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6527);
    acc = helper_324_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6528);
    acc = helper_324_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6529);
    acc = helper_324_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6530);
    acc = helper_324_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6531);
    acc = helper_324_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6532);
    acc = helper_324_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6533);
    acc = helper_324_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6534);
    acc = helper_324_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6535);
    acc = helper_324_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6536);
    acc = helper_324_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6537);
    acc = helper_324_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6538);
    acc = helper_324_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6539);
    acc = helper_324_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6540);
    acc = helper_324_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6541);
    acc = helper_324_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6542);
    acc = helper_324_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6543);
    acc
}

pub fn helper_324_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(324);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10044)
}

pub fn helper_324_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(325);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10045)
}

pub fn helper_324_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(326);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10046)
}

pub fn helper_324_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(327);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10047)
}

pub fn helper_324_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(328);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10048)
}

pub fn helper_324_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(329);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10049)
}

pub fn helper_324_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(330);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10050)
}

pub fn helper_324_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(331);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10051)
}

pub fn helper_324_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(332);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10052)
}

pub fn helper_324_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(333);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10053)
}

pub fn helper_324_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(334);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10054)
}

pub fn helper_324_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(335);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10055)
}

pub fn helper_324_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(336);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10056)
}

pub fn helper_324_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(337);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10057)
}

pub fn helper_324_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(338);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10058)
}

pub fn helper_324_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(339);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10059)
}

pub fn helper_324_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(340);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10060)
}

pub fn helper_324_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(341);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10061)
}

pub fn helper_324_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(342);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10062)
}

pub fn helper_324_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(343);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10063)
}

pub fn helper_324_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(344);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10064)
}

pub fn helper_324_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(345);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10065)
}

pub fn helper_324_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(346);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10066)
}

pub fn helper_324_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(347);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10067)
}

pub fn helper_324_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(348);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10068)
}

pub fn helper_324_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(349);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10069)
}

pub fn helper_324_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(350);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10070)
}

pub fn helper_324_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(351);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10071)
}

pub fn helper_324_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(352);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10072)
}

pub fn helper_324_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(353);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10073)
}

pub fn helper_324_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(354);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10074)
}

pub fn helper_324_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(355);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10075)
}

pub fn helper_324_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(356);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10076)
}

pub fn helper_324_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(357);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10077)
}

pub fn helper_324_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(358);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10078)
}

pub fn helper_324_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(359);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10079)
}
