pub fn mix_89(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(106);
    acc = helper_89_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2513);
    acc = helper_89_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2514);
    acc = helper_89_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2515);
    acc = helper_89_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2516);
    acc = helper_89_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2517);
    acc = helper_89_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2518);
    acc = helper_89_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2519);
    acc = helper_89_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2520);
    acc = helper_89_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2521);
    acc = helper_89_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2522);
    acc = helper_89_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2523);
    acc = helper_89_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2524);
    acc = helper_89_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2525);
    acc = helper_89_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2526);
    acc = helper_89_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2527);
    acc = helper_89_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2528);
    acc = helper_89_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2529);
    acc = helper_89_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2530);
    acc = helper_89_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2531);
    acc = helper_89_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2532);
    acc = helper_89_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2533);
    acc = helper_89_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2534);
    acc = helper_89_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2535);
    acc = helper_89_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2536);
    acc = helper_89_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2537);
    acc = helper_89_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2538);
    acc = helper_89_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2539);
    acc = helper_89_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2540);
    acc = helper_89_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2541);
    acc = helper_89_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2542);
    acc = helper_89_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2543);
    acc = helper_89_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2544);
    acc = helper_89_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2545);
    acc = helper_89_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2546);
    acc = helper_89_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2547);
    acc = helper_89_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2548);
    acc
}

pub fn helper_89_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(89);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2759)
}

pub fn helper_89_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(90);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2760)
}

pub fn helper_89_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(91);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2761)
}

pub fn helper_89_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(92);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2762)
}

pub fn helper_89_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(93);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2763)
}

pub fn helper_89_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(94);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2764)
}

pub fn helper_89_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(95);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2765)
}

pub fn helper_89_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(96);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2766)
}

pub fn helper_89_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(97);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2767)
}

pub fn helper_89_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(98);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2768)
}

pub fn helper_89_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(99);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2769)
}

pub fn helper_89_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(100);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2770)
}

pub fn helper_89_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(101);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2771)
}

pub fn helper_89_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(102);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2772)
}

pub fn helper_89_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(103);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2773)
}

pub fn helper_89_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(104);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2774)
}

pub fn helper_89_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(105);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2775)
}

pub fn helper_89_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(106);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2776)
}

pub fn helper_89_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(107);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2777)
}

pub fn helper_89_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(108);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2778)
}

pub fn helper_89_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(109);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2779)
}

pub fn helper_89_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(110);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2780)
}

pub fn helper_89_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(111);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2781)
}

pub fn helper_89_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(112);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2782)
}

pub fn helper_89_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(113);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2783)
}

pub fn helper_89_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(114);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2784)
}

pub fn helper_89_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(115);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2785)
}

pub fn helper_89_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(116);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2786)
}

pub fn helper_89_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(117);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2787)
}

pub fn helper_89_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(118);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2788)
}

pub fn helper_89_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(119);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2789)
}

pub fn helper_89_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(120);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2790)
}

pub fn helper_89_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(121);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2791)
}

pub fn helper_89_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(122);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2792)
}

pub fn helper_89_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(123);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2793)
}

pub fn helper_89_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(124);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2794)
}
