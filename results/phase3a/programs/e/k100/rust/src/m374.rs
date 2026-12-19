pub fn mix_374(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(391);
    acc = helper_374_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7358);
    acc = helper_374_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7359);
    acc = helper_374_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7360);
    acc = helper_374_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7361);
    acc = helper_374_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7362);
    acc = helper_374_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7363);
    acc = helper_374_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7364);
    acc = helper_374_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7365);
    acc = helper_374_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7366);
    acc = helper_374_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7367);
    acc = helper_374_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7368);
    acc = helper_374_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7369);
    acc = helper_374_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7370);
    acc = helper_374_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7371);
    acc = helper_374_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7372);
    acc = helper_374_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7373);
    acc = helper_374_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7374);
    acc = helper_374_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7375);
    acc = helper_374_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7376);
    acc = helper_374_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7377);
    acc = helper_374_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7378);
    acc = helper_374_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7379);
    acc = helper_374_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7380);
    acc = helper_374_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7381);
    acc = helper_374_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7382);
    acc = helper_374_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7383);
    acc = helper_374_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7384);
    acc = helper_374_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7385);
    acc = helper_374_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7386);
    acc = helper_374_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7387);
    acc = helper_374_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7388);
    acc = helper_374_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7389);
    acc = helper_374_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7390);
    acc = helper_374_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7391);
    acc = helper_374_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7392);
    acc = helper_374_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7393);
    acc
}

pub fn helper_374_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(374);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11594)
}

pub fn helper_374_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(375);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11595)
}

pub fn helper_374_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(376);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11596)
}

pub fn helper_374_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(377);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11597)
}

pub fn helper_374_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(378);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11598)
}

pub fn helper_374_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(379);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11599)
}

pub fn helper_374_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(380);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11600)
}

pub fn helper_374_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(381);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11601)
}

pub fn helper_374_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(382);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11602)
}

pub fn helper_374_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(383);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11603)
}

pub fn helper_374_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(384);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11604)
}

pub fn helper_374_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(385);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11605)
}

pub fn helper_374_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(386);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11606)
}

pub fn helper_374_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(387);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11607)
}

pub fn helper_374_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(388);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11608)
}

pub fn helper_374_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(389);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11609)
}

pub fn helper_374_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(390);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11610)
}

pub fn helper_374_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(391);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11611)
}

pub fn helper_374_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(392);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11612)
}

pub fn helper_374_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(393);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11613)
}

pub fn helper_374_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(394);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11614)
}

pub fn helper_374_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(395);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11615)
}

pub fn helper_374_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(396);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11616)
}

pub fn helper_374_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(397);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11617)
}

pub fn helper_374_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(398);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11618)
}

pub fn helper_374_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(399);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11619)
}

pub fn helper_374_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(400);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11620)
}

pub fn helper_374_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(401);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11621)
}

pub fn helper_374_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(402);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11622)
}

pub fn helper_374_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(403);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11623)
}

pub fn helper_374_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(404);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11624)
}

pub fn helper_374_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(405);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11625)
}

pub fn helper_374_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(406);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11626)
}

pub fn helper_374_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(407);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11627)
}

pub fn helper_374_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(408);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11628)
}

pub fn helper_374_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(409);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11629)
}
