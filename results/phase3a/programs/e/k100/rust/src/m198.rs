pub fn mix_198(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(215);
    acc = helper_198_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4366);
    acc = helper_198_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4367);
    acc = helper_198_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4368);
    acc = helper_198_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4369);
    acc = helper_198_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4370);
    acc = helper_198_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4371);
    acc = helper_198_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4372);
    acc = helper_198_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4373);
    acc = helper_198_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4374);
    acc = helper_198_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4375);
    acc = helper_198_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4376);
    acc = helper_198_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4377);
    acc = helper_198_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4378);
    acc = helper_198_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4379);
    acc = helper_198_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4380);
    acc = helper_198_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4381);
    acc = helper_198_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4382);
    acc = helper_198_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4383);
    acc = helper_198_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4384);
    acc = helper_198_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4385);
    acc = helper_198_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4386);
    acc = helper_198_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4387);
    acc = helper_198_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4388);
    acc = helper_198_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4389);
    acc = helper_198_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4390);
    acc = helper_198_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4391);
    acc = helper_198_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4392);
    acc = helper_198_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4393);
    acc = helper_198_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4394);
    acc = helper_198_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4395);
    acc = helper_198_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4396);
    acc = helper_198_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4397);
    acc = helper_198_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4398);
    acc = helper_198_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4399);
    acc = helper_198_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4400);
    acc = helper_198_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4401);
    acc
}

pub fn helper_198_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(198);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6138)
}

pub fn helper_198_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(199);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6139)
}

pub fn helper_198_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(200);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6140)
}

pub fn helper_198_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(201);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6141)
}

pub fn helper_198_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(202);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6142)
}

pub fn helper_198_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(203);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6143)
}

pub fn helper_198_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(204);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6144)
}

pub fn helper_198_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(205);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6145)
}

pub fn helper_198_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(206);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6146)
}

pub fn helper_198_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(207);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6147)
}

pub fn helper_198_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(208);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6148)
}

pub fn helper_198_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(209);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6149)
}

pub fn helper_198_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(210);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6150)
}

pub fn helper_198_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(211);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6151)
}

pub fn helper_198_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(212);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6152)
}

pub fn helper_198_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(213);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6153)
}

pub fn helper_198_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(214);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6154)
}

pub fn helper_198_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(215);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6155)
}

pub fn helper_198_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(216);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6156)
}

pub fn helper_198_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(217);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6157)
}

pub fn helper_198_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(218);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6158)
}

pub fn helper_198_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(219);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6159)
}

pub fn helper_198_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(220);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6160)
}

pub fn helper_198_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(221);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6161)
}

pub fn helper_198_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(222);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6162)
}

pub fn helper_198_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(223);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6163)
}

pub fn helper_198_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(224);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6164)
}

pub fn helper_198_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(225);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6165)
}

pub fn helper_198_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(226);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6166)
}

pub fn helper_198_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(227);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6167)
}

pub fn helper_198_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(228);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6168)
}

pub fn helper_198_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(229);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6169)
}

pub fn helper_198_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(230);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6170)
}

pub fn helper_198_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(231);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6171)
}

pub fn helper_198_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(232);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6172)
}

pub fn helper_198_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(233);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6173)
}
