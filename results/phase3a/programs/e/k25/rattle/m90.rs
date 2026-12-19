pub fn mix_90(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(107);
    acc = helper_90_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2530);
    acc = helper_90_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2531);
    acc = helper_90_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2532);
    acc = helper_90_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2533);
    acc = helper_90_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2534);
    acc = helper_90_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2535);
    acc = helper_90_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2536);
    acc = helper_90_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2537);
    acc = helper_90_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2538);
    acc = helper_90_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2539);
    acc = helper_90_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2540);
    acc = helper_90_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2541);
    acc = helper_90_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2542);
    acc = helper_90_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2543);
    acc = helper_90_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2544);
    acc = helper_90_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2545);
    acc = helper_90_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2546);
    acc = helper_90_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2547);
    acc = helper_90_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2548);
    acc = helper_90_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2549);
    acc = helper_90_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2550);
    acc = helper_90_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2551);
    acc = helper_90_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2552);
    acc = helper_90_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2553);
    acc = helper_90_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2554);
    acc = helper_90_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2555);
    acc = helper_90_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2556);
    acc = helper_90_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2557);
    acc = helper_90_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2558);
    acc = helper_90_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2559);
    acc = helper_90_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2560);
    acc = helper_90_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2561);
    acc = helper_90_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2562);
    acc = helper_90_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2563);
    acc = helper_90_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2564);
    acc = helper_90_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2565);
    acc
}

pub fn helper_90_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(90);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2790)
}

pub fn helper_90_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(91);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2791)
}

pub fn helper_90_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(92);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2792)
}

pub fn helper_90_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(93);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2793)
}

pub fn helper_90_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(94);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2794)
}

pub fn helper_90_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(95);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2795)
}

pub fn helper_90_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(96);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2796)
}

pub fn helper_90_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(97);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2797)
}

pub fn helper_90_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(98);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2798)
}

pub fn helper_90_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(99);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2799)
}

pub fn helper_90_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(100);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2800)
}

pub fn helper_90_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(101);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2801)
}

pub fn helper_90_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(102);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2802)
}

pub fn helper_90_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(103);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2803)
}

pub fn helper_90_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(104);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2804)
}

pub fn helper_90_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(105);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2805)
}

pub fn helper_90_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(106);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2806)
}

pub fn helper_90_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(107);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2807)
}

pub fn helper_90_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(108);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2808)
}

pub fn helper_90_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(109);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2809)
}

pub fn helper_90_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(110);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2810)
}

pub fn helper_90_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(111);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2811)
}

pub fn helper_90_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(112);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2812)
}

pub fn helper_90_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(113);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2813)
}

pub fn helper_90_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(114);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2814)
}

pub fn helper_90_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(115);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2815)
}

pub fn helper_90_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(116);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2816)
}

pub fn helper_90_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(117);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2817)
}

pub fn helper_90_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(118);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2818)
}

pub fn helper_90_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(119);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2819)
}

pub fn helper_90_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(120);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2820)
}

pub fn helper_90_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(121);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2821)
}

pub fn helper_90_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(122);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2822)
}

pub fn helper_90_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(123);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2823)
}

pub fn helper_90_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(124);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2824)
}

pub fn helper_90_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(125);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2825)
}
