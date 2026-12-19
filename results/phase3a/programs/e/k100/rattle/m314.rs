pub fn mix_314(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(331);
    acc = helper_314_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6338);
    acc = helper_314_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6339);
    acc = helper_314_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6340);
    acc = helper_314_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6341);
    acc = helper_314_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6342);
    acc = helper_314_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6343);
    acc = helper_314_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6344);
    acc = helper_314_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6345);
    acc = helper_314_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6346);
    acc = helper_314_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6347);
    acc = helper_314_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6348);
    acc = helper_314_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6349);
    acc = helper_314_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6350);
    acc = helper_314_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6351);
    acc = helper_314_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6352);
    acc = helper_314_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6353);
    acc = helper_314_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6354);
    acc = helper_314_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6355);
    acc = helper_314_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6356);
    acc = helper_314_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6357);
    acc = helper_314_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6358);
    acc = helper_314_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6359);
    acc = helper_314_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6360);
    acc = helper_314_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6361);
    acc = helper_314_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6362);
    acc = helper_314_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6363);
    acc = helper_314_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6364);
    acc = helper_314_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6365);
    acc = helper_314_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6366);
    acc = helper_314_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6367);
    acc = helper_314_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6368);
    acc = helper_314_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6369);
    acc = helper_314_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6370);
    acc = helper_314_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6371);
    acc = helper_314_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6372);
    acc = helper_314_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6373);
    acc
}

pub fn helper_314_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(314);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9734)
}

pub fn helper_314_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(315);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9735)
}

pub fn helper_314_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(316);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9736)
}

pub fn helper_314_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(317);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9737)
}

pub fn helper_314_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(318);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9738)
}

pub fn helper_314_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(319);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9739)
}

pub fn helper_314_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(320);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9740)
}

pub fn helper_314_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(321);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9741)
}

pub fn helper_314_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(322);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9742)
}

pub fn helper_314_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(323);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9743)
}

pub fn helper_314_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(324);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9744)
}

pub fn helper_314_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(325);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9745)
}

pub fn helper_314_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(326);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9746)
}

pub fn helper_314_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(327);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9747)
}

pub fn helper_314_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(328);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9748)
}

pub fn helper_314_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(329);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9749)
}

pub fn helper_314_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(330);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9750)
}

pub fn helper_314_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(331);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9751)
}

pub fn helper_314_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(332);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9752)
}

pub fn helper_314_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(333);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9753)
}

pub fn helper_314_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(334);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9754)
}

pub fn helper_314_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(335);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9755)
}

pub fn helper_314_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(336);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9756)
}

pub fn helper_314_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(337);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9757)
}

pub fn helper_314_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(338);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9758)
}

pub fn helper_314_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(339);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9759)
}

pub fn helper_314_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(340);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9760)
}

pub fn helper_314_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(341);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9761)
}

pub fn helper_314_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(342);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9762)
}

pub fn helper_314_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(343);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9763)
}

pub fn helper_314_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(344);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9764)
}

pub fn helper_314_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(345);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9765)
}

pub fn helper_314_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(346);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9766)
}

pub fn helper_314_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(347);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9767)
}

pub fn helper_314_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(348);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9768)
}

pub fn helper_314_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(349);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9769)
}
