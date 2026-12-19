pub fn mix_79(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(96);
    acc = helper_79_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2343);
    acc = helper_79_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2344);
    acc = helper_79_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2345);
    acc = helper_79_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2346);
    acc = helper_79_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2347);
    acc = helper_79_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2348);
    acc = helper_79_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2349);
    acc = helper_79_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2350);
    acc = helper_79_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2351);
    acc = helper_79_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2352);
    acc = helper_79_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2353);
    acc = helper_79_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2354);
    acc = helper_79_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2355);
    acc = helper_79_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2356);
    acc = helper_79_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2357);
    acc = helper_79_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2358);
    acc = helper_79_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2359);
    acc = helper_79_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2360);
    acc = helper_79_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2361);
    acc = helper_79_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2362);
    acc = helper_79_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2363);
    acc = helper_79_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2364);
    acc = helper_79_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2365);
    acc = helper_79_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2366);
    acc = helper_79_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2367);
    acc = helper_79_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2368);
    acc = helper_79_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2369);
    acc = helper_79_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2370);
    acc = helper_79_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2371);
    acc = helper_79_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2372);
    acc = helper_79_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2373);
    acc = helper_79_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2374);
    acc = helper_79_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2375);
    acc = helper_79_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2376);
    acc = helper_79_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2377);
    acc = helper_79_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2378);
    acc
}

pub fn helper_79_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(79);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2449)
}

pub fn helper_79_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(80);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2450)
}

pub fn helper_79_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(81);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2451)
}

pub fn helper_79_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(82);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2452)
}

pub fn helper_79_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(83);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2453)
}

pub fn helper_79_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(84);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2454)
}

pub fn helper_79_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(85);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2455)
}

pub fn helper_79_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(86);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2456)
}

pub fn helper_79_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(87);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2457)
}

pub fn helper_79_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(88);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2458)
}

pub fn helper_79_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(89);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2459)
}

pub fn helper_79_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(90);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2460)
}

pub fn helper_79_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(91);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2461)
}

pub fn helper_79_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(92);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2462)
}

pub fn helper_79_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(93);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2463)
}

pub fn helper_79_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(94);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2464)
}

pub fn helper_79_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(95);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2465)
}

pub fn helper_79_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(96);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2466)
}

pub fn helper_79_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(97);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2467)
}

pub fn helper_79_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(98);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2468)
}

pub fn helper_79_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(99);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2469)
}

pub fn helper_79_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(100);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2470)
}

pub fn helper_79_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(101);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2471)
}

pub fn helper_79_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(102);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2472)
}

pub fn helper_79_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(103);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2473)
}

pub fn helper_79_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(104);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2474)
}

pub fn helper_79_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(105);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2475)
}

pub fn helper_79_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(106);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2476)
}

pub fn helper_79_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(107);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2477)
}

pub fn helper_79_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(108);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2478)
}

pub fn helper_79_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(109);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2479)
}

pub fn helper_79_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(110);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2480)
}

pub fn helper_79_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(111);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2481)
}

pub fn helper_79_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(112);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2482)
}

pub fn helper_79_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(113);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2483)
}

pub fn helper_79_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(114);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2484)
}
