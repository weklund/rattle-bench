pub fn mix_251(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(268);
    acc = helper_251_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5267);
    acc = helper_251_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5268);
    acc = helper_251_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5269);
    acc = helper_251_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5270);
    acc = helper_251_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5271);
    acc = helper_251_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5272);
    acc = helper_251_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5273);
    acc = helper_251_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5274);
    acc = helper_251_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5275);
    acc = helper_251_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5276);
    acc = helper_251_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5277);
    acc = helper_251_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5278);
    acc = helper_251_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5279);
    acc = helper_251_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5280);
    acc = helper_251_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5281);
    acc = helper_251_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5282);
    acc = helper_251_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5283);
    acc = helper_251_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5284);
    acc = helper_251_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5285);
    acc = helper_251_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5286);
    acc = helper_251_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5287);
    acc = helper_251_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5288);
    acc = helper_251_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5289);
    acc = helper_251_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5290);
    acc = helper_251_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5291);
    acc = helper_251_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5292);
    acc = helper_251_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5293);
    acc = helper_251_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5294);
    acc = helper_251_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5295);
    acc = helper_251_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5296);
    acc = helper_251_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5297);
    acc = helper_251_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5298);
    acc = helper_251_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5299);
    acc = helper_251_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5300);
    acc = helper_251_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5301);
    acc = helper_251_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5302);
    acc
}

pub fn helper_251_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(251);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7781)
}

pub fn helper_251_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(252);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7782)
}

pub fn helper_251_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(253);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7783)
}

pub fn helper_251_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(254);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7784)
}

pub fn helper_251_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(255);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7785)
}

pub fn helper_251_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(256);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7786)
}

pub fn helper_251_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(257);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7787)
}

pub fn helper_251_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(258);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7788)
}

pub fn helper_251_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(259);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7789)
}

pub fn helper_251_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(260);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7790)
}

pub fn helper_251_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(261);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7791)
}

pub fn helper_251_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(262);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7792)
}

pub fn helper_251_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(263);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7793)
}

pub fn helper_251_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(264);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7794)
}

pub fn helper_251_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(265);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7795)
}

pub fn helper_251_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(266);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7796)
}

pub fn helper_251_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(267);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7797)
}

pub fn helper_251_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(268);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7798)
}

pub fn helper_251_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(269);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7799)
}

pub fn helper_251_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(270);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7800)
}

pub fn helper_251_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(271);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7801)
}

pub fn helper_251_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(272);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7802)
}

pub fn helper_251_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(273);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7803)
}

pub fn helper_251_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(274);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7804)
}

pub fn helper_251_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(275);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7805)
}

pub fn helper_251_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(276);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7806)
}

pub fn helper_251_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(277);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7807)
}

pub fn helper_251_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(278);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7808)
}

pub fn helper_251_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(279);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7809)
}

pub fn helper_251_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(280);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7810)
}

pub fn helper_251_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(281);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7811)
}

pub fn helper_251_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(282);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7812)
}

pub fn helper_251_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(283);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7813)
}

pub fn helper_251_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(284);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7814)
}

pub fn helper_251_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(285);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7815)
}

pub fn helper_251_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(286);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7816)
}
