pub fn mix_111(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(128);
    acc = helper_111_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2887);
    acc = helper_111_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2888);
    acc = helper_111_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2889);
    acc = helper_111_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2890);
    acc = helper_111_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2891);
    acc = helper_111_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2892);
    acc = helper_111_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2893);
    acc = helper_111_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2894);
    acc = helper_111_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2895);
    acc = helper_111_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2896);
    acc = helper_111_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2897);
    acc = helper_111_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2898);
    acc = helper_111_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2899);
    acc = helper_111_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2900);
    acc = helper_111_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2901);
    acc = helper_111_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2902);
    acc = helper_111_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2903);
    acc = helper_111_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2904);
    acc = helper_111_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2905);
    acc = helper_111_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2906);
    acc = helper_111_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2907);
    acc = helper_111_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2908);
    acc = helper_111_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2909);
    acc = helper_111_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2910);
    acc = helper_111_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2911);
    acc = helper_111_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2912);
    acc = helper_111_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2913);
    acc = helper_111_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2914);
    acc = helper_111_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2915);
    acc = helper_111_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2916);
    acc = helper_111_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2917);
    acc = helper_111_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2918);
    acc = helper_111_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2919);
    acc = helper_111_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2920);
    acc = helper_111_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2921);
    acc = helper_111_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2922);
    acc
}

pub fn helper_111_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(111);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3441)
}

pub fn helper_111_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(112);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3442)
}

pub fn helper_111_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(113);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3443)
}

pub fn helper_111_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(114);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3444)
}

pub fn helper_111_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(115);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3445)
}

pub fn helper_111_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(116);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3446)
}

pub fn helper_111_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(117);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3447)
}

pub fn helper_111_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(118);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3448)
}

pub fn helper_111_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(119);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3449)
}

pub fn helper_111_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(120);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3450)
}

pub fn helper_111_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(121);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3451)
}

pub fn helper_111_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(122);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3452)
}

pub fn helper_111_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(123);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3453)
}

pub fn helper_111_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(124);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3454)
}

pub fn helper_111_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(125);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3455)
}

pub fn helper_111_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(126);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3456)
}

pub fn helper_111_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(127);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3457)
}

pub fn helper_111_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(128);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3458)
}

pub fn helper_111_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(129);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3459)
}

pub fn helper_111_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(130);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3460)
}

pub fn helper_111_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(131);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3461)
}

pub fn helper_111_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(132);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3462)
}

pub fn helper_111_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(133);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3463)
}

pub fn helper_111_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(134);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3464)
}

pub fn helper_111_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(135);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3465)
}

pub fn helper_111_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(136);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3466)
}

pub fn helper_111_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(137);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3467)
}

pub fn helper_111_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(138);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3468)
}

pub fn helper_111_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(139);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3469)
}

pub fn helper_111_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(140);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3470)
}

pub fn helper_111_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(141);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3471)
}

pub fn helper_111_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(142);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3472)
}

pub fn helper_111_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(143);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3473)
}

pub fn helper_111_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(144);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3474)
}

pub fn helper_111_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(145);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3475)
}

pub fn helper_111_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(146);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3476)
}
