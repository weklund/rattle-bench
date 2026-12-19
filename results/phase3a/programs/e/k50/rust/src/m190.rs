pub fn mix_190(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(207);
    acc = helper_190_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4230);
    acc = helper_190_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4231);
    acc = helper_190_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4232);
    acc = helper_190_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4233);
    acc = helper_190_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4234);
    acc = helper_190_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4235);
    acc = helper_190_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4236);
    acc = helper_190_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4237);
    acc = helper_190_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4238);
    acc = helper_190_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4239);
    acc = helper_190_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4240);
    acc = helper_190_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4241);
    acc = helper_190_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4242);
    acc = helper_190_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4243);
    acc = helper_190_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4244);
    acc = helper_190_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4245);
    acc = helper_190_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4246);
    acc = helper_190_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4247);
    acc = helper_190_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4248);
    acc = helper_190_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4249);
    acc = helper_190_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4250);
    acc = helper_190_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4251);
    acc = helper_190_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4252);
    acc = helper_190_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4253);
    acc = helper_190_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4254);
    acc = helper_190_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4255);
    acc = helper_190_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4256);
    acc = helper_190_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4257);
    acc = helper_190_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4258);
    acc = helper_190_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4259);
    acc = helper_190_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4260);
    acc = helper_190_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4261);
    acc = helper_190_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4262);
    acc = helper_190_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4263);
    acc = helper_190_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4264);
    acc = helper_190_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4265);
    acc
}

pub fn helper_190_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(190);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5890)
}

pub fn helper_190_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(191);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5891)
}

pub fn helper_190_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(192);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5892)
}

pub fn helper_190_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(193);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5893)
}

pub fn helper_190_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(194);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5894)
}

pub fn helper_190_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(195);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5895)
}

pub fn helper_190_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(196);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5896)
}

pub fn helper_190_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(197);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5897)
}

pub fn helper_190_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(198);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5898)
}

pub fn helper_190_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(199);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5899)
}

pub fn helper_190_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(200);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5900)
}

pub fn helper_190_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(201);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5901)
}

pub fn helper_190_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(202);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5902)
}

pub fn helper_190_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(203);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5903)
}

pub fn helper_190_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(204);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5904)
}

pub fn helper_190_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(205);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5905)
}

pub fn helper_190_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(206);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5906)
}

pub fn helper_190_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(207);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5907)
}

pub fn helper_190_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(208);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5908)
}

pub fn helper_190_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(209);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5909)
}

pub fn helper_190_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(210);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5910)
}

pub fn helper_190_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(211);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5911)
}

pub fn helper_190_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(212);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5912)
}

pub fn helper_190_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(213);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5913)
}

pub fn helper_190_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(214);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5914)
}

pub fn helper_190_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(215);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5915)
}

pub fn helper_190_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(216);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5916)
}

pub fn helper_190_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(217);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5917)
}

pub fn helper_190_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(218);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5918)
}

pub fn helper_190_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(219);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5919)
}

pub fn helper_190_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(220);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5920)
}

pub fn helper_190_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(221);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5921)
}

pub fn helper_190_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(222);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5922)
}

pub fn helper_190_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(223);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5923)
}

pub fn helper_190_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(224);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5924)
}

pub fn helper_190_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(225);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5925)
}
