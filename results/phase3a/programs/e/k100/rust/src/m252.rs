pub fn mix_252(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(269);
    acc = helper_252_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5284);
    acc = helper_252_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5285);
    acc = helper_252_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5286);
    acc = helper_252_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5287);
    acc = helper_252_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5288);
    acc = helper_252_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5289);
    acc = helper_252_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5290);
    acc = helper_252_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5291);
    acc = helper_252_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5292);
    acc = helper_252_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5293);
    acc = helper_252_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5294);
    acc = helper_252_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5295);
    acc = helper_252_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5296);
    acc = helper_252_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5297);
    acc = helper_252_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5298);
    acc = helper_252_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5299);
    acc = helper_252_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5300);
    acc = helper_252_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5301);
    acc = helper_252_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5302);
    acc = helper_252_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5303);
    acc = helper_252_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5304);
    acc = helper_252_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5305);
    acc = helper_252_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5306);
    acc = helper_252_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5307);
    acc = helper_252_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5308);
    acc = helper_252_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5309);
    acc = helper_252_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5310);
    acc = helper_252_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5311);
    acc = helper_252_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5312);
    acc = helper_252_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5313);
    acc = helper_252_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5314);
    acc = helper_252_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5315);
    acc = helper_252_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5316);
    acc = helper_252_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5317);
    acc = helper_252_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5318);
    acc = helper_252_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5319);
    acc
}

pub fn helper_252_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(252);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7812)
}

pub fn helper_252_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(253);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7813)
}

pub fn helper_252_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(254);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7814)
}

pub fn helper_252_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(255);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7815)
}

pub fn helper_252_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(256);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7816)
}

pub fn helper_252_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(257);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7817)
}

pub fn helper_252_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(258);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7818)
}

pub fn helper_252_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(259);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7819)
}

pub fn helper_252_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(260);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7820)
}

pub fn helper_252_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(261);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7821)
}

pub fn helper_252_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(262);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7822)
}

pub fn helper_252_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(263);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7823)
}

pub fn helper_252_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(264);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7824)
}

pub fn helper_252_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(265);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7825)
}

pub fn helper_252_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(266);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7826)
}

pub fn helper_252_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(267);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7827)
}

pub fn helper_252_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(268);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7828)
}

pub fn helper_252_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(269);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7829)
}

pub fn helper_252_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(270);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7830)
}

pub fn helper_252_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(271);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7831)
}

pub fn helper_252_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(272);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7832)
}

pub fn helper_252_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(273);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7833)
}

pub fn helper_252_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(274);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7834)
}

pub fn helper_252_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(275);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7835)
}

pub fn helper_252_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(276);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7836)
}

pub fn helper_252_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(277);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7837)
}

pub fn helper_252_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(278);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7838)
}

pub fn helper_252_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(279);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7839)
}

pub fn helper_252_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(280);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7840)
}

pub fn helper_252_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(281);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7841)
}

pub fn helper_252_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(282);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7842)
}

pub fn helper_252_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(283);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7843)
}

pub fn helper_252_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(284);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7844)
}

pub fn helper_252_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(285);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7845)
}

pub fn helper_252_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(286);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7846)
}

pub fn helper_252_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(287);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7847)
}
