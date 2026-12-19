pub fn mix_342(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(359);
    acc = helper_342_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6814);
    acc = helper_342_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6815);
    acc = helper_342_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6816);
    acc = helper_342_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6817);
    acc = helper_342_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6818);
    acc = helper_342_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6819);
    acc = helper_342_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6820);
    acc = helper_342_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6821);
    acc = helper_342_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6822);
    acc = helper_342_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6823);
    acc = helper_342_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6824);
    acc = helper_342_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6825);
    acc = helper_342_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6826);
    acc = helper_342_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6827);
    acc = helper_342_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6828);
    acc = helper_342_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6829);
    acc = helper_342_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6830);
    acc = helper_342_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6831);
    acc = helper_342_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6832);
    acc = helper_342_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6833);
    acc = helper_342_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6834);
    acc = helper_342_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6835);
    acc = helper_342_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6836);
    acc = helper_342_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6837);
    acc = helper_342_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6838);
    acc = helper_342_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6839);
    acc = helper_342_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6840);
    acc = helper_342_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6841);
    acc = helper_342_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6842);
    acc = helper_342_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6843);
    acc = helper_342_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6844);
    acc = helper_342_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6845);
    acc = helper_342_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6846);
    acc = helper_342_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6847);
    acc = helper_342_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6848);
    acc = helper_342_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6849);
    acc
}

pub fn helper_342_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(342);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10602)
}

pub fn helper_342_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(343);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10603)
}

pub fn helper_342_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(344);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10604)
}

pub fn helper_342_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(345);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10605)
}

pub fn helper_342_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(346);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10606)
}

pub fn helper_342_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(347);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10607)
}

pub fn helper_342_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(348);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10608)
}

pub fn helper_342_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(349);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10609)
}

pub fn helper_342_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(350);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10610)
}

pub fn helper_342_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(351);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10611)
}

pub fn helper_342_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(352);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10612)
}

pub fn helper_342_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(353);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10613)
}

pub fn helper_342_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(354);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10614)
}

pub fn helper_342_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(355);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10615)
}

pub fn helper_342_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(356);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10616)
}

pub fn helper_342_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(357);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10617)
}

pub fn helper_342_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(358);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10618)
}

pub fn helper_342_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(359);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10619)
}

pub fn helper_342_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(360);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10620)
}

pub fn helper_342_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(361);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10621)
}

pub fn helper_342_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(362);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10622)
}

pub fn helper_342_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(363);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10623)
}

pub fn helper_342_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(364);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10624)
}

pub fn helper_342_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(365);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10625)
}

pub fn helper_342_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(366);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10626)
}

pub fn helper_342_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(367);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10627)
}

pub fn helper_342_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(368);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10628)
}

pub fn helper_342_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(369);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10629)
}

pub fn helper_342_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(370);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10630)
}

pub fn helper_342_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(371);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10631)
}

pub fn helper_342_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(372);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10632)
}

pub fn helper_342_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(373);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10633)
}

pub fn helper_342_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(374);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10634)
}

pub fn helper_342_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(375);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10635)
}

pub fn helper_342_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(376);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10636)
}

pub fn helper_342_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(377);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10637)
}
