pub fn mix_193(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(210);
    acc = helper_193_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4281);
    acc = helper_193_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4282);
    acc = helper_193_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4283);
    acc = helper_193_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4284);
    acc = helper_193_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4285);
    acc = helper_193_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4286);
    acc = helper_193_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4287);
    acc = helper_193_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4288);
    acc = helper_193_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4289);
    acc = helper_193_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4290);
    acc = helper_193_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4291);
    acc = helper_193_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4292);
    acc = helper_193_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4293);
    acc = helper_193_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4294);
    acc = helper_193_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4295);
    acc = helper_193_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4296);
    acc = helper_193_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4297);
    acc = helper_193_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4298);
    acc = helper_193_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4299);
    acc = helper_193_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4300);
    acc = helper_193_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4301);
    acc = helper_193_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4302);
    acc = helper_193_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4303);
    acc = helper_193_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4304);
    acc = helper_193_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4305);
    acc = helper_193_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4306);
    acc = helper_193_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4307);
    acc = helper_193_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4308);
    acc = helper_193_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4309);
    acc = helper_193_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4310);
    acc = helper_193_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4311);
    acc = helper_193_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4312);
    acc = helper_193_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4313);
    acc = helper_193_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4314);
    acc = helper_193_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4315);
    acc = helper_193_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4316);
    acc
}

pub fn helper_193_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(193);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5983)
}

pub fn helper_193_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(194);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5984)
}

pub fn helper_193_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(195);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5985)
}

pub fn helper_193_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(196);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5986)
}

pub fn helper_193_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(197);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5987)
}

pub fn helper_193_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(198);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5988)
}

pub fn helper_193_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(199);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5989)
}

pub fn helper_193_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(200);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5990)
}

pub fn helper_193_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(201);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5991)
}

pub fn helper_193_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(202);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5992)
}

pub fn helper_193_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(203);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5993)
}

pub fn helper_193_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(204);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5994)
}

pub fn helper_193_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(205);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5995)
}

pub fn helper_193_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(206);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5996)
}

pub fn helper_193_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(207);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5997)
}

pub fn helper_193_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(208);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5998)
}

pub fn helper_193_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(209);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5999)
}

pub fn helper_193_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(210);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6000)
}

pub fn helper_193_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(211);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6001)
}

pub fn helper_193_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(212);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6002)
}

pub fn helper_193_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(213);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6003)
}

pub fn helper_193_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(214);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6004)
}

pub fn helper_193_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(215);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6005)
}

pub fn helper_193_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(216);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6006)
}

pub fn helper_193_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(217);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6007)
}

pub fn helper_193_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(218);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6008)
}

pub fn helper_193_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(219);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6009)
}

pub fn helper_193_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(220);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6010)
}

pub fn helper_193_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(221);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6011)
}

pub fn helper_193_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(222);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6012)
}

pub fn helper_193_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(223);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6013)
}

pub fn helper_193_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(224);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6014)
}

pub fn helper_193_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(225);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6015)
}

pub fn helper_193_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(226);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6016)
}

pub fn helper_193_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(227);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6017)
}

pub fn helper_193_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(228);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6018)
}
