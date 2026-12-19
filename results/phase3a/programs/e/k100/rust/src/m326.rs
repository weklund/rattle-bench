pub fn mix_326(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(343);
    acc = helper_326_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6542);
    acc = helper_326_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6543);
    acc = helper_326_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6544);
    acc = helper_326_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6545);
    acc = helper_326_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6546);
    acc = helper_326_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6547);
    acc = helper_326_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6548);
    acc = helper_326_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6549);
    acc = helper_326_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6550);
    acc = helper_326_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6551);
    acc = helper_326_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6552);
    acc = helper_326_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6553);
    acc = helper_326_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6554);
    acc = helper_326_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6555);
    acc = helper_326_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6556);
    acc = helper_326_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6557);
    acc = helper_326_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6558);
    acc = helper_326_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6559);
    acc = helper_326_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6560);
    acc = helper_326_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6561);
    acc = helper_326_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6562);
    acc = helper_326_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6563);
    acc = helper_326_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6564);
    acc = helper_326_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6565);
    acc = helper_326_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6566);
    acc = helper_326_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6567);
    acc = helper_326_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6568);
    acc = helper_326_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6569);
    acc = helper_326_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6570);
    acc = helper_326_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6571);
    acc = helper_326_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6572);
    acc = helper_326_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6573);
    acc = helper_326_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6574);
    acc = helper_326_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6575);
    acc = helper_326_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6576);
    acc = helper_326_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6577);
    acc
}

pub fn helper_326_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(326);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10106)
}

pub fn helper_326_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(327);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10107)
}

pub fn helper_326_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(328);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10108)
}

pub fn helper_326_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(329);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10109)
}

pub fn helper_326_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(330);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10110)
}

pub fn helper_326_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(331);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10111)
}

pub fn helper_326_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(332);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10112)
}

pub fn helper_326_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(333);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10113)
}

pub fn helper_326_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(334);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10114)
}

pub fn helper_326_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(335);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10115)
}

pub fn helper_326_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(336);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10116)
}

pub fn helper_326_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(337);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10117)
}

pub fn helper_326_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(338);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10118)
}

pub fn helper_326_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(339);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10119)
}

pub fn helper_326_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(340);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10120)
}

pub fn helper_326_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(341);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10121)
}

pub fn helper_326_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(342);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10122)
}

pub fn helper_326_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(343);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10123)
}

pub fn helper_326_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(344);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10124)
}

pub fn helper_326_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(345);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10125)
}

pub fn helper_326_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(346);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10126)
}

pub fn helper_326_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(347);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10127)
}

pub fn helper_326_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(348);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10128)
}

pub fn helper_326_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(349);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10129)
}

pub fn helper_326_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(350);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10130)
}

pub fn helper_326_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(351);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10131)
}

pub fn helper_326_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(352);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10132)
}

pub fn helper_326_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(353);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10133)
}

pub fn helper_326_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(354);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10134)
}

pub fn helper_326_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(355);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10135)
}

pub fn helper_326_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(356);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10136)
}

pub fn helper_326_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(357);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10137)
}

pub fn helper_326_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(358);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10138)
}

pub fn helper_326_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(359);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10139)
}

pub fn helper_326_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(360);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10140)
}

pub fn helper_326_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(361);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10141)
}
