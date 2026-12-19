pub fn mix_354(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(371);
    acc = helper_354_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7018);
    acc = helper_354_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7019);
    acc = helper_354_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7020);
    acc = helper_354_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7021);
    acc = helper_354_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7022);
    acc = helper_354_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7023);
    acc = helper_354_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7024);
    acc = helper_354_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7025);
    acc = helper_354_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7026);
    acc = helper_354_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7027);
    acc = helper_354_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7028);
    acc = helper_354_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7029);
    acc = helper_354_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7030);
    acc = helper_354_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7031);
    acc = helper_354_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7032);
    acc = helper_354_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7033);
    acc = helper_354_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7034);
    acc = helper_354_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7035);
    acc = helper_354_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7036);
    acc = helper_354_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7037);
    acc = helper_354_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7038);
    acc = helper_354_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7039);
    acc = helper_354_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7040);
    acc = helper_354_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7041);
    acc = helper_354_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7042);
    acc = helper_354_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7043);
    acc = helper_354_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7044);
    acc = helper_354_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7045);
    acc = helper_354_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7046);
    acc = helper_354_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7047);
    acc = helper_354_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7048);
    acc = helper_354_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7049);
    acc = helper_354_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7050);
    acc = helper_354_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7051);
    acc = helper_354_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7052);
    acc = helper_354_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7053);
    acc
}

pub fn helper_354_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(354);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10974)
}

pub fn helper_354_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(355);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10975)
}

pub fn helper_354_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(356);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10976)
}

pub fn helper_354_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(357);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10977)
}

pub fn helper_354_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(358);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10978)
}

pub fn helper_354_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(359);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10979)
}

pub fn helper_354_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(360);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10980)
}

pub fn helper_354_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(361);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10981)
}

pub fn helper_354_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(362);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10982)
}

pub fn helper_354_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(363);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10983)
}

pub fn helper_354_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(364);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10984)
}

pub fn helper_354_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(365);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10985)
}

pub fn helper_354_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(366);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10986)
}

pub fn helper_354_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(367);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10987)
}

pub fn helper_354_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(368);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10988)
}

pub fn helper_354_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(369);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10989)
}

pub fn helper_354_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(370);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10990)
}

pub fn helper_354_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(371);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10991)
}

pub fn helper_354_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(372);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10992)
}

pub fn helper_354_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(373);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10993)
}

pub fn helper_354_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(374);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10994)
}

pub fn helper_354_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(375);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10995)
}

pub fn helper_354_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(376);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10996)
}

pub fn helper_354_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(377);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10997)
}

pub fn helper_354_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(378);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10998)
}

pub fn helper_354_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(379);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10999)
}

pub fn helper_354_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(380);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11000)
}

pub fn helper_354_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(381);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11001)
}

pub fn helper_354_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(382);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11002)
}

pub fn helper_354_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(383);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11003)
}

pub fn helper_354_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(384);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11004)
}

pub fn helper_354_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(385);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11005)
}

pub fn helper_354_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(386);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11006)
}

pub fn helper_354_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(387);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11007)
}

pub fn helper_354_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(388);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11008)
}

pub fn helper_354_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(389);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11009)
}
