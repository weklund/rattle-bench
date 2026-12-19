pub fn mix_242(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(259);
    acc = helper_242_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5114);
    acc = helper_242_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5115);
    acc = helper_242_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5116);
    acc = helper_242_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5117);
    acc = helper_242_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5118);
    acc = helper_242_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5119);
    acc = helper_242_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5120);
    acc = helper_242_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5121);
    acc = helper_242_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5122);
    acc = helper_242_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5123);
    acc = helper_242_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5124);
    acc = helper_242_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5125);
    acc = helper_242_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5126);
    acc = helper_242_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5127);
    acc = helper_242_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5128);
    acc = helper_242_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5129);
    acc = helper_242_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5130);
    acc = helper_242_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5131);
    acc = helper_242_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5132);
    acc = helper_242_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5133);
    acc = helper_242_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5134);
    acc = helper_242_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5135);
    acc = helper_242_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5136);
    acc = helper_242_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5137);
    acc = helper_242_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5138);
    acc = helper_242_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5139);
    acc = helper_242_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5140);
    acc = helper_242_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5141);
    acc = helper_242_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5142);
    acc = helper_242_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5143);
    acc = helper_242_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5144);
    acc = helper_242_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5145);
    acc = helper_242_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5146);
    acc = helper_242_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5147);
    acc = helper_242_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5148);
    acc = helper_242_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5149);
    acc
}

pub fn helper_242_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(242);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7502)
}

pub fn helper_242_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(243);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7503)
}

pub fn helper_242_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(244);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7504)
}

pub fn helper_242_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(245);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7505)
}

pub fn helper_242_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(246);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7506)
}

pub fn helper_242_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(247);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7507)
}

pub fn helper_242_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(248);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7508)
}

pub fn helper_242_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(249);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7509)
}

pub fn helper_242_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(250);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7510)
}

pub fn helper_242_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(251);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7511)
}

pub fn helper_242_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(252);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7512)
}

pub fn helper_242_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(253);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7513)
}

pub fn helper_242_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(254);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7514)
}

pub fn helper_242_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(255);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7515)
}

pub fn helper_242_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(256);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7516)
}

pub fn helper_242_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(257);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7517)
}

pub fn helper_242_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(258);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7518)
}

pub fn helper_242_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(259);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7519)
}

pub fn helper_242_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(260);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7520)
}

pub fn helper_242_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(261);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7521)
}

pub fn helper_242_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(262);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7522)
}

pub fn helper_242_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(263);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7523)
}

pub fn helper_242_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(264);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7524)
}

pub fn helper_242_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(265);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7525)
}

pub fn helper_242_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(266);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7526)
}

pub fn helper_242_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(267);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7527)
}

pub fn helper_242_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(268);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7528)
}

pub fn helper_242_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(269);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7529)
}

pub fn helper_242_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(270);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7530)
}

pub fn helper_242_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(271);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7531)
}

pub fn helper_242_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(272);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7532)
}

pub fn helper_242_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(273);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7533)
}

pub fn helper_242_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(274);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7534)
}

pub fn helper_242_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(275);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7535)
}

pub fn helper_242_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(276);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7536)
}

pub fn helper_242_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(277);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7537)
}
