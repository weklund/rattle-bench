pub fn mix_71(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(88);
    acc = helper_71_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2207);
    acc = helper_71_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2208);
    acc = helper_71_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2209);
    acc = helper_71_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2210);
    acc = helper_71_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2211);
    acc = helper_71_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2212);
    acc = helper_71_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2213);
    acc = helper_71_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2214);
    acc = helper_71_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2215);
    acc = helper_71_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2216);
    acc = helper_71_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2217);
    acc = helper_71_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2218);
    acc = helper_71_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2219);
    acc = helper_71_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2220);
    acc = helper_71_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2221);
    acc = helper_71_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2222);
    acc = helper_71_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2223);
    acc = helper_71_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2224);
    acc = helper_71_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2225);
    acc = helper_71_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2226);
    acc = helper_71_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2227);
    acc = helper_71_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2228);
    acc = helper_71_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2229);
    acc = helper_71_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2230);
    acc = helper_71_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2231);
    acc = helper_71_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2232);
    acc = helper_71_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2233);
    acc = helper_71_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2234);
    acc = helper_71_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2235);
    acc = helper_71_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2236);
    acc = helper_71_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2237);
    acc = helper_71_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2238);
    acc = helper_71_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2239);
    acc = helper_71_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2240);
    acc = helper_71_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2241);
    acc = helper_71_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2242);
    acc
}

pub fn helper_71_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(71);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2201)
}

pub fn helper_71_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(72);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2202)
}

pub fn helper_71_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(73);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2203)
}

pub fn helper_71_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(74);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2204)
}

pub fn helper_71_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(75);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2205)
}

pub fn helper_71_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(76);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2206)
}

pub fn helper_71_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(77);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2207)
}

pub fn helper_71_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(78);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2208)
}

pub fn helper_71_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(79);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2209)
}

pub fn helper_71_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(80);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2210)
}

pub fn helper_71_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(81);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2211)
}

pub fn helper_71_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(82);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2212)
}

pub fn helper_71_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(83);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2213)
}

pub fn helper_71_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(84);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2214)
}

pub fn helper_71_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(85);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2215)
}

pub fn helper_71_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(86);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2216)
}

pub fn helper_71_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(87);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2217)
}

pub fn helper_71_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(88);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2218)
}

pub fn helper_71_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(89);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2219)
}

pub fn helper_71_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(90);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2220)
}

pub fn helper_71_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(91);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2221)
}

pub fn helper_71_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(92);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2222)
}

pub fn helper_71_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(93);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2223)
}

pub fn helper_71_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(94);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2224)
}

pub fn helper_71_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(95);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2225)
}

pub fn helper_71_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(96);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2226)
}

pub fn helper_71_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(97);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2227)
}

pub fn helper_71_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(98);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2228)
}

pub fn helper_71_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(99);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2229)
}

pub fn helper_71_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(100);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2230)
}

pub fn helper_71_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(101);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2231)
}

pub fn helper_71_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(102);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2232)
}

pub fn helper_71_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(103);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2233)
}

pub fn helper_71_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(104);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2234)
}

pub fn helper_71_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(105);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2235)
}

pub fn helper_71_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(106);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2236)
}
