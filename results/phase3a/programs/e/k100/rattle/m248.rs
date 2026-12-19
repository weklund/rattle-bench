pub fn mix_248(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(265);
    acc = helper_248_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5216);
    acc = helper_248_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5217);
    acc = helper_248_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5218);
    acc = helper_248_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5219);
    acc = helper_248_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5220);
    acc = helper_248_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5221);
    acc = helper_248_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5222);
    acc = helper_248_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5223);
    acc = helper_248_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5224);
    acc = helper_248_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5225);
    acc = helper_248_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5226);
    acc = helper_248_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5227);
    acc = helper_248_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5228);
    acc = helper_248_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5229);
    acc = helper_248_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5230);
    acc = helper_248_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5231);
    acc = helper_248_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5232);
    acc = helper_248_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5233);
    acc = helper_248_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5234);
    acc = helper_248_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5235);
    acc = helper_248_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5236);
    acc = helper_248_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5237);
    acc = helper_248_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5238);
    acc = helper_248_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5239);
    acc = helper_248_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5240);
    acc = helper_248_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5241);
    acc = helper_248_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5242);
    acc = helper_248_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5243);
    acc = helper_248_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5244);
    acc = helper_248_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5245);
    acc = helper_248_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5246);
    acc = helper_248_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5247);
    acc = helper_248_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5248);
    acc = helper_248_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5249);
    acc = helper_248_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5250);
    acc = helper_248_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5251);
    acc
}

pub fn helper_248_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(248);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7688)
}

pub fn helper_248_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(249);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7689)
}

pub fn helper_248_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(250);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7690)
}

pub fn helper_248_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(251);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7691)
}

pub fn helper_248_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(252);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7692)
}

pub fn helper_248_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(253);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7693)
}

pub fn helper_248_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(254);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7694)
}

pub fn helper_248_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(255);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7695)
}

pub fn helper_248_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(256);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7696)
}

pub fn helper_248_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(257);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7697)
}

pub fn helper_248_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(258);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7698)
}

pub fn helper_248_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(259);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7699)
}

pub fn helper_248_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(260);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7700)
}

pub fn helper_248_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(261);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7701)
}

pub fn helper_248_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(262);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7702)
}

pub fn helper_248_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(263);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7703)
}

pub fn helper_248_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(264);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7704)
}

pub fn helper_248_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(265);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7705)
}

pub fn helper_248_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(266);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7706)
}

pub fn helper_248_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(267);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7707)
}

pub fn helper_248_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(268);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7708)
}

pub fn helper_248_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(269);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7709)
}

pub fn helper_248_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(270);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7710)
}

pub fn helper_248_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(271);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7711)
}

pub fn helper_248_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(272);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7712)
}

pub fn helper_248_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(273);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7713)
}

pub fn helper_248_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(274);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7714)
}

pub fn helper_248_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(275);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7715)
}

pub fn helper_248_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(276);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7716)
}

pub fn helper_248_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(277);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7717)
}

pub fn helper_248_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(278);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7718)
}

pub fn helper_248_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(279);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7719)
}

pub fn helper_248_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(280);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7720)
}

pub fn helper_248_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(281);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7721)
}

pub fn helper_248_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(282);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7722)
}

pub fn helper_248_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(283);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7723)
}
