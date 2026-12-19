pub fn mix_313(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(330);
    acc = helper_313_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6321);
    acc = helper_313_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6322);
    acc = helper_313_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6323);
    acc = helper_313_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6324);
    acc = helper_313_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6325);
    acc = helper_313_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6326);
    acc = helper_313_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6327);
    acc = helper_313_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6328);
    acc = helper_313_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6329);
    acc = helper_313_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6330);
    acc = helper_313_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6331);
    acc = helper_313_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6332);
    acc = helper_313_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6333);
    acc = helper_313_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6334);
    acc = helper_313_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6335);
    acc = helper_313_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6336);
    acc = helper_313_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6337);
    acc = helper_313_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6338);
    acc = helper_313_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6339);
    acc = helper_313_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6340);
    acc = helper_313_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6341);
    acc = helper_313_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6342);
    acc = helper_313_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6343);
    acc = helper_313_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6344);
    acc = helper_313_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6345);
    acc = helper_313_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6346);
    acc = helper_313_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6347);
    acc = helper_313_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6348);
    acc = helper_313_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6349);
    acc = helper_313_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6350);
    acc = helper_313_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6351);
    acc = helper_313_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6352);
    acc = helper_313_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6353);
    acc = helper_313_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6354);
    acc = helper_313_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6355);
    acc = helper_313_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6356);
    acc
}

pub fn helper_313_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(313);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9703)
}

pub fn helper_313_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(314);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9704)
}

pub fn helper_313_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(315);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9705)
}

pub fn helper_313_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(316);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9706)
}

pub fn helper_313_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(317);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9707)
}

pub fn helper_313_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(318);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9708)
}

pub fn helper_313_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(319);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9709)
}

pub fn helper_313_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(320);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9710)
}

pub fn helper_313_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(321);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9711)
}

pub fn helper_313_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(322);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9712)
}

pub fn helper_313_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(323);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9713)
}

pub fn helper_313_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(324);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9714)
}

pub fn helper_313_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(325);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9715)
}

pub fn helper_313_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(326);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9716)
}

pub fn helper_313_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(327);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9717)
}

pub fn helper_313_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(328);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9718)
}

pub fn helper_313_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(329);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9719)
}

pub fn helper_313_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(330);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9720)
}

pub fn helper_313_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(331);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9721)
}

pub fn helper_313_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(332);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9722)
}

pub fn helper_313_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(333);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9723)
}

pub fn helper_313_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(334);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9724)
}

pub fn helper_313_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(335);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9725)
}

pub fn helper_313_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(336);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9726)
}

pub fn helper_313_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(337);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9727)
}

pub fn helper_313_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(338);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9728)
}

pub fn helper_313_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(339);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9729)
}

pub fn helper_313_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(340);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9730)
}

pub fn helper_313_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(341);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9731)
}

pub fn helper_313_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(342);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9732)
}

pub fn helper_313_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(343);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9733)
}

pub fn helper_313_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(344);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9734)
}

pub fn helper_313_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(345);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9735)
}

pub fn helper_313_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(346);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9736)
}

pub fn helper_313_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(347);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9737)
}

pub fn helper_313_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(348);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9738)
}
