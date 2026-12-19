pub fn mix_356(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(373);
    acc = helper_356_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7052);
    acc = helper_356_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7053);
    acc = helper_356_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7054);
    acc = helper_356_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7055);
    acc = helper_356_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7056);
    acc = helper_356_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7057);
    acc = helper_356_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7058);
    acc = helper_356_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7059);
    acc = helper_356_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7060);
    acc = helper_356_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7061);
    acc = helper_356_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7062);
    acc = helper_356_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7063);
    acc = helper_356_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7064);
    acc = helper_356_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7065);
    acc = helper_356_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7066);
    acc = helper_356_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7067);
    acc = helper_356_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7068);
    acc = helper_356_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7069);
    acc = helper_356_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7070);
    acc = helper_356_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7071);
    acc = helper_356_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7072);
    acc = helper_356_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7073);
    acc = helper_356_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7074);
    acc = helper_356_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7075);
    acc = helper_356_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7076);
    acc = helper_356_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7077);
    acc = helper_356_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7078);
    acc = helper_356_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7079);
    acc = helper_356_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7080);
    acc = helper_356_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7081);
    acc = helper_356_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7082);
    acc = helper_356_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7083);
    acc = helper_356_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7084);
    acc = helper_356_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7085);
    acc = helper_356_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7086);
    acc = helper_356_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7087);
    acc
}

pub fn helper_356_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(356);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11036)
}

pub fn helper_356_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(357);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11037)
}

pub fn helper_356_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(358);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11038)
}

pub fn helper_356_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(359);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11039)
}

pub fn helper_356_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(360);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11040)
}

pub fn helper_356_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(361);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11041)
}

pub fn helper_356_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(362);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11042)
}

pub fn helper_356_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(363);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11043)
}

pub fn helper_356_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(364);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11044)
}

pub fn helper_356_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(365);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11045)
}

pub fn helper_356_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(366);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11046)
}

pub fn helper_356_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(367);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11047)
}

pub fn helper_356_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(368);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11048)
}

pub fn helper_356_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(369);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11049)
}

pub fn helper_356_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(370);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11050)
}

pub fn helper_356_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(371);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11051)
}

pub fn helper_356_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(372);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11052)
}

pub fn helper_356_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(373);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11053)
}

pub fn helper_356_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(374);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11054)
}

pub fn helper_356_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(375);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11055)
}

pub fn helper_356_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(376);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11056)
}

pub fn helper_356_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(377);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11057)
}

pub fn helper_356_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(378);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11058)
}

pub fn helper_356_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(379);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11059)
}

pub fn helper_356_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(380);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11060)
}

pub fn helper_356_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(381);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11061)
}

pub fn helper_356_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(382);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11062)
}

pub fn helper_356_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(383);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11063)
}

pub fn helper_356_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(384);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11064)
}

pub fn helper_356_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(385);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11065)
}

pub fn helper_356_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(386);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11066)
}

pub fn helper_356_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(387);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11067)
}

pub fn helper_356_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(388);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11068)
}

pub fn helper_356_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(389);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11069)
}

pub fn helper_356_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(390);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11070)
}

pub fn helper_356_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(391);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11071)
}
