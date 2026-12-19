pub fn mix_368(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(385);
    acc = helper_368_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7256);
    acc = helper_368_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7257);
    acc = helper_368_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7258);
    acc = helper_368_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7259);
    acc = helper_368_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7260);
    acc = helper_368_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7261);
    acc = helper_368_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7262);
    acc = helper_368_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7263);
    acc = helper_368_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7264);
    acc = helper_368_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7265);
    acc = helper_368_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7266);
    acc = helper_368_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7267);
    acc = helper_368_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7268);
    acc = helper_368_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7269);
    acc = helper_368_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7270);
    acc = helper_368_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7271);
    acc = helper_368_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7272);
    acc = helper_368_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7273);
    acc = helper_368_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7274);
    acc = helper_368_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7275);
    acc = helper_368_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7276);
    acc = helper_368_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7277);
    acc = helper_368_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7278);
    acc = helper_368_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7279);
    acc = helper_368_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7280);
    acc = helper_368_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7281);
    acc = helper_368_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7282);
    acc = helper_368_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7283);
    acc = helper_368_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7284);
    acc = helper_368_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7285);
    acc = helper_368_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7286);
    acc = helper_368_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7287);
    acc = helper_368_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7288);
    acc = helper_368_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7289);
    acc = helper_368_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7290);
    acc = helper_368_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7291);
    acc
}

pub fn helper_368_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(368);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11408)
}

pub fn helper_368_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(369);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11409)
}

pub fn helper_368_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(370);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11410)
}

pub fn helper_368_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(371);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11411)
}

pub fn helper_368_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(372);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11412)
}

pub fn helper_368_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(373);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11413)
}

pub fn helper_368_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(374);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11414)
}

pub fn helper_368_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(375);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11415)
}

pub fn helper_368_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(376);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11416)
}

pub fn helper_368_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(377);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11417)
}

pub fn helper_368_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(378);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11418)
}

pub fn helper_368_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(379);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11419)
}

pub fn helper_368_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(380);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11420)
}

pub fn helper_368_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(381);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11421)
}

pub fn helper_368_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(382);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11422)
}

pub fn helper_368_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(383);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11423)
}

pub fn helper_368_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(384);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11424)
}

pub fn helper_368_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(385);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11425)
}

pub fn helper_368_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(386);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11426)
}

pub fn helper_368_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(387);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11427)
}

pub fn helper_368_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(388);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11428)
}

pub fn helper_368_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(389);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11429)
}

pub fn helper_368_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(390);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11430)
}

pub fn helper_368_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(391);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11431)
}

pub fn helper_368_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(392);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11432)
}

pub fn helper_368_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(393);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11433)
}

pub fn helper_368_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(394);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11434)
}

pub fn helper_368_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(395);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11435)
}

pub fn helper_368_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(396);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11436)
}

pub fn helper_368_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(397);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11437)
}

pub fn helper_368_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(398);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11438)
}

pub fn helper_368_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(399);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11439)
}

pub fn helper_368_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(400);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11440)
}

pub fn helper_368_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(401);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11441)
}

pub fn helper_368_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(402);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11442)
}

pub fn helper_368_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(403);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11443)
}
