pub fn mix_80(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(97);
    acc = helper_80_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2360);
    acc = helper_80_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2361);
    acc = helper_80_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2362);
    acc = helper_80_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2363);
    acc = helper_80_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2364);
    acc = helper_80_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2365);
    acc = helper_80_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2366);
    acc = helper_80_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2367);
    acc = helper_80_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2368);
    acc = helper_80_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2369);
    acc = helper_80_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2370);
    acc = helper_80_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2371);
    acc = helper_80_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2372);
    acc = helper_80_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2373);
    acc = helper_80_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2374);
    acc = helper_80_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2375);
    acc = helper_80_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2376);
    acc = helper_80_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2377);
    acc = helper_80_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2378);
    acc = helper_80_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2379);
    acc = helper_80_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2380);
    acc = helper_80_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2381);
    acc = helper_80_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2382);
    acc = helper_80_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2383);
    acc = helper_80_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2384);
    acc = helper_80_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2385);
    acc = helper_80_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2386);
    acc = helper_80_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2387);
    acc = helper_80_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2388);
    acc = helper_80_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2389);
    acc = helper_80_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2390);
    acc = helper_80_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2391);
    acc = helper_80_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2392);
    acc = helper_80_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2393);
    acc = helper_80_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2394);
    acc = helper_80_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2395);
    acc
}

pub fn helper_80_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(80);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2480)
}

pub fn helper_80_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(81);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2481)
}

pub fn helper_80_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(82);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2482)
}

pub fn helper_80_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(83);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2483)
}

pub fn helper_80_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(84);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2484)
}

pub fn helper_80_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(85);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2485)
}

pub fn helper_80_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(86);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2486)
}

pub fn helper_80_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(87);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2487)
}

pub fn helper_80_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(88);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2488)
}

pub fn helper_80_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(89);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2489)
}

pub fn helper_80_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(90);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2490)
}

pub fn helper_80_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(91);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2491)
}

pub fn helper_80_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(92);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2492)
}

pub fn helper_80_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(93);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2493)
}

pub fn helper_80_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(94);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2494)
}

pub fn helper_80_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(95);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2495)
}

pub fn helper_80_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(96);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2496)
}

pub fn helper_80_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(97);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2497)
}

pub fn helper_80_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(98);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2498)
}

pub fn helper_80_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(99);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2499)
}

pub fn helper_80_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(100);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2500)
}

pub fn helper_80_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(101);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2501)
}

pub fn helper_80_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(102);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2502)
}

pub fn helper_80_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(103);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2503)
}

pub fn helper_80_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(104);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2504)
}

pub fn helper_80_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(105);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2505)
}

pub fn helper_80_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(106);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2506)
}

pub fn helper_80_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(107);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2507)
}

pub fn helper_80_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(108);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2508)
}

pub fn helper_80_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(109);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2509)
}

pub fn helper_80_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(110);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2510)
}

pub fn helper_80_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(111);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2511)
}

pub fn helper_80_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(112);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2512)
}

pub fn helper_80_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(113);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2513)
}

pub fn helper_80_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(114);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2514)
}

pub fn helper_80_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(115);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2515)
}
