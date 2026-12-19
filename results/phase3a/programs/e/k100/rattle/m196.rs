pub fn mix_196(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(213);
    acc = helper_196_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4332);
    acc = helper_196_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4333);
    acc = helper_196_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4334);
    acc = helper_196_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4335);
    acc = helper_196_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4336);
    acc = helper_196_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4337);
    acc = helper_196_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4338);
    acc = helper_196_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4339);
    acc = helper_196_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4340);
    acc = helper_196_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4341);
    acc = helper_196_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4342);
    acc = helper_196_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4343);
    acc = helper_196_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4344);
    acc = helper_196_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4345);
    acc = helper_196_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4346);
    acc = helper_196_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4347);
    acc = helper_196_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4348);
    acc = helper_196_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4349);
    acc = helper_196_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4350);
    acc = helper_196_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4351);
    acc = helper_196_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4352);
    acc = helper_196_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4353);
    acc = helper_196_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4354);
    acc = helper_196_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4355);
    acc = helper_196_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4356);
    acc = helper_196_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4357);
    acc = helper_196_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4358);
    acc = helper_196_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4359);
    acc = helper_196_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4360);
    acc = helper_196_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4361);
    acc = helper_196_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4362);
    acc = helper_196_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4363);
    acc = helper_196_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4364);
    acc = helper_196_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4365);
    acc = helper_196_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4366);
    acc = helper_196_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4367);
    acc
}

pub fn helper_196_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(196);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6076)
}

pub fn helper_196_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(197);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6077)
}

pub fn helper_196_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(198);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6078)
}

pub fn helper_196_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(199);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6079)
}

pub fn helper_196_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(200);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6080)
}

pub fn helper_196_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(201);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6081)
}

pub fn helper_196_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(202);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6082)
}

pub fn helper_196_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(203);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6083)
}

pub fn helper_196_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(204);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6084)
}

pub fn helper_196_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(205);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6085)
}

pub fn helper_196_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(206);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6086)
}

pub fn helper_196_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(207);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6087)
}

pub fn helper_196_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(208);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6088)
}

pub fn helper_196_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(209);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6089)
}

pub fn helper_196_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(210);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6090)
}

pub fn helper_196_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(211);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6091)
}

pub fn helper_196_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(212);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6092)
}

pub fn helper_196_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(213);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6093)
}

pub fn helper_196_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(214);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6094)
}

pub fn helper_196_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(215);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6095)
}

pub fn helper_196_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(216);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6096)
}

pub fn helper_196_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(217);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6097)
}

pub fn helper_196_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(218);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6098)
}

pub fn helper_196_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(219);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6099)
}

pub fn helper_196_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(220);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6100)
}

pub fn helper_196_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(221);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6101)
}

pub fn helper_196_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(222);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6102)
}

pub fn helper_196_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(223);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6103)
}

pub fn helper_196_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(224);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6104)
}

pub fn helper_196_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(225);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6105)
}

pub fn helper_196_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(226);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6106)
}

pub fn helper_196_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(227);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6107)
}

pub fn helper_196_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(228);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6108)
}

pub fn helper_196_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(229);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6109)
}

pub fn helper_196_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(230);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6110)
}

pub fn helper_196_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(231);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6111)
}
