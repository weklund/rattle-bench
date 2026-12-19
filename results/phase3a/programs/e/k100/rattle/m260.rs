pub fn mix_260(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(277);
    acc = helper_260_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5420);
    acc = helper_260_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5421);
    acc = helper_260_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5422);
    acc = helper_260_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5423);
    acc = helper_260_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5424);
    acc = helper_260_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5425);
    acc = helper_260_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5426);
    acc = helper_260_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5427);
    acc = helper_260_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5428);
    acc = helper_260_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5429);
    acc = helper_260_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5430);
    acc = helper_260_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5431);
    acc = helper_260_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5432);
    acc = helper_260_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5433);
    acc = helper_260_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5434);
    acc = helper_260_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5435);
    acc = helper_260_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5436);
    acc = helper_260_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5437);
    acc = helper_260_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5438);
    acc = helper_260_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5439);
    acc = helper_260_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5440);
    acc = helper_260_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5441);
    acc = helper_260_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5442);
    acc = helper_260_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5443);
    acc = helper_260_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5444);
    acc = helper_260_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5445);
    acc = helper_260_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5446);
    acc = helper_260_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5447);
    acc = helper_260_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5448);
    acc = helper_260_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5449);
    acc = helper_260_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5450);
    acc = helper_260_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5451);
    acc = helper_260_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5452);
    acc = helper_260_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5453);
    acc = helper_260_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5454);
    acc = helper_260_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5455);
    acc
}

pub fn helper_260_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(260);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8060)
}

pub fn helper_260_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(261);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8061)
}

pub fn helper_260_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(262);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8062)
}

pub fn helper_260_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(263);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8063)
}

pub fn helper_260_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(264);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8064)
}

pub fn helper_260_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(265);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8065)
}

pub fn helper_260_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(266);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8066)
}

pub fn helper_260_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(267);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8067)
}

pub fn helper_260_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(268);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8068)
}

pub fn helper_260_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(269);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8069)
}

pub fn helper_260_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(270);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8070)
}

pub fn helper_260_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(271);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8071)
}

pub fn helper_260_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(272);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8072)
}

pub fn helper_260_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(273);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8073)
}

pub fn helper_260_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(274);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8074)
}

pub fn helper_260_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(275);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8075)
}

pub fn helper_260_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(276);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8076)
}

pub fn helper_260_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(277);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8077)
}

pub fn helper_260_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(278);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8078)
}

pub fn helper_260_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(279);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8079)
}

pub fn helper_260_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(280);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8080)
}

pub fn helper_260_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(281);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8081)
}

pub fn helper_260_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(282);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8082)
}

pub fn helper_260_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(283);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8083)
}

pub fn helper_260_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(284);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8084)
}

pub fn helper_260_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(285);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8085)
}

pub fn helper_260_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(286);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8086)
}

pub fn helper_260_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(287);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8087)
}

pub fn helper_260_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(288);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8088)
}

pub fn helper_260_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(289);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8089)
}

pub fn helper_260_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(290);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8090)
}

pub fn helper_260_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(291);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8091)
}

pub fn helper_260_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(292);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8092)
}

pub fn helper_260_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(293);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8093)
}

pub fn helper_260_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(294);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8094)
}

pub fn helper_260_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(295);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8095)
}
