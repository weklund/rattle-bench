pub fn mix_381(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(398);
    acc = helper_381_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7477);
    acc = helper_381_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7478);
    acc = helper_381_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7479);
    acc = helper_381_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7480);
    acc = helper_381_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7481);
    acc = helper_381_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7482);
    acc = helper_381_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7483);
    acc = helper_381_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7484);
    acc = helper_381_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7485);
    acc = helper_381_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7486);
    acc = helper_381_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7487);
    acc = helper_381_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7488);
    acc = helper_381_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7489);
    acc = helper_381_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7490);
    acc = helper_381_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7491);
    acc = helper_381_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7492);
    acc = helper_381_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7493);
    acc = helper_381_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7494);
    acc = helper_381_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7495);
    acc = helper_381_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7496);
    acc = helper_381_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7497);
    acc = helper_381_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7498);
    acc = helper_381_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7499);
    acc = helper_381_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7500);
    acc = helper_381_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7501);
    acc = helper_381_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7502);
    acc = helper_381_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7503);
    acc = helper_381_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7504);
    acc = helper_381_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7505);
    acc = helper_381_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7506);
    acc = helper_381_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7507);
    acc = helper_381_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7508);
    acc = helper_381_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7509);
    acc = helper_381_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7510);
    acc = helper_381_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7511);
    acc = helper_381_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7512);
    acc
}

pub fn helper_381_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(381);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11811)
}

pub fn helper_381_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(382);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11812)
}

pub fn helper_381_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(383);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11813)
}

pub fn helper_381_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(384);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11814)
}

pub fn helper_381_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(385);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11815)
}

pub fn helper_381_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(386);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11816)
}

pub fn helper_381_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(387);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11817)
}

pub fn helper_381_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(388);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11818)
}

pub fn helper_381_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(389);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11819)
}

pub fn helper_381_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(390);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11820)
}

pub fn helper_381_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(391);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11821)
}

pub fn helper_381_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(392);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11822)
}

pub fn helper_381_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(393);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11823)
}

pub fn helper_381_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(394);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11824)
}

pub fn helper_381_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(395);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11825)
}

pub fn helper_381_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(396);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11826)
}

pub fn helper_381_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(397);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11827)
}

pub fn helper_381_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(398);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11828)
}

pub fn helper_381_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(399);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11829)
}

pub fn helper_381_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(400);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11830)
}

pub fn helper_381_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(401);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11831)
}

pub fn helper_381_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(402);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11832)
}

pub fn helper_381_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(403);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11833)
}

pub fn helper_381_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(404);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11834)
}

pub fn helper_381_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(405);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11835)
}

pub fn helper_381_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(406);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11836)
}

pub fn helper_381_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(407);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11837)
}

pub fn helper_381_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(408);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11838)
}

pub fn helper_381_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(409);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11839)
}

pub fn helper_381_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(410);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11840)
}

pub fn helper_381_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(411);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11841)
}

pub fn helper_381_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(412);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11842)
}

pub fn helper_381_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(413);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11843)
}

pub fn helper_381_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(414);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11844)
}

pub fn helper_381_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(415);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11845)
}

pub fn helper_381_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(416);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11846)
}
