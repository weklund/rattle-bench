pub fn mix_344(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(361);
    acc = helper_344_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6848);
    acc = helper_344_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6849);
    acc = helper_344_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6850);
    acc = helper_344_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6851);
    acc = helper_344_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6852);
    acc = helper_344_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6853);
    acc = helper_344_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6854);
    acc = helper_344_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6855);
    acc = helper_344_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6856);
    acc = helper_344_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6857);
    acc = helper_344_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6858);
    acc = helper_344_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6859);
    acc = helper_344_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6860);
    acc = helper_344_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6861);
    acc = helper_344_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6862);
    acc = helper_344_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6863);
    acc = helper_344_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6864);
    acc = helper_344_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6865);
    acc = helper_344_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6866);
    acc = helper_344_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6867);
    acc = helper_344_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6868);
    acc = helper_344_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6869);
    acc = helper_344_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6870);
    acc = helper_344_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6871);
    acc = helper_344_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6872);
    acc = helper_344_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6873);
    acc = helper_344_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6874);
    acc = helper_344_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6875);
    acc = helper_344_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6876);
    acc = helper_344_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6877);
    acc = helper_344_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6878);
    acc = helper_344_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6879);
    acc = helper_344_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6880);
    acc = helper_344_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6881);
    acc = helper_344_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6882);
    acc = helper_344_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6883);
    acc
}

pub fn helper_344_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(344);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10664)
}

pub fn helper_344_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(345);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10665)
}

pub fn helper_344_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(346);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10666)
}

pub fn helper_344_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(347);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10667)
}

pub fn helper_344_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(348);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10668)
}

pub fn helper_344_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(349);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10669)
}

pub fn helper_344_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(350);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10670)
}

pub fn helper_344_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(351);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10671)
}

pub fn helper_344_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(352);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10672)
}

pub fn helper_344_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(353);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10673)
}

pub fn helper_344_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(354);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10674)
}

pub fn helper_344_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(355);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10675)
}

pub fn helper_344_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(356);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10676)
}

pub fn helper_344_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(357);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10677)
}

pub fn helper_344_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(358);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10678)
}

pub fn helper_344_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(359);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10679)
}

pub fn helper_344_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(360);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10680)
}

pub fn helper_344_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(361);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10681)
}

pub fn helper_344_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(362);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10682)
}

pub fn helper_344_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(363);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10683)
}

pub fn helper_344_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(364);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10684)
}

pub fn helper_344_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(365);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10685)
}

pub fn helper_344_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(366);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10686)
}

pub fn helper_344_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(367);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10687)
}

pub fn helper_344_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(368);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10688)
}

pub fn helper_344_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(369);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10689)
}

pub fn helper_344_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(370);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10690)
}

pub fn helper_344_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(371);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10691)
}

pub fn helper_344_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(372);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10692)
}

pub fn helper_344_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(373);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10693)
}

pub fn helper_344_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(374);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10694)
}

pub fn helper_344_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(375);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10695)
}

pub fn helper_344_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(376);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10696)
}

pub fn helper_344_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(377);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10697)
}

pub fn helper_344_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(378);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10698)
}

pub fn helper_344_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(379);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10699)
}
