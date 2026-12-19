pub fn mix_276(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(293);
    acc = helper_276_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5692);
    acc = helper_276_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5693);
    acc = helper_276_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5694);
    acc = helper_276_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5695);
    acc = helper_276_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5696);
    acc = helper_276_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5697);
    acc = helper_276_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5698);
    acc = helper_276_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5699);
    acc = helper_276_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5700);
    acc = helper_276_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5701);
    acc = helper_276_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5702);
    acc = helper_276_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5703);
    acc = helper_276_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5704);
    acc = helper_276_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5705);
    acc = helper_276_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5706);
    acc = helper_276_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5707);
    acc = helper_276_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5708);
    acc = helper_276_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5709);
    acc = helper_276_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5710);
    acc = helper_276_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5711);
    acc = helper_276_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5712);
    acc = helper_276_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5713);
    acc = helper_276_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5714);
    acc = helper_276_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5715);
    acc = helper_276_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5716);
    acc = helper_276_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5717);
    acc = helper_276_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5718);
    acc = helper_276_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5719);
    acc = helper_276_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5720);
    acc = helper_276_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5721);
    acc = helper_276_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5722);
    acc = helper_276_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5723);
    acc = helper_276_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5724);
    acc = helper_276_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5725);
    acc = helper_276_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5726);
    acc = helper_276_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5727);
    acc
}

pub fn helper_276_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(276);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8556)
}

pub fn helper_276_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(277);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8557)
}

pub fn helper_276_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(278);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8558)
}

pub fn helper_276_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(279);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8559)
}

pub fn helper_276_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(280);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8560)
}

pub fn helper_276_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(281);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8561)
}

pub fn helper_276_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(282);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8562)
}

pub fn helper_276_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(283);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8563)
}

pub fn helper_276_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(284);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8564)
}

pub fn helper_276_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(285);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8565)
}

pub fn helper_276_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(286);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8566)
}

pub fn helper_276_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(287);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8567)
}

pub fn helper_276_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(288);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8568)
}

pub fn helper_276_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(289);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8569)
}

pub fn helper_276_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(290);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8570)
}

pub fn helper_276_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(291);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8571)
}

pub fn helper_276_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(292);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8572)
}

pub fn helper_276_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(293);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8573)
}

pub fn helper_276_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(294);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8574)
}

pub fn helper_276_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(295);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8575)
}

pub fn helper_276_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(296);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8576)
}

pub fn helper_276_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(297);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8577)
}

pub fn helper_276_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(298);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8578)
}

pub fn helper_276_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(299);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8579)
}

pub fn helper_276_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(300);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8580)
}

pub fn helper_276_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(301);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8581)
}

pub fn helper_276_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(302);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8582)
}

pub fn helper_276_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(303);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8583)
}

pub fn helper_276_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(304);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8584)
}

pub fn helper_276_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(305);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8585)
}

pub fn helper_276_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(306);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8586)
}

pub fn helper_276_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(307);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8587)
}

pub fn helper_276_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(308);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8588)
}

pub fn helper_276_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(309);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8589)
}

pub fn helper_276_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(310);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8590)
}

pub fn helper_276_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(311);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8591)
}
