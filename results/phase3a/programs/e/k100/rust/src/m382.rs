pub fn mix_382(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(399);
    acc = helper_382_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7494);
    acc = helper_382_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7495);
    acc = helper_382_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7496);
    acc = helper_382_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7497);
    acc = helper_382_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7498);
    acc = helper_382_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7499);
    acc = helper_382_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7500);
    acc = helper_382_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7501);
    acc = helper_382_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7502);
    acc = helper_382_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7503);
    acc = helper_382_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7504);
    acc = helper_382_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7505);
    acc = helper_382_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7506);
    acc = helper_382_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7507);
    acc = helper_382_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7508);
    acc = helper_382_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7509);
    acc = helper_382_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7510);
    acc = helper_382_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7511);
    acc = helper_382_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7512);
    acc = helper_382_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7513);
    acc = helper_382_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7514);
    acc = helper_382_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7515);
    acc = helper_382_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7516);
    acc = helper_382_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7517);
    acc = helper_382_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7518);
    acc = helper_382_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7519);
    acc = helper_382_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7520);
    acc = helper_382_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7521);
    acc = helper_382_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7522);
    acc = helper_382_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7523);
    acc = helper_382_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7524);
    acc = helper_382_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7525);
    acc = helper_382_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7526);
    acc = helper_382_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7527);
    acc = helper_382_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7528);
    acc = helper_382_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7529);
    acc
}

pub fn helper_382_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(382);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11842)
}

pub fn helper_382_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(383);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11843)
}

pub fn helper_382_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(384);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11844)
}

pub fn helper_382_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(385);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11845)
}

pub fn helper_382_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(386);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11846)
}

pub fn helper_382_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(387);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11847)
}

pub fn helper_382_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(388);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11848)
}

pub fn helper_382_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(389);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11849)
}

pub fn helper_382_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(390);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11850)
}

pub fn helper_382_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(391);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11851)
}

pub fn helper_382_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(392);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11852)
}

pub fn helper_382_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(393);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11853)
}

pub fn helper_382_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(394);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11854)
}

pub fn helper_382_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(395);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11855)
}

pub fn helper_382_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(396);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11856)
}

pub fn helper_382_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(397);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11857)
}

pub fn helper_382_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(398);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11858)
}

pub fn helper_382_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(399);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11859)
}

pub fn helper_382_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(400);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11860)
}

pub fn helper_382_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(401);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11861)
}

pub fn helper_382_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(402);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11862)
}

pub fn helper_382_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(403);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11863)
}

pub fn helper_382_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(404);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11864)
}

pub fn helper_382_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(405);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11865)
}

pub fn helper_382_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(406);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11866)
}

pub fn helper_382_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(407);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11867)
}

pub fn helper_382_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(408);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11868)
}

pub fn helper_382_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(409);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11869)
}

pub fn helper_382_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(410);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11870)
}

pub fn helper_382_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(411);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11871)
}

pub fn helper_382_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(412);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11872)
}

pub fn helper_382_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(413);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11873)
}

pub fn helper_382_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(414);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11874)
}

pub fn helper_382_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(415);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11875)
}

pub fn helper_382_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(416);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11876)
}

pub fn helper_382_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(417);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11877)
}
