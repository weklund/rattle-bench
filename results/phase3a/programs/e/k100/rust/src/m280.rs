pub fn mix_280(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(297);
    acc = helper_280_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5760);
    acc = helper_280_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5761);
    acc = helper_280_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5762);
    acc = helper_280_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5763);
    acc = helper_280_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5764);
    acc = helper_280_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5765);
    acc = helper_280_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5766);
    acc = helper_280_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5767);
    acc = helper_280_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5768);
    acc = helper_280_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5769);
    acc = helper_280_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5770);
    acc = helper_280_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5771);
    acc = helper_280_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5772);
    acc = helper_280_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5773);
    acc = helper_280_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5774);
    acc = helper_280_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5775);
    acc = helper_280_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5776);
    acc = helper_280_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5777);
    acc = helper_280_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5778);
    acc = helper_280_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5779);
    acc = helper_280_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5780);
    acc = helper_280_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5781);
    acc = helper_280_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5782);
    acc = helper_280_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5783);
    acc = helper_280_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5784);
    acc = helper_280_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5785);
    acc = helper_280_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5786);
    acc = helper_280_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5787);
    acc = helper_280_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5788);
    acc = helper_280_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5789);
    acc = helper_280_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5790);
    acc = helper_280_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5791);
    acc = helper_280_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5792);
    acc = helper_280_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5793);
    acc = helper_280_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5794);
    acc = helper_280_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5795);
    acc
}

pub fn helper_280_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(280);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8680)
}

pub fn helper_280_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(281);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8681)
}

pub fn helper_280_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(282);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8682)
}

pub fn helper_280_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(283);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8683)
}

pub fn helper_280_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(284);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8684)
}

pub fn helper_280_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(285);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8685)
}

pub fn helper_280_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(286);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8686)
}

pub fn helper_280_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(287);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8687)
}

pub fn helper_280_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(288);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8688)
}

pub fn helper_280_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(289);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8689)
}

pub fn helper_280_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(290);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8690)
}

pub fn helper_280_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(291);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8691)
}

pub fn helper_280_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(292);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8692)
}

pub fn helper_280_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(293);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8693)
}

pub fn helper_280_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(294);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8694)
}

pub fn helper_280_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(295);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8695)
}

pub fn helper_280_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(296);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8696)
}

pub fn helper_280_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(297);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8697)
}

pub fn helper_280_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(298);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8698)
}

pub fn helper_280_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(299);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8699)
}

pub fn helper_280_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(300);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8700)
}

pub fn helper_280_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(301);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8701)
}

pub fn helper_280_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(302);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8702)
}

pub fn helper_280_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(303);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8703)
}

pub fn helper_280_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(304);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8704)
}

pub fn helper_280_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(305);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8705)
}

pub fn helper_280_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(306);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8706)
}

pub fn helper_280_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(307);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8707)
}

pub fn helper_280_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(308);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8708)
}

pub fn helper_280_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(309);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8709)
}

pub fn helper_280_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(310);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8710)
}

pub fn helper_280_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(311);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8711)
}

pub fn helper_280_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(312);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8712)
}

pub fn helper_280_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(313);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8713)
}

pub fn helper_280_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(314);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8714)
}

pub fn helper_280_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(315);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8715)
}
