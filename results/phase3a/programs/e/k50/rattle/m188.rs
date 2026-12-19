pub fn mix_188(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(205);
    acc = helper_188_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4196);
    acc = helper_188_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4197);
    acc = helper_188_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4198);
    acc = helper_188_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4199);
    acc = helper_188_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4200);
    acc = helper_188_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4201);
    acc = helper_188_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4202);
    acc = helper_188_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4203);
    acc = helper_188_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4204);
    acc = helper_188_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4205);
    acc = helper_188_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4206);
    acc = helper_188_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4207);
    acc = helper_188_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4208);
    acc = helper_188_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4209);
    acc = helper_188_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4210);
    acc = helper_188_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4211);
    acc = helper_188_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4212);
    acc = helper_188_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4213);
    acc = helper_188_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4214);
    acc = helper_188_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4215);
    acc = helper_188_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4216);
    acc = helper_188_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4217);
    acc = helper_188_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4218);
    acc = helper_188_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4219);
    acc = helper_188_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4220);
    acc = helper_188_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4221);
    acc = helper_188_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4222);
    acc = helper_188_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4223);
    acc = helper_188_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4224);
    acc = helper_188_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4225);
    acc = helper_188_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4226);
    acc = helper_188_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4227);
    acc = helper_188_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4228);
    acc = helper_188_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4229);
    acc = helper_188_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4230);
    acc = helper_188_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4231);
    acc
}

pub fn helper_188_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(188);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5828)
}

pub fn helper_188_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(189);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5829)
}

pub fn helper_188_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(190);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5830)
}

pub fn helper_188_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(191);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5831)
}

pub fn helper_188_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(192);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5832)
}

pub fn helper_188_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(193);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5833)
}

pub fn helper_188_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(194);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5834)
}

pub fn helper_188_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(195);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5835)
}

pub fn helper_188_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(196);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5836)
}

pub fn helper_188_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(197);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5837)
}

pub fn helper_188_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(198);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5838)
}

pub fn helper_188_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(199);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5839)
}

pub fn helper_188_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(200);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5840)
}

pub fn helper_188_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(201);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5841)
}

pub fn helper_188_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(202);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5842)
}

pub fn helper_188_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(203);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5843)
}

pub fn helper_188_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(204);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5844)
}

pub fn helper_188_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(205);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5845)
}

pub fn helper_188_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(206);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5846)
}

pub fn helper_188_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(207);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5847)
}

pub fn helper_188_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(208);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5848)
}

pub fn helper_188_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(209);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5849)
}

pub fn helper_188_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(210);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5850)
}

pub fn helper_188_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(211);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5851)
}

pub fn helper_188_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(212);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5852)
}

pub fn helper_188_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(213);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5853)
}

pub fn helper_188_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(214);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5854)
}

pub fn helper_188_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(215);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5855)
}

pub fn helper_188_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(216);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5856)
}

pub fn helper_188_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(217);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5857)
}

pub fn helper_188_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(218);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5858)
}

pub fn helper_188_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(219);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5859)
}

pub fn helper_188_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(220);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5860)
}

pub fn helper_188_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(221);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5861)
}

pub fn helper_188_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(222);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5862)
}

pub fn helper_188_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(223);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5863)
}
