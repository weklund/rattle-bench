pub fn mix_81(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(98);
    acc = helper_81_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2377);
    acc = helper_81_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2378);
    acc = helper_81_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2379);
    acc = helper_81_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2380);
    acc = helper_81_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2381);
    acc = helper_81_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2382);
    acc = helper_81_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2383);
    acc = helper_81_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2384);
    acc = helper_81_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2385);
    acc = helper_81_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2386);
    acc = helper_81_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2387);
    acc = helper_81_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2388);
    acc = helper_81_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2389);
    acc = helper_81_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2390);
    acc = helper_81_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2391);
    acc = helper_81_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2392);
    acc = helper_81_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2393);
    acc = helper_81_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2394);
    acc = helper_81_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2395);
    acc = helper_81_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2396);
    acc = helper_81_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2397);
    acc = helper_81_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2398);
    acc = helper_81_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2399);
    acc = helper_81_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2400);
    acc = helper_81_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2401);
    acc = helper_81_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2402);
    acc = helper_81_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2403);
    acc = helper_81_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2404);
    acc = helper_81_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2405);
    acc = helper_81_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2406);
    acc = helper_81_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2407);
    acc = helper_81_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2408);
    acc = helper_81_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2409);
    acc = helper_81_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2410);
    acc = helper_81_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2411);
    acc = helper_81_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2412);
    acc
}

pub fn helper_81_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(81);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2511)
}

pub fn helper_81_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(82);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2512)
}

pub fn helper_81_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(83);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2513)
}

pub fn helper_81_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(84);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2514)
}

pub fn helper_81_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(85);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2515)
}

pub fn helper_81_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(86);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2516)
}

pub fn helper_81_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(87);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2517)
}

pub fn helper_81_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(88);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2518)
}

pub fn helper_81_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(89);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2519)
}

pub fn helper_81_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(90);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2520)
}

pub fn helper_81_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(91);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2521)
}

pub fn helper_81_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(92);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2522)
}

pub fn helper_81_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(93);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2523)
}

pub fn helper_81_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(94);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2524)
}

pub fn helper_81_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(95);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2525)
}

pub fn helper_81_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(96);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2526)
}

pub fn helper_81_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(97);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2527)
}

pub fn helper_81_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(98);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2528)
}

pub fn helper_81_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(99);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2529)
}

pub fn helper_81_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(100);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2530)
}

pub fn helper_81_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(101);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2531)
}

pub fn helper_81_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(102);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2532)
}

pub fn helper_81_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(103);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2533)
}

pub fn helper_81_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(104);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2534)
}

pub fn helper_81_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(105);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2535)
}

pub fn helper_81_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(106);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2536)
}

pub fn helper_81_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(107);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2537)
}

pub fn helper_81_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(108);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2538)
}

pub fn helper_81_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(109);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2539)
}

pub fn helper_81_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(110);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2540)
}

pub fn helper_81_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(111);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2541)
}

pub fn helper_81_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(112);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2542)
}

pub fn helper_81_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(113);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2543)
}

pub fn helper_81_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(114);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2544)
}

pub fn helper_81_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(115);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2545)
}

pub fn helper_81_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(116);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2546)
}
