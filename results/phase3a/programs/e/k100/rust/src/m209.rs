pub fn mix_209(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(226);
    acc = helper_209_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4553);
    acc = helper_209_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4554);
    acc = helper_209_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4555);
    acc = helper_209_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4556);
    acc = helper_209_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4557);
    acc = helper_209_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4558);
    acc = helper_209_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4559);
    acc = helper_209_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4560);
    acc = helper_209_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4561);
    acc = helper_209_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4562);
    acc = helper_209_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4563);
    acc = helper_209_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4564);
    acc = helper_209_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4565);
    acc = helper_209_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4566);
    acc = helper_209_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4567);
    acc = helper_209_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4568);
    acc = helper_209_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4569);
    acc = helper_209_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4570);
    acc = helper_209_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4571);
    acc = helper_209_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4572);
    acc = helper_209_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4573);
    acc = helper_209_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4574);
    acc = helper_209_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4575);
    acc = helper_209_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4576);
    acc = helper_209_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4577);
    acc = helper_209_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4578);
    acc = helper_209_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4579);
    acc = helper_209_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4580);
    acc = helper_209_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4581);
    acc = helper_209_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4582);
    acc = helper_209_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4583);
    acc = helper_209_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4584);
    acc = helper_209_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4585);
    acc = helper_209_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4586);
    acc = helper_209_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4587);
    acc = helper_209_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4588);
    acc
}

pub fn helper_209_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(209);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6479)
}

pub fn helper_209_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(210);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6480)
}

pub fn helper_209_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(211);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6481)
}

pub fn helper_209_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(212);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6482)
}

pub fn helper_209_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(213);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6483)
}

pub fn helper_209_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(214);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6484)
}

pub fn helper_209_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(215);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6485)
}

pub fn helper_209_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(216);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6486)
}

pub fn helper_209_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(217);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6487)
}

pub fn helper_209_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(218);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6488)
}

pub fn helper_209_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(219);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6489)
}

pub fn helper_209_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(220);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6490)
}

pub fn helper_209_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(221);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6491)
}

pub fn helper_209_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(222);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6492)
}

pub fn helper_209_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(223);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6493)
}

pub fn helper_209_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(224);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6494)
}

pub fn helper_209_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(225);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6495)
}

pub fn helper_209_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(226);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6496)
}

pub fn helper_209_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(227);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6497)
}

pub fn helper_209_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(228);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6498)
}

pub fn helper_209_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(229);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6499)
}

pub fn helper_209_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(230);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6500)
}

pub fn helper_209_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(231);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6501)
}

pub fn helper_209_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(232);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6502)
}

pub fn helper_209_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(233);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6503)
}

pub fn helper_209_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(234);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6504)
}

pub fn helper_209_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(235);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6505)
}

pub fn helper_209_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(236);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6506)
}

pub fn helper_209_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(237);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6507)
}

pub fn helper_209_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(238);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6508)
}

pub fn helper_209_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(239);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6509)
}

pub fn helper_209_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(240);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6510)
}

pub fn helper_209_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(241);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6511)
}

pub fn helper_209_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(242);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6512)
}

pub fn helper_209_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(243);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6513)
}

pub fn helper_209_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(244);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6514)
}
