pub fn mix_200(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(217);
    acc = helper_200_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4400);
    acc = helper_200_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4401);
    acc = helper_200_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4402);
    acc = helper_200_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4403);
    acc = helper_200_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4404);
    acc = helper_200_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4405);
    acc = helper_200_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4406);
    acc = helper_200_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4407);
    acc = helper_200_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4408);
    acc = helper_200_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4409);
    acc = helper_200_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4410);
    acc = helper_200_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4411);
    acc = helper_200_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4412);
    acc = helper_200_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4413);
    acc = helper_200_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4414);
    acc = helper_200_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4415);
    acc = helper_200_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4416);
    acc = helper_200_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4417);
    acc = helper_200_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4418);
    acc = helper_200_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4419);
    acc = helper_200_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4420);
    acc = helper_200_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4421);
    acc = helper_200_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4422);
    acc = helper_200_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4423);
    acc = helper_200_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4424);
    acc = helper_200_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4425);
    acc = helper_200_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4426);
    acc = helper_200_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4427);
    acc = helper_200_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4428);
    acc = helper_200_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4429);
    acc = helper_200_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4430);
    acc = helper_200_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4431);
    acc = helper_200_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4432);
    acc = helper_200_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4433);
    acc = helper_200_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4434);
    acc = helper_200_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4435);
    acc
}

pub fn helper_200_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(200);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6200)
}

pub fn helper_200_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(201);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6201)
}

pub fn helper_200_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(202);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6202)
}

pub fn helper_200_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(203);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6203)
}

pub fn helper_200_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(204);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6204)
}

pub fn helper_200_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(205);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6205)
}

pub fn helper_200_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(206);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6206)
}

pub fn helper_200_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(207);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6207)
}

pub fn helper_200_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(208);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6208)
}

pub fn helper_200_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(209);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6209)
}

pub fn helper_200_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(210);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6210)
}

pub fn helper_200_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(211);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6211)
}

pub fn helper_200_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(212);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6212)
}

pub fn helper_200_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(213);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6213)
}

pub fn helper_200_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(214);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6214)
}

pub fn helper_200_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(215);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6215)
}

pub fn helper_200_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(216);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6216)
}

pub fn helper_200_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(217);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6217)
}

pub fn helper_200_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(218);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6218)
}

pub fn helper_200_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(219);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6219)
}

pub fn helper_200_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(220);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6220)
}

pub fn helper_200_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(221);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6221)
}

pub fn helper_200_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(222);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6222)
}

pub fn helper_200_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(223);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6223)
}

pub fn helper_200_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(224);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6224)
}

pub fn helper_200_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(225);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6225)
}

pub fn helper_200_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(226);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6226)
}

pub fn helper_200_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(227);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6227)
}

pub fn helper_200_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(228);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6228)
}

pub fn helper_200_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(229);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6229)
}

pub fn helper_200_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(230);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6230)
}

pub fn helper_200_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(231);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6231)
}

pub fn helper_200_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(232);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6232)
}

pub fn helper_200_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(233);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6233)
}

pub fn helper_200_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(234);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6234)
}

pub fn helper_200_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(235);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6235)
}
