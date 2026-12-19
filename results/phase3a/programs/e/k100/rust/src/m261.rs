pub fn mix_261(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(278);
    acc = helper_261_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5437);
    acc = helper_261_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5438);
    acc = helper_261_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5439);
    acc = helper_261_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5440);
    acc = helper_261_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5441);
    acc = helper_261_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5442);
    acc = helper_261_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5443);
    acc = helper_261_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5444);
    acc = helper_261_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5445);
    acc = helper_261_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5446);
    acc = helper_261_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5447);
    acc = helper_261_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5448);
    acc = helper_261_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5449);
    acc = helper_261_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5450);
    acc = helper_261_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5451);
    acc = helper_261_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5452);
    acc = helper_261_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5453);
    acc = helper_261_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5454);
    acc = helper_261_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5455);
    acc = helper_261_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5456);
    acc = helper_261_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5457);
    acc = helper_261_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5458);
    acc = helper_261_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5459);
    acc = helper_261_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5460);
    acc = helper_261_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5461);
    acc = helper_261_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5462);
    acc = helper_261_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5463);
    acc = helper_261_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5464);
    acc = helper_261_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5465);
    acc = helper_261_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5466);
    acc = helper_261_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5467);
    acc = helper_261_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5468);
    acc = helper_261_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5469);
    acc = helper_261_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5470);
    acc = helper_261_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5471);
    acc = helper_261_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5472);
    acc
}

pub fn helper_261_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(261);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8091)
}

pub fn helper_261_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(262);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8092)
}

pub fn helper_261_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(263);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8093)
}

pub fn helper_261_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(264);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8094)
}

pub fn helper_261_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(265);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8095)
}

pub fn helper_261_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(266);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8096)
}

pub fn helper_261_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(267);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8097)
}

pub fn helper_261_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(268);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8098)
}

pub fn helper_261_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(269);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8099)
}

pub fn helper_261_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(270);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8100)
}

pub fn helper_261_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(271);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8101)
}

pub fn helper_261_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(272);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8102)
}

pub fn helper_261_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(273);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8103)
}

pub fn helper_261_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(274);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8104)
}

pub fn helper_261_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(275);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8105)
}

pub fn helper_261_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(276);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8106)
}

pub fn helper_261_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(277);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8107)
}

pub fn helper_261_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(278);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8108)
}

pub fn helper_261_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(279);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8109)
}

pub fn helper_261_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(280);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8110)
}

pub fn helper_261_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(281);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8111)
}

pub fn helper_261_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(282);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8112)
}

pub fn helper_261_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(283);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8113)
}

pub fn helper_261_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(284);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8114)
}

pub fn helper_261_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(285);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8115)
}

pub fn helper_261_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(286);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8116)
}

pub fn helper_261_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(287);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8117)
}

pub fn helper_261_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(288);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8118)
}

pub fn helper_261_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(289);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8119)
}

pub fn helper_261_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(290);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8120)
}

pub fn helper_261_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(291);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8121)
}

pub fn helper_261_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(292);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8122)
}

pub fn helper_261_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(293);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8123)
}

pub fn helper_261_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(294);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8124)
}

pub fn helper_261_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(295);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8125)
}

pub fn helper_261_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(296);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8126)
}
