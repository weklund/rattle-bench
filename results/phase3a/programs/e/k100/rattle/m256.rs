pub fn mix_256(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(273);
    acc = helper_256_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5352);
    acc = helper_256_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5353);
    acc = helper_256_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5354);
    acc = helper_256_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5355);
    acc = helper_256_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5356);
    acc = helper_256_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5357);
    acc = helper_256_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5358);
    acc = helper_256_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5359);
    acc = helper_256_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5360);
    acc = helper_256_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5361);
    acc = helper_256_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5362);
    acc = helper_256_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5363);
    acc = helper_256_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5364);
    acc = helper_256_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5365);
    acc = helper_256_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5366);
    acc = helper_256_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5367);
    acc = helper_256_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5368);
    acc = helper_256_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5369);
    acc = helper_256_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5370);
    acc = helper_256_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5371);
    acc = helper_256_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5372);
    acc = helper_256_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5373);
    acc = helper_256_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5374);
    acc = helper_256_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5375);
    acc = helper_256_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5376);
    acc = helper_256_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5377);
    acc = helper_256_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5378);
    acc = helper_256_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5379);
    acc = helper_256_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5380);
    acc = helper_256_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5381);
    acc = helper_256_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5382);
    acc = helper_256_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5383);
    acc = helper_256_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5384);
    acc = helper_256_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5385);
    acc = helper_256_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5386);
    acc = helper_256_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5387);
    acc
}

pub fn helper_256_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(256);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7936)
}

pub fn helper_256_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(257);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7937)
}

pub fn helper_256_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(258);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7938)
}

pub fn helper_256_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(259);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7939)
}

pub fn helper_256_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(260);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7940)
}

pub fn helper_256_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(261);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7941)
}

pub fn helper_256_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(262);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7942)
}

pub fn helper_256_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(263);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7943)
}

pub fn helper_256_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(264);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7944)
}

pub fn helper_256_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(265);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7945)
}

pub fn helper_256_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(266);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7946)
}

pub fn helper_256_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(267);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7947)
}

pub fn helper_256_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(268);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7948)
}

pub fn helper_256_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(269);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7949)
}

pub fn helper_256_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(270);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7950)
}

pub fn helper_256_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(271);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7951)
}

pub fn helper_256_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(272);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7952)
}

pub fn helper_256_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(273);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7953)
}

pub fn helper_256_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(274);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7954)
}

pub fn helper_256_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(275);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7955)
}

pub fn helper_256_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(276);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7956)
}

pub fn helper_256_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(277);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7957)
}

pub fn helper_256_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(278);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7958)
}

pub fn helper_256_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(279);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7959)
}

pub fn helper_256_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(280);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7960)
}

pub fn helper_256_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(281);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7961)
}

pub fn helper_256_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(282);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7962)
}

pub fn helper_256_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(283);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7963)
}

pub fn helper_256_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(284);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7964)
}

pub fn helper_256_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(285);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7965)
}

pub fn helper_256_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(286);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7966)
}

pub fn helper_256_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(287);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7967)
}

pub fn helper_256_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(288);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7968)
}

pub fn helper_256_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(289);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7969)
}

pub fn helper_256_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(290);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7970)
}

pub fn helper_256_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(291);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7971)
}
