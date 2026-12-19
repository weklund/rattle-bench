pub fn mix_207(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(224);
    acc = helper_207_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4519);
    acc = helper_207_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4520);
    acc = helper_207_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4521);
    acc = helper_207_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4522);
    acc = helper_207_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4523);
    acc = helper_207_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4524);
    acc = helper_207_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4525);
    acc = helper_207_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4526);
    acc = helper_207_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4527);
    acc = helper_207_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4528);
    acc = helper_207_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4529);
    acc = helper_207_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4530);
    acc = helper_207_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4531);
    acc = helper_207_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4532);
    acc = helper_207_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4533);
    acc = helper_207_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4534);
    acc = helper_207_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4535);
    acc = helper_207_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4536);
    acc = helper_207_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4537);
    acc = helper_207_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4538);
    acc = helper_207_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4539);
    acc = helper_207_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4540);
    acc = helper_207_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4541);
    acc = helper_207_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4542);
    acc = helper_207_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4543);
    acc = helper_207_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4544);
    acc = helper_207_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4545);
    acc = helper_207_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4546);
    acc = helper_207_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4547);
    acc = helper_207_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4548);
    acc = helper_207_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4549);
    acc = helper_207_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4550);
    acc = helper_207_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4551);
    acc = helper_207_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4552);
    acc = helper_207_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4553);
    acc = helper_207_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4554);
    acc
}

pub fn helper_207_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(207);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6417)
}

pub fn helper_207_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(208);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6418)
}

pub fn helper_207_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(209);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6419)
}

pub fn helper_207_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(210);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6420)
}

pub fn helper_207_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(211);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6421)
}

pub fn helper_207_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(212);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6422)
}

pub fn helper_207_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(213);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6423)
}

pub fn helper_207_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(214);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6424)
}

pub fn helper_207_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(215);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6425)
}

pub fn helper_207_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(216);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6426)
}

pub fn helper_207_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(217);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6427)
}

pub fn helper_207_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(218);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6428)
}

pub fn helper_207_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(219);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6429)
}

pub fn helper_207_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(220);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6430)
}

pub fn helper_207_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(221);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6431)
}

pub fn helper_207_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(222);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6432)
}

pub fn helper_207_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(223);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6433)
}

pub fn helper_207_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(224);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6434)
}

pub fn helper_207_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(225);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6435)
}

pub fn helper_207_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(226);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6436)
}

pub fn helper_207_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(227);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6437)
}

pub fn helper_207_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(228);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6438)
}

pub fn helper_207_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(229);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6439)
}

pub fn helper_207_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(230);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6440)
}

pub fn helper_207_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(231);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6441)
}

pub fn helper_207_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(232);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6442)
}

pub fn helper_207_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(233);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6443)
}

pub fn helper_207_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(234);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6444)
}

pub fn helper_207_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(235);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6445)
}

pub fn helper_207_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(236);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6446)
}

pub fn helper_207_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(237);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6447)
}

pub fn helper_207_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(238);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6448)
}

pub fn helper_207_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(239);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6449)
}

pub fn helper_207_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(240);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6450)
}

pub fn helper_207_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(241);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6451)
}

pub fn helper_207_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(242);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6452)
}
