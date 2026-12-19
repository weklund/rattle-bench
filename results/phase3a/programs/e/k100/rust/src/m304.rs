pub fn mix_304(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(321);
    acc = helper_304_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6168);
    acc = helper_304_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6169);
    acc = helper_304_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6170);
    acc = helper_304_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6171);
    acc = helper_304_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6172);
    acc = helper_304_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6173);
    acc = helper_304_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6174);
    acc = helper_304_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6175);
    acc = helper_304_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6176);
    acc = helper_304_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6177);
    acc = helper_304_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6178);
    acc = helper_304_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6179);
    acc = helper_304_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6180);
    acc = helper_304_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6181);
    acc = helper_304_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6182);
    acc = helper_304_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6183);
    acc = helper_304_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6184);
    acc = helper_304_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6185);
    acc = helper_304_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6186);
    acc = helper_304_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6187);
    acc = helper_304_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6188);
    acc = helper_304_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6189);
    acc = helper_304_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6190);
    acc = helper_304_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6191);
    acc = helper_304_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6192);
    acc = helper_304_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6193);
    acc = helper_304_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6194);
    acc = helper_304_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6195);
    acc = helper_304_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6196);
    acc = helper_304_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6197);
    acc = helper_304_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6198);
    acc = helper_304_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6199);
    acc = helper_304_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6200);
    acc = helper_304_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6201);
    acc = helper_304_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6202);
    acc = helper_304_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6203);
    acc
}

pub fn helper_304_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(304);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9424)
}

pub fn helper_304_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(305);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9425)
}

pub fn helper_304_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(306);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9426)
}

pub fn helper_304_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(307);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9427)
}

pub fn helper_304_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(308);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9428)
}

pub fn helper_304_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(309);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9429)
}

pub fn helper_304_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(310);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9430)
}

pub fn helper_304_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(311);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9431)
}

pub fn helper_304_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(312);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9432)
}

pub fn helper_304_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(313);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9433)
}

pub fn helper_304_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(314);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9434)
}

pub fn helper_304_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(315);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9435)
}

pub fn helper_304_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(316);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9436)
}

pub fn helper_304_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(317);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9437)
}

pub fn helper_304_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(318);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9438)
}

pub fn helper_304_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(319);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9439)
}

pub fn helper_304_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(320);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9440)
}

pub fn helper_304_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(321);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9441)
}

pub fn helper_304_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(322);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9442)
}

pub fn helper_304_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(323);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9443)
}

pub fn helper_304_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(324);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9444)
}

pub fn helper_304_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(325);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9445)
}

pub fn helper_304_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(326);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9446)
}

pub fn helper_304_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(327);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9447)
}

pub fn helper_304_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(328);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9448)
}

pub fn helper_304_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(329);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9449)
}

pub fn helper_304_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(330);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9450)
}

pub fn helper_304_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(331);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9451)
}

pub fn helper_304_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(332);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9452)
}

pub fn helper_304_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(333);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9453)
}

pub fn helper_304_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(334);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9454)
}

pub fn helper_304_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(335);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9455)
}

pub fn helper_304_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(336);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9456)
}

pub fn helper_304_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(337);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9457)
}

pub fn helper_304_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(338);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9458)
}

pub fn helper_304_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(339);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9459)
}
