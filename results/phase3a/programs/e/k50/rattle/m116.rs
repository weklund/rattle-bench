pub fn mix_116(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(133);
    acc = helper_116_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2972);
    acc = helper_116_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2973);
    acc = helper_116_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2974);
    acc = helper_116_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2975);
    acc = helper_116_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2976);
    acc = helper_116_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2977);
    acc = helper_116_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2978);
    acc = helper_116_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2979);
    acc = helper_116_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2980);
    acc = helper_116_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2981);
    acc = helper_116_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2982);
    acc = helper_116_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2983);
    acc = helper_116_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2984);
    acc = helper_116_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2985);
    acc = helper_116_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2986);
    acc = helper_116_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2987);
    acc = helper_116_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2988);
    acc = helper_116_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2989);
    acc = helper_116_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2990);
    acc = helper_116_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2991);
    acc = helper_116_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2992);
    acc = helper_116_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2993);
    acc = helper_116_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2994);
    acc = helper_116_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2995);
    acc = helper_116_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2996);
    acc = helper_116_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2997);
    acc = helper_116_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2998);
    acc = helper_116_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2999);
    acc = helper_116_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3000);
    acc = helper_116_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3001);
    acc = helper_116_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3002);
    acc = helper_116_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3003);
    acc = helper_116_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3004);
    acc = helper_116_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3005);
    acc = helper_116_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3006);
    acc = helper_116_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3007);
    acc
}

pub fn helper_116_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(116);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3596)
}

pub fn helper_116_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(117);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3597)
}

pub fn helper_116_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(118);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3598)
}

pub fn helper_116_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(119);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3599)
}

pub fn helper_116_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(120);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3600)
}

pub fn helper_116_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(121);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3601)
}

pub fn helper_116_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(122);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3602)
}

pub fn helper_116_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(123);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3603)
}

pub fn helper_116_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(124);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3604)
}

pub fn helper_116_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(125);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3605)
}

pub fn helper_116_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(126);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3606)
}

pub fn helper_116_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(127);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3607)
}

pub fn helper_116_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(128);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3608)
}

pub fn helper_116_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(129);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3609)
}

pub fn helper_116_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(130);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3610)
}

pub fn helper_116_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(131);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3611)
}

pub fn helper_116_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(132);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3612)
}

pub fn helper_116_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(133);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3613)
}

pub fn helper_116_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(134);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3614)
}

pub fn helper_116_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(135);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3615)
}

pub fn helper_116_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(136);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3616)
}

pub fn helper_116_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(137);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3617)
}

pub fn helper_116_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(138);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3618)
}

pub fn helper_116_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(139);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3619)
}

pub fn helper_116_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(140);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3620)
}

pub fn helper_116_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(141);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3621)
}

pub fn helper_116_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(142);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3622)
}

pub fn helper_116_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(143);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3623)
}

pub fn helper_116_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(144);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3624)
}

pub fn helper_116_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(145);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3625)
}

pub fn helper_116_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(146);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3626)
}

pub fn helper_116_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(147);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3627)
}

pub fn helper_116_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(148);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3628)
}

pub fn helper_116_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(149);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3629)
}

pub fn helper_116_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(150);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3630)
}

pub fn helper_116_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(151);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3631)
}
