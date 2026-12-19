pub fn mix_310(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(327);
    acc = helper_310_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6270);
    acc = helper_310_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6271);
    acc = helper_310_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6272);
    acc = helper_310_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6273);
    acc = helper_310_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6274);
    acc = helper_310_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6275);
    acc = helper_310_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6276);
    acc = helper_310_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6277);
    acc = helper_310_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6278);
    acc = helper_310_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6279);
    acc = helper_310_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6280);
    acc = helper_310_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6281);
    acc = helper_310_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6282);
    acc = helper_310_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6283);
    acc = helper_310_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6284);
    acc = helper_310_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6285);
    acc = helper_310_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6286);
    acc = helper_310_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6287);
    acc = helper_310_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6288);
    acc = helper_310_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6289);
    acc = helper_310_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6290);
    acc = helper_310_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6291);
    acc = helper_310_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6292);
    acc = helper_310_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6293);
    acc = helper_310_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6294);
    acc = helper_310_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6295);
    acc = helper_310_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6296);
    acc = helper_310_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6297);
    acc = helper_310_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6298);
    acc = helper_310_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6299);
    acc = helper_310_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6300);
    acc = helper_310_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6301);
    acc = helper_310_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6302);
    acc = helper_310_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6303);
    acc = helper_310_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6304);
    acc = helper_310_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6305);
    acc
}

pub fn helper_310_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(310);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9610)
}

pub fn helper_310_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(311);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9611)
}

pub fn helper_310_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(312);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9612)
}

pub fn helper_310_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(313);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9613)
}

pub fn helper_310_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(314);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9614)
}

pub fn helper_310_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(315);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9615)
}

pub fn helper_310_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(316);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9616)
}

pub fn helper_310_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(317);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9617)
}

pub fn helper_310_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(318);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9618)
}

pub fn helper_310_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(319);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9619)
}

pub fn helper_310_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(320);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9620)
}

pub fn helper_310_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(321);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9621)
}

pub fn helper_310_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(322);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9622)
}

pub fn helper_310_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(323);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9623)
}

pub fn helper_310_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(324);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9624)
}

pub fn helper_310_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(325);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9625)
}

pub fn helper_310_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(326);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9626)
}

pub fn helper_310_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(327);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9627)
}

pub fn helper_310_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(328);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9628)
}

pub fn helper_310_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(329);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9629)
}

pub fn helper_310_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(330);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9630)
}

pub fn helper_310_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(331);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9631)
}

pub fn helper_310_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(332);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9632)
}

pub fn helper_310_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(333);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9633)
}

pub fn helper_310_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(334);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9634)
}

pub fn helper_310_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(335);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9635)
}

pub fn helper_310_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(336);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9636)
}

pub fn helper_310_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(337);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9637)
}

pub fn helper_310_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(338);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9638)
}

pub fn helper_310_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(339);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9639)
}

pub fn helper_310_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(340);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9640)
}

pub fn helper_310_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(341);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9641)
}

pub fn helper_310_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(342);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9642)
}

pub fn helper_310_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(343);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9643)
}

pub fn helper_310_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(344);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9644)
}

pub fn helper_310_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(345);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9645)
}
