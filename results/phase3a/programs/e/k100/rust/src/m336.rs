pub fn mix_336(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(353);
    acc = helper_336_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6712);
    acc = helper_336_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6713);
    acc = helper_336_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6714);
    acc = helper_336_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6715);
    acc = helper_336_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6716);
    acc = helper_336_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6717);
    acc = helper_336_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6718);
    acc = helper_336_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6719);
    acc = helper_336_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6720);
    acc = helper_336_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6721);
    acc = helper_336_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6722);
    acc = helper_336_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6723);
    acc = helper_336_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6724);
    acc = helper_336_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6725);
    acc = helper_336_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6726);
    acc = helper_336_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6727);
    acc = helper_336_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6728);
    acc = helper_336_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6729);
    acc = helper_336_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6730);
    acc = helper_336_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6731);
    acc = helper_336_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6732);
    acc = helper_336_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6733);
    acc = helper_336_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6734);
    acc = helper_336_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6735);
    acc = helper_336_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6736);
    acc = helper_336_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6737);
    acc = helper_336_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6738);
    acc = helper_336_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6739);
    acc = helper_336_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6740);
    acc = helper_336_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6741);
    acc = helper_336_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6742);
    acc = helper_336_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6743);
    acc = helper_336_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6744);
    acc = helper_336_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6745);
    acc = helper_336_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6746);
    acc = helper_336_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6747);
    acc
}

pub fn helper_336_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(336);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10416)
}

pub fn helper_336_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(337);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10417)
}

pub fn helper_336_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(338);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10418)
}

pub fn helper_336_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(339);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10419)
}

pub fn helper_336_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(340);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10420)
}

pub fn helper_336_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(341);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10421)
}

pub fn helper_336_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(342);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10422)
}

pub fn helper_336_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(343);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10423)
}

pub fn helper_336_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(344);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10424)
}

pub fn helper_336_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(345);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10425)
}

pub fn helper_336_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(346);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10426)
}

pub fn helper_336_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(347);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10427)
}

pub fn helper_336_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(348);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10428)
}

pub fn helper_336_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(349);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10429)
}

pub fn helper_336_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(350);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10430)
}

pub fn helper_336_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(351);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10431)
}

pub fn helper_336_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(352);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10432)
}

pub fn helper_336_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(353);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10433)
}

pub fn helper_336_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(354);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10434)
}

pub fn helper_336_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(355);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10435)
}

pub fn helper_336_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(356);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10436)
}

pub fn helper_336_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(357);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10437)
}

pub fn helper_336_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(358);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10438)
}

pub fn helper_336_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(359);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10439)
}

pub fn helper_336_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(360);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10440)
}

pub fn helper_336_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(361);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10441)
}

pub fn helper_336_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(362);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10442)
}

pub fn helper_336_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(363);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10443)
}

pub fn helper_336_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(364);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10444)
}

pub fn helper_336_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(365);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10445)
}

pub fn helper_336_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(366);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10446)
}

pub fn helper_336_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(367);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10447)
}

pub fn helper_336_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(368);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10448)
}

pub fn helper_336_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(369);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10449)
}

pub fn helper_336_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(370);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10450)
}

pub fn helper_336_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(371);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10451)
}
