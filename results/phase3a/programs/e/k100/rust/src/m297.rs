pub fn mix_297(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(314);
    acc = helper_297_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6049);
    acc = helper_297_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6050);
    acc = helper_297_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6051);
    acc = helper_297_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6052);
    acc = helper_297_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6053);
    acc = helper_297_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6054);
    acc = helper_297_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6055);
    acc = helper_297_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6056);
    acc = helper_297_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6057);
    acc = helper_297_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6058);
    acc = helper_297_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6059);
    acc = helper_297_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6060);
    acc = helper_297_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6061);
    acc = helper_297_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6062);
    acc = helper_297_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6063);
    acc = helper_297_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6064);
    acc = helper_297_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6065);
    acc = helper_297_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6066);
    acc = helper_297_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6067);
    acc = helper_297_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6068);
    acc = helper_297_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6069);
    acc = helper_297_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6070);
    acc = helper_297_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6071);
    acc = helper_297_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6072);
    acc = helper_297_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6073);
    acc = helper_297_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6074);
    acc = helper_297_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6075);
    acc = helper_297_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6076);
    acc = helper_297_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6077);
    acc = helper_297_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6078);
    acc = helper_297_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6079);
    acc = helper_297_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6080);
    acc = helper_297_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6081);
    acc = helper_297_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6082);
    acc = helper_297_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6083);
    acc = helper_297_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6084);
    acc
}

pub fn helper_297_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(297);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9207)
}

pub fn helper_297_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(298);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9208)
}

pub fn helper_297_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(299);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9209)
}

pub fn helper_297_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(300);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9210)
}

pub fn helper_297_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(301);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9211)
}

pub fn helper_297_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(302);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9212)
}

pub fn helper_297_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(303);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9213)
}

pub fn helper_297_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(304);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9214)
}

pub fn helper_297_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(305);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9215)
}

pub fn helper_297_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(306);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9216)
}

pub fn helper_297_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(307);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9217)
}

pub fn helper_297_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(308);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9218)
}

pub fn helper_297_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(309);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9219)
}

pub fn helper_297_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(310);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9220)
}

pub fn helper_297_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(311);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9221)
}

pub fn helper_297_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(312);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9222)
}

pub fn helper_297_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(313);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9223)
}

pub fn helper_297_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(314);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9224)
}

pub fn helper_297_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(315);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9225)
}

pub fn helper_297_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(316);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9226)
}

pub fn helper_297_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(317);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9227)
}

pub fn helper_297_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(318);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9228)
}

pub fn helper_297_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(319);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9229)
}

pub fn helper_297_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(320);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9230)
}

pub fn helper_297_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(321);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9231)
}

pub fn helper_297_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(322);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9232)
}

pub fn helper_297_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(323);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9233)
}

pub fn helper_297_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(324);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9234)
}

pub fn helper_297_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(325);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9235)
}

pub fn helper_297_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(326);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9236)
}

pub fn helper_297_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(327);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9237)
}

pub fn helper_297_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(328);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9238)
}

pub fn helper_297_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(329);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9239)
}

pub fn helper_297_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(330);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9240)
}

pub fn helper_297_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(331);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9241)
}

pub fn helper_297_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(332);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9242)
}
