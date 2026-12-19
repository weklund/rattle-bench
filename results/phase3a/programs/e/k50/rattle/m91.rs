pub fn mix_91(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(108);
    acc = helper_91_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2547);
    acc = helper_91_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2548);
    acc = helper_91_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2549);
    acc = helper_91_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2550);
    acc = helper_91_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2551);
    acc = helper_91_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2552);
    acc = helper_91_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2553);
    acc = helper_91_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2554);
    acc = helper_91_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2555);
    acc = helper_91_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2556);
    acc = helper_91_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2557);
    acc = helper_91_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2558);
    acc = helper_91_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2559);
    acc = helper_91_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2560);
    acc = helper_91_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2561);
    acc = helper_91_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2562);
    acc = helper_91_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2563);
    acc = helper_91_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2564);
    acc = helper_91_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2565);
    acc = helper_91_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2566);
    acc = helper_91_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2567);
    acc = helper_91_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2568);
    acc = helper_91_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2569);
    acc = helper_91_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2570);
    acc = helper_91_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2571);
    acc = helper_91_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2572);
    acc = helper_91_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2573);
    acc = helper_91_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2574);
    acc = helper_91_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2575);
    acc = helper_91_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2576);
    acc = helper_91_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2577);
    acc = helper_91_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2578);
    acc = helper_91_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2579);
    acc = helper_91_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2580);
    acc = helper_91_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2581);
    acc = helper_91_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2582);
    acc
}

pub fn helper_91_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(91);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2821)
}

pub fn helper_91_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(92);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2822)
}

pub fn helper_91_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(93);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2823)
}

pub fn helper_91_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(94);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2824)
}

pub fn helper_91_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(95);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2825)
}

pub fn helper_91_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(96);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2826)
}

pub fn helper_91_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(97);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2827)
}

pub fn helper_91_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(98);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2828)
}

pub fn helper_91_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(99);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2829)
}

pub fn helper_91_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(100);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2830)
}

pub fn helper_91_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(101);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2831)
}

pub fn helper_91_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(102);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2832)
}

pub fn helper_91_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(103);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2833)
}

pub fn helper_91_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(104);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2834)
}

pub fn helper_91_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(105);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2835)
}

pub fn helper_91_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(106);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2836)
}

pub fn helper_91_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(107);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2837)
}

pub fn helper_91_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(108);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2838)
}

pub fn helper_91_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(109);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2839)
}

pub fn helper_91_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(110);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2840)
}

pub fn helper_91_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(111);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2841)
}

pub fn helper_91_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(112);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2842)
}

pub fn helper_91_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(113);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2843)
}

pub fn helper_91_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(114);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2844)
}

pub fn helper_91_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(115);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2845)
}

pub fn helper_91_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(116);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2846)
}

pub fn helper_91_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(117);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2847)
}

pub fn helper_91_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(118);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2848)
}

pub fn helper_91_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(119);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2849)
}

pub fn helper_91_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(120);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2850)
}

pub fn helper_91_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(121);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2851)
}

pub fn helper_91_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(122);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2852)
}

pub fn helper_91_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(123);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2853)
}

pub fn helper_91_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(124);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2854)
}

pub fn helper_91_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(125);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2855)
}

pub fn helper_91_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(126);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2856)
}
