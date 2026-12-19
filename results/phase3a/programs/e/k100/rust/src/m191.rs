pub fn mix_191(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(208);
    acc = helper_191_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4247);
    acc = helper_191_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4248);
    acc = helper_191_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4249);
    acc = helper_191_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4250);
    acc = helper_191_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4251);
    acc = helper_191_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4252);
    acc = helper_191_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4253);
    acc = helper_191_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4254);
    acc = helper_191_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4255);
    acc = helper_191_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4256);
    acc = helper_191_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4257);
    acc = helper_191_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4258);
    acc = helper_191_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4259);
    acc = helper_191_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4260);
    acc = helper_191_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4261);
    acc = helper_191_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4262);
    acc = helper_191_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4263);
    acc = helper_191_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4264);
    acc = helper_191_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4265);
    acc = helper_191_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4266);
    acc = helper_191_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4267);
    acc = helper_191_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4268);
    acc = helper_191_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4269);
    acc = helper_191_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4270);
    acc = helper_191_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4271);
    acc = helper_191_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4272);
    acc = helper_191_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4273);
    acc = helper_191_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4274);
    acc = helper_191_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4275);
    acc = helper_191_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4276);
    acc = helper_191_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4277);
    acc = helper_191_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4278);
    acc = helper_191_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4279);
    acc = helper_191_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4280);
    acc = helper_191_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4281);
    acc = helper_191_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4282);
    acc
}

pub fn helper_191_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(191);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5921)
}

pub fn helper_191_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(192);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5922)
}

pub fn helper_191_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(193);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5923)
}

pub fn helper_191_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(194);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5924)
}

pub fn helper_191_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(195);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5925)
}

pub fn helper_191_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(196);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5926)
}

pub fn helper_191_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(197);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5927)
}

pub fn helper_191_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(198);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5928)
}

pub fn helper_191_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(199);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5929)
}

pub fn helper_191_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(200);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5930)
}

pub fn helper_191_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(201);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5931)
}

pub fn helper_191_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(202);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5932)
}

pub fn helper_191_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(203);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5933)
}

pub fn helper_191_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(204);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5934)
}

pub fn helper_191_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(205);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5935)
}

pub fn helper_191_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(206);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5936)
}

pub fn helper_191_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(207);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5937)
}

pub fn helper_191_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(208);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5938)
}

pub fn helper_191_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(209);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5939)
}

pub fn helper_191_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(210);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5940)
}

pub fn helper_191_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(211);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5941)
}

pub fn helper_191_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(212);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5942)
}

pub fn helper_191_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(213);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5943)
}

pub fn helper_191_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(214);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5944)
}

pub fn helper_191_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(215);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5945)
}

pub fn helper_191_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(216);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5946)
}

pub fn helper_191_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(217);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5947)
}

pub fn helper_191_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(218);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5948)
}

pub fn helper_191_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(219);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5949)
}

pub fn helper_191_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(220);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5950)
}

pub fn helper_191_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(221);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5951)
}

pub fn helper_191_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(222);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5952)
}

pub fn helper_191_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(223);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5953)
}

pub fn helper_191_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(224);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5954)
}

pub fn helper_191_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(225);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5955)
}

pub fn helper_191_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(226);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5956)
}
