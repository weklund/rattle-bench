pub fn mix_272(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(289);
    acc = helper_272_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5624);
    acc = helper_272_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5625);
    acc = helper_272_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5626);
    acc = helper_272_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5627);
    acc = helper_272_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5628);
    acc = helper_272_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5629);
    acc = helper_272_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5630);
    acc = helper_272_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5631);
    acc = helper_272_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5632);
    acc = helper_272_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5633);
    acc = helper_272_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5634);
    acc = helper_272_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5635);
    acc = helper_272_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5636);
    acc = helper_272_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5637);
    acc = helper_272_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5638);
    acc = helper_272_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5639);
    acc = helper_272_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5640);
    acc = helper_272_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5641);
    acc = helper_272_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5642);
    acc = helper_272_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5643);
    acc = helper_272_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5644);
    acc = helper_272_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5645);
    acc = helper_272_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5646);
    acc = helper_272_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5647);
    acc = helper_272_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5648);
    acc = helper_272_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5649);
    acc = helper_272_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5650);
    acc = helper_272_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5651);
    acc = helper_272_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5652);
    acc = helper_272_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5653);
    acc = helper_272_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5654);
    acc = helper_272_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5655);
    acc = helper_272_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5656);
    acc = helper_272_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5657);
    acc = helper_272_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5658);
    acc = helper_272_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5659);
    acc
}

pub fn helper_272_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(272);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8432)
}

pub fn helper_272_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(273);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8433)
}

pub fn helper_272_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(274);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8434)
}

pub fn helper_272_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(275);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8435)
}

pub fn helper_272_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(276);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8436)
}

pub fn helper_272_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(277);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8437)
}

pub fn helper_272_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(278);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8438)
}

pub fn helper_272_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(279);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8439)
}

pub fn helper_272_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(280);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8440)
}

pub fn helper_272_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(281);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8441)
}

pub fn helper_272_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(282);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8442)
}

pub fn helper_272_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(283);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8443)
}

pub fn helper_272_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(284);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8444)
}

pub fn helper_272_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(285);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8445)
}

pub fn helper_272_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(286);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8446)
}

pub fn helper_272_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(287);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8447)
}

pub fn helper_272_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(288);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8448)
}

pub fn helper_272_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(289);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8449)
}

pub fn helper_272_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(290);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8450)
}

pub fn helper_272_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(291);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8451)
}

pub fn helper_272_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(292);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8452)
}

pub fn helper_272_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(293);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8453)
}

pub fn helper_272_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(294);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8454)
}

pub fn helper_272_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(295);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8455)
}

pub fn helper_272_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(296);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8456)
}

pub fn helper_272_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(297);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8457)
}

pub fn helper_272_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(298);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8458)
}

pub fn helper_272_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(299);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8459)
}

pub fn helper_272_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(300);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8460)
}

pub fn helper_272_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(301);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8461)
}

pub fn helper_272_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(302);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8462)
}

pub fn helper_272_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(303);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8463)
}

pub fn helper_272_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(304);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8464)
}

pub fn helper_272_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(305);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8465)
}

pub fn helper_272_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(306);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8466)
}

pub fn helper_272_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(307);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8467)
}
