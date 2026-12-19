pub fn mix_265(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(282);
    acc = helper_265_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5505);
    acc = helper_265_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5506);
    acc = helper_265_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5507);
    acc = helper_265_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5508);
    acc = helper_265_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5509);
    acc = helper_265_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5510);
    acc = helper_265_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5511);
    acc = helper_265_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5512);
    acc = helper_265_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5513);
    acc = helper_265_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5514);
    acc = helper_265_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5515);
    acc = helper_265_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5516);
    acc = helper_265_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5517);
    acc = helper_265_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5518);
    acc = helper_265_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5519);
    acc = helper_265_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5520);
    acc = helper_265_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5521);
    acc = helper_265_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5522);
    acc = helper_265_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5523);
    acc = helper_265_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5524);
    acc = helper_265_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5525);
    acc = helper_265_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5526);
    acc = helper_265_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5527);
    acc = helper_265_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5528);
    acc = helper_265_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5529);
    acc = helper_265_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5530);
    acc = helper_265_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5531);
    acc = helper_265_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5532);
    acc = helper_265_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5533);
    acc = helper_265_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5534);
    acc = helper_265_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5535);
    acc = helper_265_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5536);
    acc = helper_265_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5537);
    acc = helper_265_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5538);
    acc = helper_265_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5539);
    acc = helper_265_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5540);
    acc
}

pub fn helper_265_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(265);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8215)
}

pub fn helper_265_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(266);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8216)
}

pub fn helper_265_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(267);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8217)
}

pub fn helper_265_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(268);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8218)
}

pub fn helper_265_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(269);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8219)
}

pub fn helper_265_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(270);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8220)
}

pub fn helper_265_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(271);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8221)
}

pub fn helper_265_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(272);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8222)
}

pub fn helper_265_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(273);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8223)
}

pub fn helper_265_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(274);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8224)
}

pub fn helper_265_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(275);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8225)
}

pub fn helper_265_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(276);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8226)
}

pub fn helper_265_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(277);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8227)
}

pub fn helper_265_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(278);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8228)
}

pub fn helper_265_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(279);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8229)
}

pub fn helper_265_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(280);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8230)
}

pub fn helper_265_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(281);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8231)
}

pub fn helper_265_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(282);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8232)
}

pub fn helper_265_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(283);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8233)
}

pub fn helper_265_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(284);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8234)
}

pub fn helper_265_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(285);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8235)
}

pub fn helper_265_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(286);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8236)
}

pub fn helper_265_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(287);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8237)
}

pub fn helper_265_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(288);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8238)
}

pub fn helper_265_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(289);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8239)
}

pub fn helper_265_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(290);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8240)
}

pub fn helper_265_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(291);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8241)
}

pub fn helper_265_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(292);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8242)
}

pub fn helper_265_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(293);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8243)
}

pub fn helper_265_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(294);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8244)
}

pub fn helper_265_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(295);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8245)
}

pub fn helper_265_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(296);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8246)
}

pub fn helper_265_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(297);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8247)
}

pub fn helper_265_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(298);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8248)
}

pub fn helper_265_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(299);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8249)
}

pub fn helper_265_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(300);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8250)
}
