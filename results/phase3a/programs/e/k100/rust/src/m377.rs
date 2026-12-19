pub fn mix_377(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(394);
    acc = helper_377_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7409);
    acc = helper_377_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7410);
    acc = helper_377_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7411);
    acc = helper_377_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7412);
    acc = helper_377_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7413);
    acc = helper_377_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7414);
    acc = helper_377_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7415);
    acc = helper_377_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7416);
    acc = helper_377_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7417);
    acc = helper_377_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7418);
    acc = helper_377_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7419);
    acc = helper_377_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7420);
    acc = helper_377_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7421);
    acc = helper_377_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7422);
    acc = helper_377_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7423);
    acc = helper_377_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7424);
    acc = helper_377_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7425);
    acc = helper_377_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7426);
    acc = helper_377_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7427);
    acc = helper_377_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7428);
    acc = helper_377_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7429);
    acc = helper_377_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7430);
    acc = helper_377_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7431);
    acc = helper_377_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7432);
    acc = helper_377_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7433);
    acc = helper_377_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7434);
    acc = helper_377_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7435);
    acc = helper_377_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7436);
    acc = helper_377_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7437);
    acc = helper_377_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7438);
    acc = helper_377_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7439);
    acc = helper_377_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7440);
    acc = helper_377_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7441);
    acc = helper_377_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7442);
    acc = helper_377_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7443);
    acc = helper_377_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7444);
    acc
}

pub fn helper_377_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(377);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11687)
}

pub fn helper_377_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(378);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11688)
}

pub fn helper_377_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(379);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11689)
}

pub fn helper_377_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(380);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11690)
}

pub fn helper_377_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(381);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11691)
}

pub fn helper_377_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(382);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11692)
}

pub fn helper_377_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(383);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11693)
}

pub fn helper_377_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(384);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11694)
}

pub fn helper_377_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(385);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11695)
}

pub fn helper_377_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(386);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11696)
}

pub fn helper_377_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(387);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11697)
}

pub fn helper_377_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(388);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11698)
}

pub fn helper_377_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(389);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11699)
}

pub fn helper_377_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(390);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11700)
}

pub fn helper_377_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(391);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11701)
}

pub fn helper_377_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(392);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11702)
}

pub fn helper_377_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(393);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11703)
}

pub fn helper_377_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(394);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11704)
}

pub fn helper_377_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(395);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11705)
}

pub fn helper_377_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(396);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11706)
}

pub fn helper_377_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(397);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11707)
}

pub fn helper_377_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(398);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11708)
}

pub fn helper_377_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(399);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11709)
}

pub fn helper_377_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(400);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11710)
}

pub fn helper_377_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(401);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11711)
}

pub fn helper_377_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(402);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11712)
}

pub fn helper_377_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(403);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11713)
}

pub fn helper_377_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(404);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11714)
}

pub fn helper_377_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(405);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11715)
}

pub fn helper_377_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(406);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11716)
}

pub fn helper_377_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(407);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11717)
}

pub fn helper_377_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(408);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11718)
}

pub fn helper_377_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(409);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11719)
}

pub fn helper_377_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(410);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11720)
}

pub fn helper_377_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(411);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11721)
}

pub fn helper_377_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(412);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11722)
}
