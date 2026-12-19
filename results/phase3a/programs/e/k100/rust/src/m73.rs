pub fn mix_73(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(90);
    acc = helper_73_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2241);
    acc = helper_73_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2242);
    acc = helper_73_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2243);
    acc = helper_73_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2244);
    acc = helper_73_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2245);
    acc = helper_73_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2246);
    acc = helper_73_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2247);
    acc = helper_73_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2248);
    acc = helper_73_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2249);
    acc = helper_73_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2250);
    acc = helper_73_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2251);
    acc = helper_73_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2252);
    acc = helper_73_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2253);
    acc = helper_73_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2254);
    acc = helper_73_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2255);
    acc = helper_73_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2256);
    acc = helper_73_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2257);
    acc = helper_73_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2258);
    acc = helper_73_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2259);
    acc = helper_73_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2260);
    acc = helper_73_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2261);
    acc = helper_73_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2262);
    acc = helper_73_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2263);
    acc = helper_73_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2264);
    acc = helper_73_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2265);
    acc = helper_73_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2266);
    acc = helper_73_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2267);
    acc = helper_73_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2268);
    acc = helper_73_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2269);
    acc = helper_73_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2270);
    acc = helper_73_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2271);
    acc = helper_73_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2272);
    acc = helper_73_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2273);
    acc = helper_73_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2274);
    acc = helper_73_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2275);
    acc = helper_73_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2276);
    acc
}

pub fn helper_73_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(73);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2263)
}

pub fn helper_73_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(74);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2264)
}

pub fn helper_73_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(75);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2265)
}

pub fn helper_73_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(76);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2266)
}

pub fn helper_73_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(77);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2267)
}

pub fn helper_73_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(78);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2268)
}

pub fn helper_73_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(79);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2269)
}

pub fn helper_73_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(80);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2270)
}

pub fn helper_73_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(81);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2271)
}

pub fn helper_73_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(82);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2272)
}

pub fn helper_73_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(83);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2273)
}

pub fn helper_73_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(84);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2274)
}

pub fn helper_73_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(85);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2275)
}

pub fn helper_73_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(86);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2276)
}

pub fn helper_73_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(87);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2277)
}

pub fn helper_73_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(88);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2278)
}

pub fn helper_73_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(89);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2279)
}

pub fn helper_73_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(90);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2280)
}

pub fn helper_73_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(91);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2281)
}

pub fn helper_73_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(92);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2282)
}

pub fn helper_73_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(93);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2283)
}

pub fn helper_73_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(94);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2284)
}

pub fn helper_73_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(95);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2285)
}

pub fn helper_73_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(96);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2286)
}

pub fn helper_73_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(97);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2287)
}

pub fn helper_73_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(98);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2288)
}

pub fn helper_73_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(99);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2289)
}

pub fn helper_73_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(100);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2290)
}

pub fn helper_73_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(101);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2291)
}

pub fn helper_73_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(102);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2292)
}

pub fn helper_73_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(103);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2293)
}

pub fn helper_73_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(104);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2294)
}

pub fn helper_73_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(105);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2295)
}

pub fn helper_73_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(106);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2296)
}

pub fn helper_73_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(107);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2297)
}

pub fn helper_73_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(108);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2298)
}
