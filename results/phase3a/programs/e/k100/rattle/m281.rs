pub fn mix_281(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(298);
    acc = helper_281_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5777);
    acc = helper_281_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5778);
    acc = helper_281_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5779);
    acc = helper_281_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5780);
    acc = helper_281_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5781);
    acc = helper_281_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5782);
    acc = helper_281_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5783);
    acc = helper_281_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5784);
    acc = helper_281_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5785);
    acc = helper_281_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5786);
    acc = helper_281_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5787);
    acc = helper_281_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5788);
    acc = helper_281_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5789);
    acc = helper_281_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5790);
    acc = helper_281_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5791);
    acc = helper_281_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5792);
    acc = helper_281_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5793);
    acc = helper_281_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5794);
    acc = helper_281_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5795);
    acc = helper_281_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5796);
    acc = helper_281_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5797);
    acc = helper_281_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5798);
    acc = helper_281_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5799);
    acc = helper_281_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5800);
    acc = helper_281_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5801);
    acc = helper_281_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5802);
    acc = helper_281_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5803);
    acc = helper_281_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5804);
    acc = helper_281_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5805);
    acc = helper_281_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5806);
    acc = helper_281_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5807);
    acc = helper_281_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5808);
    acc = helper_281_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5809);
    acc = helper_281_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5810);
    acc = helper_281_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5811);
    acc = helper_281_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5812);
    acc
}

pub fn helper_281_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(281);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8711)
}

pub fn helper_281_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(282);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8712)
}

pub fn helper_281_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(283);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8713)
}

pub fn helper_281_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(284);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8714)
}

pub fn helper_281_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(285);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8715)
}

pub fn helper_281_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(286);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8716)
}

pub fn helper_281_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(287);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8717)
}

pub fn helper_281_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(288);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8718)
}

pub fn helper_281_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(289);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8719)
}

pub fn helper_281_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(290);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8720)
}

pub fn helper_281_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(291);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8721)
}

pub fn helper_281_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(292);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8722)
}

pub fn helper_281_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(293);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8723)
}

pub fn helper_281_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(294);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8724)
}

pub fn helper_281_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(295);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8725)
}

pub fn helper_281_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(296);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8726)
}

pub fn helper_281_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(297);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8727)
}

pub fn helper_281_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(298);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8728)
}

pub fn helper_281_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(299);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8729)
}

pub fn helper_281_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(300);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8730)
}

pub fn helper_281_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(301);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8731)
}

pub fn helper_281_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(302);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8732)
}

pub fn helper_281_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(303);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8733)
}

pub fn helper_281_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(304);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8734)
}

pub fn helper_281_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(305);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8735)
}

pub fn helper_281_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(306);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8736)
}

pub fn helper_281_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(307);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8737)
}

pub fn helper_281_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(308);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8738)
}

pub fn helper_281_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(309);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8739)
}

pub fn helper_281_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(310);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8740)
}

pub fn helper_281_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(311);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8741)
}

pub fn helper_281_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(312);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8742)
}

pub fn helper_281_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(313);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8743)
}

pub fn helper_281_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(314);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8744)
}

pub fn helper_281_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(315);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8745)
}

pub fn helper_281_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(316);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8746)
}
