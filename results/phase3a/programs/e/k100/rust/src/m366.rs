pub fn mix_366(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(383);
    acc = helper_366_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7222);
    acc = helper_366_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7223);
    acc = helper_366_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7224);
    acc = helper_366_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7225);
    acc = helper_366_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7226);
    acc = helper_366_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7227);
    acc = helper_366_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7228);
    acc = helper_366_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7229);
    acc = helper_366_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7230);
    acc = helper_366_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7231);
    acc = helper_366_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7232);
    acc = helper_366_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7233);
    acc = helper_366_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7234);
    acc = helper_366_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7235);
    acc = helper_366_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7236);
    acc = helper_366_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7237);
    acc = helper_366_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7238);
    acc = helper_366_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7239);
    acc = helper_366_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7240);
    acc = helper_366_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7241);
    acc = helper_366_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7242);
    acc = helper_366_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7243);
    acc = helper_366_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7244);
    acc = helper_366_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7245);
    acc = helper_366_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7246);
    acc = helper_366_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7247);
    acc = helper_366_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7248);
    acc = helper_366_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7249);
    acc = helper_366_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7250);
    acc = helper_366_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7251);
    acc = helper_366_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7252);
    acc = helper_366_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7253);
    acc = helper_366_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7254);
    acc = helper_366_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7255);
    acc = helper_366_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7256);
    acc = helper_366_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7257);
    acc
}

pub fn helper_366_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(366);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11346)
}

pub fn helper_366_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(367);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11347)
}

pub fn helper_366_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(368);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11348)
}

pub fn helper_366_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(369);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11349)
}

pub fn helper_366_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(370);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11350)
}

pub fn helper_366_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(371);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11351)
}

pub fn helper_366_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(372);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11352)
}

pub fn helper_366_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(373);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11353)
}

pub fn helper_366_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(374);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11354)
}

pub fn helper_366_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(375);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11355)
}

pub fn helper_366_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(376);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11356)
}

pub fn helper_366_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(377);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11357)
}

pub fn helper_366_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(378);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11358)
}

pub fn helper_366_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(379);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11359)
}

pub fn helper_366_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(380);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11360)
}

pub fn helper_366_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(381);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11361)
}

pub fn helper_366_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(382);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11362)
}

pub fn helper_366_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(383);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11363)
}

pub fn helper_366_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(384);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11364)
}

pub fn helper_366_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(385);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11365)
}

pub fn helper_366_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(386);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11366)
}

pub fn helper_366_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(387);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11367)
}

pub fn helper_366_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(388);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11368)
}

pub fn helper_366_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(389);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11369)
}

pub fn helper_366_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(390);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11370)
}

pub fn helper_366_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(391);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11371)
}

pub fn helper_366_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(392);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11372)
}

pub fn helper_366_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(393);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11373)
}

pub fn helper_366_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(394);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11374)
}

pub fn helper_366_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(395);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11375)
}

pub fn helper_366_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(396);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11376)
}

pub fn helper_366_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(397);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11377)
}

pub fn helper_366_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(398);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11378)
}

pub fn helper_366_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(399);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11379)
}

pub fn helper_366_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(400);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11380)
}

pub fn helper_366_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(401);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11381)
}
