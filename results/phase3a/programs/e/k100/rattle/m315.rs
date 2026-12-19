pub fn mix_315(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(332);
    acc = helper_315_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6355);
    acc = helper_315_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6356);
    acc = helper_315_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6357);
    acc = helper_315_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6358);
    acc = helper_315_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6359);
    acc = helper_315_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6360);
    acc = helper_315_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6361);
    acc = helper_315_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6362);
    acc = helper_315_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6363);
    acc = helper_315_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6364);
    acc = helper_315_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6365);
    acc = helper_315_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6366);
    acc = helper_315_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6367);
    acc = helper_315_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6368);
    acc = helper_315_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6369);
    acc = helper_315_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6370);
    acc = helper_315_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6371);
    acc = helper_315_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6372);
    acc = helper_315_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6373);
    acc = helper_315_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6374);
    acc = helper_315_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6375);
    acc = helper_315_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6376);
    acc = helper_315_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6377);
    acc = helper_315_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6378);
    acc = helper_315_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6379);
    acc = helper_315_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6380);
    acc = helper_315_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6381);
    acc = helper_315_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6382);
    acc = helper_315_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6383);
    acc = helper_315_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6384);
    acc = helper_315_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6385);
    acc = helper_315_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6386);
    acc = helper_315_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6387);
    acc = helper_315_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6388);
    acc = helper_315_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6389);
    acc = helper_315_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6390);
    acc
}

pub fn helper_315_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(315);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9765)
}

pub fn helper_315_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(316);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9766)
}

pub fn helper_315_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(317);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9767)
}

pub fn helper_315_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(318);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9768)
}

pub fn helper_315_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(319);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9769)
}

pub fn helper_315_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(320);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9770)
}

pub fn helper_315_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(321);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9771)
}

pub fn helper_315_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(322);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9772)
}

pub fn helper_315_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(323);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9773)
}

pub fn helper_315_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(324);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9774)
}

pub fn helper_315_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(325);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9775)
}

pub fn helper_315_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(326);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9776)
}

pub fn helper_315_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(327);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9777)
}

pub fn helper_315_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(328);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9778)
}

pub fn helper_315_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(329);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9779)
}

pub fn helper_315_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(330);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9780)
}

pub fn helper_315_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(331);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9781)
}

pub fn helper_315_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(332);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9782)
}

pub fn helper_315_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(333);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9783)
}

pub fn helper_315_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(334);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9784)
}

pub fn helper_315_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(335);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9785)
}

pub fn helper_315_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(336);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9786)
}

pub fn helper_315_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(337);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9787)
}

pub fn helper_315_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(338);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9788)
}

pub fn helper_315_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(339);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9789)
}

pub fn helper_315_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(340);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9790)
}

pub fn helper_315_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(341);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9791)
}

pub fn helper_315_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(342);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9792)
}

pub fn helper_315_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(343);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9793)
}

pub fn helper_315_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(344);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9794)
}

pub fn helper_315_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(345);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9795)
}

pub fn helper_315_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(346);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9796)
}

pub fn helper_315_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(347);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9797)
}

pub fn helper_315_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(348);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9798)
}

pub fn helper_315_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(349);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9799)
}

pub fn helper_315_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(350);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9800)
}
