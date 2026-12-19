pub fn mix_247(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(264);
    acc = helper_247_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5199);
    acc = helper_247_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5200);
    acc = helper_247_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5201);
    acc = helper_247_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5202);
    acc = helper_247_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5203);
    acc = helper_247_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5204);
    acc = helper_247_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5205);
    acc = helper_247_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5206);
    acc = helper_247_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5207);
    acc = helper_247_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5208);
    acc = helper_247_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5209);
    acc = helper_247_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5210);
    acc = helper_247_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5211);
    acc = helper_247_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5212);
    acc = helper_247_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5213);
    acc = helper_247_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5214);
    acc = helper_247_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5215);
    acc = helper_247_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5216);
    acc = helper_247_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5217);
    acc = helper_247_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5218);
    acc = helper_247_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5219);
    acc = helper_247_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5220);
    acc = helper_247_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5221);
    acc = helper_247_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5222);
    acc = helper_247_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5223);
    acc = helper_247_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5224);
    acc = helper_247_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5225);
    acc = helper_247_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5226);
    acc = helper_247_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5227);
    acc = helper_247_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5228);
    acc = helper_247_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5229);
    acc = helper_247_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5230);
    acc = helper_247_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5231);
    acc = helper_247_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5232);
    acc = helper_247_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5233);
    acc = helper_247_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5234);
    acc
}

pub fn helper_247_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(247);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7657)
}

pub fn helper_247_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(248);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7658)
}

pub fn helper_247_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(249);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7659)
}

pub fn helper_247_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(250);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7660)
}

pub fn helper_247_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(251);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7661)
}

pub fn helper_247_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(252);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7662)
}

pub fn helper_247_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(253);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7663)
}

pub fn helper_247_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(254);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7664)
}

pub fn helper_247_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(255);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7665)
}

pub fn helper_247_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(256);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7666)
}

pub fn helper_247_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(257);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7667)
}

pub fn helper_247_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(258);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7668)
}

pub fn helper_247_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(259);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7669)
}

pub fn helper_247_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(260);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7670)
}

pub fn helper_247_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(261);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7671)
}

pub fn helper_247_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(262);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7672)
}

pub fn helper_247_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(263);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7673)
}

pub fn helper_247_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(264);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7674)
}

pub fn helper_247_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(265);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7675)
}

pub fn helper_247_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(266);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7676)
}

pub fn helper_247_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(267);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7677)
}

pub fn helper_247_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(268);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7678)
}

pub fn helper_247_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(269);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7679)
}

pub fn helper_247_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(270);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7680)
}

pub fn helper_247_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(271);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7681)
}

pub fn helper_247_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(272);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7682)
}

pub fn helper_247_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(273);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7683)
}

pub fn helper_247_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(274);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7684)
}

pub fn helper_247_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(275);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7685)
}

pub fn helper_247_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(276);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7686)
}

pub fn helper_247_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(277);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7687)
}

pub fn helper_247_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(278);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7688)
}

pub fn helper_247_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(279);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7689)
}

pub fn helper_247_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(280);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7690)
}

pub fn helper_247_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(281);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7691)
}

pub fn helper_247_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(282);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7692)
}
