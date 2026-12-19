pub fn mix_250(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(267);
    acc = helper_250_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5250);
    acc = helper_250_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5251);
    acc = helper_250_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5252);
    acc = helper_250_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5253);
    acc = helper_250_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5254);
    acc = helper_250_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5255);
    acc = helper_250_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5256);
    acc = helper_250_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5257);
    acc = helper_250_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5258);
    acc = helper_250_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5259);
    acc = helper_250_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5260);
    acc = helper_250_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5261);
    acc = helper_250_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5262);
    acc = helper_250_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5263);
    acc = helper_250_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5264);
    acc = helper_250_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5265);
    acc = helper_250_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5266);
    acc = helper_250_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5267);
    acc = helper_250_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5268);
    acc = helper_250_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5269);
    acc = helper_250_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5270);
    acc = helper_250_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5271);
    acc = helper_250_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5272);
    acc = helper_250_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5273);
    acc = helper_250_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5274);
    acc = helper_250_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5275);
    acc = helper_250_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5276);
    acc = helper_250_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5277);
    acc = helper_250_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5278);
    acc = helper_250_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5279);
    acc = helper_250_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5280);
    acc = helper_250_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5281);
    acc = helper_250_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5282);
    acc = helper_250_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5283);
    acc = helper_250_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5284);
    acc = helper_250_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5285);
    acc
}

pub fn helper_250_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(250);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7750)
}

pub fn helper_250_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(251);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7751)
}

pub fn helper_250_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(252);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7752)
}

pub fn helper_250_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(253);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7753)
}

pub fn helper_250_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(254);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7754)
}

pub fn helper_250_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(255);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7755)
}

pub fn helper_250_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(256);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7756)
}

pub fn helper_250_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(257);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7757)
}

pub fn helper_250_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(258);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7758)
}

pub fn helper_250_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(259);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7759)
}

pub fn helper_250_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(260);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7760)
}

pub fn helper_250_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(261);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7761)
}

pub fn helper_250_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(262);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7762)
}

pub fn helper_250_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(263);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7763)
}

pub fn helper_250_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(264);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7764)
}

pub fn helper_250_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(265);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7765)
}

pub fn helper_250_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(266);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7766)
}

pub fn helper_250_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(267);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7767)
}

pub fn helper_250_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(268);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7768)
}

pub fn helper_250_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(269);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7769)
}

pub fn helper_250_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(270);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7770)
}

pub fn helper_250_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(271);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7771)
}

pub fn helper_250_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(272);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7772)
}

pub fn helper_250_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(273);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7773)
}

pub fn helper_250_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(274);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7774)
}

pub fn helper_250_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(275);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7775)
}

pub fn helper_250_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(276);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7776)
}

pub fn helper_250_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(277);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7777)
}

pub fn helper_250_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(278);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7778)
}

pub fn helper_250_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(279);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7779)
}

pub fn helper_250_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(280);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7780)
}

pub fn helper_250_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(281);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7781)
}

pub fn helper_250_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(282);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7782)
}

pub fn helper_250_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(283);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7783)
}

pub fn helper_250_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(284);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7784)
}

pub fn helper_250_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(285);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7785)
}
