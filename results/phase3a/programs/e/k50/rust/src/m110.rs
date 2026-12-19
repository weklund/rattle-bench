pub fn mix_110(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(127);
    acc = helper_110_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2870);
    acc = helper_110_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2871);
    acc = helper_110_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2872);
    acc = helper_110_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2873);
    acc = helper_110_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2874);
    acc = helper_110_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 2875);
    acc = helper_110_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 2876);
    acc = helper_110_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 2877);
    acc = helper_110_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 2878);
    acc = helper_110_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 2879);
    acc = helper_110_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 2880);
    acc = helper_110_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 2881);
    acc = helper_110_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 2882);
    acc = helper_110_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 2883);
    acc = helper_110_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 2884);
    acc = helper_110_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 2885);
    acc = helper_110_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 2886);
    acc = helper_110_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 2887);
    acc = helper_110_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 2888);
    acc = helper_110_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 2889);
    acc = helper_110_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 2890);
    acc = helper_110_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 2891);
    acc = helper_110_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 2892);
    acc = helper_110_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 2893);
    acc = helper_110_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 2894);
    acc = helper_110_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 2895);
    acc = helper_110_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 2896);
    acc = helper_110_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 2897);
    acc = helper_110_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 2898);
    acc = helper_110_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 2899);
    acc = helper_110_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 2900);
    acc = helper_110_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 2901);
    acc = helper_110_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 2902);
    acc = helper_110_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 2903);
    acc = helper_110_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 2904);
    acc = helper_110_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 2905);
    acc
}

pub fn helper_110_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(110);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3410)
}

pub fn helper_110_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(111);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3411)
}

pub fn helper_110_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(112);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3412)
}

pub fn helper_110_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(113);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3413)
}

pub fn helper_110_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(114);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3414)
}

pub fn helper_110_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(115);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3415)
}

pub fn helper_110_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(116);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3416)
}

pub fn helper_110_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(117);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3417)
}

pub fn helper_110_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(118);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3418)
}

pub fn helper_110_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(119);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3419)
}

pub fn helper_110_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(120);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3420)
}

pub fn helper_110_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(121);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3421)
}

pub fn helper_110_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(122);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3422)
}

pub fn helper_110_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(123);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3423)
}

pub fn helper_110_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(124);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3424)
}

pub fn helper_110_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(125);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3425)
}

pub fn helper_110_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(126);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3426)
}

pub fn helper_110_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(127);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3427)
}

pub fn helper_110_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(128);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3428)
}

pub fn helper_110_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(129);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3429)
}

pub fn helper_110_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(130);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3430)
}

pub fn helper_110_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(131);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3431)
}

pub fn helper_110_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(132);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3432)
}

pub fn helper_110_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(133);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3433)
}

pub fn helper_110_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(134);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3434)
}

pub fn helper_110_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(135);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3435)
}

pub fn helper_110_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(136);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3436)
}

pub fn helper_110_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(137);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3437)
}

pub fn helper_110_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(138);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3438)
}

pub fn helper_110_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(139);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3439)
}

pub fn helper_110_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(140);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3440)
}

pub fn helper_110_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(141);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3441)
}

pub fn helper_110_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(142);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3442)
}

pub fn helper_110_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(143);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3443)
}

pub fn helper_110_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(144);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3444)
}

pub fn helper_110_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(145);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3445)
}
