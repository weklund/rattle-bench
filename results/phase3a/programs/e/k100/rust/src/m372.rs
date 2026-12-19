pub fn mix_372(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(389);
    acc = helper_372_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7324);
    acc = helper_372_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7325);
    acc = helper_372_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7326);
    acc = helper_372_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7327);
    acc = helper_372_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7328);
    acc = helper_372_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7329);
    acc = helper_372_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7330);
    acc = helper_372_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7331);
    acc = helper_372_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7332);
    acc = helper_372_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7333);
    acc = helper_372_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7334);
    acc = helper_372_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7335);
    acc = helper_372_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7336);
    acc = helper_372_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7337);
    acc = helper_372_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7338);
    acc = helper_372_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7339);
    acc = helper_372_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7340);
    acc = helper_372_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7341);
    acc = helper_372_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7342);
    acc = helper_372_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7343);
    acc = helper_372_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7344);
    acc = helper_372_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7345);
    acc = helper_372_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7346);
    acc = helper_372_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7347);
    acc = helper_372_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7348);
    acc = helper_372_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7349);
    acc = helper_372_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7350);
    acc = helper_372_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7351);
    acc = helper_372_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7352);
    acc = helper_372_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7353);
    acc = helper_372_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7354);
    acc = helper_372_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7355);
    acc = helper_372_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7356);
    acc = helper_372_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7357);
    acc = helper_372_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7358);
    acc = helper_372_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7359);
    acc
}

pub fn helper_372_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(372);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11532)
}

pub fn helper_372_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(373);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11533)
}

pub fn helper_372_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(374);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11534)
}

pub fn helper_372_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(375);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11535)
}

pub fn helper_372_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(376);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11536)
}

pub fn helper_372_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(377);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11537)
}

pub fn helper_372_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(378);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11538)
}

pub fn helper_372_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(379);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11539)
}

pub fn helper_372_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(380);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11540)
}

pub fn helper_372_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(381);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11541)
}

pub fn helper_372_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(382);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11542)
}

pub fn helper_372_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(383);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11543)
}

pub fn helper_372_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(384);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11544)
}

pub fn helper_372_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(385);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11545)
}

pub fn helper_372_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(386);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11546)
}

pub fn helper_372_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(387);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11547)
}

pub fn helper_372_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(388);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11548)
}

pub fn helper_372_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(389);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11549)
}

pub fn helper_372_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(390);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11550)
}

pub fn helper_372_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(391);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11551)
}

pub fn helper_372_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(392);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11552)
}

pub fn helper_372_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(393);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11553)
}

pub fn helper_372_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(394);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11554)
}

pub fn helper_372_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(395);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11555)
}

pub fn helper_372_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(396);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11556)
}

pub fn helper_372_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(397);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11557)
}

pub fn helper_372_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(398);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11558)
}

pub fn helper_372_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(399);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11559)
}

pub fn helper_372_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(400);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11560)
}

pub fn helper_372_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(401);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11561)
}

pub fn helper_372_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(402);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11562)
}

pub fn helper_372_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(403);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11563)
}

pub fn helper_372_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(404);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11564)
}

pub fn helper_372_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(405);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11565)
}

pub fn helper_372_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(406);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11566)
}

pub fn helper_372_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(407);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11567)
}
