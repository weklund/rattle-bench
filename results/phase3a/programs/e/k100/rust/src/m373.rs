pub fn mix_373(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(390);
    acc = helper_373_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7341);
    acc = helper_373_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7342);
    acc = helper_373_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7343);
    acc = helper_373_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7344);
    acc = helper_373_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7345);
    acc = helper_373_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7346);
    acc = helper_373_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7347);
    acc = helper_373_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7348);
    acc = helper_373_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7349);
    acc = helper_373_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7350);
    acc = helper_373_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7351);
    acc = helper_373_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7352);
    acc = helper_373_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7353);
    acc = helper_373_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7354);
    acc = helper_373_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7355);
    acc = helper_373_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7356);
    acc = helper_373_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7357);
    acc = helper_373_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7358);
    acc = helper_373_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7359);
    acc = helper_373_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7360);
    acc = helper_373_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7361);
    acc = helper_373_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7362);
    acc = helper_373_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7363);
    acc = helper_373_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7364);
    acc = helper_373_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7365);
    acc = helper_373_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7366);
    acc = helper_373_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7367);
    acc = helper_373_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7368);
    acc = helper_373_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7369);
    acc = helper_373_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7370);
    acc = helper_373_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7371);
    acc = helper_373_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7372);
    acc = helper_373_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7373);
    acc = helper_373_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7374);
    acc = helper_373_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7375);
    acc = helper_373_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7376);
    acc
}

pub fn helper_373_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(373);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11563)
}

pub fn helper_373_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(374);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11564)
}

pub fn helper_373_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(375);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11565)
}

pub fn helper_373_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(376);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11566)
}

pub fn helper_373_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(377);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11567)
}

pub fn helper_373_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(378);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11568)
}

pub fn helper_373_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(379);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11569)
}

pub fn helper_373_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(380);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11570)
}

pub fn helper_373_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(381);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11571)
}

pub fn helper_373_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(382);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11572)
}

pub fn helper_373_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(383);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11573)
}

pub fn helper_373_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(384);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11574)
}

pub fn helper_373_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(385);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11575)
}

pub fn helper_373_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(386);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11576)
}

pub fn helper_373_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(387);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11577)
}

pub fn helper_373_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(388);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11578)
}

pub fn helper_373_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(389);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11579)
}

pub fn helper_373_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(390);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11580)
}

pub fn helper_373_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(391);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11581)
}

pub fn helper_373_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(392);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11582)
}

pub fn helper_373_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(393);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11583)
}

pub fn helper_373_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(394);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11584)
}

pub fn helper_373_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(395);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11585)
}

pub fn helper_373_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(396);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11586)
}

pub fn helper_373_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(397);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11587)
}

pub fn helper_373_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(398);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11588)
}

pub fn helper_373_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(399);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11589)
}

pub fn helper_373_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(400);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11590)
}

pub fn helper_373_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(401);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11591)
}

pub fn helper_373_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(402);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11592)
}

pub fn helper_373_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(403);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11593)
}

pub fn helper_373_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(404);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11594)
}

pub fn helper_373_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(405);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11595)
}

pub fn helper_373_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(406);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11596)
}

pub fn helper_373_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(407);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11597)
}

pub fn helper_373_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(408);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11598)
}
