pub fn mix_82(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(99);
    acc = helper_82_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2394);
    acc = helper_82_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2395);
    acc = helper_82_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2396);
    acc = helper_82_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2397);
    acc = helper_82_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2398);
    acc = helper_82_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2399);
    acc = helper_82_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2400);
    acc = helper_82_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2401);
    acc = helper_82_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2402);
    acc = helper_82_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2403);
    acc = helper_82_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2404);
    acc = helper_82_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2405);
    acc = helper_82_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2406);
    acc = helper_82_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2407);
    acc = helper_82_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2408);
    acc = helper_82_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2409);
    acc = helper_82_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2410);
    acc = helper_82_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2411);
    acc = helper_82_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2412);
    acc = helper_82_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2413);
    acc = helper_82_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2414);
    acc = helper_82_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2415);
    acc = helper_82_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2416);
    acc = helper_82_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2417);
    acc = helper_82_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2418);
    acc = helper_82_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2419);
    acc = helper_82_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2420);
    acc = helper_82_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2421);
    acc = helper_82_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2422);
    acc = helper_82_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2423);
    acc = helper_82_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2424);
    acc = helper_82_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2425);
    acc = helper_82_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2426);
    acc = helper_82_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2427);
    acc = helper_82_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2428);
    acc = helper_82_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2429);
    acc
}

pub fn helper_82_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(82);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2542)
}

pub fn helper_82_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(83);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2543)
}

pub fn helper_82_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(84);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2544)
}

pub fn helper_82_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(85);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2545)
}

pub fn helper_82_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(86);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2546)
}

pub fn helper_82_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(87);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2547)
}

pub fn helper_82_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(88);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2548)
}

pub fn helper_82_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(89);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2549)
}

pub fn helper_82_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(90);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2550)
}

pub fn helper_82_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(91);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2551)
}

pub fn helper_82_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(92);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2552)
}

pub fn helper_82_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(93);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2553)
}

pub fn helper_82_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(94);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2554)
}

pub fn helper_82_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(95);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2555)
}

pub fn helper_82_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(96);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2556)
}

pub fn helper_82_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(97);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2557)
}

pub fn helper_82_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(98);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2558)
}

pub fn helper_82_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(99);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2559)
}

pub fn helper_82_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(100);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2560)
}

pub fn helper_82_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(101);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2561)
}

pub fn helper_82_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(102);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2562)
}

pub fn helper_82_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(103);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2563)
}

pub fn helper_82_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(104);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2564)
}

pub fn helper_82_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(105);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2565)
}

pub fn helper_82_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(106);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2566)
}

pub fn helper_82_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(107);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2567)
}

pub fn helper_82_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(108);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2568)
}

pub fn helper_82_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(109);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2569)
}

pub fn helper_82_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(110);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2570)
}

pub fn helper_82_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(111);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2571)
}

pub fn helper_82_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(112);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2572)
}

pub fn helper_82_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(113);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2573)
}

pub fn helper_82_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(114);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2574)
}

pub fn helper_82_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(115);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2575)
}

pub fn helper_82_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(116);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2576)
}

pub fn helper_82_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(117);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2577)
}
