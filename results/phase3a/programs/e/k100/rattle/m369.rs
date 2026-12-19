pub fn mix_369(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(386);
    acc = helper_369_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7273);
    acc = helper_369_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7274);
    acc = helper_369_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7275);
    acc = helper_369_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7276);
    acc = helper_369_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7277);
    acc = helper_369_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7278);
    acc = helper_369_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7279);
    acc = helper_369_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7280);
    acc = helper_369_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7281);
    acc = helper_369_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7282);
    acc = helper_369_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7283);
    acc = helper_369_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7284);
    acc = helper_369_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7285);
    acc = helper_369_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7286);
    acc = helper_369_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7287);
    acc = helper_369_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7288);
    acc = helper_369_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7289);
    acc = helper_369_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7290);
    acc = helper_369_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7291);
    acc = helper_369_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7292);
    acc = helper_369_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7293);
    acc = helper_369_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7294);
    acc = helper_369_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7295);
    acc = helper_369_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7296);
    acc = helper_369_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7297);
    acc = helper_369_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7298);
    acc = helper_369_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7299);
    acc = helper_369_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7300);
    acc = helper_369_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7301);
    acc = helper_369_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7302);
    acc = helper_369_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7303);
    acc = helper_369_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7304);
    acc = helper_369_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7305);
    acc = helper_369_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7306);
    acc = helper_369_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7307);
    acc = helper_369_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7308);
    acc
}

pub fn helper_369_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(369);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11439)
}

pub fn helper_369_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(370);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11440)
}

pub fn helper_369_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(371);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11441)
}

pub fn helper_369_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(372);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11442)
}

pub fn helper_369_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(373);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11443)
}

pub fn helper_369_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(374);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11444)
}

pub fn helper_369_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(375);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11445)
}

pub fn helper_369_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(376);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11446)
}

pub fn helper_369_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(377);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11447)
}

pub fn helper_369_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(378);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11448)
}

pub fn helper_369_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(379);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11449)
}

pub fn helper_369_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(380);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11450)
}

pub fn helper_369_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(381);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11451)
}

pub fn helper_369_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(382);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11452)
}

pub fn helper_369_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(383);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11453)
}

pub fn helper_369_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(384);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11454)
}

pub fn helper_369_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(385);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11455)
}

pub fn helper_369_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(386);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11456)
}

pub fn helper_369_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(387);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11457)
}

pub fn helper_369_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(388);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11458)
}

pub fn helper_369_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(389);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11459)
}

pub fn helper_369_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(390);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11460)
}

pub fn helper_369_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(391);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11461)
}

pub fn helper_369_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(392);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11462)
}

pub fn helper_369_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(393);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11463)
}

pub fn helper_369_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(394);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11464)
}

pub fn helper_369_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(395);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11465)
}

pub fn helper_369_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(396);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11466)
}

pub fn helper_369_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(397);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11467)
}

pub fn helper_369_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(398);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11468)
}

pub fn helper_369_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(399);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11469)
}

pub fn helper_369_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(400);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11470)
}

pub fn helper_369_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(401);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11471)
}

pub fn helper_369_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(402);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11472)
}

pub fn helper_369_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(403);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11473)
}

pub fn helper_369_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(404);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11474)
}
