pub fn mix_246(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(263);
    acc = helper_246_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5182);
    acc = helper_246_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5183);
    acc = helper_246_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5184);
    acc = helper_246_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5185);
    acc = helper_246_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5186);
    acc = helper_246_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5187);
    acc = helper_246_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5188);
    acc = helper_246_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5189);
    acc = helper_246_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5190);
    acc = helper_246_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5191);
    acc = helper_246_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5192);
    acc = helper_246_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5193);
    acc = helper_246_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5194);
    acc = helper_246_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5195);
    acc = helper_246_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5196);
    acc = helper_246_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5197);
    acc = helper_246_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5198);
    acc = helper_246_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5199);
    acc = helper_246_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5200);
    acc = helper_246_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5201);
    acc = helper_246_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5202);
    acc = helper_246_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5203);
    acc = helper_246_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5204);
    acc = helper_246_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5205);
    acc = helper_246_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5206);
    acc = helper_246_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5207);
    acc = helper_246_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5208);
    acc = helper_246_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5209);
    acc = helper_246_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5210);
    acc = helper_246_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5211);
    acc = helper_246_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5212);
    acc = helper_246_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5213);
    acc = helper_246_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5214);
    acc = helper_246_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5215);
    acc = helper_246_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5216);
    acc = helper_246_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5217);
    acc
}

pub fn helper_246_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(246);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7626)
}

pub fn helper_246_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(247);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7627)
}

pub fn helper_246_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(248);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7628)
}

pub fn helper_246_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(249);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7629)
}

pub fn helper_246_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(250);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7630)
}

pub fn helper_246_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(251);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7631)
}

pub fn helper_246_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(252);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7632)
}

pub fn helper_246_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(253);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7633)
}

pub fn helper_246_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(254);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7634)
}

pub fn helper_246_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(255);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7635)
}

pub fn helper_246_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(256);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7636)
}

pub fn helper_246_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(257);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7637)
}

pub fn helper_246_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(258);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7638)
}

pub fn helper_246_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(259);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7639)
}

pub fn helper_246_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(260);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7640)
}

pub fn helper_246_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(261);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7641)
}

pub fn helper_246_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(262);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7642)
}

pub fn helper_246_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(263);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7643)
}

pub fn helper_246_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(264);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7644)
}

pub fn helper_246_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(265);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7645)
}

pub fn helper_246_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(266);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7646)
}

pub fn helper_246_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(267);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7647)
}

pub fn helper_246_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(268);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7648)
}

pub fn helper_246_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(269);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7649)
}

pub fn helper_246_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(270);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7650)
}

pub fn helper_246_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(271);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7651)
}

pub fn helper_246_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(272);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7652)
}

pub fn helper_246_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(273);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7653)
}

pub fn helper_246_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(274);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7654)
}

pub fn helper_246_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(275);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7655)
}

pub fn helper_246_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(276);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7656)
}

pub fn helper_246_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(277);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7657)
}

pub fn helper_246_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(278);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7658)
}

pub fn helper_246_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(279);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7659)
}

pub fn helper_246_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(280);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7660)
}

pub fn helper_246_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(281);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7661)
}
