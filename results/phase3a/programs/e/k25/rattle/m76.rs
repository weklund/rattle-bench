pub fn mix_76(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(93);
    acc = helper_76_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2292);
    acc = helper_76_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2293);
    acc = helper_76_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2294);
    acc = helper_76_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2295);
    acc = helper_76_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2296);
    acc = helper_76_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2297);
    acc = helper_76_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2298);
    acc = helper_76_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2299);
    acc = helper_76_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2300);
    acc = helper_76_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2301);
    acc = helper_76_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2302);
    acc = helper_76_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2303);
    acc = helper_76_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2304);
    acc = helper_76_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2305);
    acc = helper_76_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2306);
    acc = helper_76_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2307);
    acc = helper_76_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2308);
    acc = helper_76_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2309);
    acc = helper_76_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2310);
    acc = helper_76_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2311);
    acc = helper_76_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2312);
    acc = helper_76_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2313);
    acc = helper_76_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2314);
    acc = helper_76_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2315);
    acc = helper_76_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2316);
    acc = helper_76_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2317);
    acc = helper_76_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2318);
    acc = helper_76_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2319);
    acc = helper_76_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2320);
    acc = helper_76_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2321);
    acc = helper_76_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2322);
    acc = helper_76_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2323);
    acc = helper_76_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2324);
    acc = helper_76_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2325);
    acc = helper_76_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2326);
    acc = helper_76_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2327);
    acc
}

pub fn helper_76_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(76);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2356)
}

pub fn helper_76_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(77);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2357)
}

pub fn helper_76_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(78);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2358)
}

pub fn helper_76_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(79);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2359)
}

pub fn helper_76_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(80);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2360)
}

pub fn helper_76_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(81);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2361)
}

pub fn helper_76_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(82);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2362)
}

pub fn helper_76_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(83);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2363)
}

pub fn helper_76_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(84);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2364)
}

pub fn helper_76_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(85);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2365)
}

pub fn helper_76_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(86);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2366)
}

pub fn helper_76_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(87);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2367)
}

pub fn helper_76_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(88);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2368)
}

pub fn helper_76_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(89);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2369)
}

pub fn helper_76_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(90);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2370)
}

pub fn helper_76_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(91);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2371)
}

pub fn helper_76_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(92);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2372)
}

pub fn helper_76_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(93);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2373)
}

pub fn helper_76_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(94);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2374)
}

pub fn helper_76_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(95);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2375)
}

pub fn helper_76_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(96);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2376)
}

pub fn helper_76_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(97);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2377)
}

pub fn helper_76_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(98);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2378)
}

pub fn helper_76_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(99);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2379)
}

pub fn helper_76_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(100);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2380)
}

pub fn helper_76_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(101);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2381)
}

pub fn helper_76_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(102);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2382)
}

pub fn helper_76_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(103);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2383)
}

pub fn helper_76_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(104);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2384)
}

pub fn helper_76_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(105);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2385)
}

pub fn helper_76_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(106);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2386)
}

pub fn helper_76_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(107);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2387)
}

pub fn helper_76_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(108);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2388)
}

pub fn helper_76_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(109);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2389)
}

pub fn helper_76_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(110);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2390)
}

pub fn helper_76_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(111);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2391)
}
