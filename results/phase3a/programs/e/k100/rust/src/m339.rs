pub fn mix_339(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(356);
    acc = helper_339_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6763);
    acc = helper_339_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6764);
    acc = helper_339_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6765);
    acc = helper_339_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6766);
    acc = helper_339_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6767);
    acc = helper_339_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6768);
    acc = helper_339_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6769);
    acc = helper_339_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6770);
    acc = helper_339_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6771);
    acc = helper_339_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6772);
    acc = helper_339_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6773);
    acc = helper_339_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6774);
    acc = helper_339_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6775);
    acc = helper_339_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6776);
    acc = helper_339_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6777);
    acc = helper_339_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6778);
    acc = helper_339_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6779);
    acc = helper_339_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6780);
    acc = helper_339_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6781);
    acc = helper_339_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6782);
    acc = helper_339_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6783);
    acc = helper_339_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6784);
    acc = helper_339_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6785);
    acc = helper_339_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6786);
    acc = helper_339_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6787);
    acc = helper_339_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6788);
    acc = helper_339_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6789);
    acc = helper_339_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6790);
    acc = helper_339_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6791);
    acc = helper_339_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6792);
    acc = helper_339_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6793);
    acc = helper_339_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6794);
    acc = helper_339_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6795);
    acc = helper_339_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6796);
    acc = helper_339_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6797);
    acc = helper_339_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6798);
    acc
}

pub fn helper_339_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(339);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10509)
}

pub fn helper_339_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(340);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10510)
}

pub fn helper_339_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(341);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10511)
}

pub fn helper_339_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(342);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10512)
}

pub fn helper_339_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(343);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10513)
}

pub fn helper_339_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(344);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10514)
}

pub fn helper_339_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(345);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10515)
}

pub fn helper_339_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(346);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10516)
}

pub fn helper_339_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(347);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10517)
}

pub fn helper_339_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(348);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10518)
}

pub fn helper_339_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(349);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10519)
}

pub fn helper_339_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(350);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10520)
}

pub fn helper_339_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(351);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10521)
}

pub fn helper_339_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(352);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10522)
}

pub fn helper_339_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(353);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10523)
}

pub fn helper_339_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(354);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10524)
}

pub fn helper_339_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(355);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10525)
}

pub fn helper_339_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(356);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10526)
}

pub fn helper_339_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(357);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10527)
}

pub fn helper_339_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(358);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10528)
}

pub fn helper_339_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(359);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10529)
}

pub fn helper_339_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(360);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10530)
}

pub fn helper_339_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(361);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10531)
}

pub fn helper_339_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(362);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10532)
}

pub fn helper_339_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(363);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10533)
}

pub fn helper_339_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(364);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10534)
}

pub fn helper_339_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(365);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10535)
}

pub fn helper_339_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(366);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10536)
}

pub fn helper_339_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(367);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10537)
}

pub fn helper_339_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(368);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10538)
}

pub fn helper_339_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(369);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10539)
}

pub fn helper_339_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(370);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10540)
}

pub fn helper_339_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(371);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10541)
}

pub fn helper_339_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(372);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10542)
}

pub fn helper_339_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(373);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10543)
}

pub fn helper_339_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(374);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10544)
}
