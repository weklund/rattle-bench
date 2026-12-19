pub fn mix_115(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(132);
    acc = helper_115_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2955);
    acc = helper_115_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2956);
    acc = helper_115_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2957);
    acc = helper_115_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2958);
    acc = helper_115_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2959);
    acc = helper_115_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2960);
    acc = helper_115_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2961);
    acc = helper_115_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2962);
    acc = helper_115_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2963);
    acc = helper_115_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2964);
    acc = helper_115_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2965);
    acc = helper_115_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2966);
    acc = helper_115_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2967);
    acc = helper_115_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2968);
    acc = helper_115_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2969);
    acc = helper_115_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2970);
    acc = helper_115_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2971);
    acc = helper_115_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2972);
    acc = helper_115_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2973);
    acc = helper_115_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2974);
    acc = helper_115_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2975);
    acc = helper_115_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2976);
    acc = helper_115_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2977);
    acc = helper_115_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2978);
    acc = helper_115_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2979);
    acc = helper_115_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2980);
    acc = helper_115_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2981);
    acc = helper_115_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2982);
    acc = helper_115_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2983);
    acc = helper_115_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2984);
    acc = helper_115_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2985);
    acc = helper_115_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2986);
    acc = helper_115_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2987);
    acc = helper_115_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2988);
    acc = helper_115_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2989);
    acc = helper_115_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2990);
    acc
}

pub fn helper_115_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(115);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3565)
}

pub fn helper_115_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(116);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3566)
}

pub fn helper_115_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(117);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3567)
}

pub fn helper_115_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(118);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3568)
}

pub fn helper_115_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(119);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3569)
}

pub fn helper_115_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(120);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3570)
}

pub fn helper_115_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(121);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3571)
}

pub fn helper_115_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(122);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3572)
}

pub fn helper_115_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(123);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3573)
}

pub fn helper_115_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(124);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3574)
}

pub fn helper_115_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(125);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3575)
}

pub fn helper_115_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(126);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3576)
}

pub fn helper_115_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(127);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3577)
}

pub fn helper_115_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(128);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3578)
}

pub fn helper_115_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(129);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3579)
}

pub fn helper_115_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(130);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3580)
}

pub fn helper_115_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(131);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3581)
}

pub fn helper_115_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(132);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3582)
}

pub fn helper_115_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(133);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3583)
}

pub fn helper_115_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(134);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3584)
}

pub fn helper_115_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(135);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3585)
}

pub fn helper_115_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(136);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3586)
}

pub fn helper_115_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(137);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3587)
}

pub fn helper_115_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(138);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3588)
}

pub fn helper_115_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(139);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3589)
}

pub fn helper_115_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(140);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3590)
}

pub fn helper_115_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(141);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3591)
}

pub fn helper_115_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(142);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3592)
}

pub fn helper_115_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(143);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3593)
}

pub fn helper_115_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(144);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3594)
}

pub fn helper_115_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(145);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3595)
}

pub fn helper_115_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(146);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3596)
}

pub fn helper_115_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(147);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3597)
}

pub fn helper_115_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(148);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3598)
}

pub fn helper_115_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(149);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3599)
}

pub fn helper_115_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(150);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3600)
}
