pub fn mix_199(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(216);
    acc = helper_199_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4383);
    acc = helper_199_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4384);
    acc = helper_199_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4385);
    acc = helper_199_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4386);
    acc = helper_199_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4387);
    acc = helper_199_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4388);
    acc = helper_199_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4389);
    acc = helper_199_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4390);
    acc = helper_199_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4391);
    acc = helper_199_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4392);
    acc = helper_199_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4393);
    acc = helper_199_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4394);
    acc = helper_199_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4395);
    acc = helper_199_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4396);
    acc = helper_199_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4397);
    acc = helper_199_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4398);
    acc = helper_199_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4399);
    acc = helper_199_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4400);
    acc = helper_199_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4401);
    acc = helper_199_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4402);
    acc = helper_199_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4403);
    acc = helper_199_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4404);
    acc = helper_199_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4405);
    acc = helper_199_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4406);
    acc = helper_199_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4407);
    acc = helper_199_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4408);
    acc = helper_199_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4409);
    acc = helper_199_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4410);
    acc = helper_199_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4411);
    acc = helper_199_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4412);
    acc = helper_199_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4413);
    acc = helper_199_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4414);
    acc = helper_199_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4415);
    acc = helper_199_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4416);
    acc = helper_199_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4417);
    acc = helper_199_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4418);
    acc
}

pub fn helper_199_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(199);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6169)
}

pub fn helper_199_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(200);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6170)
}

pub fn helper_199_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(201);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6171)
}

pub fn helper_199_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(202);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6172)
}

pub fn helper_199_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(203);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6173)
}

pub fn helper_199_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(204);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6174)
}

pub fn helper_199_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(205);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6175)
}

pub fn helper_199_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(206);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6176)
}

pub fn helper_199_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(207);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6177)
}

pub fn helper_199_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(208);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6178)
}

pub fn helper_199_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(209);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6179)
}

pub fn helper_199_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(210);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6180)
}

pub fn helper_199_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(211);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6181)
}

pub fn helper_199_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(212);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6182)
}

pub fn helper_199_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(213);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6183)
}

pub fn helper_199_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(214);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6184)
}

pub fn helper_199_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(215);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6185)
}

pub fn helper_199_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(216);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6186)
}

pub fn helper_199_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(217);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6187)
}

pub fn helper_199_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(218);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6188)
}

pub fn helper_199_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(219);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6189)
}

pub fn helper_199_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(220);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6190)
}

pub fn helper_199_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(221);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6191)
}

pub fn helper_199_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(222);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6192)
}

pub fn helper_199_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(223);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6193)
}

pub fn helper_199_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(224);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6194)
}

pub fn helper_199_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(225);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6195)
}

pub fn helper_199_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(226);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6196)
}

pub fn helper_199_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(227);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6197)
}

pub fn helper_199_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(228);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6198)
}

pub fn helper_199_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(229);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6199)
}

pub fn helper_199_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(230);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6200)
}

pub fn helper_199_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(231);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6201)
}

pub fn helper_199_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(232);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6202)
}

pub fn helper_199_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(233);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6203)
}

pub fn helper_199_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(234);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6204)
}
