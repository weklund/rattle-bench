pub fn mix_253(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(270);
    acc = helper_253_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5301);
    acc = helper_253_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5302);
    acc = helper_253_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5303);
    acc = helper_253_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5304);
    acc = helper_253_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5305);
    acc = helper_253_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5306);
    acc = helper_253_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5307);
    acc = helper_253_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5308);
    acc = helper_253_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5309);
    acc = helper_253_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5310);
    acc = helper_253_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5311);
    acc = helper_253_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5312);
    acc = helper_253_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5313);
    acc = helper_253_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5314);
    acc = helper_253_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5315);
    acc = helper_253_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5316);
    acc = helper_253_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5317);
    acc = helper_253_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5318);
    acc = helper_253_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5319);
    acc = helper_253_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5320);
    acc = helper_253_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5321);
    acc = helper_253_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5322);
    acc = helper_253_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5323);
    acc = helper_253_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5324);
    acc = helper_253_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5325);
    acc = helper_253_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5326);
    acc = helper_253_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5327);
    acc = helper_253_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5328);
    acc = helper_253_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5329);
    acc = helper_253_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5330);
    acc = helper_253_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5331);
    acc = helper_253_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5332);
    acc = helper_253_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5333);
    acc = helper_253_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5334);
    acc = helper_253_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5335);
    acc = helper_253_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5336);
    acc
}

pub fn helper_253_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(253);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7843)
}

pub fn helper_253_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(254);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7844)
}

pub fn helper_253_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(255);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7845)
}

pub fn helper_253_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(256);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7846)
}

pub fn helper_253_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(257);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7847)
}

pub fn helper_253_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(258);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7848)
}

pub fn helper_253_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(259);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7849)
}

pub fn helper_253_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(260);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7850)
}

pub fn helper_253_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(261);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7851)
}

pub fn helper_253_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(262);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7852)
}

pub fn helper_253_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(263);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7853)
}

pub fn helper_253_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(264);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7854)
}

pub fn helper_253_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(265);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7855)
}

pub fn helper_253_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(266);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7856)
}

pub fn helper_253_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(267);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7857)
}

pub fn helper_253_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(268);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7858)
}

pub fn helper_253_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(269);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7859)
}

pub fn helper_253_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(270);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7860)
}

pub fn helper_253_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(271);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7861)
}

pub fn helper_253_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(272);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7862)
}

pub fn helper_253_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(273);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7863)
}

pub fn helper_253_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(274);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7864)
}

pub fn helper_253_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(275);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7865)
}

pub fn helper_253_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(276);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7866)
}

pub fn helper_253_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(277);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7867)
}

pub fn helper_253_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(278);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7868)
}

pub fn helper_253_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(279);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7869)
}

pub fn helper_253_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(280);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7870)
}

pub fn helper_253_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(281);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7871)
}

pub fn helper_253_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(282);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7872)
}

pub fn helper_253_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(283);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7873)
}

pub fn helper_253_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(284);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7874)
}

pub fn helper_253_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(285);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7875)
}

pub fn helper_253_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(286);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7876)
}

pub fn helper_253_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(287);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7877)
}

pub fn helper_253_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(288);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7878)
}
