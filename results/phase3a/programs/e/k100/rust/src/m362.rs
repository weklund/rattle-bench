pub fn mix_362(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(379);
    acc = helper_362_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7154);
    acc = helper_362_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7155);
    acc = helper_362_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7156);
    acc = helper_362_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7157);
    acc = helper_362_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7158);
    acc = helper_362_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7159);
    acc = helper_362_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7160);
    acc = helper_362_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7161);
    acc = helper_362_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7162);
    acc = helper_362_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7163);
    acc = helper_362_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7164);
    acc = helper_362_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7165);
    acc = helper_362_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7166);
    acc = helper_362_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7167);
    acc = helper_362_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7168);
    acc = helper_362_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7169);
    acc = helper_362_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7170);
    acc = helper_362_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7171);
    acc = helper_362_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7172);
    acc = helper_362_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7173);
    acc = helper_362_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7174);
    acc = helper_362_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7175);
    acc = helper_362_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7176);
    acc = helper_362_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7177);
    acc = helper_362_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7178);
    acc = helper_362_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7179);
    acc = helper_362_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7180);
    acc = helper_362_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7181);
    acc = helper_362_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7182);
    acc = helper_362_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7183);
    acc = helper_362_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7184);
    acc = helper_362_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7185);
    acc = helper_362_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7186);
    acc = helper_362_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7187);
    acc = helper_362_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7188);
    acc = helper_362_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7189);
    acc
}

pub fn helper_362_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(362);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11222)
}

pub fn helper_362_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(363);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11223)
}

pub fn helper_362_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(364);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11224)
}

pub fn helper_362_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(365);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11225)
}

pub fn helper_362_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(366);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11226)
}

pub fn helper_362_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(367);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11227)
}

pub fn helper_362_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(368);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11228)
}

pub fn helper_362_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(369);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11229)
}

pub fn helper_362_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(370);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11230)
}

pub fn helper_362_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(371);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11231)
}

pub fn helper_362_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(372);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11232)
}

pub fn helper_362_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(373);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11233)
}

pub fn helper_362_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(374);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11234)
}

pub fn helper_362_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(375);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11235)
}

pub fn helper_362_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(376);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11236)
}

pub fn helper_362_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(377);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11237)
}

pub fn helper_362_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(378);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11238)
}

pub fn helper_362_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(379);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11239)
}

pub fn helper_362_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(380);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11240)
}

pub fn helper_362_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(381);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11241)
}

pub fn helper_362_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(382);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11242)
}

pub fn helper_362_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(383);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11243)
}

pub fn helper_362_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(384);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11244)
}

pub fn helper_362_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(385);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11245)
}

pub fn helper_362_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(386);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11246)
}

pub fn helper_362_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(387);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11247)
}

pub fn helper_362_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(388);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11248)
}

pub fn helper_362_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(389);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11249)
}

pub fn helper_362_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(390);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11250)
}

pub fn helper_362_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(391);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11251)
}

pub fn helper_362_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(392);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11252)
}

pub fn helper_362_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(393);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11253)
}

pub fn helper_362_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(394);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11254)
}

pub fn helper_362_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(395);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11255)
}

pub fn helper_362_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(396);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11256)
}

pub fn helper_362_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(397);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11257)
}
