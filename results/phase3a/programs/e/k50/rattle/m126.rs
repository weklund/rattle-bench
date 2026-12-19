pub fn mix_126(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(143);
    acc = helper_126_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3142);
    acc = helper_126_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3143);
    acc = helper_126_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3144);
    acc = helper_126_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3145);
    acc = helper_126_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3146);
    acc = helper_126_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3147);
    acc = helper_126_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3148);
    acc = helper_126_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3149);
    acc = helper_126_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3150);
    acc = helper_126_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3151);
    acc = helper_126_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3152);
    acc = helper_126_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3153);
    acc = helper_126_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3154);
    acc = helper_126_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3155);
    acc = helper_126_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3156);
    acc = helper_126_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3157);
    acc = helper_126_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3158);
    acc = helper_126_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3159);
    acc = helper_126_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3160);
    acc = helper_126_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3161);
    acc = helper_126_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3162);
    acc = helper_126_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3163);
    acc = helper_126_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3164);
    acc = helper_126_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3165);
    acc = helper_126_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3166);
    acc = helper_126_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3167);
    acc = helper_126_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3168);
    acc = helper_126_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3169);
    acc = helper_126_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3170);
    acc = helper_126_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3171);
    acc = helper_126_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3172);
    acc = helper_126_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3173);
    acc = helper_126_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3174);
    acc = helper_126_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3175);
    acc = helper_126_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3176);
    acc = helper_126_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3177);
    acc
}

pub fn helper_126_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(126);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3906)
}

pub fn helper_126_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(127);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3907)
}

pub fn helper_126_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(128);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3908)
}

pub fn helper_126_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(129);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3909)
}

pub fn helper_126_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(130);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3910)
}

pub fn helper_126_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(131);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3911)
}

pub fn helper_126_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(132);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3912)
}

pub fn helper_126_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(133);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3913)
}

pub fn helper_126_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(134);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3914)
}

pub fn helper_126_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(135);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3915)
}

pub fn helper_126_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(136);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3916)
}

pub fn helper_126_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(137);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3917)
}

pub fn helper_126_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(138);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3918)
}

pub fn helper_126_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(139);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3919)
}

pub fn helper_126_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(140);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3920)
}

pub fn helper_126_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(141);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3921)
}

pub fn helper_126_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(142);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3922)
}

pub fn helper_126_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(143);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3923)
}

pub fn helper_126_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(144);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3924)
}

pub fn helper_126_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(145);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3925)
}

pub fn helper_126_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(146);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3926)
}

pub fn helper_126_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(147);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3927)
}

pub fn helper_126_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(148);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3928)
}

pub fn helper_126_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(149);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3929)
}

pub fn helper_126_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(150);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3930)
}

pub fn helper_126_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(151);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3931)
}

pub fn helper_126_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(152);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3932)
}

pub fn helper_126_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(153);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3933)
}

pub fn helper_126_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(154);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3934)
}

pub fn helper_126_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(155);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3935)
}

pub fn helper_126_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(156);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3936)
}

pub fn helper_126_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(157);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3937)
}

pub fn helper_126_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(158);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3938)
}

pub fn helper_126_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(159);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3939)
}

pub fn helper_126_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(160);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3940)
}

pub fn helper_126_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(161);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3941)
}
