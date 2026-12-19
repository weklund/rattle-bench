pub fn mix_75(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(92);
    acc = helper_75_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2275);
    acc = helper_75_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2276);
    acc = helper_75_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2277);
    acc = helper_75_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2278);
    acc = helper_75_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2279);
    acc = helper_75_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2280);
    acc = helper_75_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2281);
    acc = helper_75_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2282);
    acc = helper_75_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2283);
    acc = helper_75_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2284);
    acc = helper_75_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2285);
    acc = helper_75_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2286);
    acc = helper_75_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2287);
    acc = helper_75_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2288);
    acc = helper_75_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2289);
    acc = helper_75_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2290);
    acc = helper_75_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2291);
    acc = helper_75_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2292);
    acc = helper_75_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2293);
    acc = helper_75_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2294);
    acc = helper_75_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2295);
    acc = helper_75_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2296);
    acc = helper_75_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2297);
    acc = helper_75_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2298);
    acc = helper_75_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2299);
    acc = helper_75_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2300);
    acc = helper_75_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2301);
    acc = helper_75_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2302);
    acc = helper_75_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2303);
    acc = helper_75_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2304);
    acc = helper_75_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2305);
    acc = helper_75_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2306);
    acc = helper_75_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2307);
    acc = helper_75_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2308);
    acc = helper_75_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2309);
    acc = helper_75_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2310);
    acc
}

pub fn helper_75_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(75);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2325)
}

pub fn helper_75_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(76);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2326)
}

pub fn helper_75_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(77);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2327)
}

pub fn helper_75_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(78);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2328)
}

pub fn helper_75_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(79);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2329)
}

pub fn helper_75_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(80);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2330)
}

pub fn helper_75_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(81);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2331)
}

pub fn helper_75_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(82);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2332)
}

pub fn helper_75_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(83);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2333)
}

pub fn helper_75_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(84);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2334)
}

pub fn helper_75_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(85);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2335)
}

pub fn helper_75_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(86);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2336)
}

pub fn helper_75_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(87);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2337)
}

pub fn helper_75_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(88);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2338)
}

pub fn helper_75_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(89);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2339)
}

pub fn helper_75_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(90);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2340)
}

pub fn helper_75_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(91);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2341)
}

pub fn helper_75_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(92);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2342)
}

pub fn helper_75_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(93);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2343)
}

pub fn helper_75_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(94);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2344)
}

pub fn helper_75_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(95);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2345)
}

pub fn helper_75_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(96);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2346)
}

pub fn helper_75_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(97);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2347)
}

pub fn helper_75_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(98);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2348)
}

pub fn helper_75_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(99);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2349)
}

pub fn helper_75_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(100);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2350)
}

pub fn helper_75_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(101);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2351)
}

pub fn helper_75_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(102);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2352)
}

pub fn helper_75_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(103);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2353)
}

pub fn helper_75_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(104);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2354)
}

pub fn helper_75_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(105);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2355)
}

pub fn helper_75_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(106);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2356)
}

pub fn helper_75_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(107);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2357)
}

pub fn helper_75_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(108);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2358)
}

pub fn helper_75_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(109);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2359)
}

pub fn helper_75_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(110);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2360)
}
