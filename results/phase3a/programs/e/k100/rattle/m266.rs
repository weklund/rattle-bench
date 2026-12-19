pub fn mix_266(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(283);
    acc = helper_266_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5522);
    acc = helper_266_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5523);
    acc = helper_266_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5524);
    acc = helper_266_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5525);
    acc = helper_266_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5526);
    acc = helper_266_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5527);
    acc = helper_266_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5528);
    acc = helper_266_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5529);
    acc = helper_266_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5530);
    acc = helper_266_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5531);
    acc = helper_266_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5532);
    acc = helper_266_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5533);
    acc = helper_266_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5534);
    acc = helper_266_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5535);
    acc = helper_266_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5536);
    acc = helper_266_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5537);
    acc = helper_266_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5538);
    acc = helper_266_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5539);
    acc = helper_266_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5540);
    acc = helper_266_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5541);
    acc = helper_266_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5542);
    acc = helper_266_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5543);
    acc = helper_266_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5544);
    acc = helper_266_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5545);
    acc = helper_266_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5546);
    acc = helper_266_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5547);
    acc = helper_266_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5548);
    acc = helper_266_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5549);
    acc = helper_266_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5550);
    acc = helper_266_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5551);
    acc = helper_266_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5552);
    acc = helper_266_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5553);
    acc = helper_266_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5554);
    acc = helper_266_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5555);
    acc = helper_266_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5556);
    acc = helper_266_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5557);
    acc
}

pub fn helper_266_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(266);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8246)
}

pub fn helper_266_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(267);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8247)
}

pub fn helper_266_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(268);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8248)
}

pub fn helper_266_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(269);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8249)
}

pub fn helper_266_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(270);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8250)
}

pub fn helper_266_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(271);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8251)
}

pub fn helper_266_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(272);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8252)
}

pub fn helper_266_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(273);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8253)
}

pub fn helper_266_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(274);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8254)
}

pub fn helper_266_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(275);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8255)
}

pub fn helper_266_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(276);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8256)
}

pub fn helper_266_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(277);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8257)
}

pub fn helper_266_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(278);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8258)
}

pub fn helper_266_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(279);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8259)
}

pub fn helper_266_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(280);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8260)
}

pub fn helper_266_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(281);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8261)
}

pub fn helper_266_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(282);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8262)
}

pub fn helper_266_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(283);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8263)
}

pub fn helper_266_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(284);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8264)
}

pub fn helper_266_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(285);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8265)
}

pub fn helper_266_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(286);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8266)
}

pub fn helper_266_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(287);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8267)
}

pub fn helper_266_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(288);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8268)
}

pub fn helper_266_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(289);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8269)
}

pub fn helper_266_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(290);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8270)
}

pub fn helper_266_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(291);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8271)
}

pub fn helper_266_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(292);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8272)
}

pub fn helper_266_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(293);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8273)
}

pub fn helper_266_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(294);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8274)
}

pub fn helper_266_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(295);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8275)
}

pub fn helper_266_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(296);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8276)
}

pub fn helper_266_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(297);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8277)
}

pub fn helper_266_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(298);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8278)
}

pub fn helper_266_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(299);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8279)
}

pub fn helper_266_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(300);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8280)
}

pub fn helper_266_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(301);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8281)
}
