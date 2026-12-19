pub fn mix_274(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(291);
    acc = helper_274_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5658);
    acc = helper_274_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5659);
    acc = helper_274_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5660);
    acc = helper_274_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5661);
    acc = helper_274_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5662);
    acc = helper_274_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5663);
    acc = helper_274_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5664);
    acc = helper_274_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5665);
    acc = helper_274_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5666);
    acc = helper_274_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5667);
    acc = helper_274_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5668);
    acc = helper_274_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5669);
    acc = helper_274_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5670);
    acc = helper_274_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5671);
    acc = helper_274_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5672);
    acc = helper_274_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5673);
    acc = helper_274_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5674);
    acc = helper_274_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5675);
    acc = helper_274_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5676);
    acc = helper_274_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5677);
    acc = helper_274_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5678);
    acc = helper_274_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5679);
    acc = helper_274_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5680);
    acc = helper_274_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5681);
    acc = helper_274_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5682);
    acc = helper_274_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5683);
    acc = helper_274_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5684);
    acc = helper_274_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5685);
    acc = helper_274_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5686);
    acc = helper_274_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5687);
    acc = helper_274_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5688);
    acc = helper_274_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5689);
    acc = helper_274_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5690);
    acc = helper_274_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5691);
    acc = helper_274_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5692);
    acc = helper_274_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5693);
    acc
}

pub fn helper_274_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(274);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8494)
}

pub fn helper_274_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(275);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8495)
}

pub fn helper_274_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(276);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8496)
}

pub fn helper_274_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(277);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8497)
}

pub fn helper_274_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(278);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8498)
}

pub fn helper_274_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(279);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8499)
}

pub fn helper_274_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(280);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8500)
}

pub fn helper_274_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(281);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8501)
}

pub fn helper_274_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(282);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8502)
}

pub fn helper_274_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(283);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8503)
}

pub fn helper_274_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(284);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8504)
}

pub fn helper_274_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(285);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8505)
}

pub fn helper_274_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(286);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8506)
}

pub fn helper_274_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(287);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8507)
}

pub fn helper_274_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(288);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8508)
}

pub fn helper_274_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(289);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8509)
}

pub fn helper_274_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(290);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8510)
}

pub fn helper_274_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(291);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8511)
}

pub fn helper_274_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(292);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8512)
}

pub fn helper_274_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(293);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8513)
}

pub fn helper_274_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(294);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8514)
}

pub fn helper_274_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(295);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8515)
}

pub fn helper_274_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(296);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8516)
}

pub fn helper_274_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(297);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8517)
}

pub fn helper_274_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(298);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8518)
}

pub fn helper_274_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(299);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8519)
}

pub fn helper_274_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(300);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8520)
}

pub fn helper_274_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(301);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8521)
}

pub fn helper_274_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(302);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8522)
}

pub fn helper_274_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(303);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8523)
}

pub fn helper_274_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(304);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8524)
}

pub fn helper_274_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(305);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8525)
}

pub fn helper_274_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(306);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8526)
}

pub fn helper_274_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(307);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8527)
}

pub fn helper_274_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(308);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8528)
}

pub fn helper_274_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(309);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8529)
}
