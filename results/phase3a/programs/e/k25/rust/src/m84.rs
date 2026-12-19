pub fn mix_84(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(101);
    acc = helper_84_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2428);
    acc = helper_84_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2429);
    acc = helper_84_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2430);
    acc = helper_84_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2431);
    acc = helper_84_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2432);
    acc = helper_84_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2433);
    acc = helper_84_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2434);
    acc = helper_84_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2435);
    acc = helper_84_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2436);
    acc = helper_84_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2437);
    acc = helper_84_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2438);
    acc = helper_84_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2439);
    acc = helper_84_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2440);
    acc = helper_84_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2441);
    acc = helper_84_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2442);
    acc = helper_84_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2443);
    acc = helper_84_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2444);
    acc = helper_84_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2445);
    acc = helper_84_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2446);
    acc = helper_84_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2447);
    acc = helper_84_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2448);
    acc = helper_84_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2449);
    acc = helper_84_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2450);
    acc = helper_84_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2451);
    acc = helper_84_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2452);
    acc = helper_84_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2453);
    acc = helper_84_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2454);
    acc = helper_84_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2455);
    acc = helper_84_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2456);
    acc = helper_84_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2457);
    acc = helper_84_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2458);
    acc = helper_84_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2459);
    acc = helper_84_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2460);
    acc = helper_84_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2461);
    acc = helper_84_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2462);
    acc = helper_84_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2463);
    acc
}

pub fn helper_84_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(84);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2604)
}

pub fn helper_84_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(85);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2605)
}

pub fn helper_84_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(86);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2606)
}

pub fn helper_84_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(87);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2607)
}

pub fn helper_84_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(88);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2608)
}

pub fn helper_84_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(89);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2609)
}

pub fn helper_84_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(90);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2610)
}

pub fn helper_84_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(91);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2611)
}

pub fn helper_84_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(92);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2612)
}

pub fn helper_84_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(93);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2613)
}

pub fn helper_84_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(94);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2614)
}

pub fn helper_84_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(95);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2615)
}

pub fn helper_84_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(96);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2616)
}

pub fn helper_84_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(97);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2617)
}

pub fn helper_84_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(98);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2618)
}

pub fn helper_84_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(99);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2619)
}

pub fn helper_84_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(100);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2620)
}

pub fn helper_84_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(101);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2621)
}

pub fn helper_84_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(102);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2622)
}

pub fn helper_84_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(103);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2623)
}

pub fn helper_84_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(104);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2624)
}

pub fn helper_84_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(105);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2625)
}

pub fn helper_84_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(106);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2626)
}

pub fn helper_84_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(107);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2627)
}

pub fn helper_84_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(108);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2628)
}

pub fn helper_84_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(109);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2629)
}

pub fn helper_84_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(110);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2630)
}

pub fn helper_84_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(111);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2631)
}

pub fn helper_84_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(112);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2632)
}

pub fn helper_84_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(113);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2633)
}

pub fn helper_84_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(114);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2634)
}

pub fn helper_84_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(115);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2635)
}

pub fn helper_84_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(116);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2636)
}

pub fn helper_84_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(117);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2637)
}

pub fn helper_84_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(118);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2638)
}

pub fn helper_84_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(119);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2639)
}
