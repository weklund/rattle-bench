pub fn mix_355(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(372);
    acc = helper_355_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7035);
    acc = helper_355_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7036);
    acc = helper_355_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7037);
    acc = helper_355_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7038);
    acc = helper_355_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7039);
    acc = helper_355_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7040);
    acc = helper_355_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7041);
    acc = helper_355_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7042);
    acc = helper_355_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7043);
    acc = helper_355_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7044);
    acc = helper_355_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7045);
    acc = helper_355_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7046);
    acc = helper_355_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7047);
    acc = helper_355_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7048);
    acc = helper_355_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7049);
    acc = helper_355_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7050);
    acc = helper_355_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7051);
    acc = helper_355_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7052);
    acc = helper_355_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7053);
    acc = helper_355_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7054);
    acc = helper_355_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7055);
    acc = helper_355_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7056);
    acc = helper_355_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7057);
    acc = helper_355_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7058);
    acc = helper_355_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7059);
    acc = helper_355_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7060);
    acc = helper_355_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7061);
    acc = helper_355_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7062);
    acc = helper_355_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7063);
    acc = helper_355_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7064);
    acc = helper_355_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7065);
    acc = helper_355_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7066);
    acc = helper_355_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7067);
    acc = helper_355_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7068);
    acc = helper_355_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7069);
    acc = helper_355_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7070);
    acc
}

pub fn helper_355_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(355);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11005)
}

pub fn helper_355_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(356);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11006)
}

pub fn helper_355_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(357);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11007)
}

pub fn helper_355_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(358);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11008)
}

pub fn helper_355_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(359);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11009)
}

pub fn helper_355_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(360);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11010)
}

pub fn helper_355_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(361);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11011)
}

pub fn helper_355_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(362);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11012)
}

pub fn helper_355_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(363);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11013)
}

pub fn helper_355_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(364);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11014)
}

pub fn helper_355_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(365);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11015)
}

pub fn helper_355_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(366);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11016)
}

pub fn helper_355_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(367);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11017)
}

pub fn helper_355_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(368);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11018)
}

pub fn helper_355_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(369);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11019)
}

pub fn helper_355_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(370);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11020)
}

pub fn helper_355_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(371);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11021)
}

pub fn helper_355_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(372);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11022)
}

pub fn helper_355_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(373);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11023)
}

pub fn helper_355_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(374);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11024)
}

pub fn helper_355_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(375);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11025)
}

pub fn helper_355_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(376);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11026)
}

pub fn helper_355_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(377);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11027)
}

pub fn helper_355_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(378);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11028)
}

pub fn helper_355_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(379);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11029)
}

pub fn helper_355_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(380);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11030)
}

pub fn helper_355_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(381);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11031)
}

pub fn helper_355_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(382);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11032)
}

pub fn helper_355_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(383);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11033)
}

pub fn helper_355_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(384);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11034)
}

pub fn helper_355_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(385);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11035)
}

pub fn helper_355_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(386);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11036)
}

pub fn helper_355_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(387);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11037)
}

pub fn helper_355_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(388);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11038)
}

pub fn helper_355_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(389);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11039)
}

pub fn helper_355_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(390);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11040)
}
