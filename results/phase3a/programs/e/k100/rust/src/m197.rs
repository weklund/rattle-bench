pub fn mix_197(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(214);
    acc = helper_197_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4349);
    acc = helper_197_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4350);
    acc = helper_197_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4351);
    acc = helper_197_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4352);
    acc = helper_197_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4353);
    acc = helper_197_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4354);
    acc = helper_197_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4355);
    acc = helper_197_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4356);
    acc = helper_197_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4357);
    acc = helper_197_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4358);
    acc = helper_197_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4359);
    acc = helper_197_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4360);
    acc = helper_197_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4361);
    acc = helper_197_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4362);
    acc = helper_197_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4363);
    acc = helper_197_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4364);
    acc = helper_197_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4365);
    acc = helper_197_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4366);
    acc = helper_197_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4367);
    acc = helper_197_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4368);
    acc = helper_197_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4369);
    acc = helper_197_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4370);
    acc = helper_197_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4371);
    acc = helper_197_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4372);
    acc = helper_197_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4373);
    acc = helper_197_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4374);
    acc = helper_197_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4375);
    acc = helper_197_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4376);
    acc = helper_197_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4377);
    acc = helper_197_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4378);
    acc = helper_197_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4379);
    acc = helper_197_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4380);
    acc = helper_197_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4381);
    acc = helper_197_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4382);
    acc = helper_197_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4383);
    acc = helper_197_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4384);
    acc
}

pub fn helper_197_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(197);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6107)
}

pub fn helper_197_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(198);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6108)
}

pub fn helper_197_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(199);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6109)
}

pub fn helper_197_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(200);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6110)
}

pub fn helper_197_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(201);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6111)
}

pub fn helper_197_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(202);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6112)
}

pub fn helper_197_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(203);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6113)
}

pub fn helper_197_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(204);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6114)
}

pub fn helper_197_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(205);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6115)
}

pub fn helper_197_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(206);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6116)
}

pub fn helper_197_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(207);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6117)
}

pub fn helper_197_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(208);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6118)
}

pub fn helper_197_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(209);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6119)
}

pub fn helper_197_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(210);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6120)
}

pub fn helper_197_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(211);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6121)
}

pub fn helper_197_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(212);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6122)
}

pub fn helper_197_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(213);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6123)
}

pub fn helper_197_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(214);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6124)
}

pub fn helper_197_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(215);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6125)
}

pub fn helper_197_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(216);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6126)
}

pub fn helper_197_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(217);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6127)
}

pub fn helper_197_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(218);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6128)
}

pub fn helper_197_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(219);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6129)
}

pub fn helper_197_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(220);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6130)
}

pub fn helper_197_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(221);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6131)
}

pub fn helper_197_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(222);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6132)
}

pub fn helper_197_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(223);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6133)
}

pub fn helper_197_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(224);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6134)
}

pub fn helper_197_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(225);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6135)
}

pub fn helper_197_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(226);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6136)
}

pub fn helper_197_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(227);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6137)
}

pub fn helper_197_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(228);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6138)
}

pub fn helper_197_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(229);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6139)
}

pub fn helper_197_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(230);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6140)
}

pub fn helper_197_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(231);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6141)
}

pub fn helper_197_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(232);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6142)
}
