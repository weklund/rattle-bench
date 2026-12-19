pub fn mix_189(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(206);
    acc = helper_189_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4213);
    acc = helper_189_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4214);
    acc = helper_189_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4215);
    acc = helper_189_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4216);
    acc = helper_189_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4217);
    acc = helper_189_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4218);
    acc = helper_189_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4219);
    acc = helper_189_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4220);
    acc = helper_189_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4221);
    acc = helper_189_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4222);
    acc = helper_189_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4223);
    acc = helper_189_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4224);
    acc = helper_189_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4225);
    acc = helper_189_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4226);
    acc = helper_189_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4227);
    acc = helper_189_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4228);
    acc = helper_189_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4229);
    acc = helper_189_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4230);
    acc = helper_189_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4231);
    acc = helper_189_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4232);
    acc = helper_189_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4233);
    acc = helper_189_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4234);
    acc = helper_189_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4235);
    acc = helper_189_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4236);
    acc = helper_189_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4237);
    acc = helper_189_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4238);
    acc = helper_189_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4239);
    acc = helper_189_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4240);
    acc = helper_189_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4241);
    acc = helper_189_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4242);
    acc = helper_189_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4243);
    acc = helper_189_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4244);
    acc = helper_189_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4245);
    acc = helper_189_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4246);
    acc = helper_189_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4247);
    acc = helper_189_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4248);
    acc
}

pub fn helper_189_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(189);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5859)
}

pub fn helper_189_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(190);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5860)
}

pub fn helper_189_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(191);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5861)
}

pub fn helper_189_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(192);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5862)
}

pub fn helper_189_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(193);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5863)
}

pub fn helper_189_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(194);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5864)
}

pub fn helper_189_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(195);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5865)
}

pub fn helper_189_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(196);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5866)
}

pub fn helper_189_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(197);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5867)
}

pub fn helper_189_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(198);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5868)
}

pub fn helper_189_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(199);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5869)
}

pub fn helper_189_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(200);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5870)
}

pub fn helper_189_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(201);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5871)
}

pub fn helper_189_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(202);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5872)
}

pub fn helper_189_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(203);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5873)
}

pub fn helper_189_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(204);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5874)
}

pub fn helper_189_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(205);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5875)
}

pub fn helper_189_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(206);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5876)
}

pub fn helper_189_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(207);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5877)
}

pub fn helper_189_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(208);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5878)
}

pub fn helper_189_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(209);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5879)
}

pub fn helper_189_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(210);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5880)
}

pub fn helper_189_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(211);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5881)
}

pub fn helper_189_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(212);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5882)
}

pub fn helper_189_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(213);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5883)
}

pub fn helper_189_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(214);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5884)
}

pub fn helper_189_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(215);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5885)
}

pub fn helper_189_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(216);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5886)
}

pub fn helper_189_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(217);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5887)
}

pub fn helper_189_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(218);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5888)
}

pub fn helper_189_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(219);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5889)
}

pub fn helper_189_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(220);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5890)
}

pub fn helper_189_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(221);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5891)
}

pub fn helper_189_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(222);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5892)
}

pub fn helper_189_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(223);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5893)
}

pub fn helper_189_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(224);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5894)
}
