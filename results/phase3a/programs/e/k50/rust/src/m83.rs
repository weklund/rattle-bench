pub fn mix_83(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(100);
    acc = helper_83_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2411);
    acc = helper_83_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2412);
    acc = helper_83_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2413);
    acc = helper_83_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2414);
    acc = helper_83_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2415);
    acc = helper_83_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2416);
    acc = helper_83_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2417);
    acc = helper_83_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2418);
    acc = helper_83_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2419);
    acc = helper_83_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2420);
    acc = helper_83_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2421);
    acc = helper_83_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2422);
    acc = helper_83_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2423);
    acc = helper_83_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2424);
    acc = helper_83_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2425);
    acc = helper_83_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2426);
    acc = helper_83_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2427);
    acc = helper_83_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2428);
    acc = helper_83_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2429);
    acc = helper_83_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2430);
    acc = helper_83_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2431);
    acc = helper_83_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2432);
    acc = helper_83_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2433);
    acc = helper_83_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2434);
    acc = helper_83_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2435);
    acc = helper_83_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2436);
    acc = helper_83_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2437);
    acc = helper_83_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2438);
    acc = helper_83_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2439);
    acc = helper_83_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2440);
    acc = helper_83_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2441);
    acc = helper_83_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2442);
    acc = helper_83_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2443);
    acc = helper_83_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2444);
    acc = helper_83_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2445);
    acc = helper_83_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2446);
    acc
}

pub fn helper_83_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(83);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2573)
}

pub fn helper_83_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(84);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2574)
}

pub fn helper_83_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(85);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2575)
}

pub fn helper_83_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(86);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2576)
}

pub fn helper_83_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(87);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2577)
}

pub fn helper_83_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(88);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2578)
}

pub fn helper_83_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(89);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2579)
}

pub fn helper_83_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(90);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2580)
}

pub fn helper_83_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(91);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2581)
}

pub fn helper_83_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(92);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2582)
}

pub fn helper_83_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(93);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2583)
}

pub fn helper_83_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(94);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2584)
}

pub fn helper_83_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(95);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2585)
}

pub fn helper_83_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(96);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2586)
}

pub fn helper_83_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(97);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2587)
}

pub fn helper_83_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(98);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2588)
}

pub fn helper_83_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(99);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2589)
}

pub fn helper_83_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(100);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2590)
}

pub fn helper_83_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(101);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2591)
}

pub fn helper_83_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(102);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2592)
}

pub fn helper_83_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(103);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2593)
}

pub fn helper_83_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(104);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2594)
}

pub fn helper_83_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(105);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2595)
}

pub fn helper_83_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(106);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2596)
}

pub fn helper_83_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(107);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2597)
}

pub fn helper_83_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(108);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2598)
}

pub fn helper_83_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(109);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2599)
}

pub fn helper_83_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(110);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2600)
}

pub fn helper_83_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(111);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2601)
}

pub fn helper_83_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(112);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2602)
}

pub fn helper_83_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(113);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2603)
}

pub fn helper_83_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(114);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2604)
}

pub fn helper_83_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(115);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2605)
}

pub fn helper_83_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(116);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2606)
}

pub fn helper_83_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(117);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2607)
}

pub fn helper_83_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(118);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2608)
}
