pub fn mix_254(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(271);
    acc = helper_254_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5318);
    acc = helper_254_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5319);
    acc = helper_254_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5320);
    acc = helper_254_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5321);
    acc = helper_254_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5322);
    acc = helper_254_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5323);
    acc = helper_254_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5324);
    acc = helper_254_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5325);
    acc = helper_254_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5326);
    acc = helper_254_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5327);
    acc = helper_254_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5328);
    acc = helper_254_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5329);
    acc = helper_254_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5330);
    acc = helper_254_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5331);
    acc = helper_254_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5332);
    acc = helper_254_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5333);
    acc = helper_254_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5334);
    acc = helper_254_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5335);
    acc = helper_254_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5336);
    acc = helper_254_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5337);
    acc = helper_254_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5338);
    acc = helper_254_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5339);
    acc = helper_254_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5340);
    acc = helper_254_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5341);
    acc = helper_254_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5342);
    acc = helper_254_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5343);
    acc = helper_254_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5344);
    acc = helper_254_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5345);
    acc = helper_254_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5346);
    acc = helper_254_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5347);
    acc = helper_254_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5348);
    acc = helper_254_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5349);
    acc = helper_254_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5350);
    acc = helper_254_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5351);
    acc = helper_254_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5352);
    acc = helper_254_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5353);
    acc
}

pub fn helper_254_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(254);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7874)
}

pub fn helper_254_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(255);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7875)
}

pub fn helper_254_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(256);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7876)
}

pub fn helper_254_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(257);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7877)
}

pub fn helper_254_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(258);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7878)
}

pub fn helper_254_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(259);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7879)
}

pub fn helper_254_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(260);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7880)
}

pub fn helper_254_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(261);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7881)
}

pub fn helper_254_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(262);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7882)
}

pub fn helper_254_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(263);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7883)
}

pub fn helper_254_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(264);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7884)
}

pub fn helper_254_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(265);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7885)
}

pub fn helper_254_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(266);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7886)
}

pub fn helper_254_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(267);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7887)
}

pub fn helper_254_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(268);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7888)
}

pub fn helper_254_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(269);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7889)
}

pub fn helper_254_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(270);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7890)
}

pub fn helper_254_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(271);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7891)
}

pub fn helper_254_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(272);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7892)
}

pub fn helper_254_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(273);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7893)
}

pub fn helper_254_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(274);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7894)
}

pub fn helper_254_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(275);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7895)
}

pub fn helper_254_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(276);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7896)
}

pub fn helper_254_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(277);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7897)
}

pub fn helper_254_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(278);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7898)
}

pub fn helper_254_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(279);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7899)
}

pub fn helper_254_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(280);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7900)
}

pub fn helper_254_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(281);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7901)
}

pub fn helper_254_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(282);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7902)
}

pub fn helper_254_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(283);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7903)
}

pub fn helper_254_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(284);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7904)
}

pub fn helper_254_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(285);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7905)
}

pub fn helper_254_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(286);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7906)
}

pub fn helper_254_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(287);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7907)
}

pub fn helper_254_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(288);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7908)
}

pub fn helper_254_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(289);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7909)
}
