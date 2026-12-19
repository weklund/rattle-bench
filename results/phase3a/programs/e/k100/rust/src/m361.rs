pub fn mix_361(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(378);
    acc = helper_361_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7137);
    acc = helper_361_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7138);
    acc = helper_361_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7139);
    acc = helper_361_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7140);
    acc = helper_361_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7141);
    acc = helper_361_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7142);
    acc = helper_361_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7143);
    acc = helper_361_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7144);
    acc = helper_361_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7145);
    acc = helper_361_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7146);
    acc = helper_361_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7147);
    acc = helper_361_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7148);
    acc = helper_361_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7149);
    acc = helper_361_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7150);
    acc = helper_361_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7151);
    acc = helper_361_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7152);
    acc = helper_361_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7153);
    acc = helper_361_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7154);
    acc = helper_361_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7155);
    acc = helper_361_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7156);
    acc = helper_361_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7157);
    acc = helper_361_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7158);
    acc = helper_361_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7159);
    acc = helper_361_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7160);
    acc = helper_361_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7161);
    acc = helper_361_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7162);
    acc = helper_361_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7163);
    acc = helper_361_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7164);
    acc = helper_361_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7165);
    acc = helper_361_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7166);
    acc = helper_361_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7167);
    acc = helper_361_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7168);
    acc = helper_361_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7169);
    acc = helper_361_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7170);
    acc = helper_361_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7171);
    acc = helper_361_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7172);
    acc
}

pub fn helper_361_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(361);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11191)
}

pub fn helper_361_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(362);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11192)
}

pub fn helper_361_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(363);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11193)
}

pub fn helper_361_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(364);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11194)
}

pub fn helper_361_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(365);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11195)
}

pub fn helper_361_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(366);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11196)
}

pub fn helper_361_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(367);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11197)
}

pub fn helper_361_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(368);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11198)
}

pub fn helper_361_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(369);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11199)
}

pub fn helper_361_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(370);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11200)
}

pub fn helper_361_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(371);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11201)
}

pub fn helper_361_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(372);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11202)
}

pub fn helper_361_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(373);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11203)
}

pub fn helper_361_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(374);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11204)
}

pub fn helper_361_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(375);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11205)
}

pub fn helper_361_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(376);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11206)
}

pub fn helper_361_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(377);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11207)
}

pub fn helper_361_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(378);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11208)
}

pub fn helper_361_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(379);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11209)
}

pub fn helper_361_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(380);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11210)
}

pub fn helper_361_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(381);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11211)
}

pub fn helper_361_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(382);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11212)
}

pub fn helper_361_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(383);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11213)
}

pub fn helper_361_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(384);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11214)
}

pub fn helper_361_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(385);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11215)
}

pub fn helper_361_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(386);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11216)
}

pub fn helper_361_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(387);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11217)
}

pub fn helper_361_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(388);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11218)
}

pub fn helper_361_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(389);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11219)
}

pub fn helper_361_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(390);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11220)
}

pub fn helper_361_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(391);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11221)
}

pub fn helper_361_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(392);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11222)
}

pub fn helper_361_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(393);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11223)
}

pub fn helper_361_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(394);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11224)
}

pub fn helper_361_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(395);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11225)
}

pub fn helper_361_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(396);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11226)
}
