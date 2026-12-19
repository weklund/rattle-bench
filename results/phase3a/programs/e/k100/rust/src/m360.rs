pub fn mix_360(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(377);
    acc = helper_360_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7120);
    acc = helper_360_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7121);
    acc = helper_360_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7122);
    acc = helper_360_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7123);
    acc = helper_360_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7124);
    acc = helper_360_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7125);
    acc = helper_360_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7126);
    acc = helper_360_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7127);
    acc = helper_360_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7128);
    acc = helper_360_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7129);
    acc = helper_360_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7130);
    acc = helper_360_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7131);
    acc = helper_360_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7132);
    acc = helper_360_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7133);
    acc = helper_360_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7134);
    acc = helper_360_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7135);
    acc = helper_360_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7136);
    acc = helper_360_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7137);
    acc = helper_360_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7138);
    acc = helper_360_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7139);
    acc = helper_360_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7140);
    acc = helper_360_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7141);
    acc = helper_360_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7142);
    acc = helper_360_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7143);
    acc = helper_360_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7144);
    acc = helper_360_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7145);
    acc = helper_360_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7146);
    acc = helper_360_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7147);
    acc = helper_360_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7148);
    acc = helper_360_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7149);
    acc = helper_360_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7150);
    acc = helper_360_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7151);
    acc = helper_360_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7152);
    acc = helper_360_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7153);
    acc = helper_360_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7154);
    acc = helper_360_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7155);
    acc
}

pub fn helper_360_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(360);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11160)
}

pub fn helper_360_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(361);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11161)
}

pub fn helper_360_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(362);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11162)
}

pub fn helper_360_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(363);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11163)
}

pub fn helper_360_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(364);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11164)
}

pub fn helper_360_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(365);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11165)
}

pub fn helper_360_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(366);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11166)
}

pub fn helper_360_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(367);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11167)
}

pub fn helper_360_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(368);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11168)
}

pub fn helper_360_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(369);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11169)
}

pub fn helper_360_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(370);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11170)
}

pub fn helper_360_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(371);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11171)
}

pub fn helper_360_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(372);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11172)
}

pub fn helper_360_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(373);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11173)
}

pub fn helper_360_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(374);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11174)
}

pub fn helper_360_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(375);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11175)
}

pub fn helper_360_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(376);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11176)
}

pub fn helper_360_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(377);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11177)
}

pub fn helper_360_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(378);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11178)
}

pub fn helper_360_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(379);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11179)
}

pub fn helper_360_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(380);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11180)
}

pub fn helper_360_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(381);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11181)
}

pub fn helper_360_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(382);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11182)
}

pub fn helper_360_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(383);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11183)
}

pub fn helper_360_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(384);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11184)
}

pub fn helper_360_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(385);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11185)
}

pub fn helper_360_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(386);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11186)
}

pub fn helper_360_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(387);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11187)
}

pub fn helper_360_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(388);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11188)
}

pub fn helper_360_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(389);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11189)
}

pub fn helper_360_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(390);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11190)
}

pub fn helper_360_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(391);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11191)
}

pub fn helper_360_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(392);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11192)
}

pub fn helper_360_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(393);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11193)
}

pub fn helper_360_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(394);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11194)
}

pub fn helper_360_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(395);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11195)
}
