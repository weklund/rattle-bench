pub fn mix_85(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(102);
    acc = helper_85_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2445);
    acc = helper_85_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2446);
    acc = helper_85_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2447);
    acc = helper_85_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2448);
    acc = helper_85_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2449);
    acc = helper_85_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2450);
    acc = helper_85_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2451);
    acc = helper_85_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2452);
    acc = helper_85_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2453);
    acc = helper_85_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2454);
    acc = helper_85_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2455);
    acc = helper_85_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2456);
    acc = helper_85_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2457);
    acc = helper_85_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2458);
    acc = helper_85_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2459);
    acc = helper_85_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2460);
    acc = helper_85_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2461);
    acc = helper_85_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2462);
    acc = helper_85_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2463);
    acc = helper_85_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2464);
    acc = helper_85_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2465);
    acc = helper_85_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2466);
    acc = helper_85_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2467);
    acc = helper_85_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2468);
    acc = helper_85_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2469);
    acc = helper_85_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2470);
    acc = helper_85_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2471);
    acc = helper_85_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2472);
    acc = helper_85_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2473);
    acc = helper_85_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2474);
    acc = helper_85_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2475);
    acc = helper_85_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2476);
    acc = helper_85_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2477);
    acc = helper_85_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2478);
    acc = helper_85_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2479);
    acc = helper_85_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2480);
    acc
}

pub fn helper_85_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(85);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2635)
}

pub fn helper_85_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(86);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2636)
}

pub fn helper_85_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(87);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2637)
}

pub fn helper_85_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(88);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2638)
}

pub fn helper_85_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(89);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2639)
}

pub fn helper_85_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(90);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2640)
}

pub fn helper_85_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(91);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2641)
}

pub fn helper_85_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(92);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2642)
}

pub fn helper_85_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(93);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2643)
}

pub fn helper_85_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(94);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2644)
}

pub fn helper_85_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(95);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2645)
}

pub fn helper_85_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(96);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2646)
}

pub fn helper_85_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(97);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2647)
}

pub fn helper_85_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(98);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2648)
}

pub fn helper_85_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(99);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2649)
}

pub fn helper_85_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(100);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2650)
}

pub fn helper_85_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(101);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2651)
}

pub fn helper_85_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(102);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2652)
}

pub fn helper_85_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(103);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2653)
}

pub fn helper_85_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(104);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2654)
}

pub fn helper_85_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(105);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2655)
}

pub fn helper_85_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(106);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2656)
}

pub fn helper_85_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(107);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2657)
}

pub fn helper_85_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(108);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2658)
}

pub fn helper_85_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(109);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2659)
}

pub fn helper_85_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(110);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2660)
}

pub fn helper_85_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(111);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2661)
}

pub fn helper_85_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(112);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2662)
}

pub fn helper_85_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(113);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2663)
}

pub fn helper_85_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(114);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2664)
}

pub fn helper_85_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(115);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2665)
}

pub fn helper_85_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(116);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2666)
}

pub fn helper_85_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(117);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2667)
}

pub fn helper_85_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(118);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2668)
}

pub fn helper_85_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(119);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2669)
}

pub fn helper_85_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(120);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2670)
}
