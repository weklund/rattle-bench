pub fn mix_284(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(301);
    acc = helper_284_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5828);
    acc = helper_284_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5829);
    acc = helper_284_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5830);
    acc = helper_284_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5831);
    acc = helper_284_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5832);
    acc = helper_284_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5833);
    acc = helper_284_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5834);
    acc = helper_284_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5835);
    acc = helper_284_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5836);
    acc = helper_284_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5837);
    acc = helper_284_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5838);
    acc = helper_284_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5839);
    acc = helper_284_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5840);
    acc = helper_284_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5841);
    acc = helper_284_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5842);
    acc = helper_284_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5843);
    acc = helper_284_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5844);
    acc = helper_284_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5845);
    acc = helper_284_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5846);
    acc = helper_284_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5847);
    acc = helper_284_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5848);
    acc = helper_284_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5849);
    acc = helper_284_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5850);
    acc = helper_284_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5851);
    acc = helper_284_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5852);
    acc = helper_284_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5853);
    acc = helper_284_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5854);
    acc = helper_284_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5855);
    acc = helper_284_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5856);
    acc = helper_284_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5857);
    acc = helper_284_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5858);
    acc = helper_284_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5859);
    acc = helper_284_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5860);
    acc = helper_284_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5861);
    acc = helper_284_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5862);
    acc = helper_284_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5863);
    acc
}

pub fn helper_284_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(284);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8804)
}

pub fn helper_284_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(285);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8805)
}

pub fn helper_284_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(286);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8806)
}

pub fn helper_284_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(287);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8807)
}

pub fn helper_284_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(288);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8808)
}

pub fn helper_284_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(289);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8809)
}

pub fn helper_284_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(290);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8810)
}

pub fn helper_284_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(291);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8811)
}

pub fn helper_284_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(292);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8812)
}

pub fn helper_284_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(293);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8813)
}

pub fn helper_284_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(294);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8814)
}

pub fn helper_284_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(295);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8815)
}

pub fn helper_284_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(296);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8816)
}

pub fn helper_284_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(297);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8817)
}

pub fn helper_284_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(298);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8818)
}

pub fn helper_284_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(299);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8819)
}

pub fn helper_284_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(300);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8820)
}

pub fn helper_284_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(301);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8821)
}

pub fn helper_284_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(302);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8822)
}

pub fn helper_284_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(303);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8823)
}

pub fn helper_284_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(304);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8824)
}

pub fn helper_284_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(305);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8825)
}

pub fn helper_284_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(306);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8826)
}

pub fn helper_284_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(307);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8827)
}

pub fn helper_284_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(308);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8828)
}

pub fn helper_284_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(309);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8829)
}

pub fn helper_284_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(310);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8830)
}

pub fn helper_284_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(311);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8831)
}

pub fn helper_284_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(312);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8832)
}

pub fn helper_284_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(313);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8833)
}

pub fn helper_284_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(314);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8834)
}

pub fn helper_284_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(315);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8835)
}

pub fn helper_284_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(316);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8836)
}

pub fn helper_284_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(317);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8837)
}

pub fn helper_284_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(318);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8838)
}

pub fn helper_284_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(319);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8839)
}
