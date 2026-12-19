pub fn mix_273(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(290);
    acc = helper_273_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5641);
    acc = helper_273_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5642);
    acc = helper_273_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5643);
    acc = helper_273_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5644);
    acc = helper_273_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5645);
    acc = helper_273_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5646);
    acc = helper_273_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5647);
    acc = helper_273_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5648);
    acc = helper_273_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5649);
    acc = helper_273_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5650);
    acc = helper_273_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5651);
    acc = helper_273_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5652);
    acc = helper_273_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5653);
    acc = helper_273_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5654);
    acc = helper_273_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5655);
    acc = helper_273_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5656);
    acc = helper_273_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5657);
    acc = helper_273_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5658);
    acc = helper_273_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5659);
    acc = helper_273_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5660);
    acc = helper_273_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5661);
    acc = helper_273_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5662);
    acc = helper_273_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5663);
    acc = helper_273_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5664);
    acc = helper_273_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5665);
    acc = helper_273_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5666);
    acc = helper_273_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5667);
    acc = helper_273_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5668);
    acc = helper_273_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5669);
    acc = helper_273_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5670);
    acc = helper_273_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5671);
    acc = helper_273_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5672);
    acc = helper_273_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5673);
    acc = helper_273_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5674);
    acc = helper_273_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5675);
    acc = helper_273_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5676);
    acc
}

pub fn helper_273_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(273);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8463)
}

pub fn helper_273_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(274);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8464)
}

pub fn helper_273_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(275);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8465)
}

pub fn helper_273_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(276);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8466)
}

pub fn helper_273_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(277);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8467)
}

pub fn helper_273_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(278);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8468)
}

pub fn helper_273_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(279);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8469)
}

pub fn helper_273_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(280);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8470)
}

pub fn helper_273_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(281);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8471)
}

pub fn helper_273_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(282);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8472)
}

pub fn helper_273_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(283);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8473)
}

pub fn helper_273_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(284);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8474)
}

pub fn helper_273_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(285);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8475)
}

pub fn helper_273_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(286);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8476)
}

pub fn helper_273_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(287);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8477)
}

pub fn helper_273_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(288);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8478)
}

pub fn helper_273_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(289);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8479)
}

pub fn helper_273_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(290);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8480)
}

pub fn helper_273_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(291);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8481)
}

pub fn helper_273_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(292);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8482)
}

pub fn helper_273_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(293);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8483)
}

pub fn helper_273_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(294);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8484)
}

pub fn helper_273_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(295);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8485)
}

pub fn helper_273_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(296);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8486)
}

pub fn helper_273_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(297);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8487)
}

pub fn helper_273_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(298);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8488)
}

pub fn helper_273_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(299);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8489)
}

pub fn helper_273_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(300);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8490)
}

pub fn helper_273_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(301);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8491)
}

pub fn helper_273_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(302);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8492)
}

pub fn helper_273_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(303);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8493)
}

pub fn helper_273_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(304);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8494)
}

pub fn helper_273_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(305);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8495)
}

pub fn helper_273_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(306);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8496)
}

pub fn helper_273_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(307);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8497)
}

pub fn helper_273_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(308);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8498)
}
