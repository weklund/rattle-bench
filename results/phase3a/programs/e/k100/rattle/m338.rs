pub fn mix_338(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(355);
    acc = helper_338_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6746);
    acc = helper_338_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6747);
    acc = helper_338_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6748);
    acc = helper_338_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6749);
    acc = helper_338_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6750);
    acc = helper_338_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6751);
    acc = helper_338_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6752);
    acc = helper_338_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6753);
    acc = helper_338_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6754);
    acc = helper_338_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6755);
    acc = helper_338_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6756);
    acc = helper_338_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6757);
    acc = helper_338_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6758);
    acc = helper_338_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6759);
    acc = helper_338_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6760);
    acc = helper_338_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6761);
    acc = helper_338_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6762);
    acc = helper_338_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6763);
    acc = helper_338_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6764);
    acc = helper_338_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6765);
    acc = helper_338_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6766);
    acc = helper_338_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6767);
    acc = helper_338_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6768);
    acc = helper_338_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6769);
    acc = helper_338_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6770);
    acc = helper_338_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6771);
    acc = helper_338_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6772);
    acc = helper_338_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6773);
    acc = helper_338_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6774);
    acc = helper_338_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6775);
    acc = helper_338_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6776);
    acc = helper_338_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6777);
    acc = helper_338_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6778);
    acc = helper_338_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6779);
    acc = helper_338_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6780);
    acc = helper_338_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6781);
    acc
}

pub fn helper_338_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(338);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10478)
}

pub fn helper_338_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(339);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10479)
}

pub fn helper_338_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(340);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10480)
}

pub fn helper_338_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(341);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10481)
}

pub fn helper_338_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(342);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10482)
}

pub fn helper_338_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(343);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10483)
}

pub fn helper_338_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(344);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10484)
}

pub fn helper_338_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(345);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10485)
}

pub fn helper_338_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(346);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10486)
}

pub fn helper_338_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(347);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10487)
}

pub fn helper_338_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(348);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10488)
}

pub fn helper_338_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(349);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10489)
}

pub fn helper_338_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(350);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10490)
}

pub fn helper_338_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(351);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10491)
}

pub fn helper_338_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(352);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10492)
}

pub fn helper_338_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(353);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10493)
}

pub fn helper_338_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(354);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10494)
}

pub fn helper_338_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(355);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10495)
}

pub fn helper_338_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(356);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10496)
}

pub fn helper_338_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(357);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10497)
}

pub fn helper_338_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(358);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10498)
}

pub fn helper_338_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(359);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10499)
}

pub fn helper_338_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(360);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10500)
}

pub fn helper_338_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(361);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10501)
}

pub fn helper_338_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(362);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10502)
}

pub fn helper_338_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(363);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10503)
}

pub fn helper_338_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(364);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10504)
}

pub fn helper_338_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(365);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10505)
}

pub fn helper_338_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(366);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10506)
}

pub fn helper_338_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(367);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10507)
}

pub fn helper_338_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(368);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10508)
}

pub fn helper_338_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(369);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10509)
}

pub fn helper_338_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(370);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10510)
}

pub fn helper_338_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(371);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10511)
}

pub fn helper_338_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(372);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10512)
}

pub fn helper_338_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(373);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10513)
}
