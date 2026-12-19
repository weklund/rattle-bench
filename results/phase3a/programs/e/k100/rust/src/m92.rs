pub fn mix_92(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(109);
    acc = helper_92_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2564);
    acc = helper_92_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2565);
    acc = helper_92_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2566);
    acc = helper_92_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2567);
    acc = helper_92_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2568);
    acc = helper_92_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2569);
    acc = helper_92_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2570);
    acc = helper_92_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2571);
    acc = helper_92_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2572);
    acc = helper_92_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2573);
    acc = helper_92_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2574);
    acc = helper_92_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2575);
    acc = helper_92_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2576);
    acc = helper_92_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2577);
    acc = helper_92_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2578);
    acc = helper_92_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2579);
    acc = helper_92_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2580);
    acc = helper_92_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2581);
    acc = helper_92_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2582);
    acc = helper_92_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2583);
    acc = helper_92_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2584);
    acc = helper_92_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2585);
    acc = helper_92_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2586);
    acc = helper_92_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2587);
    acc = helper_92_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2588);
    acc = helper_92_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2589);
    acc = helper_92_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2590);
    acc = helper_92_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2591);
    acc = helper_92_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2592);
    acc = helper_92_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2593);
    acc = helper_92_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2594);
    acc = helper_92_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2595);
    acc = helper_92_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2596);
    acc = helper_92_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2597);
    acc = helper_92_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2598);
    acc = helper_92_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2599);
    acc
}

pub fn helper_92_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(92);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2852)
}

pub fn helper_92_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(93);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2853)
}

pub fn helper_92_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(94);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2854)
}

pub fn helper_92_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(95);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2855)
}

pub fn helper_92_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(96);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2856)
}

pub fn helper_92_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(97);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2857)
}

pub fn helper_92_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(98);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2858)
}

pub fn helper_92_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(99);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2859)
}

pub fn helper_92_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(100);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2860)
}

pub fn helper_92_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(101);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2861)
}

pub fn helper_92_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(102);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2862)
}

pub fn helper_92_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(103);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2863)
}

pub fn helper_92_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(104);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2864)
}

pub fn helper_92_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(105);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2865)
}

pub fn helper_92_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(106);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2866)
}

pub fn helper_92_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(107);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2867)
}

pub fn helper_92_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(108);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2868)
}

pub fn helper_92_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(109);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2869)
}

pub fn helper_92_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(110);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2870)
}

pub fn helper_92_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(111);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2871)
}

pub fn helper_92_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(112);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2872)
}

pub fn helper_92_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(113);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2873)
}

pub fn helper_92_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(114);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2874)
}

pub fn helper_92_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(115);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2875)
}

pub fn helper_92_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(116);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2876)
}

pub fn helper_92_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(117);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2877)
}

pub fn helper_92_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(118);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2878)
}

pub fn helper_92_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(119);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2879)
}

pub fn helper_92_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(120);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2880)
}

pub fn helper_92_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(121);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2881)
}

pub fn helper_92_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(122);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2882)
}

pub fn helper_92_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(123);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2883)
}

pub fn helper_92_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(124);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2884)
}

pub fn helper_92_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(125);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2885)
}

pub fn helper_92_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(126);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2886)
}

pub fn helper_92_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(127);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2887)
}
