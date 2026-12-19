pub fn mix_343(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(360);
    acc = helper_343_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6831);
    acc = helper_343_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6832);
    acc = helper_343_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6833);
    acc = helper_343_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6834);
    acc = helper_343_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6835);
    acc = helper_343_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6836);
    acc = helper_343_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6837);
    acc = helper_343_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6838);
    acc = helper_343_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6839);
    acc = helper_343_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6840);
    acc = helper_343_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6841);
    acc = helper_343_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6842);
    acc = helper_343_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6843);
    acc = helper_343_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6844);
    acc = helper_343_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6845);
    acc = helper_343_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6846);
    acc = helper_343_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6847);
    acc = helper_343_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6848);
    acc = helper_343_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6849);
    acc = helper_343_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6850);
    acc = helper_343_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6851);
    acc = helper_343_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6852);
    acc = helper_343_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6853);
    acc = helper_343_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6854);
    acc = helper_343_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6855);
    acc = helper_343_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6856);
    acc = helper_343_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6857);
    acc = helper_343_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6858);
    acc = helper_343_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6859);
    acc = helper_343_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6860);
    acc = helper_343_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6861);
    acc = helper_343_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6862);
    acc = helper_343_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6863);
    acc = helper_343_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6864);
    acc = helper_343_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6865);
    acc = helper_343_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6866);
    acc
}

pub fn helper_343_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(343);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10633)
}

pub fn helper_343_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(344);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10634)
}

pub fn helper_343_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(345);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10635)
}

pub fn helper_343_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(346);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10636)
}

pub fn helper_343_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(347);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10637)
}

pub fn helper_343_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(348);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10638)
}

pub fn helper_343_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(349);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10639)
}

pub fn helper_343_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(350);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10640)
}

pub fn helper_343_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(351);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10641)
}

pub fn helper_343_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(352);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10642)
}

pub fn helper_343_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(353);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10643)
}

pub fn helper_343_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(354);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10644)
}

pub fn helper_343_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(355);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10645)
}

pub fn helper_343_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(356);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10646)
}

pub fn helper_343_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(357);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10647)
}

pub fn helper_343_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(358);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10648)
}

pub fn helper_343_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(359);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10649)
}

pub fn helper_343_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(360);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10650)
}

pub fn helper_343_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(361);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10651)
}

pub fn helper_343_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(362);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10652)
}

pub fn helper_343_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(363);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10653)
}

pub fn helper_343_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(364);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10654)
}

pub fn helper_343_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(365);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10655)
}

pub fn helper_343_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(366);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10656)
}

pub fn helper_343_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(367);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10657)
}

pub fn helper_343_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(368);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10658)
}

pub fn helper_343_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(369);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10659)
}

pub fn helper_343_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(370);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10660)
}

pub fn helper_343_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(371);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10661)
}

pub fn helper_343_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(372);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10662)
}

pub fn helper_343_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(373);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10663)
}

pub fn helper_343_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(374);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10664)
}

pub fn helper_343_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(375);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10665)
}

pub fn helper_343_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(376);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10666)
}

pub fn helper_343_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(377);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10667)
}

pub fn helper_343_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(378);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10668)
}
