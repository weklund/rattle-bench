pub fn mix_94(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(111);
    acc = helper_94_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2598);
    acc = helper_94_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2599);
    acc = helper_94_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2600);
    acc = helper_94_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2601);
    acc = helper_94_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2602);
    acc = helper_94_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2603);
    acc = helper_94_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2604);
    acc = helper_94_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2605);
    acc = helper_94_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2606);
    acc = helper_94_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2607);
    acc = helper_94_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2608);
    acc = helper_94_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2609);
    acc = helper_94_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2610);
    acc = helper_94_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2611);
    acc = helper_94_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2612);
    acc = helper_94_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2613);
    acc = helper_94_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2614);
    acc = helper_94_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2615);
    acc = helper_94_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2616);
    acc = helper_94_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2617);
    acc = helper_94_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2618);
    acc = helper_94_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2619);
    acc = helper_94_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2620);
    acc = helper_94_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2621);
    acc = helper_94_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2622);
    acc = helper_94_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2623);
    acc = helper_94_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2624);
    acc = helper_94_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2625);
    acc = helper_94_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2626);
    acc = helper_94_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2627);
    acc = helper_94_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2628);
    acc = helper_94_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2629);
    acc = helper_94_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2630);
    acc = helper_94_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2631);
    acc = helper_94_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2632);
    acc = helper_94_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2633);
    acc
}

pub fn helper_94_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(94);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2914)
}

pub fn helper_94_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(95);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2915)
}

pub fn helper_94_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(96);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2916)
}

pub fn helper_94_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(97);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2917)
}

pub fn helper_94_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(98);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2918)
}

pub fn helper_94_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(99);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2919)
}

pub fn helper_94_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(100);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2920)
}

pub fn helper_94_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(101);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2921)
}

pub fn helper_94_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(102);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2922)
}

pub fn helper_94_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(103);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2923)
}

pub fn helper_94_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(104);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2924)
}

pub fn helper_94_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(105);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2925)
}

pub fn helper_94_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(106);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2926)
}

pub fn helper_94_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(107);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2927)
}

pub fn helper_94_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(108);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2928)
}

pub fn helper_94_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(109);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2929)
}

pub fn helper_94_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(110);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2930)
}

pub fn helper_94_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(111);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2931)
}

pub fn helper_94_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(112);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2932)
}

pub fn helper_94_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(113);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2933)
}

pub fn helper_94_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(114);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2934)
}

pub fn helper_94_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(115);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2935)
}

pub fn helper_94_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(116);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2936)
}

pub fn helper_94_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(117);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2937)
}

pub fn helper_94_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(118);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2938)
}

pub fn helper_94_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(119);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2939)
}

pub fn helper_94_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(120);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2940)
}

pub fn helper_94_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(121);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2941)
}

pub fn helper_94_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(122);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2942)
}

pub fn helper_94_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(123);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2943)
}

pub fn helper_94_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(124);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2944)
}

pub fn helper_94_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(125);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2945)
}

pub fn helper_94_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(126);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2946)
}

pub fn helper_94_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(127);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2947)
}

pub fn helper_94_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(128);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2948)
}

pub fn helper_94_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(129);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2949)
}
