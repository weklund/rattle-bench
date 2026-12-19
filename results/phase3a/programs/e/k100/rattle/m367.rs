pub fn mix_367(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(384);
    acc = helper_367_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7239);
    acc = helper_367_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7240);
    acc = helper_367_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7241);
    acc = helper_367_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7242);
    acc = helper_367_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7243);
    acc = helper_367_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7244);
    acc = helper_367_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7245);
    acc = helper_367_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7246);
    acc = helper_367_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7247);
    acc = helper_367_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7248);
    acc = helper_367_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7249);
    acc = helper_367_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7250);
    acc = helper_367_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7251);
    acc = helper_367_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7252);
    acc = helper_367_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7253);
    acc = helper_367_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7254);
    acc = helper_367_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7255);
    acc = helper_367_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7256);
    acc = helper_367_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7257);
    acc = helper_367_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7258);
    acc = helper_367_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7259);
    acc = helper_367_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7260);
    acc = helper_367_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7261);
    acc = helper_367_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7262);
    acc = helper_367_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7263);
    acc = helper_367_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7264);
    acc = helper_367_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7265);
    acc = helper_367_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7266);
    acc = helper_367_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7267);
    acc = helper_367_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7268);
    acc = helper_367_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7269);
    acc = helper_367_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7270);
    acc = helper_367_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7271);
    acc = helper_367_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7272);
    acc = helper_367_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7273);
    acc = helper_367_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7274);
    acc
}

pub fn helper_367_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(367);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11377)
}

pub fn helper_367_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(368);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11378)
}

pub fn helper_367_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(369);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11379)
}

pub fn helper_367_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(370);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11380)
}

pub fn helper_367_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(371);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11381)
}

pub fn helper_367_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(372);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11382)
}

pub fn helper_367_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(373);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11383)
}

pub fn helper_367_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(374);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11384)
}

pub fn helper_367_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(375);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11385)
}

pub fn helper_367_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(376);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11386)
}

pub fn helper_367_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(377);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11387)
}

pub fn helper_367_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(378);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11388)
}

pub fn helper_367_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(379);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11389)
}

pub fn helper_367_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(380);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11390)
}

pub fn helper_367_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(381);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11391)
}

pub fn helper_367_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(382);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11392)
}

pub fn helper_367_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(383);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11393)
}

pub fn helper_367_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(384);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11394)
}

pub fn helper_367_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(385);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11395)
}

pub fn helper_367_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(386);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11396)
}

pub fn helper_367_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(387);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11397)
}

pub fn helper_367_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(388);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11398)
}

pub fn helper_367_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(389);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11399)
}

pub fn helper_367_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(390);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11400)
}

pub fn helper_367_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(391);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11401)
}

pub fn helper_367_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(392);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11402)
}

pub fn helper_367_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(393);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11403)
}

pub fn helper_367_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(394);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11404)
}

pub fn helper_367_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(395);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11405)
}

pub fn helper_367_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(396);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11406)
}

pub fn helper_367_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(397);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11407)
}

pub fn helper_367_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(398);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11408)
}

pub fn helper_367_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(399);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11409)
}

pub fn helper_367_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(400);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11410)
}

pub fn helper_367_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(401);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11411)
}

pub fn helper_367_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(402);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11412)
}
