pub fn mix_70(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(87);
    acc = helper_70_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2190);
    acc = helper_70_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2191);
    acc = helper_70_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2192);
    acc = helper_70_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2193);
    acc = helper_70_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2194);
    acc = helper_70_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2195);
    acc = helper_70_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2196);
    acc = helper_70_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2197);
    acc = helper_70_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2198);
    acc = helper_70_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2199);
    acc = helper_70_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2200);
    acc = helper_70_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2201);
    acc = helper_70_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2202);
    acc = helper_70_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2203);
    acc = helper_70_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2204);
    acc = helper_70_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2205);
    acc = helper_70_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2206);
    acc = helper_70_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2207);
    acc = helper_70_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2208);
    acc = helper_70_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2209);
    acc = helper_70_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2210);
    acc = helper_70_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2211);
    acc = helper_70_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2212);
    acc = helper_70_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2213);
    acc = helper_70_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2214);
    acc = helper_70_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2215);
    acc = helper_70_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2216);
    acc = helper_70_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2217);
    acc = helper_70_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2218);
    acc = helper_70_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2219);
    acc = helper_70_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2220);
    acc = helper_70_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2221);
    acc = helper_70_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2222);
    acc = helper_70_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2223);
    acc = helper_70_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2224);
    acc = helper_70_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2225);
    acc
}

pub fn helper_70_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(70);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2170)
}

pub fn helper_70_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(71);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2171)
}

pub fn helper_70_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(72);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2172)
}

pub fn helper_70_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(73);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2173)
}

pub fn helper_70_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(74);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2174)
}

pub fn helper_70_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(75);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2175)
}

pub fn helper_70_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(76);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2176)
}

pub fn helper_70_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(77);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2177)
}

pub fn helper_70_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(78);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2178)
}

pub fn helper_70_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(79);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2179)
}

pub fn helper_70_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(80);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2180)
}

pub fn helper_70_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(81);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2181)
}

pub fn helper_70_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(82);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2182)
}

pub fn helper_70_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(83);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2183)
}

pub fn helper_70_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(84);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2184)
}

pub fn helper_70_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(85);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2185)
}

pub fn helper_70_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(86);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2186)
}

pub fn helper_70_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(87);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2187)
}

pub fn helper_70_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(88);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2188)
}

pub fn helper_70_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(89);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2189)
}

pub fn helper_70_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(90);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2190)
}

pub fn helper_70_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(91);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2191)
}

pub fn helper_70_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(92);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2192)
}

pub fn helper_70_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(93);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2193)
}

pub fn helper_70_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(94);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2194)
}

pub fn helper_70_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(95);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2195)
}

pub fn helper_70_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(96);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2196)
}

pub fn helper_70_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(97);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2197)
}

pub fn helper_70_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(98);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2198)
}

pub fn helper_70_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(99);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2199)
}

pub fn helper_70_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(100);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2200)
}

pub fn helper_70_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(101);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2201)
}

pub fn helper_70_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(102);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2202)
}

pub fn helper_70_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(103);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2203)
}

pub fn helper_70_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(104);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2204)
}

pub fn helper_70_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(105);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2205)
}
