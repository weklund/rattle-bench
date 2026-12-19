pub fn mix_201(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(218);
    acc = helper_201_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4417);
    acc = helper_201_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4418);
    acc = helper_201_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4419);
    acc = helper_201_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4420);
    acc = helper_201_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4421);
    acc = helper_201_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4422);
    acc = helper_201_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4423);
    acc = helper_201_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4424);
    acc = helper_201_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4425);
    acc = helper_201_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4426);
    acc = helper_201_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4427);
    acc = helper_201_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4428);
    acc = helper_201_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4429);
    acc = helper_201_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4430);
    acc = helper_201_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4431);
    acc = helper_201_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4432);
    acc = helper_201_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4433);
    acc = helper_201_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4434);
    acc = helper_201_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4435);
    acc = helper_201_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4436);
    acc = helper_201_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4437);
    acc = helper_201_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4438);
    acc = helper_201_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4439);
    acc = helper_201_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4440);
    acc = helper_201_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4441);
    acc = helper_201_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4442);
    acc = helper_201_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4443);
    acc = helper_201_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4444);
    acc = helper_201_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4445);
    acc = helper_201_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4446);
    acc = helper_201_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4447);
    acc = helper_201_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4448);
    acc = helper_201_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4449);
    acc = helper_201_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4450);
    acc = helper_201_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4451);
    acc = helper_201_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4452);
    acc
}

pub fn helper_201_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(201);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6231)
}

pub fn helper_201_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(202);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6232)
}

pub fn helper_201_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(203);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6233)
}

pub fn helper_201_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(204);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6234)
}

pub fn helper_201_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(205);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6235)
}

pub fn helper_201_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(206);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6236)
}

pub fn helper_201_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(207);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6237)
}

pub fn helper_201_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(208);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6238)
}

pub fn helper_201_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(209);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6239)
}

pub fn helper_201_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(210);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6240)
}

pub fn helper_201_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(211);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6241)
}

pub fn helper_201_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(212);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6242)
}

pub fn helper_201_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(213);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6243)
}

pub fn helper_201_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(214);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6244)
}

pub fn helper_201_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(215);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6245)
}

pub fn helper_201_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(216);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6246)
}

pub fn helper_201_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(217);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6247)
}

pub fn helper_201_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(218);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6248)
}

pub fn helper_201_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(219);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6249)
}

pub fn helper_201_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(220);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6250)
}

pub fn helper_201_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(221);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6251)
}

pub fn helper_201_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(222);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6252)
}

pub fn helper_201_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(223);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6253)
}

pub fn helper_201_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(224);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6254)
}

pub fn helper_201_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(225);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6255)
}

pub fn helper_201_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(226);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6256)
}

pub fn helper_201_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(227);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6257)
}

pub fn helper_201_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(228);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6258)
}

pub fn helper_201_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(229);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6259)
}

pub fn helper_201_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(230);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6260)
}

pub fn helper_201_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(231);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6261)
}

pub fn helper_201_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(232);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6262)
}

pub fn helper_201_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(233);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6263)
}

pub fn helper_201_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(234);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6264)
}

pub fn helper_201_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(235);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6265)
}

pub fn helper_201_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(236);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6266)
}
