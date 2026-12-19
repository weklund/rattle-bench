pub fn mix_195(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(212);
    acc = helper_195_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4315);
    acc = helper_195_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4316);
    acc = helper_195_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4317);
    acc = helper_195_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4318);
    acc = helper_195_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4319);
    acc = helper_195_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4320);
    acc = helper_195_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4321);
    acc = helper_195_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4322);
    acc = helper_195_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4323);
    acc = helper_195_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4324);
    acc = helper_195_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4325);
    acc = helper_195_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4326);
    acc = helper_195_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4327);
    acc = helper_195_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4328);
    acc = helper_195_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4329);
    acc = helper_195_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4330);
    acc = helper_195_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4331);
    acc = helper_195_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4332);
    acc = helper_195_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4333);
    acc = helper_195_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4334);
    acc = helper_195_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4335);
    acc = helper_195_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4336);
    acc = helper_195_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4337);
    acc = helper_195_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4338);
    acc = helper_195_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4339);
    acc = helper_195_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4340);
    acc = helper_195_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4341);
    acc = helper_195_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4342);
    acc = helper_195_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4343);
    acc = helper_195_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4344);
    acc = helper_195_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4345);
    acc = helper_195_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4346);
    acc = helper_195_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4347);
    acc = helper_195_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4348);
    acc = helper_195_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4349);
    acc = helper_195_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4350);
    acc
}

pub fn helper_195_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(195);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6045)
}

pub fn helper_195_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(196);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6046)
}

pub fn helper_195_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(197);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6047)
}

pub fn helper_195_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(198);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6048)
}

pub fn helper_195_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(199);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6049)
}

pub fn helper_195_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(200);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6050)
}

pub fn helper_195_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(201);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6051)
}

pub fn helper_195_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(202);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6052)
}

pub fn helper_195_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(203);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6053)
}

pub fn helper_195_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(204);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6054)
}

pub fn helper_195_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(205);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6055)
}

pub fn helper_195_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(206);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6056)
}

pub fn helper_195_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(207);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6057)
}

pub fn helper_195_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(208);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6058)
}

pub fn helper_195_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(209);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6059)
}

pub fn helper_195_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(210);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6060)
}

pub fn helper_195_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(211);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6061)
}

pub fn helper_195_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(212);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6062)
}

pub fn helper_195_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(213);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6063)
}

pub fn helper_195_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(214);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6064)
}

pub fn helper_195_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(215);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6065)
}

pub fn helper_195_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(216);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6066)
}

pub fn helper_195_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(217);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6067)
}

pub fn helper_195_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(218);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6068)
}

pub fn helper_195_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(219);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6069)
}

pub fn helper_195_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(220);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6070)
}

pub fn helper_195_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(221);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6071)
}

pub fn helper_195_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(222);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6072)
}

pub fn helper_195_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(223);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6073)
}

pub fn helper_195_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(224);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6074)
}

pub fn helper_195_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(225);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6075)
}

pub fn helper_195_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(226);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6076)
}

pub fn helper_195_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(227);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6077)
}

pub fn helper_195_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(228);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6078)
}

pub fn helper_195_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(229);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6079)
}

pub fn helper_195_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(230);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6080)
}
