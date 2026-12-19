pub fn mix_249(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(266);
    acc = helper_249_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5233);
    acc = helper_249_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5234);
    acc = helper_249_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5235);
    acc = helper_249_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5236);
    acc = helper_249_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5237);
    acc = helper_249_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5238);
    acc = helper_249_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5239);
    acc = helper_249_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5240);
    acc = helper_249_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5241);
    acc = helper_249_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5242);
    acc = helper_249_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5243);
    acc = helper_249_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5244);
    acc = helper_249_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5245);
    acc = helper_249_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5246);
    acc = helper_249_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5247);
    acc = helper_249_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5248);
    acc = helper_249_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5249);
    acc = helper_249_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5250);
    acc = helper_249_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5251);
    acc = helper_249_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5252);
    acc = helper_249_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5253);
    acc = helper_249_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5254);
    acc = helper_249_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5255);
    acc = helper_249_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5256);
    acc = helper_249_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5257);
    acc = helper_249_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5258);
    acc = helper_249_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5259);
    acc = helper_249_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5260);
    acc = helper_249_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5261);
    acc = helper_249_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5262);
    acc = helper_249_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5263);
    acc = helper_249_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5264);
    acc = helper_249_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5265);
    acc = helper_249_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5266);
    acc = helper_249_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5267);
    acc = helper_249_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5268);
    acc
}

pub fn helper_249_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(249);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7719)
}

pub fn helper_249_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(250);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7720)
}

pub fn helper_249_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(251);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7721)
}

pub fn helper_249_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(252);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7722)
}

pub fn helper_249_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(253);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7723)
}

pub fn helper_249_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(254);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7724)
}

pub fn helper_249_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(255);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7725)
}

pub fn helper_249_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(256);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7726)
}

pub fn helper_249_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(257);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7727)
}

pub fn helper_249_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(258);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7728)
}

pub fn helper_249_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(259);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7729)
}

pub fn helper_249_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(260);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7730)
}

pub fn helper_249_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(261);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7731)
}

pub fn helper_249_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(262);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7732)
}

pub fn helper_249_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(263);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7733)
}

pub fn helper_249_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(264);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7734)
}

pub fn helper_249_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(265);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7735)
}

pub fn helper_249_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(266);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7736)
}

pub fn helper_249_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(267);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7737)
}

pub fn helper_249_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(268);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7738)
}

pub fn helper_249_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(269);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7739)
}

pub fn helper_249_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(270);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7740)
}

pub fn helper_249_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(271);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7741)
}

pub fn helper_249_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(272);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7742)
}

pub fn helper_249_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(273);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7743)
}

pub fn helper_249_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(274);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7744)
}

pub fn helper_249_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(275);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7745)
}

pub fn helper_249_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(276);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7746)
}

pub fn helper_249_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(277);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7747)
}

pub fn helper_249_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(278);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7748)
}

pub fn helper_249_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(279);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7749)
}

pub fn helper_249_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(280);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7750)
}

pub fn helper_249_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(281);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7751)
}

pub fn helper_249_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(282);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7752)
}

pub fn helper_249_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(283);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7753)
}

pub fn helper_249_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(284);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7754)
}
