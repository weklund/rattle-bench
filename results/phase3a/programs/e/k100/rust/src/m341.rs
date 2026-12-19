pub fn mix_341(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(358);
    acc = helper_341_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6797);
    acc = helper_341_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6798);
    acc = helper_341_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6799);
    acc = helper_341_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6800);
    acc = helper_341_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6801);
    acc = helper_341_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6802);
    acc = helper_341_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6803);
    acc = helper_341_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6804);
    acc = helper_341_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6805);
    acc = helper_341_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6806);
    acc = helper_341_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6807);
    acc = helper_341_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6808);
    acc = helper_341_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6809);
    acc = helper_341_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6810);
    acc = helper_341_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6811);
    acc = helper_341_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6812);
    acc = helper_341_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6813);
    acc = helper_341_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6814);
    acc = helper_341_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6815);
    acc = helper_341_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6816);
    acc = helper_341_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6817);
    acc = helper_341_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6818);
    acc = helper_341_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6819);
    acc = helper_341_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6820);
    acc = helper_341_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6821);
    acc = helper_341_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6822);
    acc = helper_341_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6823);
    acc = helper_341_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6824);
    acc = helper_341_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6825);
    acc = helper_341_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6826);
    acc = helper_341_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6827);
    acc = helper_341_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6828);
    acc = helper_341_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6829);
    acc = helper_341_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6830);
    acc = helper_341_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6831);
    acc = helper_341_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6832);
    acc
}

pub fn helper_341_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(341);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10571)
}

pub fn helper_341_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(342);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10572)
}

pub fn helper_341_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(343);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10573)
}

pub fn helper_341_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(344);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10574)
}

pub fn helper_341_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(345);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10575)
}

pub fn helper_341_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(346);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10576)
}

pub fn helper_341_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(347);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10577)
}

pub fn helper_341_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(348);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10578)
}

pub fn helper_341_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(349);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10579)
}

pub fn helper_341_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(350);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10580)
}

pub fn helper_341_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(351);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10581)
}

pub fn helper_341_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(352);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10582)
}

pub fn helper_341_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(353);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10583)
}

pub fn helper_341_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(354);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10584)
}

pub fn helper_341_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(355);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10585)
}

pub fn helper_341_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(356);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10586)
}

pub fn helper_341_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(357);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10587)
}

pub fn helper_341_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(358);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10588)
}

pub fn helper_341_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(359);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10589)
}

pub fn helper_341_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(360);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10590)
}

pub fn helper_341_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(361);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10591)
}

pub fn helper_341_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(362);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10592)
}

pub fn helper_341_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(363);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10593)
}

pub fn helper_341_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(364);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10594)
}

pub fn helper_341_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(365);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10595)
}

pub fn helper_341_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(366);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10596)
}

pub fn helper_341_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(367);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10597)
}

pub fn helper_341_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(368);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10598)
}

pub fn helper_341_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(369);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10599)
}

pub fn helper_341_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(370);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10600)
}

pub fn helper_341_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(371);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10601)
}

pub fn helper_341_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(372);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10602)
}

pub fn helper_341_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(373);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10603)
}

pub fn helper_341_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(374);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10604)
}

pub fn helper_341_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(375);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10605)
}

pub fn helper_341_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(376);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10606)
}
