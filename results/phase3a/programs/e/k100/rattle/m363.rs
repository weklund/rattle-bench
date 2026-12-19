pub fn mix_363(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(380);
    acc = helper_363_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7171);
    acc = helper_363_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7172);
    acc = helper_363_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7173);
    acc = helper_363_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7174);
    acc = helper_363_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7175);
    acc = helper_363_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7176);
    acc = helper_363_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7177);
    acc = helper_363_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7178);
    acc = helper_363_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7179);
    acc = helper_363_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7180);
    acc = helper_363_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7181);
    acc = helper_363_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7182);
    acc = helper_363_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7183);
    acc = helper_363_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7184);
    acc = helper_363_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7185);
    acc = helper_363_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7186);
    acc = helper_363_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7187);
    acc = helper_363_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7188);
    acc = helper_363_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7189);
    acc = helper_363_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7190);
    acc = helper_363_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7191);
    acc = helper_363_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7192);
    acc = helper_363_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7193);
    acc = helper_363_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7194);
    acc = helper_363_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7195);
    acc = helper_363_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7196);
    acc = helper_363_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7197);
    acc = helper_363_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7198);
    acc = helper_363_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7199);
    acc = helper_363_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7200);
    acc = helper_363_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7201);
    acc = helper_363_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7202);
    acc = helper_363_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7203);
    acc = helper_363_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7204);
    acc = helper_363_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7205);
    acc = helper_363_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7206);
    acc
}

pub fn helper_363_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(363);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11253)
}

pub fn helper_363_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(364);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11254)
}

pub fn helper_363_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(365);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11255)
}

pub fn helper_363_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(366);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11256)
}

pub fn helper_363_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(367);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11257)
}

pub fn helper_363_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(368);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11258)
}

pub fn helper_363_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(369);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11259)
}

pub fn helper_363_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(370);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11260)
}

pub fn helper_363_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(371);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11261)
}

pub fn helper_363_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(372);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11262)
}

pub fn helper_363_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(373);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11263)
}

pub fn helper_363_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(374);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11264)
}

pub fn helper_363_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(375);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11265)
}

pub fn helper_363_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(376);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11266)
}

pub fn helper_363_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(377);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11267)
}

pub fn helper_363_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(378);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11268)
}

pub fn helper_363_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(379);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11269)
}

pub fn helper_363_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(380);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11270)
}

pub fn helper_363_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(381);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11271)
}

pub fn helper_363_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(382);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11272)
}

pub fn helper_363_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(383);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11273)
}

pub fn helper_363_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(384);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11274)
}

pub fn helper_363_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(385);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11275)
}

pub fn helper_363_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(386);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11276)
}

pub fn helper_363_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(387);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11277)
}

pub fn helper_363_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(388);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11278)
}

pub fn helper_363_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(389);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11279)
}

pub fn helper_363_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(390);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11280)
}

pub fn helper_363_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(391);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11281)
}

pub fn helper_363_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(392);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11282)
}

pub fn helper_363_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(393);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11283)
}

pub fn helper_363_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(394);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11284)
}

pub fn helper_363_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(395);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11285)
}

pub fn helper_363_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(396);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11286)
}

pub fn helper_363_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(397);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11287)
}

pub fn helper_363_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(398);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11288)
}
