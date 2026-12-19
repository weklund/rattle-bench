pub fn mix_95(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(112);
    acc = helper_95_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2615);
    acc = helper_95_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2616);
    acc = helper_95_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2617);
    acc = helper_95_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2618);
    acc = helper_95_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2619);
    acc = helper_95_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2620);
    acc = helper_95_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2621);
    acc = helper_95_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2622);
    acc = helper_95_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2623);
    acc = helper_95_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2624);
    acc = helper_95_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2625);
    acc = helper_95_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2626);
    acc = helper_95_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2627);
    acc = helper_95_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2628);
    acc = helper_95_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2629);
    acc = helper_95_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2630);
    acc = helper_95_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2631);
    acc = helper_95_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2632);
    acc = helper_95_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2633);
    acc = helper_95_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2634);
    acc = helper_95_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2635);
    acc = helper_95_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2636);
    acc = helper_95_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2637);
    acc = helper_95_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2638);
    acc = helper_95_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2639);
    acc = helper_95_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2640);
    acc = helper_95_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2641);
    acc = helper_95_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2642);
    acc = helper_95_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2643);
    acc = helper_95_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2644);
    acc = helper_95_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2645);
    acc = helper_95_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2646);
    acc = helper_95_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2647);
    acc = helper_95_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2648);
    acc = helper_95_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2649);
    acc = helper_95_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2650);
    acc
}

pub fn helper_95_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(95);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2945)
}

pub fn helper_95_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(96);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2946)
}

pub fn helper_95_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(97);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2947)
}

pub fn helper_95_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(98);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2948)
}

pub fn helper_95_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(99);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2949)
}

pub fn helper_95_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(100);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2950)
}

pub fn helper_95_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(101);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2951)
}

pub fn helper_95_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(102);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2952)
}

pub fn helper_95_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(103);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2953)
}

pub fn helper_95_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(104);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2954)
}

pub fn helper_95_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(105);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2955)
}

pub fn helper_95_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(106);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2956)
}

pub fn helper_95_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(107);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2957)
}

pub fn helper_95_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(108);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2958)
}

pub fn helper_95_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(109);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2959)
}

pub fn helper_95_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(110);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2960)
}

pub fn helper_95_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(111);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2961)
}

pub fn helper_95_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(112);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2962)
}

pub fn helper_95_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(113);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2963)
}

pub fn helper_95_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(114);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2964)
}

pub fn helper_95_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(115);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2965)
}

pub fn helper_95_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(116);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 2966)
}

pub fn helper_95_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(117);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 2967)
}

pub fn helper_95_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(118);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 2968)
}

pub fn helper_95_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(119);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 2969)
}

pub fn helper_95_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(120);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 2970)
}

pub fn helper_95_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(121);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 2971)
}

pub fn helper_95_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(122);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 2972)
}

pub fn helper_95_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(123);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 2973)
}

pub fn helper_95_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(124);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 2974)
}

pub fn helper_95_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(125);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 2975)
}

pub fn helper_95_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(126);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 2976)
}

pub fn helper_95_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(127);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 2977)
}

pub fn helper_95_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(128);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 2978)
}

pub fn helper_95_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(129);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 2979)
}

pub fn helper_95_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(130);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 2980)
}
