pub fn mix_285(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(302);
    acc = helper_285_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5845);
    acc = helper_285_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5846);
    acc = helper_285_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5847);
    acc = helper_285_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5848);
    acc = helper_285_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5849);
    acc = helper_285_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5850);
    acc = helper_285_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5851);
    acc = helper_285_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5852);
    acc = helper_285_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5853);
    acc = helper_285_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5854);
    acc = helper_285_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5855);
    acc = helper_285_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5856);
    acc = helper_285_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5857);
    acc = helper_285_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5858);
    acc = helper_285_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5859);
    acc = helper_285_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5860);
    acc = helper_285_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5861);
    acc = helper_285_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5862);
    acc = helper_285_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5863);
    acc = helper_285_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5864);
    acc = helper_285_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5865);
    acc = helper_285_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5866);
    acc = helper_285_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5867);
    acc = helper_285_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5868);
    acc = helper_285_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5869);
    acc = helper_285_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5870);
    acc = helper_285_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5871);
    acc = helper_285_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5872);
    acc = helper_285_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5873);
    acc = helper_285_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5874);
    acc = helper_285_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5875);
    acc = helper_285_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5876);
    acc = helper_285_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5877);
    acc = helper_285_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5878);
    acc = helper_285_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5879);
    acc = helper_285_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5880);
    acc
}

pub fn helper_285_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(285);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8835)
}

pub fn helper_285_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(286);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8836)
}

pub fn helper_285_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(287);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8837)
}

pub fn helper_285_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(288);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8838)
}

pub fn helper_285_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(289);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8839)
}

pub fn helper_285_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(290);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8840)
}

pub fn helper_285_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(291);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8841)
}

pub fn helper_285_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(292);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8842)
}

pub fn helper_285_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(293);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8843)
}

pub fn helper_285_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(294);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8844)
}

pub fn helper_285_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(295);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8845)
}

pub fn helper_285_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(296);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8846)
}

pub fn helper_285_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(297);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8847)
}

pub fn helper_285_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(298);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8848)
}

pub fn helper_285_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(299);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8849)
}

pub fn helper_285_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(300);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8850)
}

pub fn helper_285_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(301);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8851)
}

pub fn helper_285_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(302);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8852)
}

pub fn helper_285_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(303);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8853)
}

pub fn helper_285_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(304);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8854)
}

pub fn helper_285_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(305);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8855)
}

pub fn helper_285_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(306);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8856)
}

pub fn helper_285_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(307);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8857)
}

pub fn helper_285_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(308);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8858)
}

pub fn helper_285_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(309);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8859)
}

pub fn helper_285_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(310);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8860)
}

pub fn helper_285_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(311);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8861)
}

pub fn helper_285_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(312);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8862)
}

pub fn helper_285_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(313);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8863)
}

pub fn helper_285_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(314);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8864)
}

pub fn helper_285_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(315);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8865)
}

pub fn helper_285_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(316);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8866)
}

pub fn helper_285_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(317);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8867)
}

pub fn helper_285_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(318);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8868)
}

pub fn helper_285_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(319);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8869)
}

pub fn helper_285_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(320);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8870)
}
