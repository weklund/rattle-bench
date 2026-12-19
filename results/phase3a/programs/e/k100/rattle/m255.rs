pub fn mix_255(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(272);
    acc = helper_255_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5335);
    acc = helper_255_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5336);
    acc = helper_255_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5337);
    acc = helper_255_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5338);
    acc = helper_255_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5339);
    acc = helper_255_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5340);
    acc = helper_255_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5341);
    acc = helper_255_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5342);
    acc = helper_255_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5343);
    acc = helper_255_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5344);
    acc = helper_255_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5345);
    acc = helper_255_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5346);
    acc = helper_255_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5347);
    acc = helper_255_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5348);
    acc = helper_255_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5349);
    acc = helper_255_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5350);
    acc = helper_255_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5351);
    acc = helper_255_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5352);
    acc = helper_255_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5353);
    acc = helper_255_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5354);
    acc = helper_255_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5355);
    acc = helper_255_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5356);
    acc = helper_255_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5357);
    acc = helper_255_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5358);
    acc = helper_255_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5359);
    acc = helper_255_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5360);
    acc = helper_255_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5361);
    acc = helper_255_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5362);
    acc = helper_255_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5363);
    acc = helper_255_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5364);
    acc = helper_255_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5365);
    acc = helper_255_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5366);
    acc = helper_255_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5367);
    acc = helper_255_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5368);
    acc = helper_255_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5369);
    acc = helper_255_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5370);
    acc
}

pub fn helper_255_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(255);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7905)
}

pub fn helper_255_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(256);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7906)
}

pub fn helper_255_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(257);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7907)
}

pub fn helper_255_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(258);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7908)
}

pub fn helper_255_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(259);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7909)
}

pub fn helper_255_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(260);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7910)
}

pub fn helper_255_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(261);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7911)
}

pub fn helper_255_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(262);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7912)
}

pub fn helper_255_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(263);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7913)
}

pub fn helper_255_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(264);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7914)
}

pub fn helper_255_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(265);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7915)
}

pub fn helper_255_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(266);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7916)
}

pub fn helper_255_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(267);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7917)
}

pub fn helper_255_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(268);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7918)
}

pub fn helper_255_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(269);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7919)
}

pub fn helper_255_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(270);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7920)
}

pub fn helper_255_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(271);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7921)
}

pub fn helper_255_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(272);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7922)
}

pub fn helper_255_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(273);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7923)
}

pub fn helper_255_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(274);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7924)
}

pub fn helper_255_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(275);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7925)
}

pub fn helper_255_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(276);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7926)
}

pub fn helper_255_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(277);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7927)
}

pub fn helper_255_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(278);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7928)
}

pub fn helper_255_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(279);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7929)
}

pub fn helper_255_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(280);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7930)
}

pub fn helper_255_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(281);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7931)
}

pub fn helper_255_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(282);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7932)
}

pub fn helper_255_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(283);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7933)
}

pub fn helper_255_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(284);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7934)
}

pub fn helper_255_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(285);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7935)
}

pub fn helper_255_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(286);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7936)
}

pub fn helper_255_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(287);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7937)
}

pub fn helper_255_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(288);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7938)
}

pub fn helper_255_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(289);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7939)
}

pub fn helper_255_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(290);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7940)
}
