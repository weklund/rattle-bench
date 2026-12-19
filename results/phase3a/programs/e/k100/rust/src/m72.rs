pub fn mix_72(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(89);
    acc = helper_72_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2224);
    acc = helper_72_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2225);
    acc = helper_72_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2226);
    acc = helper_72_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2227);
    acc = helper_72_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2228);
    acc = helper_72_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2229);
    acc = helper_72_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2230);
    acc = helper_72_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2231);
    acc = helper_72_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2232);
    acc = helper_72_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2233);
    acc = helper_72_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2234);
    acc = helper_72_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2235);
    acc = helper_72_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2236);
    acc = helper_72_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2237);
    acc = helper_72_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2238);
    acc = helper_72_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2239);
    acc = helper_72_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2240);
    acc = helper_72_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2241);
    acc = helper_72_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2242);
    acc = helper_72_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2243);
    acc = helper_72_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2244);
    acc = helper_72_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2245);
    acc = helper_72_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2246);
    acc = helper_72_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2247);
    acc = helper_72_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2248);
    acc = helper_72_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2249);
    acc = helper_72_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2250);
    acc = helper_72_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2251);
    acc = helper_72_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2252);
    acc = helper_72_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2253);
    acc = helper_72_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2254);
    acc = helper_72_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2255);
    acc = helper_72_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2256);
    acc = helper_72_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2257);
    acc = helper_72_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2258);
    acc = helper_72_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2259);
    acc
}

pub fn helper_72_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(72);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2232)
}

pub fn helper_72_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(73);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2233)
}

pub fn helper_72_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(74);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2234)
}

pub fn helper_72_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(75);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2235)
}

pub fn helper_72_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(76);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2236)
}

pub fn helper_72_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(77);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2237)
}

pub fn helper_72_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(78);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2238)
}

pub fn helper_72_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(79);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2239)
}

pub fn helper_72_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(80);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2240)
}

pub fn helper_72_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(81);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2241)
}

pub fn helper_72_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(82);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2242)
}

pub fn helper_72_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(83);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2243)
}

pub fn helper_72_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(84);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2244)
}

pub fn helper_72_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(85);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2245)
}

pub fn helper_72_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(86);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2246)
}

pub fn helper_72_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(87);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2247)
}

pub fn helper_72_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(88);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2248)
}

pub fn helper_72_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(89);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2249)
}

pub fn helper_72_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(90);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2250)
}

pub fn helper_72_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(91);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2251)
}

pub fn helper_72_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(92);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2252)
}

pub fn helper_72_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(93);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2253)
}

pub fn helper_72_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(94);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2254)
}

pub fn helper_72_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(95);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2255)
}

pub fn helper_72_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(96);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2256)
}

pub fn helper_72_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(97);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2257)
}

pub fn helper_72_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(98);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2258)
}

pub fn helper_72_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(99);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2259)
}

pub fn helper_72_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(100);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2260)
}

pub fn helper_72_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(101);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2261)
}

pub fn helper_72_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(102);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2262)
}

pub fn helper_72_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(103);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2263)
}

pub fn helper_72_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(104);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2264)
}

pub fn helper_72_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(105);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2265)
}

pub fn helper_72_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(106);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2266)
}

pub fn helper_72_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(107);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2267)
}
