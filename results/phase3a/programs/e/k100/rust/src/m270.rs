pub fn mix_270(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(287);
    acc = helper_270_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5590);
    acc = helper_270_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5591);
    acc = helper_270_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5592);
    acc = helper_270_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5593);
    acc = helper_270_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5594);
    acc = helper_270_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5595);
    acc = helper_270_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5596);
    acc = helper_270_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5597);
    acc = helper_270_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5598);
    acc = helper_270_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5599);
    acc = helper_270_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5600);
    acc = helper_270_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5601);
    acc = helper_270_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5602);
    acc = helper_270_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5603);
    acc = helper_270_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5604);
    acc = helper_270_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5605);
    acc = helper_270_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5606);
    acc = helper_270_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5607);
    acc = helper_270_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5608);
    acc = helper_270_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5609);
    acc = helper_270_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5610);
    acc = helper_270_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5611);
    acc = helper_270_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5612);
    acc = helper_270_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5613);
    acc = helper_270_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5614);
    acc = helper_270_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5615);
    acc = helper_270_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5616);
    acc = helper_270_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5617);
    acc = helper_270_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5618);
    acc = helper_270_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5619);
    acc = helper_270_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5620);
    acc = helper_270_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5621);
    acc = helper_270_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5622);
    acc = helper_270_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5623);
    acc = helper_270_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5624);
    acc = helper_270_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5625);
    acc
}

pub fn helper_270_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(270);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8370)
}

pub fn helper_270_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(271);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8371)
}

pub fn helper_270_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(272);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8372)
}

pub fn helper_270_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(273);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8373)
}

pub fn helper_270_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(274);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8374)
}

pub fn helper_270_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(275);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8375)
}

pub fn helper_270_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(276);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8376)
}

pub fn helper_270_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(277);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8377)
}

pub fn helper_270_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(278);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8378)
}

pub fn helper_270_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(279);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8379)
}

pub fn helper_270_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(280);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8380)
}

pub fn helper_270_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(281);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8381)
}

pub fn helper_270_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(282);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8382)
}

pub fn helper_270_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(283);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8383)
}

pub fn helper_270_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(284);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8384)
}

pub fn helper_270_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(285);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8385)
}

pub fn helper_270_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(286);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8386)
}

pub fn helper_270_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(287);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8387)
}

pub fn helper_270_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(288);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8388)
}

pub fn helper_270_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(289);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8389)
}

pub fn helper_270_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(290);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8390)
}

pub fn helper_270_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(291);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8391)
}

pub fn helper_270_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(292);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8392)
}

pub fn helper_270_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(293);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8393)
}

pub fn helper_270_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(294);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8394)
}

pub fn helper_270_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(295);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8395)
}

pub fn helper_270_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(296);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8396)
}

pub fn helper_270_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(297);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8397)
}

pub fn helper_270_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(298);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8398)
}

pub fn helper_270_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(299);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8399)
}

pub fn helper_270_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(300);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8400)
}

pub fn helper_270_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(301);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8401)
}

pub fn helper_270_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(302);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8402)
}

pub fn helper_270_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(303);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8403)
}

pub fn helper_270_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(304);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8404)
}

pub fn helper_270_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(305);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8405)
}
