pub fn mix_279(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(296);
    acc = helper_279_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5743);
    acc = helper_279_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5744);
    acc = helper_279_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5745);
    acc = helper_279_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5746);
    acc = helper_279_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5747);
    acc = helper_279_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5748);
    acc = helper_279_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5749);
    acc = helper_279_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5750);
    acc = helper_279_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5751);
    acc = helper_279_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5752);
    acc = helper_279_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5753);
    acc = helper_279_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5754);
    acc = helper_279_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5755);
    acc = helper_279_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5756);
    acc = helper_279_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5757);
    acc = helper_279_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5758);
    acc = helper_279_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5759);
    acc = helper_279_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5760);
    acc = helper_279_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5761);
    acc = helper_279_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5762);
    acc = helper_279_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5763);
    acc = helper_279_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5764);
    acc = helper_279_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5765);
    acc = helper_279_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5766);
    acc = helper_279_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5767);
    acc = helper_279_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5768);
    acc = helper_279_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5769);
    acc = helper_279_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5770);
    acc = helper_279_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5771);
    acc = helper_279_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5772);
    acc = helper_279_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5773);
    acc = helper_279_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5774);
    acc = helper_279_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5775);
    acc = helper_279_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5776);
    acc = helper_279_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5777);
    acc = helper_279_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5778);
    acc
}

pub fn helper_279_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(279);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8649)
}

pub fn helper_279_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(280);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8650)
}

pub fn helper_279_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(281);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8651)
}

pub fn helper_279_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(282);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8652)
}

pub fn helper_279_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(283);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8653)
}

pub fn helper_279_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(284);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8654)
}

pub fn helper_279_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(285);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8655)
}

pub fn helper_279_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(286);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8656)
}

pub fn helper_279_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(287);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8657)
}

pub fn helper_279_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(288);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8658)
}

pub fn helper_279_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(289);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8659)
}

pub fn helper_279_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(290);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8660)
}

pub fn helper_279_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(291);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8661)
}

pub fn helper_279_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(292);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8662)
}

pub fn helper_279_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(293);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8663)
}

pub fn helper_279_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(294);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8664)
}

pub fn helper_279_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(295);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8665)
}

pub fn helper_279_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(296);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8666)
}

pub fn helper_279_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(297);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8667)
}

pub fn helper_279_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(298);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8668)
}

pub fn helper_279_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(299);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8669)
}

pub fn helper_279_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(300);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8670)
}

pub fn helper_279_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(301);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8671)
}

pub fn helper_279_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(302);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8672)
}

pub fn helper_279_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(303);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8673)
}

pub fn helper_279_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(304);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8674)
}

pub fn helper_279_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(305);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8675)
}

pub fn helper_279_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(306);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8676)
}

pub fn helper_279_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(307);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8677)
}

pub fn helper_279_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(308);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8678)
}

pub fn helper_279_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(309);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8679)
}

pub fn helper_279_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(310);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8680)
}

pub fn helper_279_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(311);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8681)
}

pub fn helper_279_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(312);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8682)
}

pub fn helper_279_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(313);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8683)
}

pub fn helper_279_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(314);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8684)
}
