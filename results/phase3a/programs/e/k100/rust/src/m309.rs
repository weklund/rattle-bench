pub fn mix_309(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(326);
    acc = helper_309_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6253);
    acc = helper_309_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6254);
    acc = helper_309_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6255);
    acc = helper_309_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6256);
    acc = helper_309_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6257);
    acc = helper_309_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6258);
    acc = helper_309_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6259);
    acc = helper_309_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6260);
    acc = helper_309_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6261);
    acc = helper_309_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6262);
    acc = helper_309_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6263);
    acc = helper_309_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6264);
    acc = helper_309_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6265);
    acc = helper_309_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6266);
    acc = helper_309_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6267);
    acc = helper_309_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6268);
    acc = helper_309_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6269);
    acc = helper_309_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6270);
    acc = helper_309_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6271);
    acc = helper_309_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6272);
    acc = helper_309_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6273);
    acc = helper_309_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6274);
    acc = helper_309_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6275);
    acc = helper_309_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6276);
    acc = helper_309_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6277);
    acc = helper_309_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6278);
    acc = helper_309_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6279);
    acc = helper_309_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6280);
    acc = helper_309_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6281);
    acc = helper_309_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6282);
    acc = helper_309_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6283);
    acc = helper_309_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6284);
    acc = helper_309_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6285);
    acc = helper_309_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6286);
    acc = helper_309_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6287);
    acc = helper_309_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6288);
    acc
}

pub fn helper_309_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(309);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9579)
}

pub fn helper_309_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(310);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9580)
}

pub fn helper_309_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(311);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9581)
}

pub fn helper_309_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(312);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9582)
}

pub fn helper_309_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(313);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9583)
}

pub fn helper_309_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(314);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9584)
}

pub fn helper_309_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(315);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9585)
}

pub fn helper_309_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(316);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9586)
}

pub fn helper_309_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(317);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9587)
}

pub fn helper_309_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(318);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9588)
}

pub fn helper_309_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(319);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9589)
}

pub fn helper_309_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(320);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9590)
}

pub fn helper_309_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(321);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9591)
}

pub fn helper_309_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(322);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9592)
}

pub fn helper_309_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(323);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9593)
}

pub fn helper_309_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(324);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9594)
}

pub fn helper_309_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(325);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9595)
}

pub fn helper_309_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(326);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9596)
}

pub fn helper_309_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(327);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9597)
}

pub fn helper_309_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(328);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9598)
}

pub fn helper_309_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(329);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9599)
}

pub fn helper_309_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(330);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9600)
}

pub fn helper_309_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(331);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9601)
}

pub fn helper_309_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(332);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9602)
}

pub fn helper_309_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(333);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9603)
}

pub fn helper_309_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(334);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9604)
}

pub fn helper_309_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(335);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9605)
}

pub fn helper_309_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(336);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9606)
}

pub fn helper_309_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(337);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9607)
}

pub fn helper_309_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(338);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9608)
}

pub fn helper_309_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(339);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9609)
}

pub fn helper_309_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(340);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9610)
}

pub fn helper_309_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(341);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9611)
}

pub fn helper_309_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(342);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9612)
}

pub fn helper_309_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(343);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9613)
}

pub fn helper_309_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(344);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9614)
}
