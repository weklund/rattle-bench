pub fn mix_243(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(260);
    acc = helper_243_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5131);
    acc = helper_243_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5132);
    acc = helper_243_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5133);
    acc = helper_243_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5134);
    acc = helper_243_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5135);
    acc = helper_243_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5136);
    acc = helper_243_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5137);
    acc = helper_243_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5138);
    acc = helper_243_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5139);
    acc = helper_243_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5140);
    acc = helper_243_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5141);
    acc = helper_243_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5142);
    acc = helper_243_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5143);
    acc = helper_243_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5144);
    acc = helper_243_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5145);
    acc = helper_243_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5146);
    acc = helper_243_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5147);
    acc = helper_243_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5148);
    acc = helper_243_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5149);
    acc = helper_243_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5150);
    acc = helper_243_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5151);
    acc = helper_243_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5152);
    acc = helper_243_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5153);
    acc = helper_243_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5154);
    acc = helper_243_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5155);
    acc = helper_243_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5156);
    acc = helper_243_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5157);
    acc = helper_243_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5158);
    acc = helper_243_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5159);
    acc = helper_243_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5160);
    acc = helper_243_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5161);
    acc = helper_243_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5162);
    acc = helper_243_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5163);
    acc = helper_243_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5164);
    acc = helper_243_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5165);
    acc = helper_243_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5166);
    acc
}

pub fn helper_243_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(243);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7533)
}

pub fn helper_243_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(244);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7534)
}

pub fn helper_243_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(245);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7535)
}

pub fn helper_243_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(246);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7536)
}

pub fn helper_243_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(247);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7537)
}

pub fn helper_243_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(248);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7538)
}

pub fn helper_243_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(249);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7539)
}

pub fn helper_243_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(250);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7540)
}

pub fn helper_243_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(251);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7541)
}

pub fn helper_243_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(252);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7542)
}

pub fn helper_243_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(253);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7543)
}

pub fn helper_243_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(254);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7544)
}

pub fn helper_243_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(255);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7545)
}

pub fn helper_243_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(256);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7546)
}

pub fn helper_243_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(257);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7547)
}

pub fn helper_243_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(258);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7548)
}

pub fn helper_243_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(259);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7549)
}

pub fn helper_243_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(260);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7550)
}

pub fn helper_243_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(261);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7551)
}

pub fn helper_243_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(262);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7552)
}

pub fn helper_243_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(263);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7553)
}

pub fn helper_243_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(264);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7554)
}

pub fn helper_243_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(265);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7555)
}

pub fn helper_243_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(266);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7556)
}

pub fn helper_243_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(267);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7557)
}

pub fn helper_243_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(268);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7558)
}

pub fn helper_243_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(269);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7559)
}

pub fn helper_243_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(270);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7560)
}

pub fn helper_243_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(271);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7561)
}

pub fn helper_243_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(272);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7562)
}

pub fn helper_243_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(273);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7563)
}

pub fn helper_243_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(274);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7564)
}

pub fn helper_243_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(275);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7565)
}

pub fn helper_243_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(276);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7566)
}

pub fn helper_243_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(277);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7567)
}

pub fn helper_243_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(278);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7568)
}
