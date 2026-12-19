pub fn mix_370(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(387);
    acc = helper_370_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7290);
    acc = helper_370_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7291);
    acc = helper_370_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7292);
    acc = helper_370_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7293);
    acc = helper_370_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7294);
    acc = helper_370_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7295);
    acc = helper_370_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7296);
    acc = helper_370_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7297);
    acc = helper_370_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7298);
    acc = helper_370_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7299);
    acc = helper_370_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7300);
    acc = helper_370_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7301);
    acc = helper_370_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7302);
    acc = helper_370_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7303);
    acc = helper_370_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7304);
    acc = helper_370_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7305);
    acc = helper_370_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7306);
    acc = helper_370_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7307);
    acc = helper_370_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7308);
    acc = helper_370_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7309);
    acc = helper_370_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7310);
    acc = helper_370_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7311);
    acc = helper_370_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7312);
    acc = helper_370_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7313);
    acc = helper_370_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7314);
    acc = helper_370_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7315);
    acc = helper_370_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7316);
    acc = helper_370_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7317);
    acc = helper_370_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7318);
    acc = helper_370_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7319);
    acc = helper_370_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7320);
    acc = helper_370_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7321);
    acc = helper_370_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7322);
    acc = helper_370_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7323);
    acc = helper_370_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7324);
    acc = helper_370_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7325);
    acc
}

pub fn helper_370_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(370);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11470)
}

pub fn helper_370_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(371);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11471)
}

pub fn helper_370_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(372);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11472)
}

pub fn helper_370_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(373);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11473)
}

pub fn helper_370_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(374);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11474)
}

pub fn helper_370_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(375);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11475)
}

pub fn helper_370_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(376);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11476)
}

pub fn helper_370_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(377);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11477)
}

pub fn helper_370_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(378);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11478)
}

pub fn helper_370_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(379);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11479)
}

pub fn helper_370_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(380);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11480)
}

pub fn helper_370_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(381);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11481)
}

pub fn helper_370_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(382);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11482)
}

pub fn helper_370_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(383);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11483)
}

pub fn helper_370_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(384);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11484)
}

pub fn helper_370_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(385);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11485)
}

pub fn helper_370_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(386);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11486)
}

pub fn helper_370_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(387);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11487)
}

pub fn helper_370_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(388);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11488)
}

pub fn helper_370_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(389);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11489)
}

pub fn helper_370_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(390);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11490)
}

pub fn helper_370_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(391);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11491)
}

pub fn helper_370_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(392);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11492)
}

pub fn helper_370_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(393);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11493)
}

pub fn helper_370_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(394);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11494)
}

pub fn helper_370_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(395);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11495)
}

pub fn helper_370_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(396);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11496)
}

pub fn helper_370_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(397);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11497)
}

pub fn helper_370_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(398);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11498)
}

pub fn helper_370_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(399);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11499)
}

pub fn helper_370_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(400);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11500)
}

pub fn helper_370_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(401);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11501)
}

pub fn helper_370_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(402);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11502)
}

pub fn helper_370_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(403);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11503)
}

pub fn helper_370_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(404);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11504)
}

pub fn helper_370_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(405);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11505)
}
