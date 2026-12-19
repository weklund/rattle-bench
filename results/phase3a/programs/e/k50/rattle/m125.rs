pub fn mix_125(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(142);
    acc = helper_125_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3125);
    acc = helper_125_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3126);
    acc = helper_125_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3127);
    acc = helper_125_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3128);
    acc = helper_125_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3129);
    acc = helper_125_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 3130);
    acc = helper_125_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 3131);
    acc = helper_125_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 3132);
    acc = helper_125_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 3133);
    acc = helper_125_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 3134);
    acc = helper_125_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 3135);
    acc = helper_125_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 3136);
    acc = helper_125_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 3137);
    acc = helper_125_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 3138);
    acc = helper_125_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 3139);
    acc = helper_125_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 3140);
    acc = helper_125_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 3141);
    acc = helper_125_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 3142);
    acc = helper_125_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 3143);
    acc = helper_125_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 3144);
    acc = helper_125_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 3145);
    acc = helper_125_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 3146);
    acc = helper_125_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 3147);
    acc = helper_125_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 3148);
    acc = helper_125_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 3149);
    acc = helper_125_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 3150);
    acc = helper_125_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 3151);
    acc = helper_125_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 3152);
    acc = helper_125_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 3153);
    acc = helper_125_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 3154);
    acc = helper_125_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 3155);
    acc = helper_125_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 3156);
    acc = helper_125_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 3157);
    acc = helper_125_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 3158);
    acc = helper_125_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 3159);
    acc = helper_125_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 3160);
    acc
}

pub fn helper_125_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(125);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3875)
}

pub fn helper_125_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(126);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3876)
}

pub fn helper_125_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(127);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3877)
}

pub fn helper_125_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(128);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3878)
}

pub fn helper_125_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(129);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3879)
}

pub fn helper_125_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(130);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3880)
}

pub fn helper_125_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(131);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3881)
}

pub fn helper_125_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(132);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3882)
}

pub fn helper_125_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(133);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3883)
}

pub fn helper_125_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(134);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3884)
}

pub fn helper_125_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(135);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3885)
}

pub fn helper_125_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(136);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3886)
}

pub fn helper_125_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(137);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3887)
}

pub fn helper_125_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(138);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3888)
}

pub fn helper_125_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(139);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3889)
}

pub fn helper_125_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(140);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3890)
}

pub fn helper_125_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(141);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3891)
}

pub fn helper_125_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(142);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3892)
}

pub fn helper_125_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(143);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3893)
}

pub fn helper_125_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(144);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3894)
}

pub fn helper_125_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(145);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3895)
}

pub fn helper_125_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(146);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 3896)
}

pub fn helper_125_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(147);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 3897)
}

pub fn helper_125_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(148);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 3898)
}

pub fn helper_125_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(149);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 3899)
}

pub fn helper_125_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(150);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 3900)
}

pub fn helper_125_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(151);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 3901)
}

pub fn helper_125_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(152);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 3902)
}

pub fn helper_125_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(153);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 3903)
}

pub fn helper_125_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(154);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 3904)
}

pub fn helper_125_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(155);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 3905)
}

pub fn helper_125_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(156);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 3906)
}

pub fn helper_125_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(157);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 3907)
}

pub fn helper_125_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(158);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 3908)
}

pub fn helper_125_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(159);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 3909)
}

pub fn helper_125_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(160);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 3910)
}
