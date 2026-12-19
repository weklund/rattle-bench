pub fn mix_340(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(357);
    acc = helper_340_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6780);
    acc = helper_340_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6781);
    acc = helper_340_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6782);
    acc = helper_340_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6783);
    acc = helper_340_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6784);
    acc = helper_340_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6785);
    acc = helper_340_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6786);
    acc = helper_340_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6787);
    acc = helper_340_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6788);
    acc = helper_340_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6789);
    acc = helper_340_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6790);
    acc = helper_340_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6791);
    acc = helper_340_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6792);
    acc = helper_340_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6793);
    acc = helper_340_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6794);
    acc = helper_340_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6795);
    acc = helper_340_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6796);
    acc = helper_340_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6797);
    acc = helper_340_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6798);
    acc = helper_340_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6799);
    acc = helper_340_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6800);
    acc = helper_340_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6801);
    acc = helper_340_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6802);
    acc = helper_340_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6803);
    acc = helper_340_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6804);
    acc = helper_340_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6805);
    acc = helper_340_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6806);
    acc = helper_340_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6807);
    acc = helper_340_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6808);
    acc = helper_340_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6809);
    acc = helper_340_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6810);
    acc = helper_340_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6811);
    acc = helper_340_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6812);
    acc = helper_340_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6813);
    acc = helper_340_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6814);
    acc = helper_340_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6815);
    acc
}

pub fn helper_340_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(340);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10540)
}

pub fn helper_340_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(341);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10541)
}

pub fn helper_340_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(342);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10542)
}

pub fn helper_340_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(343);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10543)
}

pub fn helper_340_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(344);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10544)
}

pub fn helper_340_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(345);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10545)
}

pub fn helper_340_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(346);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10546)
}

pub fn helper_340_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(347);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10547)
}

pub fn helper_340_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(348);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10548)
}

pub fn helper_340_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(349);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10549)
}

pub fn helper_340_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(350);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10550)
}

pub fn helper_340_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(351);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10551)
}

pub fn helper_340_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(352);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10552)
}

pub fn helper_340_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(353);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10553)
}

pub fn helper_340_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(354);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10554)
}

pub fn helper_340_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(355);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10555)
}

pub fn helper_340_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(356);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10556)
}

pub fn helper_340_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(357);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10557)
}

pub fn helper_340_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(358);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10558)
}

pub fn helper_340_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(359);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10559)
}

pub fn helper_340_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(360);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10560)
}

pub fn helper_340_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(361);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10561)
}

pub fn helper_340_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(362);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10562)
}

pub fn helper_340_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(363);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10563)
}

pub fn helper_340_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(364);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10564)
}

pub fn helper_340_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(365);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10565)
}

pub fn helper_340_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(366);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10566)
}

pub fn helper_340_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(367);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10567)
}

pub fn helper_340_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(368);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10568)
}

pub fn helper_340_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(369);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10569)
}

pub fn helper_340_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(370);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10570)
}

pub fn helper_340_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(371);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10571)
}

pub fn helper_340_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(372);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10572)
}

pub fn helper_340_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(373);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10573)
}

pub fn helper_340_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(374);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10574)
}

pub fn helper_340_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(375);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10575)
}
