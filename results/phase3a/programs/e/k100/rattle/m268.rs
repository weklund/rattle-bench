pub fn mix_268(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(285);
    acc = helper_268_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5556);
    acc = helper_268_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5557);
    acc = helper_268_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5558);
    acc = helper_268_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5559);
    acc = helper_268_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5560);
    acc = helper_268_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5561);
    acc = helper_268_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5562);
    acc = helper_268_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5563);
    acc = helper_268_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5564);
    acc = helper_268_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5565);
    acc = helper_268_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5566);
    acc = helper_268_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5567);
    acc = helper_268_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5568);
    acc = helper_268_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5569);
    acc = helper_268_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5570);
    acc = helper_268_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5571);
    acc = helper_268_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5572);
    acc = helper_268_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5573);
    acc = helper_268_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5574);
    acc = helper_268_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5575);
    acc = helper_268_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5576);
    acc = helper_268_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5577);
    acc = helper_268_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5578);
    acc = helper_268_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5579);
    acc = helper_268_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5580);
    acc = helper_268_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5581);
    acc = helper_268_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5582);
    acc = helper_268_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5583);
    acc = helper_268_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5584);
    acc = helper_268_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5585);
    acc = helper_268_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5586);
    acc = helper_268_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5587);
    acc = helper_268_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5588);
    acc = helper_268_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5589);
    acc = helper_268_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5590);
    acc = helper_268_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5591);
    acc
}

pub fn helper_268_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(268);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8308)
}

pub fn helper_268_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(269);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8309)
}

pub fn helper_268_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(270);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8310)
}

pub fn helper_268_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(271);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8311)
}

pub fn helper_268_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(272);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8312)
}

pub fn helper_268_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(273);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8313)
}

pub fn helper_268_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(274);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8314)
}

pub fn helper_268_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(275);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8315)
}

pub fn helper_268_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(276);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8316)
}

pub fn helper_268_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(277);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8317)
}

pub fn helper_268_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(278);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8318)
}

pub fn helper_268_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(279);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8319)
}

pub fn helper_268_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(280);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8320)
}

pub fn helper_268_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(281);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8321)
}

pub fn helper_268_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(282);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8322)
}

pub fn helper_268_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(283);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8323)
}

pub fn helper_268_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(284);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8324)
}

pub fn helper_268_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(285);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8325)
}

pub fn helper_268_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(286);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8326)
}

pub fn helper_268_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(287);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8327)
}

pub fn helper_268_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(288);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8328)
}

pub fn helper_268_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(289);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8329)
}

pub fn helper_268_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(290);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8330)
}

pub fn helper_268_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(291);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8331)
}

pub fn helper_268_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(292);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8332)
}

pub fn helper_268_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(293);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8333)
}

pub fn helper_268_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(294);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8334)
}

pub fn helper_268_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(295);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8335)
}

pub fn helper_268_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(296);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8336)
}

pub fn helper_268_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(297);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8337)
}

pub fn helper_268_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(298);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8338)
}

pub fn helper_268_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(299);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8339)
}

pub fn helper_268_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(300);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8340)
}

pub fn helper_268_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(301);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8341)
}

pub fn helper_268_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(302);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8342)
}

pub fn helper_268_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(303);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8343)
}
